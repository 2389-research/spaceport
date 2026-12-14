// ABOUTME: Translates Codex app-server messages and session requests without owning I/O.
// ABOUTME: Keeps wire identity separate from Spaceport's displayed client title.
//! The translation between the session's ACP and Codex's app server, free
//! of threads and pipes.

use std::collections::{HashMap, HashSet};

use acp::v1 as wire;
use serde_json::{Value, json};

use super::{approval, background::Background, items, question, settings::Settings};
use crate::{
    harness::{Out, Translator, out},
    project::{PromptUsage, Tag},
    rpc::Inbound,
};

mod opening;
mod turn;

/// What a request to Codex is waiting for.
#[derive(Debug)]
enum Pending {
    Initialize,
    Models,
    /// `thread/start` or `thread/resume`, answering `session/new` or `load`.
    Thread,
    /// `turn/start`, answering nothing itself: the turn ends the prompt.
    Turn,
    Interrupt,
}

#[derive(Debug, Default)]
pub(super) struct Bridge {
    asks: HashMap<i64, approval::Ask>,
    background: Background,
    next_id: i64,
    next_request: i64,
    opening: opening::State,
    pending: HashMap<i64, Pending>,
    /// Questions waiting for their answers, by the request that shows them.
    questions: HashMap<i64, question::Asked>,
    settings: Settings,
    /// Items whose text came in pieces, so their whole text is not shown
    /// again.
    streamed: HashSet<String>,
    /// The turn's tokens, from the last usage update.
    tokens: Option<PromptUsage>,
    turn: turn::Turn,
}

impl Translator for Bridge {
    fn start(&mut self) -> Vec<Out> {
        vec![self.call(
            "initialize",
            json!({
                "clientInfo": {"name": "herdr-acp", "title": spaceport_client::APP_NAME, "version": env!("CARGO_PKG_VERSION")},
                "capabilities": {"experimentalApi": false, "requestAttestation": false},
            }),
            Pending::Initialize,
        )]
    }

    fn on_session(&mut self, inbound: Inbound) -> Vec<Out> {
        match inbound {
            Inbound::Request { id, method, params } => self.request(id, &method, params),
            Inbound::Notification { method, .. } if method == "session/cancel" => self.cancel(),
            Inbound::Response { id, result } => {
                let wire::RequestId::Number(id) = id else {
                    return Vec::new();
                };
                if let Some(asked) = self.questions.remove(&id) {
                    return vec![Out::Harness(asked.answer(&result))];
                }
                self.asks
                    .remove(&id)
                    .map(|ask| Out::Harness(ask.answer(&result)))
                    .into_iter()
                    .collect()
            }
            Inbound::Notification { .. } | Inbound::Closed(_) => Vec::new(),
        }
    }

    fn on_harness(&mut self, message: &Value) -> Vec<Out> {
        let method = message.get("method").and_then(Value::as_str);
        let id = message.get("id").filter(|id| !id.is_null());
        let params = message.get("params").unwrap_or(&Value::Null);
        match (method, id) {
            (Some(method), Some(id)) => self.server_request(method, id.clone(), params),
            (Some(method), None) => self.notification(method, params),
            (None, Some(id)) => self.response(id, message),
            (None, None) => Vec::new(),
        }
    }
}

impl Bridge {
    fn call(&mut self, method: &str, params: Value, pending: Pending) -> Out {
        self.next_id += 1;
        self.pending.insert(self.next_id, pending);
        Out::Harness(json!({"id": self.next_id, "method": method, "params": params}))
    }

    fn session(&self) -> &str {
        self.opening.session().unwrap_or_default()
    }

    fn request(&mut self, id: wire::RequestId, method: &str, params: Value) -> Vec<Out> {
        let field = |key: &str| params.get(key).and_then(Value::as_str).map(str::to_owned);
        match method {
            "initialize" => vec![out::reply(id, out::initialized())],
            "session/new" | "session/load" => {
                self.transition_opening(opening::Event::Ask(opening::Request {
                    acp: id,
                    cwd: field("cwd").unwrap_or_default(),
                    resume: (method == "session/load")
                        .then(|| field("sessionId"))
                        .flatten(),
                }))
            }
            "session/prompt" => self.prompt(id, &params),
            "session/set_mode" => {
                let mode = field("modeId").unwrap_or_default();
                let result = if self.settings.set_mode(&mode) {
                    Ok(json!({}))
                } else {
                    Err(wire::Error::invalid_params())
                };
                vec![out::reply(id, result)]
            }
            "session/set_config_option" => {
                let result = match out::chosen(params) {
                    Some((setting, value)) if self.settings.set(&setting, &value) => {
                        Ok(json!({"configOptions": self.settings.options()}))
                    }
                    _ => Err(wire::Error::invalid_params()),
                };
                vec![out::reply(id, result)]
            }
            _ => vec![out::reply(id, Err(wire::Error::method_not_found()))],
        }
    }

    fn transition_opening(&mut self, event: opening::Event) -> Vec<Out> {
        self.opening
            .transition(event)
            .into_iter()
            .map(|effect| match effect {
                opening::Effect::Initialized => Out::Harness(json!({"method": "initialized"})),
                opening::Effect::Models => self.call("model/list", json!({}), Pending::Models),
                opening::Effect::Thread(request) => {
                    let (method, params) = match request.resume {
                        Some(thread) => (
                            "thread/resume",
                            json!({"threadId": thread, "cwd": request.cwd}),
                        ),
                        None => ("thread/start", json!({"cwd": request.cwd})),
                    };
                    self.call(method, params, Pending::Thread)
                }
                opening::Effect::Opened {
                    acp,
                    thread,
                    models,
                } => {
                    self.settings = Settings::new(&models, &thread);
                    out::reply(
                        acp,
                        out::opened(
                            self.session(),
                            Some(self.settings.modes()),
                            &self.settings.options(),
                        ),
                    )
                }
                opening::Effect::Failed(acp, message) => {
                    out::reply(acp, Err(out::failure(message)))
                }
            })
            .collect()
    }

    fn prompt(&mut self, id: wire::RequestId, params: &Value) -> Vec<Out> {
        let Some(thread) = self.opening.session().map(str::to_owned) else {
            return vec![out::reply(id, Err(wire::Error::invalid_params()))];
        };
        if !self.turn.is_idle() {
            return vec![out::reply(id, Err(out::failure(out::BUSY)))];
        }
        let Ok(request) = serde_json::from_value::<wire::PromptRequest>(params.clone()) else {
            return vec![out::reply(id, Err(wire::Error::invalid_params()))];
        };
        if let turn::Effect::Busy(id) = self.turn.transition(turn::Event::Start {
            prompt: id,
            request: self.next_id + 1,
        }) {
            return vec![out::reply(id, Err(out::failure(out::BUSY)))];
        }
        self.tokens = None;
        let input: Vec<Value> = request.prompt.iter().filter_map(input).collect();
        let mut turn = self.settings.turn();
        turn.insert("threadId".to_owned(), json!(thread));
        turn.insert("input".to_owned(), Value::Array(input));
        vec![self.call("turn/start", Value::Object(turn), Pending::Turn)]
    }

    fn cancel(&mut self) -> Vec<Out> {
        let effect = self.turn.transition(turn::Event::Cancel);
        self.turn_effect(effect)
    }

    fn turn_effect(&mut self, effect: turn::Effect) -> Vec<Out> {
        match effect {
            turn::Effect::Interrupt(turn) => vec![self.call(
                "turn/interrupt",
                json!({"threadId": self.session(), "turnId": turn}),
                Pending::Interrupt,
            )],
            _ => Vec::new(),
        }
    }

    fn response(&mut self, id: &Value, message: &Value) -> Vec<Out> {
        let Some(id) = id.as_i64() else {
            return Vec::new();
        };
        let Some(pending) = self.pending.remove(&id) else {
            return Vec::new();
        };
        let result = match message.get("error") {
            Some(error) => Err(out::failure(
                error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("Codex refused the request.")
                    .to_owned(),
            )),
            None => Ok(message.get("result").cloned().unwrap_or(Value::Null)),
        };
        match pending {
            Pending::Initialize => self.transition_opening(opening::Event::Initialize(result)),
            Pending::Models => self.transition_opening(opening::Event::Models(result)),
            Pending::Thread => self.transition_opening(opening::Event::Thread(result)),
            Pending::Turn => match result {
                Ok(started) => self.turn_started(Some(id), started.pointer("/turn/id")),
                // A turn Codex refuses to start is the session's to explain: a
                // provider with no credentials left needs a sign-in.
                Err(error) => match self.turn.transition(turn::Event::Refused(id)) {
                    turn::Effect::Completed(id) => {
                        vec![out::reply(id, Err(out::refused(error.message)))]
                    }
                    _ => Vec::new(),
                },
            },
            Pending::Interrupt => Vec::new(),
        }
    }

    fn turn_started(&mut self, request: Option<i64>, turn: Option<&Value>) -> Vec<Out> {
        let Some(turn) = turn.and_then(Value::as_str) else {
            return Vec::new();
        };
        let effect = self.turn.transition(turn::Event::Started {
            request,
            id: turn.to_owned(),
        });
        self.turn_effect(effect)
    }

    fn server_request(&mut self, method: &str, id: Value, params: &Value) -> Vec<Out> {
        if method == question::METHOD {
            return self.ask_question(id, params);
        }
        let Some((call, options, ask)) = approval::ask(method, id.clone(), params) else {
            return vec![Out::Harness(json!({
                "id": id,
                "error": {"code": -32601, "message": format!("{} does not support this request.", spaceport_client::APP_NAME)},
            }))];
        };
        self.next_request += 1;
        self.asks.insert(self.next_request, ask);
        let request = wire::RequestPermissionRequest::new(self.session().to_owned(), call, options);
        vec![out::ask(
            self.next_request,
            "session/request_permission",
            &request,
        )]
    }

    /// Codex's question, shown to the clients that show questions; its answer
    /// comes back as the answers Codex reads. A question this chat cannot show
    /// is refused with an error, never answered with an empty set of answers.
    fn ask_question(&mut self, id: Value, params: &Value) -> Vec<Out> {
        let (request, asked) = match question::ask(self.session(), id.clone(), params) {
            Ok(asked) => asked,
            Err(unread) => {
                let error = json!({"code": question::UNANSWERED, "message": unread.refusal()});
                return vec![Out::Harness(json!({"id": id, "error": error}))];
            }
        };
        self.next_request += 1;
        self.questions.insert(self.next_request, asked);
        vec![out::elicit(self.next_request, &request)]
    }

    fn notification(&mut self, method: &str, params: &Value) -> Vec<Out> {
        let thread = params.get("threadId").and_then(Value::as_str);
        if let Some(thread) = thread.filter(|thread| Some(*thread) != self.opening.session()) {
            return self.child(method, params, thread);
        }
        let session = self.session().to_owned();
        let text = |key: &str| params.get(key).and_then(Value::as_str);
        match method {
            "item/agentMessage/delta"
            | "item/reasoning/summaryTextDelta"
            | "item/reasoning/textDelta" => {
                let (Some(item), Some(delta)) = (
                    text("itemId"),
                    text("delta").filter(|delta| !delta.is_empty()),
                ) else {
                    return Vec::new();
                };
                self.streamed.insert(item.to_owned());
                let thought = method != "item/agentMessage/delta";
                vec![out::chunk(&session, thought, delta, Some(item))]
            }
            "item/started" => {
                let Some(item) = params.get("item") else {
                    return Vec::new();
                };
                let tag = self.background.started(item);
                items::started(item)
                    .map(|call| {
                        let call = if tag == Tag::default() {
                            call
                        } else {
                            call.meta(tag.meta())
                        };
                        out::update(&session, wire::SessionUpdate::ToolCall(call))
                    })
                    .into_iter()
                    .collect()
            }
            "item/completed" => self.item_completed(params.get("item")),
            "turn/started" => self.turn_started(None, params.pointer("/turn/id")),
            "turn/completed" => self.turn_completed(params.get("turn")),
            "turn/plan/updated" => vec![out::update(
                &session,
                wire::SessionUpdate::Plan(items::plan(params)),
            )],
            "thread/tokenUsage/updated" => self.usage(params.get("tokenUsage")),
            "thread/compacted" => vec![out::notice(
                &session,
                wire::NoticeSeverity::Info,
                "Codex compacted the conversation.",
            )],
            "warning" => text("message")
                .map(|message| out::notice(&session, wire::NoticeSeverity::Warning, message))
                .into_iter()
                .collect(),
            "error" if params.get("willRetry") != Some(&Value::Bool(true)) => params
                .pointer("/error/message")
                .and_then(Value::as_str)
                .map(|message| out::notice(&session, wire::NoticeSeverity::Error, message))
                .into_iter()
                .collect(),
            _ => Vec::new(),
        }
    }

    fn item_completed(&mut self, item: Option<&Value>) -> Vec<Out> {
        let Some(item) = item else {
            return Vec::new();
        };
        let session = self.session().to_owned();
        let id = item.get("id").and_then(Value::as_str).unwrap_or_default();
        let streamed = self.streamed.remove(id);
        match item.get("type").and_then(Value::as_str) {
            Some("agentMessage") if !streamed => item
                .get("text")
                .and_then(Value::as_str)
                .filter(|text| !text.is_empty())
                .map(|text| out::chunk(&session, false, text, Some(id)))
                .into_iter()
                .collect(),
            Some("reasoning") if !streamed => {
                let summary: Vec<&str> = item
                    .get("summary")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                (!summary.is_empty())
                    .then(|| out::chunk(&session, true, &summary.join("\n\n"), Some(id)))
                    .into_iter()
                    .collect()
            }
            _ => {
                let (own, others) = self.background.completed(item);
                let mut outs: Vec<Out> = items::completed(item)
                    .map(|update| {
                        // The item's own tag says how its process ended; the
                        // background report joins it rather than replacing it.
                        let update = match own {
                            Some(report) => {
                                let mut tag = Tag::read(update.meta.as_ref());
                                tag.activity = Some(report);
                                update.meta(tag.meta())
                            }
                            None => update,
                        };
                        out::update(&session, wire::SessionUpdate::ToolCallUpdate(update))
                    })
                    .into_iter()
                    .collect();
                outs.extend(
                    others
                        .into_iter()
                        .map(|other| out::activity(self.session(), other)),
                );
                outs
            }
        }
    }

    /// An event of another thread: a sub-agent's calls show under the call
    /// that spawned it, and its turn's end ends it. Other threads are not
    /// this session's.
    fn child(&mut self, method: &str, params: &Value, thread: &str) -> Vec<Out> {
        let Some(parent) = self.background.parent(thread).map(str::to_owned) else {
            return Vec::new();
        };
        let session = self.session().to_owned();
        let item = params.get("item");
        match method {
            "item/started" => item
                .and_then(items::started)
                .map(|call| {
                    let tag = Tag {
                        parent: Some(parent),
                        ..Tag::default()
                    };
                    out::update(
                        &session,
                        wire::SessionUpdate::ToolCall(call.meta(tag.meta())),
                    )
                })
                .into_iter()
                .collect(),
            "item/completed" => item
                .and_then(items::completed)
                .map(|update| out::update(&session, wire::SessionUpdate::ToolCallUpdate(update)))
                .into_iter()
                .collect(),
            "turn/completed" => {
                let status = params.pointer("/turn/status").and_then(Value::as_str);
                self.background
                    .child_turn_completed(thread, status)
                    .map(|ended| out::activity(self.session(), ended))
                    .into_iter()
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    fn usage(&mut self, usage: Option<&Value>) -> Vec<Out> {
        let Some(usage) = usage else {
            return Vec::new();
        };
        let count = |path: &str| usage.pointer(path).and_then(Value::as_u64).unwrap_or(0);
        self.tokens = Some(PromptUsage {
            cached_read_tokens: count("/last/cachedInputTokens"),
            input_tokens: count("/last/inputTokens")
                .saturating_sub(count("/last/cachedInputTokens")),
            output_tokens: count("/last/outputTokens"),
            thought_tokens: Some(count("/last/reasoningOutputTokens")),
            total_tokens: count("/last/totalTokens"),
        });
        let Some(size) = usage.get("modelContextWindow").and_then(Value::as_u64) else {
            return Vec::new();
        };
        let used = count("/last/inputTokens") + count("/last/outputTokens");
        vec![out::update(
            self.session(),
            wire::SessionUpdate::UsageUpdate(wire::UsageUpdate::new(used, size)),
        )]
    }

    fn turn_completed(&mut self, turn: Option<&Value>) -> Vec<Out> {
        let completed = turn
            .and_then(|turn| turn.get("id"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let effect = self.turn.transition(turn::Event::Complete(completed));
        if matches!(effect, turn::Effect::Stale) {
            return Vec::new();
        }
        let backgrounded = self.background.turn_ended();
        let mut outs: Vec<Out> = backgrounded
            .into_iter()
            .map(|started| out::activity(self.session(), started))
            .collect();
        let turn::Effect::Completed(id) = effect else {
            return outs;
        };
        self.streamed.clear();
        let status = turn
            .and_then(|turn| turn.get("status"))
            .and_then(Value::as_str);
        let result = match status {
            Some("interrupted") => Ok(wire::StopReason::Cancelled),
            Some("failed") => Err(turn
                .and_then(|turn| turn.pointer("/error/message"))
                .and_then(Value::as_str)
                .unwrap_or("Codex's turn failed.")
                .to_owned()),
            _ => Ok(wire::StopReason::EndTurn),
        };
        outs.push(out::turn_ended(id, result, self.tokens.take()));
        outs
    }
}

/// One block of an ACP prompt as Codex's input. A file sent as a link is a
/// mention, which Codex reads itself.
fn input(block: &wire::ContentBlock) -> Option<Value> {
    let text = |text: String| Some(json!({"type": "text", "text": text, "text_elements": []}));
    match block {
        wire::ContentBlock::Text(content) => text(content.text.clone()),
        wire::ContentBlock::Image(image) => Some(json!({
            "type": "image",
            "url": format!("data:{};base64,{}", image.mime_type, image.data),
        })),
        wire::ContentBlock::Resource(resource) => match &resource.resource {
            wire::EmbeddedResourceResource::TextResourceContents(file) => {
                text(out::embedded_file(&file.uri, &file.text))
            }
            _ => None,
        },
        wire::ContentBlock::ResourceLink(link) => Some(json!({
            "type": "mention",
            "name": link.name,
            "path": out::file_path(&link.uri),
        })),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
