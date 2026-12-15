// ABOUTME: Keeps what a chat left behind for the exact target it was made for.
//! The shelf of chats that left the window: each entry is one target's unsent
//! draft, the files beside it, and the prompts it still owes an answer for.
//! Nothing on the shelf is ever handed to another target, and it holds only
//! what a person could still use.

use super::{ChatPane, MAX_RETAINED};
use crate::chat::{Target, outgoing};
use crate::multiline_input::MultilineInput;
use gpui::Entity;

/// What a chat leaves behind when its pane leaves the window: the draft its
/// person had not sent, the files beside it, and the prompts it still owes an
/// answer for. It is held for the exact target it was made for, so none of it
/// is ever handed to a replacement pane, program, host, or conversation.
pub(super) struct Retained {
    pub(super) attachments: Vec<std::path::PathBuf>,
    /// The composer, with the text it held.
    pub(super) composer: Option<Entity<MultilineInput>>,
    /// Words a launch took back before any composer existed for them, which
    /// this one must not drop either.
    pub(super) draft: Option<String>,
    /// Prompts sent from this pane, for Up and Down to recall.
    pub(super) history: spaceport_chat_protocol::assist::History,
    pub(super) outbox: outgoing::Outbox,
    /// The draft's files a browse kept out of sight, so going back to the chat
    /// still gives them back.
    pub(super) parked: Vec<std::path::PathBuf>,
    /// The browse the chat was in, so going back to the chat shows the same
    /// prompt and still gives the draft back.
    pub(super) recall: Option<super::Recall>,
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
            draft: pane.draft.take(),
            history: std::mem::take(&mut pane.history),
            outbox: std::mem::take(&mut pane.outbox),
            parked: std::mem::take(&mut pane.parked),
            recall: pane.recall.take(),
            target: pane.target.clone(),
        }
    }

    /// Whether it holds nothing a person could lose: no composer, no saved
    /// words, no files beside them, and no prompt waiting for an answer. A
    /// composer's text cannot be read here, so an entry holding one is never
    /// taken as empty.
    fn empty(&self) -> bool {
        self.composer.is_none()
            && self.draft.as_deref().unwrap_or_default().is_empty()
            && self.attachments.is_empty()
            // The files a browse kept out of sight are the draft's own.
            && self.parked.is_empty()
            && self.outbox.submissions.is_empty()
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
