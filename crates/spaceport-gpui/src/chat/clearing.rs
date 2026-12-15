//! Which queued prompts a first click on Clear Queue armed. Dropping a whole
//! queue is the one chat action a stray click could take away for good, so
//! the bar asks twice, and only about the prompts it named.

use spaceport_chat_protocol::CommandId;

/// What Clear Queue waits for. Arming keeps the exact IDs queued at the first
/// click, so a second click drops those and nothing a later queue brought.
#[derive(Debug, Default)]
pub(crate) struct Arming {
    armed: Option<Vec<CommandId>>,
}

impl Arming {
    /// Arms the prompts queued now, as `ids` lists them.
    pub(crate) fn arm(&mut self, ids: Vec<CommandId>) {
        self.armed = Some(ids);
    }

    /// Whether a first click armed exactly the prompts `ids` lists now.
    pub(crate) fn armed(&self, ids: &[CommandId]) -> bool {
        !ids.is_empty() && self.armed.as_deref() == Some(ids)
    }

    /// Answers the first click without clearing, or lets a command that went
    /// out settle it.
    pub(crate) fn disarm(&mut self) {
        self.armed = None;
    }
}
