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
    selection::{Key, Selection},
};
use spaceport_client::{
    ConnectTarget, briefing_roster::Attachment, session_key::Place, text::agent_name,
};
use std::sync::Arc;

impl Endpoint {
    /// Join task captions to the reading only at its exact boot and revision.
    pub(crate) fn briefing_snapshot(
        &self,
    ) -> Option<&spaceport_client::protocol::ClientShellSnapshot> {
        let held = self.briefing.held()?;
        let snapshot = self.live().latest_snapshot()?;
        (snapshot.boot_id == held.boot() && snapshot.revision == held.revision())
            .then_some(snapshot)
    }

    /// The session of this endpoint's Briefing reading that Herdr pane `pane`
    /// names, or why no single row is it.
    ///
    /// This is the reading's own resolver, so an entry click selects the row by
    /// its stable key and never by the place it was drawn at.
    pub(crate) fn briefing_selection(
        &self,
        pane: &str,
    ) -> Result<Selection, crate::briefing::selection::Refusal> {
        Selection::of_pane(&self.briefing, pane)
    }

    /// The session key of every row this endpoint's Briefing reading lists, in
    /// the order its list draws them, or nothing before its first reading.
    ///
    /// This is a return's current list: one reading per row, in the order it
    /// would show them.
    pub(crate) fn briefing_keys(&self) -> Vec<Key> {
        self.briefing
            .held()
            .map(|held| {
                held.rows()
                    .iter()
                    .map(|row| row.session().clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The caller's own word for the session `key` names, from the snapshot of
    /// this endpoint's reading, or empty when this reading has none.
    pub(crate) fn briefing_name(&self, key: &Key) -> String {
        let Some(Place::Herdr { boot, pane }) = key.location().place() else {
            return String::new();
        };
        if key.location().host() != &self.connection.target {
            return String::new();
        }
        let Some(snapshot) = self.live().latest_snapshot() else {
            return String::new();
        };
        if snapshot.boot_id != *boot {
            return String::new();
        }
        snapshot
            .agents
            .iter()
            .find(|agent| agent.pane_id == *pane)
            .map(|agent| agent_name(agent).to_owned())
            .unwrap_or_default()
    }

    /// The host and counted connection start this endpoint's Briefing roster is
    /// pinned to, whether or not a reading has arrived.
    ///
    /// This is what a frame draws its rows on: the row action it hands back
    /// names the same attachment, so a window can tell an action drawn from the
    /// reading this endpoint holds from one drawn before it retargeted or
    /// counted another connection start.
    pub(crate) fn briefing_attachment(&self) -> &Attachment<ConnectTarget> {
        self.briefing.attachment()
    }

    /// The identity of the endpoint instance this Briefing state belongs to,
    /// which its catalog id cannot say: an entry removed and added again keeps
    /// the id, and the new instance may hold the same host and counted connection
    /// start.
    ///
    /// This is what a frame names beside the attachment: a row action it hands
    /// back carries both, so a window tells its own endpoint's rows from a
    /// re-created endpoint's indistinguishable ones.
    pub(crate) fn briefing_identity(&self) -> &Arc<()> {
        &self.briefing_owner
    }

    /// The revision of the newest reading this endpoint's Briefing roster holds,
    /// or `None` before its first reading.
    ///
    /// A prepared detail speaks for one reading, and this is the revision it was
    /// prepared from: a window compares the two and draws the detail only while
    /// the reading in hand is still the one that detail states.
    pub(crate) fn briefing_revision(&self) -> Option<u64> {
        self.briefing.held().map(|held| held.revision())
    }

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
