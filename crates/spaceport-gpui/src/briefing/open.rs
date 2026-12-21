// ABOUTME: Decides which exact pane one Briefing row of a window may open now.
// ABOUTME: Resolves the row with the client's resolver, or answers why none does.
//! The one pane a caller may open, resolved from the reading the window already
//! holds.
//!
//! A caller outside the window names a pane because the rest of a row's key —
//! the host and the daemon boot beside the pane — is the reading's to supply. So
//! the lookup and the decision are two steps, and neither invents a target:
//!
//! 1. The pane is resolved to a row as a status resolves it
//!    ([`Selection::of_pane`]), so one place answers which session a caller's
//!    pane names. A reading that has not arrived, one that lists no such
//!    session, and one that lists the pane twice each open nothing
//!    ([`Refusal::Unread`], [`Refusal::Unlisted`], [`Refusal::Ambiguous`]).
//! 2. That row's key is the recorded reading. The fresh one is the same pane as
//!    the snapshot the window shows places it, so the client's
//!    [`resolve`](spaceport_client::briefing_target::resolve) tells a daemon
//!    that restarted (another place, [`Refusal::Elsewhere`]) from the same
//!    pane, and refuses a place the snapshot no longer holds or names twice.
//!
//! Nothing here reads a clock, asks a daemon, focuses, attaches to or writes a
//! terminal, sends input, spawns a pane, opens a record or marks anything
//! reviewed. The caller dispatches the accepted pane through the navigation the
//! window already has.

use super::{Held, Roster, Unnamed};
use crate::briefing::selection::{self, Selection};
use spaceport_client::{
    ConnectTarget,
    briefing_target::{
        Destination, Reading, Refusal as TargetRefusal, RouteContext, Target, resolve,
    },
    navigation::Missing,
    protocol::ClientShellSnapshot,
    session_key::{Location, Place, SessionKey},
};

/// One reading of the row's session or of the place that pane is in now.
type Read = Reading<ConnectTarget, Unnamed, Unnamed>;

/// The one pane of `roster` the session `selection` names may open now,
/// verified against `snapshot`, the live reading the window shows; or why it
/// opens none.
///
/// The selection is resolved by its exact stable key first, so a key a reading
/// no longer names is refused rather than opened as whichever session now holds
/// its pane. The accepted pane then passes the same verification
/// [`pane_to_focus`] gives a pane named outside the window.
pub(crate) fn selection_to_focus(
    roster: &Roster,
    snapshot: Option<&ClientShellSnapshot>,
    selection: &Selection,
) -> Result<String, Refusal> {
    let row = selection.resolve(roster).map_err(Refusal::of_selection)?;
    let Some(pane) = named_pane(row.session()) else {
        return Err(Refusal::Unlisted);
    };
    pane_to_focus(roster, snapshot, pane)
}

/// The Herdr 1 pane `key` names, or `None` for a key with no place.
fn named_pane(key: &selection::Key) -> Option<&str> {
    match key.location().place()? {
        Place::Herdr { pane, .. } => Some(pane.as_str()),
        // A Herdr 1 roster names no Core terminal, so no row is one.
        Place::Core(terminal) => match *terminal {},
    }
}

/// The one pane of `roster` a caller may open now, verified against `snapshot`,
/// the live reading the window shows; or why it opens none.
pub(crate) fn pane_to_focus(
    roster: &Roster,
    snapshot: Option<&ClientShellSnapshot>,
    pane: &str,
) -> Result<String, Refusal> {
    // The pane is turned into a row exactly as a status turns it into one, so a
    // command that reports a session and one that opens it cannot disagree
    // about which row a pane names.
    let selection = Selection::of_pane(roster, pane).map_err(Refusal::of_selection)?;
    // A window that shows no reading of the host has nothing to verify the
    // place the row was read from against. The reading the pane was resolved
    // in is the one it was read from, so a row and its generation come together.
    let (Some(snapshot), Some(held)) = (snapshot, roster.held()) else {
        return Err(Refusal::Unverified);
    };
    let generation = held.attachment().generation();
    let recorded = Reading::new(selection.key().clone(), generation);
    let Some(live) = shown(held, snapshot, pane) else {
        // A snapshot with no boot id names no place, so no row is verified by
        // it.
        return Err(Refusal::Unverified);
    };
    let context: RouteContext<'_, Unnamed> = RouteContext::Herdr(snapshot);
    match resolve(&recorded, &live, context) {
        // One pane, with the workspace and tab that hold it verified as the
        // route context; a desktop window focuses the pane itself.
        Ok(Target {
            destination: Destination::Pane { pane, .. },
            ..
        }) => Ok(pane),
        // The only other place a destination names is a Core terminal, which a
        // row of a Herdr 1 roster cannot be.
        Ok(Target {
            destination: Destination::Terminal { terminal, .. },
            ..
        }) => match terminal {},
        Err(refusal) => Err(Refusal::of_target(refusal)),
    }
}

/// The row's place as `snapshot` names that same pane now: its host, the boot
/// the snapshot reports and the pane the caller asked for.
///
/// `None` when the snapshot names no boot, which is no place at all.
fn shown(held: &Held, snapshot: &ClientShellSnapshot, pane: &str) -> Option<Read> {
    let location = Location::herdr(
        held.attachment().host().clone(),
        snapshot.boot_id.as_str(),
        pane,
    )?;
    let key = SessionKey::new(location, None::<Unnamed>)?;
    Some(Reading::new(key, held.attachment().generation()))
}

/// Why one pane of this window's Briefing reading opens nothing.
///
/// A refusal is a decision, not a fault: the caller says what changed and asks
/// for a fresh choice rather than opening a substitute. Its words belong to the
/// caller, which localizes them; this module names only the case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// No reading has arrived for the connection in hand, so the window claims
    /// nothing about any pane.
    Unread,
    /// The reading in hand lists no session for that pane: the agent left, the
    /// pane was closed, or this window holds another host's reading.
    Unlisted,
    /// No single row of the reading names the pane, because the daemon listed
    /// it twice or listed entries no row could be made of.
    Ambiguous,
    /// The window shows no reading of that host to verify the row against, so it
    /// cannot say the place still holds the pane.
    Unverified,
    /// The pane is no longer the place the row named: the daemon restarted, or
    /// another session holds that pane id now.
    Elsewhere,
    /// The snapshot the window shows no longer holds one level of the row's
    /// place.
    Missing(Missing),
    /// The snapshot names the row's place twice, or its rows disagree about
    /// which workspace and tab hold the pane. Neither is one route.
    Context,
}

impl Refusal {
    /// The refusal the pane's own lookup answered with, which names the same
    /// facts this module does.
    fn of_selection(refusal: selection::Refusal) -> Self {
        match refusal {
            selection::Refusal::Unavailable => Self::Unread,
            selection::Refusal::Duplicate | selection::Refusal::Unidentified => Self::Ambiguous,
            // A reading with no row for the pane, in whatever state it is in:
            // none of them says the window may open it.
            selection::Refusal::Empty
            | selection::Refusal::Missing
            | selection::Refusal::WrongHost => Self::Unlisted,
        }
    }

    /// The refusal the client's resolver answered with, which names the same
    /// facts this module does.
    fn of_target(refusal: TargetRefusal) -> Self {
        match refusal {
            TargetRefusal::Elsewhere => Self::Elsewhere,
            TargetRefusal::Missing(missing) => Self::Missing(missing),
            TargetRefusal::Ambiguous | TargetRefusal::Context => Self::Context,
            // One row of one connection is resolved in the generation it was
            // read in, and a Herdr 1 row always names a pane, so the rest
            // cannot answer here. They are the window's own state disagreeing
            // with itself rather than anything a caller could have changed.
            TargetRefusal::Generation | TargetRefusal::NoTerminal | TargetRefusal::Removed => {
                Self::Context
            }
        }
    }
}
