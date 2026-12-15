// ABOUTME: Decides which terminal one recorded agent session may still open.
// ABOUTME: Answers one exact pane or core terminal, or why nothing opens.
//! Which terminal one recorded agent session may open now, and why it may
//! open nothing.
//!
//! A Briefing row remembers the session a person selected. Opening its
//! terminal is the only thing that row does to the daemon, so the answer has
//! to reach exactly that terminal: never the pane that happens to be focused,
//! never another pane observing the same conversation, never a second process,
//! never input. A Terminal action opens the agent's own live TUI and nothing
//! else.
//!
//! The decision is pure. [`resolve`] reads the key a caller recorded, a fresh
//! reading of the same session ([`crate::session_key`]) and the route context
//! the caller can verify, and answers with one [`Target`] or one [`Refusal`].
//! It focuses nothing, starts nothing, reads no terminal and sends nothing;
//! whoever calls it dispatches an accepted target through the navigation path
//! that client already has.
//!
//! What is refused, in the order a caller sees it fail:
//!
//! - Another connection generation read the fresh key. A counter counts starts
//!   inside one connection, so a restart leaves every recording unknown. It is
//!   named before the place, because a restart ends every recording.
//! - The fresh reading names another host or another place: a reused pane id, a
//!   rebooted daemon, or the two panes swapped.
//! - The session has no place, so it is a conversation and not a terminal: an
//!   identified session without a pane, or the replacement of one. No shortcut
//!   opens it, because there is no terminal there to open.
//! - The current route context does not hold the place: the daemon boot, the
//!   workspace, the tab or the pane of a Herdr 1 route, or the tab a caller's
//!   own store holds a herdr-core terminal in.
//! - The context names the place twice, or names a tab that does not hold the
//!   pane. Neither is one route, and one route is what a client that focuses a
//!   level per request can walk.
//!
//! A place is the only thing that becomes a terminal here, so a chat cannot be
//! read as one. An ACP program sits [`Place::Core`] over the terminal that runs
//! it, an observed CLI sits [`Place::Herdr`] in its pane, and a conversation
//! with no place has neither; each opens its terminal or nothing. A replaced
//! conversation in the same place still opens that terminal, as
//! [`Match::Terminal`], while a draft or an answer follows only
//! [`Match::Conversation`]. Deciding what may be carried belongs to whoever
//! recorded it.
//!
//! The caller owns everything the answer rests on: the typed herdr-core
//! terminal identity in [`Place::Core`], the store that answers where that
//! terminal is now, and the snapshot of the daemon it read. Nothing here holds
//! a store, a connection or a clock.

use crate::{
    navigation::{Missing, NavigationTarget},
    session_key::{ConnectionGeneration, Match, Place, SessionKey},
};
use spaceport_protocol::ClientShellSnapshot;

/// One reading of a session: the key a caller took, and the connection that
/// took it.
///
/// A recorded choice and a fresh reading are the same shape, so a connection
/// counter can never be compared with the wrong key.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct Reading<H, T, C> {
    generation: ConnectionGeneration,
    key: SessionKey<H, T, C>,
}

impl<H, T, C> Reading<H, T, C> {
    pub fn new(key: SessionKey<H, T, C>, generation: ConnectionGeneration) -> Self {
        Self { generation, key }
    }

    pub fn key(&self) -> &SessionKey<H, T, C> {
        &self.key
    }

    pub fn generation(&self) -> ConnectionGeneration {
        self.generation
    }
}

/// The route context a caller can verify now for the one place a recorded key
/// names.
///
/// The caller reads it from the source that owns it and hands it over; nothing
/// here reads a daemon. Passing the evidence for the other kind of place is
/// refused rather than read as a destination.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteContext<'a, Tab> {
    /// The Herdr 1 daemon's current snapshot, read from the host the recording
    /// names. A snapshot of another daemon boot is refused by the boot check.
    Herdr(&'a ClientShellSnapshot),
    /// What the herdr-core store that owns the recorded terminal answers now:
    /// the tab holding it (the caller's own tab identity), or `None` when the
    /// store no longer holds it.
    Core(Option<Tab>),
}

/// The one terminal a recorded session may open, and how far the fresh reading
/// still agrees with the recording.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target<T, Tab> {
    /// What the destination may carry. [`Match::Conversation`] is the same
    /// conversation, and [`Match::Terminal`] only the same terminal; both open
    /// it.
    pub matched: Match,
    /// Where the terminal is now.
    pub destination: Destination<T, Tab>,
}

/// Where one target opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination<T, Tab> {
    /// A pane of one Herdr 1 daemon boot, with the workspace and tab that hold
    /// it now, in the order a client that focuses one level per request walks
    /// them.
    Pane {
        boot: String,
        workspace: String,
        tab: String,
        pane: String,
    },
    /// A herdr-core terminal, in the tab the caller's store holds it in now.
    Terminal { tab: Tab, terminal: T },
}

/// Why a recorded session opens nothing.
///
/// A refusal is a decision, not a fault: the caller says what changed and asks
/// for a fresh choice instead of opening a substitute. Its text belongs to the
/// client, which localizes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Another connection generation read the fresh key, so nothing recorded
    /// before the restart is known to be the same session.
    Generation,
    /// The fresh reading names another host or another place.
    Elsewhere,
    /// The session has no place to open: it is a conversation, or the
    /// replacement of one, and neither side has a terminal.
    NoTerminal,
    /// The current route context no longer holds one level of the place.
    Missing(Missing),
    /// The caller's store no longer holds the recorded herdr-core terminal.
    Removed,
    /// The current route context names the place more than once.
    Ambiguous,
    /// The route context does not describe the place the recording names: it
    /// answers for the other kind of place, or its rows disagree about which
    /// workspace and tab hold the pane.
    Context,
}

/// The one terminal `recorded` may open in the current `context`, read against
/// a fresh reading of the same session.
///
/// `recorded` is the key a caller recorded, with the connection generation that
/// read it; `live` is what it reads now. An accepted target changes no focus by
/// itself, and a refusal changes nothing at all.
pub fn resolve<H, T, C, Tab>(
    recorded: &Reading<H, T, C>,
    live: &Reading<H, T, C>,
    context: RouteContext<'_, Tab>,
) -> Result<Target<T, Tab>, Refusal>
where
    H: PartialEq,
    T: Clone + PartialEq,
    C: PartialEq,
{
    // The key owns whether the two readings are one session; the comparisons
    // beside it only name which part moved, so a caller can say what changed
    // instead of guessing.
    let matched = recorded
        .key
        .revalidate(recorded.generation, &live.key, live.generation);
    if matched == Match::Stale {
        return Err(stale_refusal(recorded, live));
    }
    let Some(place) = recorded.key.location().place() else {
        return Err(Refusal::NoTerminal);
    };
    let destination = match (place, context) {
        (Place::Herdr { boot, pane }, RouteContext::Herdr(snapshot)) => {
            let (workspace, tab) = herdr_context(snapshot, boot, pane)?;
            Destination::Pane {
                boot: boot.clone(),
                workspace,
                tab,
                pane: pane.clone(),
            }
        }
        (Place::Core(terminal), RouteContext::Core(held)) => Destination::Terminal {
            tab: held.ok_or(Refusal::Removed)?,
            terminal: terminal.clone(),
        },
        // The evidence answers for the other kind of place, so neither may be
        // read as this one's destination.
        _ => return Err(Refusal::Context),
    };
    Ok(Target {
        matched,
        destination,
    })
}

/// Which part of two readings that do not agree stopped matching.
fn stale_refusal<H, T, C>(recorded: &Reading<H, T, C>, live: &Reading<H, T, C>) -> Refusal
where
    H: PartialEq,
    T: PartialEq,
{
    if recorded.generation != live.generation {
        Refusal::Generation
    } else if recorded.key.location() != live.key.location() {
        Refusal::Elsewhere
    } else {
        // One host and no place on either side: these readings name different
        // conversations, and a conversation has no terminal to open.
        Refusal::NoTerminal
    }
}

/// The workspace and tab one snapshot holds `pane` in, or why it holds none.
fn herdr_context(
    snapshot: &ClientShellSnapshot,
    boot: &str,
    pane: &str,
) -> Result<(String, String), Refusal> {
    NavigationTarget::Pane(pane)
        .exists_in(snapshot, boot)
        .map_err(Refusal::Missing)?;
    let mut rows = snapshot.panes.iter().filter(|row| row.pane_id == pane);
    let Some(row) = rows.next() else {
        return Err(Refusal::Missing(Missing::Pane));
    };
    if rows.next().is_some() {
        return Err(Refusal::Ambiguous);
    }
    let (workspace, tab) = (row.workspace_id.as_str(), row.tab_id.as_str());
    for level in [
        NavigationTarget::Workspace(workspace),
        NavigationTarget::Tab(tab),
    ] {
        level.exists_in(snapshot, boot).map_err(Refusal::Missing)?;
    }
    let mut tabs = snapshot.tabs.iter().filter(|each| each.tab_id == tab);
    let holder = tabs.next().ok_or(Refusal::Missing(Missing::Tab))?;
    if tabs.next().is_some()
        || snapshot
            .workspaces
            .iter()
            .filter(|each| each.workspace_id == workspace)
            .nth(1)
            .is_some()
    {
        return Err(Refusal::Ambiguous);
    }
    if holder.workspace_id != workspace {
        return Err(Refusal::Context);
    }
    Ok((workspace.to_owned(), tab.to_owned()))
}
