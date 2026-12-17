// ABOUTME: Reports this endpoint's Briefing status for one pane a caller names.
// ABOUTME: Reads the endpoint's own reading and records, and no other endpoint's.
//! One endpoint's answer to a caller outside the window: the status of one
//! session of the host this endpoint reads, stated from the roster this endpoint
//! read and the records it kept from that same reading.
//!
//! The roster is this endpoint's, so a status names a session of the host the
//! window shows and never one of another tab's: two hosts can list the same pane
//! id, and the reading in hand is the only thing that says which session a pane
//! is. Nothing here reads a clock — the caller passes the time it asks at —
//! draws, focuses, attaches to or writes a terminal, sends input, marks anything
//! reviewed or answers a request.

use super::Endpoint;
use crate::briefing::status::{self, Refusal};
use spaceport_client::briefing_status::Status;

impl Endpoint {
    /// The status this endpoint's Briefing reading reports for Herdr pane
    /// `pane`, asked at `now_ms` on the caller's own clock.
    ///
    /// `enabled` is the caller's reading of its own Briefing entry. Asking keeps
    /// no record, marks nothing reviewed and moves no place the ceiling
    /// measures, so a status is not a visit.
    pub(crate) fn briefing_status(
        &self,
        enabled: bool,
        pane: &str,
        now_ms: u64,
    ) -> Result<Status, Refusal> {
        status::status_of_pane(
            enabled,
            &self.briefing,
            pane,
            &self.briefing_records,
            now_ms,
        )
    }
}
