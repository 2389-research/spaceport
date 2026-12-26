// ABOUTME: Read only visible Herdr rows on explicit review, without a transcript observer.
// ABOUTME: Bind each excerpt to the same workspace, tab, agent and terminal across the read.
#[cfg(test)]
mod tests;

use spaceport_client::{ScriptLimits, protocol::ClientShellAgent};
use spaceport_remote::{
    host_script::Host,
    snapshot::{AgentSession, Envelope},
};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

/// The CLI cannot follow a client socket override or verify a forwarded peer.
pub(super) fn host(target: &spaceport_client::ConnectTarget, trusted_local: bool) -> Option<Host> {
    host_with_config(
        target,
        trusted_local,
        std::env::var_os("XDG_CONFIG_HOME").as_deref(),
    )
}

fn host_with_config(
    target: &spaceport_client::ConnectTarget,
    trusted_local: bool,
    cli_home: Option<&std::ffi::OsStr>,
) -> Option<Host> {
    // A GUI launched from Finder can adopt a login shell's configuration
    // directory without exporting it to the CLI.
    if !target.is_remote()
        && (!trusted_local
            || spaceport_client::local_var("XDG_CONFIG_HOME").as_deref() != cli_home
            || target.socket_path().ok()? != target.local_session_socket_path().ok()?)
    {
        return None;
    }
    spaceport_remote::host_script::host_for(target).ok()
}

#[derive(Default)]
pub(super) struct Cancel(pub(super) Arc<AtomicBool>);
impl Drop for Cancel {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
pub(super) struct Pane {
    pane_id: String,
    workspace_id: String,
    tab_id: String,
    #[serde(default)]
    agent: String,
    state_change_seq: u64,
}

impl From<&ClientShellAgent> for Pane {
    fn from(agent: &ClientShellAgent) -> Self {
        Self {
            pane_id: agent.pane_id.clone(),
            workspace_id: agent.workspace_id.clone(),
            tab_id: agent.tab_id.clone(),
            agent: agent.agent.clone().unwrap_or_default(),
            state_change_seq: agent.state_change_seq,
        }
    }
}

pub(super) type Screens = HashMap<Pane, String>;

#[derive(serde::Deserialize)]
struct Snapshot {
    snapshot: Agents,
}
#[derive(serde::Deserialize)]
struct Agents {
    agents: Vec<Report>,
    panes: Vec<Viewport>,
}

#[derive(serde::Deserialize)]
struct Viewport {
    pane_id: String,
    terminal_id: String,
    scroll: Option<Scroll>,
}

#[derive(serde::Deserialize)]
struct Scroll {
    offset_from_bottom: u64,
}
#[derive(serde::Deserialize, PartialEq, Eq)]
struct Report {
    #[serde(flatten)]
    pane: Pane,
    terminal_id: String,
    agent_session: Option<AgentSession>,
}
impl Agents {
    fn find(&self, pane: &Pane) -> Option<&Report> {
        let mut matches = self
            .agents
            .iter()
            .filter(|r| r.pane.pane_id == pane.pane_id);
        let item = matches.next()?;
        let mut views = self.panes.iter().filter(|v| v.pane_id == pane.pane_id);
        let view = views.next()?;
        if views.next().is_some()
            || view.terminal_id != item.terminal_id
            || view.scroll.as_ref()?.offset_from_bottom != 0
        {
            return None;
        }
        (matches.next().is_none()
            && &item.pane == pane
            && !item.terminal_id.is_empty()
            && !pane.agent.is_empty())
        .then_some(item)
    }
}

fn roster(bytes: &[u8]) -> Option<Agents> {
    Some(
        serde_json::from_slice::<Envelope<Snapshot>>(bytes)
            .ok()?
            .result
            .snapshot,
    )
}

/// Run on the background executor. Neither command focuses or scrolls a pane.
pub(super) fn capture(host: &Host, panes: &[Pane], cancelled: &AtomicBool) -> Option<Screens> {
    let query = |script: &str| {
        let mut out = Vec::new();
        let limits = ScriptLimits {
            output: 1024 * 1024,
            idle: Duration::from_secs(6),
        };
        host.stream(script, std::io::empty(), &mut out, limits, cancelled)
            .ok()?;
        Some(out)
    };
    let snapshot = Host::herdr_line(&["api", "snapshot"]);
    let before = roster(&query(&snapshot)?)?;
    let targets: Vec<_> = panes.iter().filter_map(|p| before.find(p)).collect();
    if targets.is_empty() {
        return Some(Screens::new());
    }
    let mut script = String::new();
    for report in &targets {
        script.push_str(&Host::herdr_line(&[
            "pane",
            "read",
            &report.pane.pane_id,
            "--source",
            "visible",
            "--lines",
            "24",
            "--format",
            "text",
        ]));
        script.push_str("printf '\\036'\n");
    }
    script.push_str(&snapshot);
    let bytes = query(&script)?;
    let mut parts = bytes.split(|b| *b == 0x1e);
    let after = roster(parts.next_back()?)?;
    let mut screens = Screens::new();
    for report in targets {
        let text = std::str::from_utf8(parts.next()?).ok()?;
        if after.find(&report.pane) == Some(report)
            && let Some(text) = clip(text)
        {
            screens.insert(report.pane.clone(), text);
        }
    }
    // A stray separator must never shift one pane's text into a different pane.
    parts.next().is_none().then_some(screens)
}

/// Keep recent prose and results. The screen can also contain an unsubmitted
/// multiline prompt, key hints, credentials and unrelated terminal controls.
fn clip(text: &str) -> Option<String> {
    if text.to_ascii_lowercase().contains("private key") {
        return None;
    }
    let mut lines = Vec::new();
    let mut draft = false;
    for raw in text
        .lines()
        .rev()
        .take(24)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let line = raw.trim().trim_matches(['│', '┃']).trim();
        if line.starts_with(['❯', '›', '>', '❱']) {
            draft = true;
            continue;
        }
        if line.starts_with(['•', '⏺']) {
            draft = false;
        }
        if line.starts_with(['$', '%'])
            || line
                .split_whitespace()
                .next()
                .is_some_and(|s| s.ends_with('>'))
        {
            continue;
        }
        if draft || line.len() > 480 || line.chars().any(spaceport_client::text::unsafe_char) {
            continue;
        }
        let line = line.trim_matches(['•', '⏺', '│', '┃']).trim();
        let lower = line.to_ascii_lowercase();
        if !line.chars().any(char::is_alphabetic)
            || [
                "for shortcuts",
                "context left",
                "esc to",
                "ctrl+",
                "ctrl-",
                "shift+",
                "shift-",
                "⏵",
                "enter to",
                "bypass permissions",
                "token:",
                "token =",
                "secret =",
                ".env",
                "api key",
                "secret:",
                "authorization:",
            ]
            .iter()
            .any(|hint| lower.contains(hint))
        {
            continue;
        }
        let clean = super::context::clean(line, 480);
        if !clean.contains("[omitted]") && !clean.is_empty() && lines.last() != Some(&clean) {
            lines.push(clean);
        }
    }
    let mut size = 0;
    let mut rows = Vec::new();
    for line in lines.into_iter().rev().take(3) {
        size += line.len() + usize::from(!rows.is_empty());
        if size > 480 {
            break;
        }
        rows.push(line);
    }
    rows.reverse();
    (!rows.is_empty()).then(|| rows.join(" "))
}
