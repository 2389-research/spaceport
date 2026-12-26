// ABOUTME: Assemble the exact workspace context a person reviews before local inference.
// ABOUTME: Keep connection and conversation identities in memory, outside the model payload.
use super::*;
use crate::chat::{Source, Surface, Target};
use spaceport_chat_protocol::{EntryKind, PermissionId, QuestionId, Transcript, assist};
use spaceport_client::text::safe_text;

#[cfg(test)]
mod tests;

const MAX_TASKS: usize = 8;
const MAX_BYTES: usize = 8192;

#[derive(PartialEq, Eq)]
struct Binding {
    epoch: uuid::Uuid,
    generation: u64,
    permission: Option<PermissionId>,
    questions: Vec<QuestionId>,
    session: String,
    target: Target,
}

#[derive(Default, PartialEq, Eq)]
pub(super) struct Input {
    bindings: Vec<(terminal::Pane, Option<Binding>)>,
    pub(super) preview: String,
    pub(super) notes: Vec<String>,
    pub(super) titles_only: bool,
    pub(super) follow_ups: actions::FollowUps,
}

impl Input {
    pub(super) fn panes(&self) -> Vec<terminal::Pane> {
        self.bindings
            .iter()
            .filter(|(_, binding)| binding.is_none())
            .map(|(pane, _)| pane.clone())
            .collect()
    }

    pub(super) fn read(view: &SpaceportWindow, screens: &terminal::Screens) -> Option<Self> {
        let surface = view.briefing_surface.as_ref()?;
        let scope = surface.workspace.as_ref()?;
        let endpoint = view.endpoints.get(view.selected_endpoint)?;
        let snapshot = endpoint.briefing_snapshot()?;
        if !scope.belongs_to(endpoint)
            || view.briefing_workspace()? != scope.id
            || surface.endpoint != endpoint.id
            || !endpoint.live().status.is_connected()
        {
            return None;
        }
        let now = surface.now_ms();
        let List::Read {
            entries,
            link: crate::briefing::list::Link::Current,
            ambiguous: 0,
            unidentified: 0,
            ..
        } = surface.visit.list(endpoint, now)
        else {
            return None;
        };
        let tasks = report::tasks(&entries, snapshot, &scope.id, endpoint, now);
        if tasks.is_empty() || tasks.len() != report::workspace_agents(snapshot, &scope.id) {
            return None;
        }
        let mut lines = review_header(snapshot, &scope.id)?;
        let mut input = Self::default();
        let mut titles = Vec::new();
        let total = tasks.len();
        for (idx, task) in tasks.iter().take(MAX_TASKS).enumerate() {
            let agent = task_agent(snapshot, &scope.id, &task.pane)?;
            let status = crate::briefing::roster_list::attention_text(task.entry.label());
            let title = clean(&task.title, 96);
            let chat = verified(view, endpoint, snapshot, agent);
            let pane = terminal::Pane::from(agent);
            let screen = screens.get(&pane).filter(|_| chat.is_none());
            let tab = snapshot.tabs.iter().find(|t| t.tab_id == agent.tab_id)?;
            let label = if screen.is_some() {
                format!(
                    "Tab {} · {} · {title}",
                    tab.number,
                    safe_text(&agent.pane_id, 40)
                )
            } else {
                format!("{} · {title}", idx + 1)
            };
            let heading = format!("{label} — {status}");
            let details = chat
                .as_ref()
                .map(|(_, transcript)| excerpt(transcript))
                .unwrap_or_default();
            let mut block = vec![heading.clone()];
            if let Some(text) = screen {
                block.push(format!("Terminal · {text}"));
            } else {
                block.extend(details.lines());
            }
            add_status(&mut block, agent, endpoint, &task.pane, now);
            let block = block.join("\n");
            if lines.iter().map(String::len).sum::<usize>() + block.len() + 96 > MAX_BYTES {
                break;
            }
            lines.push(block);
            input
                .bindings
                .push((pane, chat.map(|(binding, _)| binding)));
            let named = is_task_title(&title, agent);
            input.follow_ups.observe(
                task,
                tab.number,
                &title,
                &details.requests,
                details.reply.as_ref().or(screen),
            );
            if let Some(text) = details.reply.as_ref().or(screen) {
                input.notes.push(if named {
                    format!("{title} — {text}")
                } else {
                    text.clone()
                });
            } else if named {
                titles.push(format!("{title} — {status}"));
            }
        }
        if input.bindings.len() < total {
            lines.insert(
                0,
                format!("Showing {} of {total} tasks", input.bindings.len()),
            );
        }
        // Activity and pane labels can be mistaken for outcomes. Keep them in
        // the review. Only send task titles alone when there are no excerpts.
        if input.notes.is_empty() {
            input.titles_only = true;
            input.notes = titles;
        }
        input.preview = lines.join("\n\n");
        Some(input)
    }
}

fn review_header(snapshot: &ClientShellSnapshot, workspace_id: &str) -> Option<Vec<String>> {
    let workspace = snapshot
        .workspaces
        .iter()
        .find(|ws| ws.workspace_id == workspace_id)?;
    let mut lines = Vec::new();
    if let Some(branch) = &workspace.branch {
        let branch = clean(branch, 72);
        let status = workspace
            .git_ahead_behind
            .map(|(a, b)| format!(" · {a} ahead · {b} behind"))
            .unwrap_or_default();
        lines.push(format!("Git branch {branch}{status}"));
    }
    Some(lines)
}

// A provider name and a status alone tell us nothing about the work.
fn is_task_title(title: &str, agent: &ClientShellAgent) -> bool {
    let provider = safe_text(spaceport_client::text::agent_name(agent), 80);
    !title.is_empty() && title != "[omitted]" && !title.eq_ignore_ascii_case(&provider)
}

#[derive(Default)]
struct Excerpt {
    prompt: Option<String>,
    reply: Option<String>,
    requests: Vec<String>,
}

impl Excerpt {
    fn lines(&self) -> Vec<String> {
        let mut lines = self.requests.clone();
        if let Some(prompt) = &self.prompt {
            lines.push(format!("Prompt · {prompt}"));
        }
        if let Some(reply) = &self.reply {
            lines.push(format!("Reply · {reply}"));
        }
        if lines.is_empty() {
            lines.push("No excerpt available".into());
        }
        lines
    }
}

// Never join chats on a pane ID alone. Recheck the same route and provider
// binding the native chat overlays use, without opening a new connection.
fn verified<'a>(
    view: &'a SpaceportWindow,
    endpoint: &Endpoint,
    snapshot: &ClientShellSnapshot,
    agent: &ClientShellAgent,
) -> Option<(Binding, &'a Transcript)> {
    let displayed = view.live.snapshot.as_ref()?;
    if !view.config.features.acp_chats
        || displayed.boot_id != snapshot.boot_id
        || displayed.revision != snapshot.revision
        || !view.chats.shown(&agent.pane_id)
    {
        return None;
    }
    let chat = view.chats.pane(&agent.pane_id)?;
    let route = spaceport_chat_core::discovery::route(&endpoint.connection.target, &view.live)?;
    if !chat.attached() || chat.target.surface != Surface::Herdr || chat.target.route != route {
        return None;
    }
    let transcript = chat.session.transcript();
    let session = &transcript.session.as_ref()?.id;
    if session.trim().is_empty() {
        return None;
    }
    let program = spaceport_chat_core::endpoint(&agent.tokens);
    let matches = match &chat.target.source {
        Source::Program(id) => program.as_ref() == Some(id),
        Source::Observed(binding) => {
            program.is_none()
                && view.config.chat.render_existing
                && view.chats.existing.error().is_none()
                && view.chats.existing.bindings().contains(binding)
                && binding.pane_id == agent.pane_id
                && agent.agent.as_deref() == Some(binding.agent.name())
                && &binding.session_id == session
        }
    };
    if !matches {
        return None;
    }
    Some((
        Binding {
            // Usage and client counts advance the cursor without changing the reviewed text.
            epoch: chat.session.since()?.epoch,
            generation: chat.generation(),
            permission: transcript.permissions.first().map(|request| request.id),
            questions: transcript.questions.iter().take(2).map(|q| q.id).collect(),
            session: session.clone(),
            target: chat.target.clone(),
        },
        transcript,
    ))
}

fn add_status(
    block: &mut Vec<String>,
    agent: &ClientShellAgent,
    endpoint: &Endpoint,
    pane: &str,
    now: u64,
) {
    if let Some(program) = program_status(agent) {
        block.push(program);
    }
    if let Ok(report) = endpoint.briefing_status(true, pane, now)
        && report.status().unread() > 0
        && report.status().gaps().is_empty()
    {
        block.push(format!(
            "Unread status changes · {}",
            report.status().unread()
        ));
    }
}

fn program_status(agent: &ClientShellAgent) -> Option<String> {
    use spaceport_backend::program::{Evidence, Kind, State};
    use spaceport_client::protocol::AgentStatus;
    let event = Evidence::from_tokens(&agent.tokens)?;
    let reason = match (agent.agent_status, event.state, event.kind) {
        (AgentStatus::Blocked, State::Blocked, Some(Kind::Permission)) => "Permission requested",
        (AgentStatus::Blocked, State::Blocked, Some(Kind::Question)) => "Question pending",
        (AgentStatus::Blocked, State::Blocked, Some(Kind::Auth)) => "Authentication requested",
        (AgentStatus::Working, State::Working, _) => "Working",
        _ => return None,
    };
    Some(
        event
            .progress
            .map_or_else(|| reason.to_owned(), |n| format!("{reason} · {n}%")),
    )
}

fn excerpt(chat: &Transcript) -> Excerpt {
    let mut details = Excerpt::default();
    for question in chat.questions.iter().take(2) {
        let text = if question.message.trim().is_empty() {
            question
                .fields
                .first()
                .map(|f| f.label.as_str())
                .unwrap_or_default()
        } else {
            &question.message
        };
        details
            .requests
            .push(fl!("briefing-action-decide", text = clean(text, 180)));
    }
    if let Some(permission) = chat.permissions.first() {
        details.requests.push(fl!(
            "briefing-action-permission",
            text = clean(&permission.title, 100)
        ));
    }
    let mut reply = None;
    // Stop at the newest submitted prompt. A previous answer belongs to another turn.
    for entry in chat.entries.iter().rev().take(64) {
        match &entry.kind {
            EntryKind::Agent { text } if reply.is_none() && !text.is_empty() => reply = Some(text),
            EntryKind::User { text, files } => {
                let prompt = clean(assist::typed(text, *files), 180);
                if !prompt.is_empty() {
                    details.prompt = Some(prompt);
                }
                break;
            }
            _ => {}
        }
    }
    details.reply = reply
        .map(|text| clean(text, 480))
        .filter(|s| !s.is_empty() && s != "[omitted]");
    details
}

// Omit obvious private lines before the preview. The person reviews the
// remaining text because a heuristic cannot recognize every sensitive value.
pub(super) fn clean(text: &str, limit: usize) -> String {
    let bounded = text.chars().take(limit * 4).collect::<String>();
    if bounded.lines().any(|line| {
        let lower = line.to_ascii_lowercase();
        lower.contains("private key")
            && (lower.contains("-----begin") || lower.contains("-----end"))
    }) {
        return "[omitted]".into();
    }
    let mut words = Vec::new();
    for line in bounded.lines() {
        let lower = line.to_ascii_lowercase();
        if [
            "api_key",
            "api-key",
            "password",
            "bearer ",
            "token=",
            "secret=",
            "private key",
            "://",
            "sk-",
            "ghp_",
            "github_pat_",
            "/users/",
            "/home/",
            "~/",
            ":\\",
        ]
        .iter()
        .any(|s| lower.contains(s))
            || line.split_whitespace().any(|w| w.starts_with('/'))
        {
            words.push("[omitted]");
        } else {
            words.extend(line.split_whitespace());
        }
    }
    let mut safe = safe_text(&words.join(" "), limit + 1);
    if safe.chars().count() > limit || bounded.len() < text.len() {
        safe = safe.chars().take(limit.saturating_sub(1)).collect();
        safe.push('…');
    }
    safe
}

pub(super) fn paragraph(answer: &str) -> Result<String, crate::briefing::Error> {
    use crate::briefing::Error;
    let text: String = serde_json::from_str(answer).map_err(|_| Error::Invalid)?;
    if text.trim().is_empty()
        || text.len() > 1200
        || text.chars().any(spaceport_client::text::unsafe_char)
    {
        return Err(Error::Invalid);
    }
    Ok(text)
}
