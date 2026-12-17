// ABOUTME: Reports this endpoint's Briefing status for one pane a caller names.
// ABOUTME: Marks one session reviewed through the boundary that caller observed.
//! One endpoint's answers to a caller outside the window: the status of one
//! session of the host this endpoint reads, and the mark of what that caller was
//! shown of it. Both are stated from the roster this endpoint read and the
//! records it kept from that same reading.
//!
//! The roster is this endpoint's, so a status names a session of the host the
//! window shows and never one of another tab's: two hosts can list the same pane
//! id, and the reading in hand is the only thing that says which session a pane
//! is. Asking for a status reads a clock only through the time its caller passes,
//! and neither call draws, focuses, attaches to or writes a terminal, sends
//! input or answers a request. A mark is the one call here that moves anything:
//! it advances one session's review marker, as the person's own mark does, and
//! nothing else.

use super::Endpoint;
use crate::briefing::{
    mark::{self, Refusal as MarkRefusal},
    status::{self, Refusal, Report},
};
use spaceport_client::briefing_review::Marked;

impl Endpoint {
    /// Marks the session this endpoint's reading lists for Herdr pane `pane`
    /// reviewed through `through`, the boundary a status answer carried.
    ///
    /// `enabled` is the caller's reading of its own Briefing entry. A boundary
    /// from another connection, another window or an earlier app run, and one
    /// ahead of every fact this endpoint observed, is refused unchanged, so a
    /// mark never reads a fact its caller did not.
    pub(crate) fn briefing_mark(
        &mut self,
        enabled: bool,
        pane: &str,
        through: &str,
    ) -> Result<Marked, MarkRefusal> {
        mark::mark_of_pane(
            enabled,
            &self.briefing,
            pane,
            through,
            &mut self.briefing_records,
        )
    }

    /// The status this endpoint's Briefing reading reports for Herdr pane
    /// `pane`, asked at `now_ms` on the caller's own clock, with the boundary it
    /// was read as of.
    ///
    /// `enabled` is the caller's reading of its own Briefing entry. Asking keeps
    /// no record, marks nothing reviewed and moves no place the ceiling
    /// measures, so a status is not a visit.
    pub(crate) fn briefing_status(
        &self,
        enabled: bool,
        pane: &str,
        now_ms: u64,
    ) -> Result<Report, Refusal> {
        status::status_of_pane(
            enabled,
            &self.briefing,
            pane,
            &self.briefing_records,
            now_ms,
        )
    }
}
