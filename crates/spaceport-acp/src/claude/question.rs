//! Claude Code's `AskUserQuestion` call as the chat's shared question, and the
//! answers its control request reads back.
//!
//! The call arrives as a `can_use_tool` control request, and its answer goes
//! back as that request's `updatedInput`: the questions Claude asked with an
//! `answers` object keyed by each question's text. Every question becomes one
//! field, several choices and free text included, so a question with more than
//! one part is answered as a whole rather than in the reply.

use acp::v1 as wire;
use serde_json::{Map, Value, json};

use spaceport_chat_protocol::QuestionField;

use super::tools;
use crate::question::{AnswerField, Answered, Reply, Unread, elicitation, reply};

/// A question waiting for its answer: the control request it answers, and the
/// input its answers go back on.
#[derive(Debug)]
pub(super) struct Asked {
    /// The control request it answers.
    control: String,
    fields: Vec<QuestionField>,
    /// What Claude asked, which the answer goes back on top of.
    input: Value,
}

/// The question `input` asks, and the request the chat shows it with.
pub(super) fn ask(
    session: &str,
    control: String,
    call: Option<&str>,
    input: Value,
) -> Result<(wire::CreateElicitationRequest, Asked), Unread> {
    let fields = tools::questions(&input)?;
    let request = elicitation(session, call, message(&input, &fields), &fields);
    Ok((
        request,
        Asked {
            control,
            fields,
            input,
        },
    ))
}

impl Asked {
    /// The control response for the session's answer: the answers Claude
    /// reads, or its refusal to ask the question here.
    pub(super) fn answer(self, result: &Result<Value, wire::Error>) -> Value {
        let reply = reply(result);
        let Some(answers) = reply.answers(&self.fields) else {
            return super::control_success(&self.control, refused(&reply));
        };
        let mut answered = self.input.as_object().cloned().unwrap_or_else(Map::new);
        answered.insert(
            "answers".to_owned(),
            Value::Object(
                answers
                    .into_iter()
                    .map(|answer| (answer.id.to_owned(), Value::String(text(&answer))))
                    .collect(),
            ),
        );
        super::control_success(
            &self.control,
            json!({"behavior": "allow", "updatedInput": answered}),
        )
    }
}

/// What the question says it asks: Claude's own title when it gives one, else
/// the question or how many there are.
fn message(input: &Value, fields: &[QuestionField]) -> String {
    let title = input
        .get("title")
        .and_then(Value::as_str)
        .filter(|title| !title.is_empty());
    match title {
        Some(title) => title.to_owned(),
        None => match fields {
            [only] => only.label.clone(),
            fields => format!("Claude asks {} questions.", fields.len()),
        },
    }
}

/// What Claude is told when the question has no answer: it asks in the reply
/// instead, or the turn the question blocked stops.
fn refused(reply: &Reply) -> Value {
    match reply {
        Reply::Declined => json!({"behavior": "deny", "message": "The user chose not to answer."}),
        Reply::Cancelled => {
            json!({"behavior": "deny", "message": "The user cancelled.", "interrupt": true})
        }
        // No window showed the question, so the turn goes on and Claude asks
        // it in the reply, where the user can answer it.
        Reply::Refused => json!({
            "behavior": "deny",
            "message": "Ask these questions in your reply instead; the user will answer there.",
        }),
        // An answer the question's fields do not carry is no answer at all.
        Reply::Answered(_) => json!({
            "behavior": "deny",
            "message": "The user's answer could not be read; ask again in your reply.",
            "interrupt": true,
        }),
    }
}

/// One field's answer as the string Claude reads: its choice's label, its
/// choices joined as Claude joins them, or what the user typed.
fn text(answer: &AnswerField<'_>) -> String {
    match answer.answered {
        Answered::One(text) => text.to_owned(),
        Answered::Many(choices) => joined(choices),
    }
}

/// Several choices as the one answer Claude reads. Claude Code's own card
/// joins them with `", "`, quoting an element that itself holds `", "` or a
/// quote, and its reader takes that apart again.
fn joined(choices: &[String]) -> String {
    choices
        .iter()
        .map(|choice| {
            if choice.contains(", ") || choice.contains('"') {
                Value::String(choice.clone()).to_string()
            } else {
                choice.clone()
            }
        })
        .collect::<Vec<String>>()
        .join(", ")
}
