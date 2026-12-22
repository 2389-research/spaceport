// ABOUTME: Reports one selected session's status to a caller outside its window.
// ABOUTME: Pairs the roster in hand, the person's selection and its own record.
//! What this window tells a caller outside it about the session its person
//! selected: one [`Status`], or why it reports none.
//!
//! The answer is assembled from three values the window already holds, and
//! nothing is derived a second time:
//!
//! - The row is the person's [`Selection`] resolved against the roster in hand
//!   ([`Selection::resolve`]), so a status is about the session they picked and
//!   never about whichever session now holds its place in the list.
//! - The catch-up is the detail this connection prepared for that row
//!   ([`Records::detail`]), so the label, the unread count and the gaps are the
//!   ones the detail itself shows.
//! - The status is the client's ([`Status::of`]), which narrows that catch-up to
//!   the four facts a caller reports and refuses a reading that dropped a
//!   listing it could not attribute.
//!
//! # The five refusals
//!
//! A status is reported only while Briefing is on, this window's reading names
//! the selected session exactly once, and the records in hand are the ones that
//! reading was kept in. [`Refusal`] keeps the five decisions a caller makes
//! apart:
//!
//! - [`Refusal::Disabled`]: Briefing is off, so this window holds no reading and
//!   claims none. It answers before anything else, so nothing is inferred from a
//!   list the window is not using.
//! - [`Refusal::Absent`]: this window reports nothing about the selected session
//!   yet, and nothing has removed it either: no reading has arrived for the
//!   connection in hand, or the reading listed no session at all.
//! - [`Refusal::Detached`]: the records in hand were kept from another host or
//!   another counted connection start, so they hold another connection's facts
//!   and marker. A session named again after a restart is a fresh record, never
//!   the one the connection that was left kept.
//! - [`Refusal::Stale`]: the reading in hand does not name the selected session.
//! - [`Refusal::Ambiguous`]: no single row of the reading is the selected
//!   session, because the daemon listed it twice or listed entries no row could
//!   be made of.
//!
//! The selection already answers with six refusals, because a list must say
//! whether it is empty, unexplained or read from another host before it draws
//! anything. A status reports nothing about a row, so those six narrow to the
//! three here, and [`Refusal::of_selection`] is the only place that narrowing is
//! written.
//!
//! # What it never does
//!
//! It reads the records by reference: preparing a detail keeps no record, marks
//! nothing reviewed and moves no place the ceiling measures, so asking for a
//! status is not a visit and a session this connection kept nothing of states
//! [`Unknown::NoRecord`](spaceport_client::briefing_catchup::Unknown::NoRecord)
//! rather than starting a record for the asking. Nothing here reads a clock —
//! the caller supplies the time it asks at — asks a daemon, draws, focuses,
//! navigates, attaches to a terminal, sends input or answers a request.
//!
//! # Who asks
//!
//! The roster draws its selected row's status from this, and the status command
//! reports the same one, so the detail a person reads and the answer a caller
//! receives cannot disagree about one session. A visit's own status is this one
//! asked of that visit's session, once the visit's binding holds
//! ([`Visit::status`](crate::briefing::visit::Visit::status)): a visit reports
//! nothing from a reading other than the one it was opened in.
//!
//! A command's caller holds a pane rather than a row's key, so it asks
//! [`status_of_pane`], which resolves that pane against the reading in hand and
//! then reports exactly what [`status_of`] reports for the row it names, with
//! the boundary that answer was read as of ([`Report::through`]): the newest
//! fact the record had kept, which is what `briefing mark` takes. Asking names
//! it and moves nothing, so a mark stays the caller's own act.

use super::{
    Roster,
    history::Records,
    selection::{self, Selection},
};
use spaceport_client::{
    briefing_attention::Failure,
    briefing_history::Marker,
    briefing_status::{Refusal as StatusRefusal, Status},
};

/// One session's status, with the boundary it was read as of.
///
/// The boundary is the newest fact the record had kept when the status was
/// prepared ([`Detail::shown`](super::history::Detail::shown)), so a caller that
/// marks through it reviews exactly the changes this status counted. A fact that
/// arrives after it stays unread, and the status says so on the next asking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    status: Status,
    through: Marker,
}

impl Report {
    /// The status a caller asked for.
    pub(crate) fn status(&self) -> &Status {
        &self.status
    }

    /// The boundary this answer was read as of, which a mark may reach.
    pub(crate) fn through(&self) -> Marker {
        self.through
    }
}

/// The status of the session listed for Herdr pane `pane`, with the boundary it
/// was read as of, as this window's Briefing reading reports it, asked at
/// `now_ms` on the caller's own clock.
///
/// A caller outside this window names a pane because the rest of a row's key is
/// its reading's to supply ([`Selection::of_pane`]); the answer is then
/// [`status_of`]'s, so the status a caller reads and the one a window draws
/// cannot disagree about one session. `enabled` and `records` mean what they
/// mean there.
pub(crate) fn status_of_pane(
    enabled: bool,
    roster: &Roster,
    pane: &str,
    records: &Records,
    now_ms: u64,
) -> Result<Report, Refusal> {
    reported(enabled, roster, records)?;
    let selection = Selection::of_pane(roster, pane).map_err(Refusal::of_selection)?;
    report(enabled, roster, &selection, records, now_ms)
}

/// The status of the session `selection` names, as this window's Briefing
/// reading reports it, asked at `now_ms` on the caller's own clock.
///
/// `enabled` is the caller's reading of its own Briefing entry; this module
/// keeps no preference of its own. `roster` is this window's latest reading and
/// `records` is what this connection kept of the sessions its readings listed,
/// so the answer is the detail's own facts narrowed rather than a second
/// reading of the same snapshot.
///
/// A caller asks this instead of preparing the answer from the three parts
/// itself, so the roster and the status command report one reading of a session.
///
/// Only tests ask a status by selection: no window or command does yet (#825),
/// so this compiles into the test build alone.
#[cfg(test)]
pub(crate) fn status_of(
    enabled: bool,
    roster: &Roster,
    selection: &Selection,
    records: &Records,
    now_ms: u64,
) -> Result<Status, Refusal> {
    report(enabled, roster, selection, records, now_ms).map(|answer| answer.status)
}

/// [`status_of`] with the boundary it was read as of, which is what a caller
/// outside the window is answered with.
fn report(
    enabled: bool,
    roster: &Roster,
    selection: &Selection,
    records: &Records,
    now_ms: u64,
) -> Result<Report, Refusal> {
    let held = reported(enabled, roster, records)?;
    // Duplicate listings are omitted before selection. Their absence cannot
    // establish that a previously selected pane disappeared, which is why the
    // row is resolved as a list resolves it.
    let row = selection.drawn(roster).map_err(Refusal::of_selection)?;
    // The source that owns a Herdr 1 session's turn reports none, and a
    // snapshot carries no conversation or request, so this detail has no
    // failure to state.
    let detail = records.detail(row, Failure::Unreported);
    let status = Status::of(enabled, held, row.session(), detail.catchup(), now_ms)
        .map_err(Refusal::of_status)?;
    Ok(Report {
        status,
        through: detail.shown(),
    })
}

/// The reading a status is reported against, or why there is none: Briefing on,
/// a reading in hand, and the records kept from that same reading.
///
/// Every status is narrowed against these three, so a caller that names a pane
/// and one that names a selection are refused for the same reasons. A mark asks
/// the same three before it reaches a record, so it is refused for the same
/// reasons too.
pub(super) fn reported<'a>(
    enabled: bool,
    roster: &'a Roster,
    records: &Records,
) -> Result<&'a super::Held, Refusal> {
    if !enabled {
        return Err(Refusal::Disabled);
    }
    // The reading the status is narrowed against. No reading yet is this
    // window having nothing to report about any session.
    let Some(held) = roster.held() else {
        return Err(Refusal::Absent);
    };
    // The records are kept per attachment, so they answer nothing for a reading
    // of another host or another counted connection start: a pane named again
    // after a restart is a fresh record rather than the one in hand.
    if !records.follows(roster) {
        return Err(Refusal::Detached);
    }
    Ok(held)
}

/// Why this window reports no status for the session its caller asked about,
/// whether the person selected its row or a command named its pane.
///
/// A refusal is a decision, not a fault: the caller says what is missing and
/// asks for a fresh choice rather than reporting a substitute. Its words belong
/// to the caller, which localizes them; this module names only the case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// Briefing is off in this installation, so this window holds no reading to
    /// report and claims none.
    Disabled,
    /// This window reports nothing about the selected session yet: no reading
    /// has arrived for the connection in hand, or the reading listed no session
    /// at all. A reading that has not arrived cannot have removed the session.
    Absent,
    /// The records in hand were kept from another host or another counted
    /// connection start, so nothing of them is reported against the reading in
    /// hand. The session a reading names again after a restart has a fresh
    /// record, and the one the connection that was left kept is not reported for
    /// it.
    Detached,
    /// The reading in hand does not name the selected session: the agent left,
    /// the pane was closed, the daemon restarted, whose boot the key names, or
    /// this window holds another host's reading. A pane id reused by that other
    /// boot or host is another session.
    Stale,
    /// No single row of the reading is the selected session: the daemon listed
    /// the session twice, listed entries no row could be made of, or named no
    /// place for what it listed.
    Ambiguous,
}

impl Refusal {
    /// The refusal a selection answered with, as a caller outside the window
    /// reads it.
    ///
    /// A list keeps these six apart because it says what to draw in place of
    /// what it cannot show. A status shows nothing, so they narrow to the three
    /// they name here: nothing yet ([`Self::Absent`]), a reading that no longer
    /// names the session ([`Self::Stale`]) and a reading that names no single one
    /// of it ([`Self::Ambiguous`]). None of them is [`Self::Detached`], which is
    /// the records' doing rather than the selection's.
    pub(super) fn of_selection(refusal: selection::Refusal) -> Self {
        match refusal {
            selection::Refusal::Empty | selection::Refusal::Unavailable => Self::Absent,
            selection::Refusal::Missing | selection::Refusal::WrongHost => Self::Stale,
            selection::Refusal::Duplicate | selection::Refusal::Unidentified => Self::Ambiguous,
        }
    }

    /// The refusal the client's status answered with, which names the same
    /// facts this module does.
    fn of_status(refusal: StatusRefusal) -> Self {
        match refusal {
            StatusRefusal::Disabled => Self::Disabled,
            StatusRefusal::Stale => Self::Stale,
            StatusRefusal::Ambiguous => Self::Ambiguous,
        }
    }
}
