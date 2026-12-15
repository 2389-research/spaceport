//! Which generation of the agent's conversation the session holds. A
//! conversation changes under a chat — the agent starts over in place, or
//! another process continues its session — and whatever the generation that
//! ended left in flight belongs to a conversation this chat no longer has.

use super::{Session, Update};

impl<R: FnMut(Update)> Session<R> {
    /// The conversation the agent holds changed, so what the generation that
    /// ended left in flight is stale: a settings change for the session that is
    /// gone is forgotten rather than applied to the one that replaced it, and a
    /// question or an approval the agent asked before it started over is
    /// withdrawn, so an answer arriving later is refused instead of reaching
    /// the agent. What still starts or runs the chat — a startup request and the
    /// running turn's own request — stays: they are how the chat reaches the
    /// session it now holds, and how the turn it is in ends.
    ///
    /// The transcript above stays as it is, and nothing is replayed or
    /// restarted. A client whose cursor is older than this point was reconciled
    /// against the conversation that is gone, so it is answered with a snapshot
    /// of what this chat holds now rather than with the changes before it.
    pub(super) fn next_generation(&mut self) {
        self.pending.retain(|_, pending| !pending.sets());
        self.resolve_all();
        // The first change the chat makes in the generation it holds now: a
        // client that stopped at the last change of the one before it holds a
        // cursor this chat no longer replays.
        self.generation_floor = self.seq.saturating_add(1);
    }
}
