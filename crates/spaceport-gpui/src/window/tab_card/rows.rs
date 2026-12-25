// ABOUTME: Lists a tab's panes for its card, from the state the window already holds.
// ABOUTME: Bounds and cleans every name, folder and message, and leaves out what is unknown.
//! One row for each pane of a tab. Nothing here asks a server anything: the
//! rows read the same snapshot, reports and roster the strip and the sidebar
//! draw. Every text is untrusted, so each becomes one bounded line.

use crate::{
    browser::TabId,
    i18n::fl,
    icons::AgentIcon,
    sidebar::{agent_name, pane_name, state_label, status_text},
};
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_client::{
    protocol::{AgentStatus, ClientShellSnapshot},
    text::unsafe_char,
};

/// The most of any one line a card reads, in characters or, for a message,
/// in grapheme clusters. Rows cut to their width long before this.
pub(super) const LINE_LIMIT: usize = 160;

pub(super) const TERMINAL: &str = "icons/terminal.svg";

/// The pane a row opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum PaneTarget {
    Core(TabId, TerminalId),
    Herdr(String),
    /// The Rex device's target and the pane's place on it.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    Rex(Option<String>, crate::rex::Key),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PaneRow {
    /// The pane went away while its card was open.
    pub(super) closed: bool,
    pub(super) folder: Option<String>,
    pub(super) icon: &'static str,
    pub(super) message: Option<String>,
    pub(super) program: String,
    pub(super) status: AgentStatus,
    pub(super) target: PaneTarget,
    /// Blocked or failed, so it leads the card.
    pub(super) urgent: bool,
    /// The status in words; none for a pane that reports no status.
    pub(super) word: Option<String>,
}

pub(super) fn herdr_rows(snapshot: &ClientShellSnapshot, tab: &str) -> Vec<PaneRow> {
    let rows = snapshot
        .panes
        .iter()
        .filter(|pane| pane.tab_id == tab)
        .map(|pane| {
            let agent = snapshot
                .agents
                .iter()
                .find(|agent| agent.pane_id == pane.pane_id);
            let label = pane.label.as_deref().and_then(line);
            let folder = [&pane.foreground_cwd, &pane.cwd]
                .into_iter()
                .flatten()
                .find_map(|path| folder(path));
            let target = PaneTarget::Herdr(pane.pane_id.clone());
            let Some(agent) = agent else {
                return PaneRow {
                    closed: false,
                    folder,
                    icon: TERMINAL,
                    message: None,
                    program: label.unwrap_or_else(terminal),
                    status: AgentStatus::Unknown,
                    target,
                    urgent: false,
                    word: None,
                };
            };
            let name = line(agent_name(agent)).unwrap_or_else(terminal);
            let status = agent.agent_status;
            let fallback = known(status).map(status_text).unwrap_or_default();
            PaneRow {
                closed: false,
                folder,
                icon: AgentIcon::from_identity(agent.agent.as_deref()).path(),
                message: spaceport_truncate::agent_terminal_title(agent)
                    .or_else(|| pane_name(agent, snapshot, &name))
                    .filter(|message| *message != name),
                program: match label.filter(|label| *label != name) {
                    Some(label) => format!("{name} · {label}"),
                    None => name,
                },
                status,
                target,
                urgent: status == AgentStatus::Blocked,
                word: line(&state_label(agent, &fallback)),
            }
        })
        .collect();
    ordered(rows)
}

/// A herdr-core pane. `title` and `status` are what its own chrome shows.
pub(super) fn core_row(
    tab: TabId,
    terminal_id: &TerminalId,
    info: Option<&TerminalInfo>,
    title: &str,
    status: AgentStatus,
) -> PaneRow {
    let job = info.and_then(|info| info.foreground.as_deref());
    let program = job
        .and_then(|job| job.name.as_deref())
        .or_else(|| info.and_then(|info| info.name.as_deref()))
        .and_then(line);
    let path = job
        .and_then(|job| job.cwd.as_deref())
        .or_else(|| info.and_then(|info| info.cwd.as_deref()));
    // With nothing better to call it, a pane's title is its folder's name or
    // its ID, neither of which is a message.
    let named = title == terminal_id.as_str()
        || path
            .and_then(|path| path.file_name())
            .is_some_and(|name| name.to_string_lossy() == title);
    let exit = info.and_then(|info| match &info.state {
        RunState::Exited(exit) => exit.code.filter(|code| *code != 0),
        RunState::Running | RunState::Lost => None,
    });
    let program = program.unwrap_or_else(terminal);
    PaneRow {
        closed: false,
        folder: path.and_then(|path| folder(&path.to_string_lossy())),
        icon: TERMINAL,
        message: line(title).filter(|title| !named && *title != program),
        program,
        status: match exit {
            Some(_) => AgentStatus::Blocked,
            None => status,
        },
        target: PaneTarget::Core(tab, terminal_id.clone()),
        urgent: exit.is_some() || status == AgentStatus::Blocked,
        word: match exit {
            Some(code) => Some(fl!("core-terminals-exited", code = code)),
            None => known(status).map(status_text),
        },
    }
}

/// Panes that need the user first; the rest keep their order.
pub(super) fn ordered(mut rows: Vec<PaneRow>) -> Vec<PaneRow> {
    rows.sort_by_key(|row| !row.urgent);
    rows
}

/// Whether a card says more than the tab named `title` does. A lone shell
/// has only its folder to add, and a card for each would open over the
/// terminal all day.
pub(super) fn worth_showing(rows: &[PaneRow], title: &str) -> bool {
    match rows {
        [] => false,
        [row] => {
            let says_more = row.message.as_deref().is_some_and(|text| text != title);
            says_more || (row.word.is_some() && row.folder.is_some())
        }
        _ => true,
    }
}

/// Brings an open card up to date. Each row stays where it is, so what is
/// under the pointer never changes: a pane that went away keeps its row and
/// says so, and a new pane goes last.
pub(super) fn update(rows: &mut Vec<PaneRow>, mut now: Vec<PaneRow>) {
    for row in rows.iter_mut() {
        match now.iter().position(|new| new.target == row.target) {
            Some(index) => *row = now.remove(index),
            None => row.closed = true,
        }
    }
    rows.append(&mut now);
}

fn known(status: AgentStatus) -> Option<AgentStatus> {
    (status != AgentStatus::Unknown).then_some(status)
}

pub(super) fn terminal() -> String {
    fl!("palette-go-to-terminal")
}

pub(super) fn line(text: &str) -> Option<String> {
    let line = spaceport_truncate::one_line(text, LINE_LIMIT);
    (!line.is_empty()).then_some(line)
}

/// A path keeps its end, the part that tells two panes apart.
fn folder(path: &str) -> Option<String> {
    let clean = |c: &char| !unsafe_char(*c);
    let mut end: Vec<char> = path
        .trim()
        .chars()
        .rev()
        .filter(clean)
        .take(LINE_LIMIT)
        .collect();
    if path
        .trim()
        .chars()
        .rev()
        .filter(clean)
        .nth(LINE_LIMIT)
        .is_some()
    {
        end.push(spaceport_truncate::ELLIPSIS);
    }
    (!end.is_empty()).then(|| end.into_iter().rev().collect())
}
