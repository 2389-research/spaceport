// ABOUTME: Answers which exact pane one Briefing row of this endpoint opens.
// ABOUTME: Reads this endpoint's own reading and the snapshot it shows, no other's.
//! One endpoint's answer to a caller outside its window: the pane a Briefing row
//! of this host may open, or why none opens.
//!
//! The roster is this endpoint's, so the pane is a session of the host the window
//! shows and never one another tab lists: two hosts can list the same pane id,
//! and the reading in hand is the only thing that says which session a pane is.
//! The snapshot is this endpoint's too, so the place the row was read from is
//! verified against the daemon the window is showing. Nothing here focuses,
//! attaches to or writes a terminal, sends input or answers a request.

use super::Endpoint;
use crate::briefing::{
    open::{self, Refusal},
    selection::Selection,
};

impl Endpoint {
    /// The exact pane this endpoint's Briefing reading may open for the session
    /// `selection` names, or why it opens none.
    ///
    /// The selection is resolved by its stable key against this endpoint's own
    /// reading and the accepted pane then verified against the snapshot this
    /// endpoint shows, so a delayed click never opens whichever session now
    /// holds the pane.
    pub(crate) fn briefing_open_selection(&self, selection: &Selection) -> Result<String, Refusal> {
        open::selection_to_focus(&self.briefing, self.live().snapshot.as_deref(), selection)
    }

    /// The exact pane this endpoint's Briefing reading may open for `pane`, or
    /// why it opens none.
    ///
    /// Opening is the caller's act: this decides only which pane a window may
    /// ask its host to focus, so nothing here moves focus.
    pub(crate) fn briefing_pane_to_open(&self, pane: &str) -> Result<String, Refusal> {
        open::pane_to_focus(&self.briefing, self.live().snapshot.as_deref(), pane)
    }
}
