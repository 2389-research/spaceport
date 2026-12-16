// ABOUTME: Holds what a chat leaves behind when its pane leaves the window.
// ABOUTME: Hands a draft, its files, and its unanswered prompts back to the same target.
//! What a chat keeps for the person who navigated away from it: the draft its
//! composer held, the files beside it, and the prompts it still owes an answer
//! for. Each entry is held for the exact [`Target`] it was made for, so none of
//! it ever reaches a replacement pane, program, host, or conversation, and a
//! chat that left with nothing to lose keeps no place at all.

use super::{ChatPane, MAX_RETAINED};
use crate::chat::Target;
use crate::chat::outgoing::Outbox;
use crate::multiline_input::MultilineInput;
use gpui::Entity;

/// What a chat leaves behind when its pane leaves the window: the draft its
/// person had not sent, the files beside it, and the prompts it still owes an
/// answer for. It is held for the exact target it was made for, so none of it
/// is ever handed to a replacement pane, program, host, or conversation.
///
/// The answers a chat handed to its session are not here: a command id belongs
/// to the session that carried it, and that session leaves with the pane. Its
/// loss proves neither that an answer ran nor that it did not, so a person
/// answering that question again writes a fresh answer rather than adopting one
/// no connection could settle.
pub(super) struct Retained {
    attachments: Vec<std::path::PathBuf>,
    /// The composer, with the text it held.
    composer: Option<Entity<MultilineInput>>,
    /// Prompts sent from this pane, for Up and Down to recall.
    history: spaceport_chat_protocol::assist::History,
    outbox: Outbox,
    pub(super) target: Target,
}

impl Retained {
    /// What `pane` holds for its person, as the chat leaves the window.
    pub(super) fn take(pane: &mut ChatPane) -> Self {
        // This window can no longer see an answer for a prompt still waiting.
        pane.outbox.abandon();
        Self {
            attachments: std::mem::take(&mut pane.attachments),
            composer: pane.composer.take(),
            history: std::mem::take(&mut pane.history),
            outbox: std::mem::take(&mut pane.outbox),
            target: pane.target.clone(),
        }
    }

    /// Whether it holds nothing a person could lose: no composer, no files
    /// beside it, and no prompt waiting for an answer. A composer's text
    /// cannot be read here, so an entry holding one is never taken as empty.
    fn empty(&self) -> bool {
        self.composer.is_none() && self.attachments.is_empty() && self.outbox.submissions.is_empty()
    }
}

impl ChatPane {
    /// Takes back what this exact target left when its chat left the window:
    /// the draft its composer held, the files beside it, and the prompts it
    /// still owed an answer for. Nothing here moves to another target, and no
    /// answer comes back with them: the session that carried one left too.
    pub(super) fn adopt(&mut self, retained: Retained) {
        self.attachments = retained.attachments;
        self.composer = retained.composer;
        self.history = retained.history;
        self.outbox = retained.outbox;
    }
}

/// Keeps what a chat left behind, bounded. A chat that left with nothing to
/// lose is not kept at all: a place on the shelf belongs to a chat that holds
/// something a person can still use. Past the bound, the oldest entry goes.
pub(super) fn shelve(shelf: &mut Vec<Retained>, leaving: Retained) {
    if leaving.empty() {
        return;
    }
    if shelf.len() >= MAX_RETAINED {
        shelf.remove(0);
    }
    shelf.push(leaving);
}
