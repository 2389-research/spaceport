// ABOUTME: Record what a New Workspace asks for before it leaves, and settle a lost reply.
// ABOUTME: Recognise a creation only as a session the fleet did not hold first.

use super::Key;
use spaceport_rex_client::{Roster, control::Pin};
use std::{collections::BTreeSet, sync::Arc};

/// What one New Workspace asks of Rex, recorded before the request leaves: one
/// workspace holding one default shell. Creation is the only request this
/// client makes whose loss could bring a second workspace into being; taking
/// ownership of an attached terminal, typing into it or fitting it changes no
/// running work.
///
/// It is also what a lost reply is settled against. The reservation the
/// request runs under is the operation's identity and the only key the window
/// has: Rex publishes no idempotency token, so no request is ever replayed
/// under it. A reply that never arrived is read back from the fleet instead.
pub(crate) struct Intent {
    /// The device address the connection was verified against.
    pub(super) target: String,
    /// The saved identity that connection was verified against, so a read
    /// after a lost reply proves the same server answered it.
    pub(super) pin: Arc<Pin>,
    /// The sessions the fleet held before dispatch. A creation is only ever a
    /// session that is not in this set: a label, a count, or a plausible name
    /// proves nothing.
    baseline: BTreeSet<Arc<str>>,
}

/// What one authoritative roster, read after a lost reply, says about the
/// request.
pub(crate) enum Settled {
    /// Exactly one session appeared that the fleet did not hold before, and it
    /// holds one terminal to open.
    Created(Key),
    /// Exactly one session appeared, and what it holds does not prove it is
    /// this creation. The work is real and named, so a person reviews that
    /// workspace instead of asking Rex for a second one.
    Unconfirmed(Arc<str>),
    /// The roster cannot settle the question, so the window asks the user to
    /// look before asking Rex again.
    Unsettled,
}

impl Intent {
    /// Record the effect and the fleet it will be judged against, taken from
    /// the last verified observation before anything is sent.
    pub(super) fn record(
        target: String,
        pin: Arc<Pin>,
        sessions: impl Iterator<Item = Arc<str>>,
    ) -> Self {
        Self {
            target,
            pin,
            baseline: sessions.collect(),
        }
    }

    /// Settle a lost reply from one roster Rex's own catalog answered. Absence
    /// settles nothing: the request may still be running, so only a visible
    /// new workspace confirms it.
    pub(super) fn settle(&self, roster: &Roster) -> Settled {
        let mut added = roster
            .sessions
            .iter()
            .filter(|session| !self.baseline.contains(session.session_id.as_str()));
        let Some(session) = added.next() else {
            return Settled::Unsettled;
        };
        // Two new workspaces cannot be told apart, so neither is named.
        if added.next().is_some() {
            return Settled::Unsettled;
        }
        let session_id: Arc<str> = session.session_id.as_str().into();
        let mut live = session
            .blocks
            .iter()
            .filter(|block| block.status.is_some() && block.window_id.is_some());
        let Some(block) = live.next() else {
            return Settled::Unconfirmed(session_id);
        };
        if live.next().is_some() {
            return Settled::Unconfirmed(session_id);
        }
        Settled::Created((session_id, block.block_id.as_str().into()))
    }
}
