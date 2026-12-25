// ABOUTME: Answers the observe family from the snapshots the app's windows hold.
// ABOUTME: Walks every window's hosts, pages the rows, and fences each target.
//! Sessions, individual targets and agent diagnostics from the Herdr 1
//! sessions its connected hosts list, as one bounded read-only answer.
//!
//! The reading is each window's own snapshot
//! ([`SpaceportWindow::live_of`]), so an answer states
//! the labels the window draws and the status its daemon reported, and never a
//! prompt, a terminal cell, a path or a draft. Every window is read, not just
//! the frontmost one, because a person's sessions are wherever their windows
//! left them; `--window` narrows the walk to one window and changes nothing
//! else.
//!
//! # The target
//!
//! A row's target is this app run's own word for it: a digest of the instance,
//! the window, the host's catalog id, the daemon boot and the pane. Nothing in
//! it names a path, an address or a command, and no caller can build one that
//! resolves, so a target from an earlier app run, from another window, or from
//! before a daemon restarted names no row. A target is the only way to ask for
//! one session, and asking for it reads nothing new: the row is answered from
//! the same snapshot the page read it out of.
//!
//! # The refusals
//!
//! - A page past the protocol's offset bound, a page of no rows, and a target
//!   this app does not issue exit 1 as `invalid_request`: none of them names
//!   something to read, and walking every window for them would spend the work
//!   on an answer that cannot exist.
//! - A target that names no row this app observed exits 5 as `not_found`: the
//!   session may be gone, may be in a daemon boot this app has not read, or the
//!   target may be another run's, and the answer says the same thing because
//!   none of them names a session to report.
//! - Two rows that share one target exit 1 as `ambiguous`: two readings of one
//!   session identify no single one of them, and this family chooses neither.
//!
//! Nothing here connects, focuses, sends, spawns or writes, and no answer
//! grants a caller any authority a later request could use.
#[cfg(test)]
mod tests;

use super::{Watches, main_windows, not_found, socket};
use crate::{
    SpaceportWindow,
    control::protocol::{
        Call, Caller, ErrorCode, Response,
        observe::{Agent, Coverage, Host, ObserveOp, Reply, Session, Target, Unread},
    },
    endpoint::Endpoint,
};
use gpui::{App, WindowHandle};
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub(super) fn serve(
    call: Call<ObserveOp>,
    incoming: socket::Incoming,
    _: &mut Watches,
    cx: &mut App,
) {
    let Call { caller, op } = call;
    let response = match op.validated() {
        Ok(()) => answer(&caller, &op, cx),
        Err(error) => Response::error(ErrorCode::InvalidRequest, error.to_string()),
    };
    incoming.respond(response);
}

/// What `op` asks of the windows `caller` reaches, or why nothing was read.
fn answer(caller: &Caller, op: &ObserveOp, cx: &mut App) -> Response {
    let windows = reached(caller, cx);
    if matches!(op, ObserveOp::Agents { .. }) {
        return agents(windows, op, cx);
    }
    let mut listings = Vec::with_capacity(windows.len());
    for handle in windows {
        let window = handle.window_id().as_u64();
        let Some(listing) = handle.read_with(cx, |view, _| listing(view, window)).ok() else {
            return Response::error(ErrorCode::NoWindow, "The window closed");
        };
        listings.push(listing);
    }
    let coverage = covered(&listings, op.status());
    let rows: Vec<Session> = listings
        .iter()
        .flat_map(|listing| sessions(listing, op.status()))
        .collect();
    if let ObserveOp::Show { target } = op {
        show(rows, target)
    } else {
        page(rows, coverage, op.offset(), op.limit())
    }
}

/// Read the same live state and clock as the sidebar, including folded rows.
fn agents(windows: Vec<WindowHandle<SpaceportWindow>>, op: &ObserveOp, cx: &mut App) -> Response {
    let now = spaceport_client::agent_idle::now_ms();
    let mut agents = Vec::new();
    let mut total = 0;
    for handle in windows {
        let window = handle.window_id().as_u64();
        let read = handle.read_with(cx, |view, _| {
            for (index, agent) in view.panel_agents_at(now) {
                if op
                    .status()
                    .is_some_and(|status| status != agent.agent_status)
                {
                    continue;
                }
                total += 1;
                if total <= op.offset() || agents.len() >= op.limit() {
                    continue;
                }
                let live = view.live_of(index);
                let Some(snapshot) = &live.snapshot else {
                    continue;
                };
                let pane = &agent.pane_id;
                let section =
                    crate::sidebar::AgentSection::of(live, agent, now, view.config.quiet_after);
                agents.push(Agent {
                    target: target(
                        super::instance(),
                        window,
                        &view.endpoints[index].id,
                        &snapshot.boot_id,
                        pane,
                    ),
                    window,
                    revision: snapshot.revision,
                    status: agent.agent_status,
                    sequence: agent.state_change_seq,
                    section: section.heading().0.to_owned(),
                    change: live.idle_tracker.change(pane),
                    osc7501: spaceport_backend::program::Evidence::from_tokens(&agent.tokens),
                    idle: live.agent_idle(pane),
                    confirmed_ms: live.agent_confirmed_at(now),
                });
            }
        });
        if read.is_err() {
            return Response::error(ErrorCode::NoWindow, "The window closed");
        }
    }
    let read = op.offset() + agents.len();
    Response::Observe {
        reply: Reply::Agents {
            agents,
            total,
            next: (read < total).then_some(read),
        },
    }
}

/// The windows this request reads: the one `--window` named, or every window.
///
/// The serving loop refuses a request naming a window that is gone before any
/// family sees it, so a named window is one this app holds.
fn reached(caller: &Caller, cx: &mut App) -> Vec<WindowHandle<SpaceportWindow>> {
    let windows = main_windows(cx);
    match caller.window {
        Some(id) => windows
            .into_iter()
            .filter(|handle| handle.window_id().as_u64() == id)
            .collect(),
        None => windows,
    }
}

/// One window's hosts, as the observe family reads them.
struct Listing {
    window: u64,
    hosts: Vec<Listed>,
}

/// One host the window holds, and what its snapshot lists.
struct Listed {
    /// The host, and `None` for a window that holds no Herdr 1 host at all.
    host: Option<Host>,
    boot: String,
    revision: u64,
    observed_ms: Option<u64>,
    rows: Vec<Row>,
    unread: Option<Unread>,
}

/// One session's labels, before a target names them.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    pane: String,
    workspace: Option<String>,
    tab: Option<String>,
    agent: Option<String>,
    status: Option<AgentStatus>,
}

fn listing(view: &SpaceportWindow, window: u64) -> Listing {
    let hosts = if view.endpoints.is_empty() {
        // A window that shows no Herdr 1 host, such as one holding only the
        // app's own Core group, states that instead of leaving a blank answer.
        vec![Listed {
            host: None,
            boot: String::new(),
            revision: 0,
            observed_ms: None,
            rows: Vec::new(),
            unread: Some(Unread::NoHost),
        }]
    } else {
        view.hosts()
            .map(|(_, endpoint, live)| host(endpoint, live))
            .collect()
    };
    Listing { window, hosts }
}

/// What one endpoint's snapshot lists.
fn host(endpoint: &Endpoint, live: &crate::state::LiveState) -> Listed {
    let host = Some(Host {
        id: endpoint.id.clone(),
        label: endpoint.label.clone(),
    });
    let unread = if !endpoint.enabled() {
        Some(Unread::Disabled)
    } else {
        live.snapshot.is_none().then_some(Unread::NoSnapshot)
    };
    let Some(snapshot) = live.snapshot.as_deref() else {
        return Listed {
            host,
            boot: String::new(),
            revision: 0,
            observed_ms: None,
            rows: Vec::new(),
            unread,
        };
    };
    Listed {
        host,
        boot: snapshot.boot_id.clone(),
        revision: snapshot.revision,
        observed_ms: (live.last_agent_snapshot_ms > 0).then_some(live.last_agent_snapshot_ms),
        rows: rows(snapshot),
        unread,
    }
}

/// The sessions `snapshot` lists, in its own order.
///
/// A row is a pane: the one the snapshot lists first, then any pane only an
/// agent names, so a session the daemon reports no pane record for is still
/// one a person sees in the sidebar. A pane appears once, whatever the daemon
/// repeats, and a snapshot listing no workspace or tab label for it leaves that
/// label absent rather than inventing one.
fn rows(snapshot: &ClientShellSnapshot) -> Vec<Row> {
    let panes = snapshot
        .panes
        .iter()
        .map(|pane| pane.pane_id.as_str())
        .chain(
            snapshot
                .agents
                .iter()
                .map(|agent| agent.pane_id.as_str())
                .filter(|pane| !snapshot.panes.iter().any(|listed| listed.pane_id == *pane)),
        );
    let mut rows: Vec<Row> = Vec::new();
    for pane in panes {
        if rows.iter().any(|row| row.pane == pane) {
            continue;
        }
        let listed = snapshot.panes.iter().find(|listed| listed.pane_id == pane);
        let workspace_id = listed.map(|listed| listed.workspace_id.as_str());
        let tab_id = listed.map(|listed| listed.tab_id.as_str());
        let agent = snapshot.agents.iter().find(|agent| agent.pane_id == pane);
        rows.push(Row {
            pane: pane.to_owned(),
            workspace: workspace_id
                .and_then(|id| {
                    snapshot
                        .workspaces
                        .iter()
                        .find(|workspace| workspace.workspace_id == id)
                })
                .map(|workspace| workspace.label.clone()),
            tab: tab_id
                .and_then(|id| snapshot.tabs.iter().find(|tab| tab.tab_id == id))
                .map(|tab| tab.label.clone()),
            agent: agent.and_then(|agent| agent.display_agent.clone().or(agent.name.clone())),
            status: agent.map(|agent| agent.agent_status),
        });
    }
    rows
}

/// The rows of `listing` its filter keeps, each named by its target.
fn sessions(listing: &Listing, status: Option<AgentStatus>) -> Vec<Session> {
    let mut sessions = Vec::new();
    for listed in &listing.hosts {
        let Some(host) = &listed.host else {
            continue;
        };
        for row in listed.rows.iter().filter(|row| kept(row, status)) {
            sessions.push(Session {
                target: target(
                    super::instance(),
                    listing.window,
                    &host.id,
                    &listed.boot,
                    &row.pane,
                ),
                window: listing.window,
                host: host.id.clone(),
                host_label: host.label.clone(),
                boot: listed.boot.clone(),
                revision: listed.revision,
                pane: row.pane.clone(),
                workspace: row.workspace.clone(),
                tab: row.tab.clone(),
                agent: row.agent.clone(),
                status: row.status,
                observed_ms: listed.observed_ms,
            });
        }
    }
    sessions
}

/// Whether a row's status is one `status` keeps, which is every row when the
/// page named none.
fn kept(row: &Row, status: Option<AgentStatus>) -> bool {
    match status {
        Some(asked) => row.status == Some(asked),
        None => true,
    }
}

/// One row per host this app looked at, and how many rows its filter kept.
fn covered(listings: &[Listing], status: Option<AgentStatus>) -> Vec<Coverage> {
    listings
        .iter()
        .flat_map(|listing| {
            listing.hosts.iter().map(move |listed| Coverage {
                window: listing.window,
                host: listed.host.clone(),
                sessions: listed.rows.iter().filter(|row| kept(row, status)).count(),
                unread: listed.unread,
            })
        })
        .collect()
}

/// `rows` from `offset`, at most a page of them, and the coverage behind them.
fn page(rows: Vec<Session>, coverage: Vec<Coverage>, offset: usize, limit: usize) -> Response {
    let total = rows.len();
    let sessions: Vec<Session> = rows.into_iter().skip(offset).take(limit).collect();
    let read = offset.saturating_add(sessions.len());
    Response::Observe {
        reply: Reply::Sessions {
            sessions,
            total,
            next: (read < total).then_some(read),
            coverage,
        },
    }
}

/// The one row `target` names.
fn show(rows: Vec<Session>, target: &Target) -> Response {
    let mut named = rows.into_iter().filter(|row| row.target == *target);
    let Some(session) = named.next() else {
        return not_found(
            "No session this app observed has that target; ask `observe sessions` again",
        );
    };
    if named.next().is_some() {
        return Response::error(
            ErrorCode::Ambiguous,
            "Two observed sessions share that target; ask again once the app has read one of them",
        );
    }
    Response::Observe {
        reply: Reply::Session {
            session: Box::new(session),
        },
    }
}

/// The opaque target for one row.
fn target(instance: u64, window: u64, host: &str, boot: &str, pane: &str) -> Target {
    // The fields are hashed with a separator so no field's text can shift
    // another's: `a:b` and `a`, `b` would otherwise name one thing.
    let mut hasher = DefaultHasher::new();
    for field in [host, boot, pane] {
        field.hash(&mut hasher);
        0xffu8.hash(&mut hasher);
    }
    instance.hash(&mut hasher);
    window.hash(&mut hasher);
    Target::issued(hasher.finish())
}
