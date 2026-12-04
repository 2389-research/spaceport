//! Go To rows: every workspace, tab, pane, and agent on each connected host,
//! the herdr-core tabs and panes this window shows, the checkouts the user
//! keeps notes on, and the check that a chosen destination still exists.

use super::{Action, Entry, Error, Source, frecency, projects};
use crate::{
    NavigationTarget, Result, SpaceportWindow,
    browser::{Location, Store, TabId},
    core_terminals::{
        panes::{CorePane, PaneOwner},
        sidebar::workspace_rows,
    },
    i18n::fl,
};
use gpui::App;
use spaceport_backend::{TerminalId, TerminalInfo};
use spaceport_client::{
    navigation::Missing,
    protocol::{AgentStatus, ClientShellSnapshot},
};

/// Whether a Go To destination listed from `boot` still exists in `snapshot`.
pub(super) fn destination_exists(
    snapshot: &ClientShellSnapshot,
    boot: &str,
    target: NavigationTarget<&str>,
) -> Result<()> {
    match target.exists_in(snapshot, boot) {
        Ok(()) => Ok(()),
        Err(Missing::Session) => Err(Error::SessionChanged.into()),
        Err(Missing::Workspace) => Err(Error::WorkspaceRemoved.into()),
        Err(Missing::Tab) => Err(Error::TabRemoved.into()),
        Err(Missing::Pane) => Err(Error::DestinationRemoved.into()),
    }
}

/// Whether the herdr-core row listed for tab `tab` of `endpoint` still
/// exists, answering the tab holding a pane's terminal, when the row names
/// one. The app's store is the authority — a herdr-core tab has no daemon
/// snapshot, so no boot is compared — and a tab another window closed is
/// refused rather than shown. A pane the row lists under the tab it has since
/// left is followed to the tab that holds it now, as #402's move leaves it.
pub(super) fn core_row_ready(
    endpoint_wanted: &str,
    tab: u64,
    terminal: Option<&str>,
    window: &SpaceportWindow,
    cx: &App,
) -> Result<Option<(TabId, TerminalId)>> {
    let host = window
        .endpoints
        .get(window.selected_endpoint)
        .ok_or(Error::HostUnavailable)?;
    if !host.enabled() || host.id != endpoint_wanted {
        return Err(Error::HostUnavailable.into());
    }
    let store = cx.try_global::<Store>().ok_or(Error::TabRemoved)?;
    let listed = store.get(TabId::from(tab)).ok_or(Error::TabRemoved)?;
    let Some(Location::CoreTerminal { panes, .. }) = &listed.location else {
        return Err(Error::TabRemoved.into());
    };
    let Some(terminal) = terminal else {
        return Ok(None);
    };
    let terminal = TerminalId::new(terminal).map_err(|_| Error::DestinationRemoved)?;
    if panes.contains(&terminal) {
        return Ok(Some((listed.id, terminal)));
    }
    // The pane left the tab the row was listed under: reach it where it lives
    // now, or refuse when no one tab of the workspace holds it alone.
    let moved = store
        .holder(listed, &terminal)
        .ok_or(Error::DestinationRemoved)?;
    Ok(Some((moved, terminal)))
}

/// An agent's status word, searched for in English whatever the language.
fn status_keyword(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Blocked => "blocked",
        AgentStatus::Done => "done",
        AgentStatus::Working => "working",
        AgentStatus::Idle => "idle",
        AgentStatus::Unknown => "",
    }
}

/// An agent's status word, as its badge shows it.
pub(super) fn status_badge(status: AgentStatus) -> String {
    match status {
        AgentStatus::Blocked => fl!("palette-go-to-blocked"),
        AgentStatus::Done => fl!("palette-go-to-done"),
        AgentStatus::Working => fl!("palette-go-to-working"),
        AgentStatus::Idle => fl!("palette-go-to-idle"),
        AgentStatus::Unknown => String::new(),
    }
}

/// One host's Go To rows: each workspace, its tabs when it has a choice of
/// them, then every pane, one row per agent or terminal so no split is hidden
/// behind its tab.
#[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 138 lines")]
pub(super) fn go_to_entries(
    endpoint: &str,
    host: Option<&str>,
    snapshot: &ClientShellSnapshot,
    entries: &mut Vec<Entry>,
) {
    let go = |target| Action::Go {
        endpoint: endpoint.to_owned(),
        boot: snapshot.boot_id.clone(),
        target,
    };
    for workspace in &snapshot.workspaces {
        let detail = [
            host,
            Some(&*format!("#{}", workspace.number)),
            workspace.branch.as_deref(),
            projects::launch_root(snapshot, &workspace.workspace_id),
        ]
        .into_iter()
        .flatten()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("  ");
        let workspace_row = entries.len();
        let mut entry = Entry::new(
            workspace.label.clone(),
            detail,
            fl!("palette-go-to-workspace"),
            go(NavigationTarget::Workspace(workspace.workspace_id.clone())),
            None,
        );
        // Its launch path and branch outlive the daemon's workspace ID.
        entry.frecency = projects::launch_root(snapshot, &workspace.workspace_id).map(|root| {
            frecency::Key::Workspace {
                endpoint: endpoint.to_owned(),
                root: root.to_owned(),
                branch: workspace.branch.clone(),
            }
        });
        entries.push(entry);
        let tabs: Vec<_> = snapshot
            .tabs
            .iter()
            .filter(|tab| tab.workspace_id == workspace.workspace_id)
            .collect();
        for tab in &tabs {
            // As in the sidebar, a tab only earns its place when there is a choice.
            let tab_row = (tabs.len() > 1 || tab.custom_label).then(|| {
                let number = format!("#{}", tab.number);
                let detail = [host, Some(workspace.label.as_str()), Some(&number)]
                    .into_iter()
                    .flatten()
                    .filter(|text| !text.is_empty())
                    .collect::<Vec<_>>()
                    .join("  ");
                let mut entry = Entry::new(
                    tab.label.clone(),
                    detail,
                    fl!("palette-go-to-tab"),
                    go(NavigationTarget::Tab(tab.tab_id.clone())),
                    Some(workspace_row),
                );
                entry.frecency = Some(frecency::Key::Tab {
                    endpoint: endpoint.to_owned(),
                    boot: snapshot.boot_id.clone(),
                    id: tab.tab_id.clone(),
                });
                entries.push(entry);
                entries.len() - 1
            });
            let parent = Some(tab_row.unwrap_or(workspace_row));
            let tab_id = &tab.tab_id;
            let tab = tab_row.map(|_| tab.label.as_str());
            let panes = snapshot.panes.iter().filter(|pane| {
                pane.workspace_id == workspace.workspace_id && pane.tab_id == *tab_id
            });
            for pane in panes {
                let agent = snapshot
                    .agents
                    .iter()
                    .find(|agent| agent.pane_id == pane.pane_id);
                let name = match agent {
                    Some(agent) => {
                        let name = crate::sidebar::agent_name(agent);
                        match crate::sidebar::pane_name(agent, snapshot, name) {
                            Some(pane) => format!("{name} · {pane}"),
                            None => name.to_owned(),
                        }
                    }
                    None => pane
                        .label
                        .as_deref()
                        .map(str::trim)
                        .filter(|label| !label.is_empty())
                        .map_or_else(|| fl!("palette-go-to-terminal"), str::to_owned),
                };
                let path = pane.foreground_cwd.as_deref().or(pane.cwd.as_deref());
                let detail = [host, Some(workspace.label.as_str()), tab, path]
                    .into_iter()
                    .flatten()
                    .filter(|text| !text.is_empty())
                    .collect::<Vec<_>>()
                    .join("  ");
                // An agent is also found by its kind, name, and plain status word,
                // whatever its row is titled or its integration labels the state,
                // and by the titles and Rename label its sidebar row can show.
                // Status and kind words match in English and as shown.
                let keywords = agent.map_or(String::new(), |agent| {
                    let badge = status_badge(agent.agent_status);
                    let kind = fl!("palette-go-to-agent");
                    [
                        agent.agent.as_deref(),
                        agent.name.as_deref(),
                        Some(status_keyword(agent.agent_status)),
                        Some(badge.as_str()),
                        // i18n: data
                        Some("agent"),
                        Some(kind.as_str()),
                        agent.title.as_deref(),
                        agent.terminal_title_stripped.as_deref(),
                        pane.label.as_deref(),
                    ]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" ")
                });
                let mut entry = Entry::with_keywords(
                    name,
                    detail,
                    agent.map_or_else(
                        || fl!("palette-go-to-terminal"),
                        |agent| {
                            let badge = status_badge(agent.agent_status);
                            crate::sidebar::state_label(agent, &badge).into_owned()
                        },
                    ),
                    go(NavigationTarget::Pane(pane.pane_id.clone())),
                    parent,
                    &keywords,
                );
                entry.status = agent.map(|agent| agent.agent_status);
                entry.frecency = Some(frecency::Key::Pane {
                    endpoint: endpoint.to_owned(),
                    boot: snapshot.boot_id.clone(),
                    id: pane.pane_id.clone(),
                });
                entries.push(entry);
            }
        }
    }
}

/// The herdr-core rows Go To lists: each tab of the group this window shows,
/// in the order its strip holds them, then every pane that tab drives. The
/// panes come from the one directory of core panes, so a pane a chat can reach
/// is a pane Go To can, and a tab's own row is named as its strip draws it. A
/// mirror only watches the terminal its row lists, and the stand-in shell
/// holds no tab to show, so neither is listed here.
pub(super) fn core_entries(window: &SpaceportWindow, cx: &App, entries: &mut Vec<Entry>) {
    if !window.core_enabled() {
        return;
    }
    // A herdr-core terminal runs on this computer, driven by the host the
    // window shows; its row is qualified by that host when there is a choice
    // of them, as a note's is.
    let Some(endpoint) = window.endpoints.get(window.selected_endpoint) else {
        return;
    };
    let endpoint_id = endpoint.id.as_str();
    let host = (window.endpoints.len() > 1).then_some(endpoint.label.as_str());
    let Some((scope, workspace)) = window.active_browser_key(cx) else {
        return;
    };
    let Some(store) = cx.try_global::<Store>() else {
        return;
    };
    let group = window.selected_core_workspace_label(cx);
    let panes: Vec<CorePane> =
        workspace_rows(window.core_terminals.panes(cx), &scope, &workspace, store).collect();
    for tab in store.in_workspace(&scope, &workspace) {
        let held: Vec<&CorePane> = panes
            .iter()
            .filter(|pane| pane.owner == PaneOwner::Tab(tab.id))
            .collect();
        if held.is_empty() {
            continue;
        }
        let go = |terminal: Option<&TerminalId>| Action::Core {
            endpoint: endpoint_id.to_owned(),
            tab: u64::from(tab.id),
            terminal: terminal.map(ToString::to_string),
        };
        // Unlike a Herdr 1 tab, a core tab row has no workspace row above it
        // to nest under, so it heads its panes whatever the group holds.
        entries.push(Entry::new(
            crate::browser::drawn_label(tab),
            core_detail(host, group, None),
            fl!("palette-go-to-tab"),
            go(None),
            None,
        ));
        let tab_row = entries.len() - 1;
        for pane in held {
            let (title, status) = window.core_pane_label(pane.owner, pane.terminal, cx);
            let path = pane.info.and_then(core_pane_path);
            // An agent is found by the names and state words its sidebar row
            // carries, as a Herdr 1 pane's row is, and a plain terminal by
            // its id and title.
            let mut keywords: Vec<&str> = vec![pane.terminal.as_str()];
            if let Some(info) = pane.info {
                keywords.extend(
                    [
                        info.name.as_deref(),
                        info.title.as_deref(),
                        info.labels
                            .get(crate::core_terminals::menu::NAME_LABEL)
                            .map(String::as_str),
                    ]
                    .into_iter()
                    .flatten(),
                );
                if status != AgentStatus::Unknown {
                    keywords.push(status_keyword(status));
                    keywords.push("agent");
                }
            }
            let keywords = keywords.join(" ");
            let mut entry = Entry::with_keywords(
                title,
                core_detail(host, group, path.as_deref()),
                core_badge(status),
                go(Some(pane.terminal)),
                Some(tab_row),
                &keywords,
            );
            entry.status = (status != AgentStatus::Unknown).then_some(status);
            entries.push(entry);
        }
    }
}

/// A herdr-core row's detail: the host it was listed from, the group it
/// belongs to, and where its program runs, as a Herdr 1 pane's row joins its
/// own.
fn core_detail(host: Option<&str>, group: Option<&str>, path: Option<&str>) -> String {
    [host, group, path]
        .into_iter()
        .flatten()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("  ")
}

/// The directory a pane's row points at: its foreground job's while one runs,
/// else the terminal's own.
fn core_pane_path(info: &TerminalInfo) -> Option<String> {
    let foreground = info.foreground.as_ref().and_then(|job| job.cwd.as_deref());
    foreground
        .or(info.cwd.as_deref())
        .map(|path| path.display().to_string())
}

/// The word a pane's row shows: its agent's status while one reports, else the
/// plain terminal's.
fn core_badge(status: AgentStatus) -> String {
    match status {
        AgentStatus::Unknown => fl!("palette-go-to-terminal"),
        status => status_badge(status),
    }
}

/// A row for each open workspace whose checkout has a note, most recently
/// edited note first, titled by the workspace and detailed by the note so a
/// search finds either. A note on a checkout no host has open has nowhere to
/// go, so it is left out.
pub(super) fn note_entries(
    notes: &crate::worktree_notes::Notes,
    sources: &[Source],
    endpoints: &[crate::endpoint::Endpoint],
    entries: &mut Vec<Entry>,
) {
    for note in notes.recent() {
        let checkout = &note.checkout;
        let Some(snapshot) = sources
            .iter()
            .find(|source| source.endpoint == checkout.endpoint && source.enabled)
            .and_then(|source| source.snapshot.as_ref())
        else {
            continue;
        };
        let host = (endpoints.len() > 1)
            .then(|| endpoints.iter().find(|e| e.id == checkout.endpoint))
            .flatten()
            .map(|endpoint| endpoint.label.as_str());
        for workspace in snapshot.workspaces.iter().filter(|w| {
            w.branch.as_deref() == Some(checkout.branch.as_str())
                && w.worktree
                    .as_ref()
                    .is_some_and(|tree| tree.key == checkout.repo_key)
        }) {
            let detail = [host, Some(note.text.as_str())]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("  ");
            entries.push(Entry::with_keywords(
                workspace.label.clone(),
                detail,
                fl!("palette-go-to-note"),
                Action::Note {
                    endpoint: checkout.endpoint.clone(),
                    boot: snapshot.boot_id.clone(),
                    workspace: workspace.workspace_id.clone(),
                },
                None,
                &checkout.branch,
            ));
        }
    }
}
