// ABOUTME: Draws one endpoint's Briefing list from the roster that endpoint read.
// ABOUTME: States a reading its link stopped refreshing as retained, never current.
//! One endpoint's Briefing list: the rows this endpoint's own connection
//! produced, never another's, with the endpoint's link stating whether they are
//! still being refreshed.
//!
//! The roster is this endpoint's, so a window that draws a list pairs one
//! endpoint's rows with that endpoint's reading and cannot show one host's
//! sessions under another's name. The link is this endpoint's too
//! ([`Endpoint::live`]): a connection that stopped answering leaves the last
//! reading in hand, and a list says those rows are what the daemon last reported
//! ([`Link::Retained`]) instead of presenting them as current.
//!
//! Nothing here reads a daemon, draws, focuses, attaches to or writes a
//! terminal, sends input, answers a request, opens a record or marks anything
//! reviewed. The clock is the caller's: a window asks for a list at the time it
//! draws.

use super::Endpoint;
use crate::briefing::{
    list::{Link, List},
    selection::Selection,
};

#[allow(
    dead_code,
    reason = "2026-12-16: no window draws the roster list yet (#752)"
)]
impl Endpoint {
    /// The rows this endpoint's Briefing list draws for the person's
    /// `selection`, with each entry's age taken at `now_ms` on the caller's own
    /// clock.
    ///
    /// This endpoint's roster is the only reading a list is built from, and this
    /// endpoint's link is what says whether that reading is still refreshed.
    /// Drawing a list keeps no record and marks nothing read.
    pub(crate) fn briefing_list(&self, selection: Option<&Selection>, now_ms: u64) -> List {
        let link = if matches!(
            self.live().status,
            crate::state::ConnectionStatus::Connected
        ) {
            Link::Current
        } else {
            Link::Retained
        };
        List::prepare(&self.briefing, selection, link, now_ms)
    }
}
