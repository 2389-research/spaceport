// ABOUTME: Keeps what a chat left behind for the exact target it was made for.
//! The shelf of chats that left the window: each entry is one target's unsent
//! draft, the files beside it, and the prompts it still owes an answer for.
//! Nothing on the shelf is ever handed to another target, and it holds only
//! what a person could still use. The first save after a chat leaves reads
//! its composer. After that the store ages the record like any closed chat.

use super::{ChatPane, MAX_RETAINED, drafts::Snapshot};
use crate::chat::{Target, draft_store, outgoing};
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
    pub(super) attachments: Vec<std::path::PathBuf>,
    /// The composer, with the text it held.
    pub(super) composer: Option<Entity<MultilineInput>>,
    /// Words a launch took back before any composer existed for them, which
    /// this one must not drop either.
    pub(super) draft: Option<String>,
    pub(super) draft_revision: Option<draft_store::Revision>,
    /// The conversation the chat was attached to when it left, which nothing
    /// in the window names any more.
    pub(super) epoch: Option<uuid::Uuid>,
    /// Prompts sent from this pane, for Up and Down to recall.
    pub(super) history: spaceport_chat_protocol::assist::History,
    /// Still owes the store the state the chat held when it left.
    pub(super) needs_save: bool,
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
            draft_revision: pane.draft_revision.take(),
            epoch: pane.session.since().map(|cursor| cursor.epoch),
            history: std::mem::take(&mut pane.history),
            needs_save: true,
            outbox: std::mem::take(&mut pane.outbox),
            parked: std::mem::take(&mut pane.parked),
            recall: pane.recall.take(),
            target: pane.target.clone(),
        }
    }

    /// What a restart must keep of this chat, or `None` when it holds nothing
    /// a person could lose. `text` is what its composer held this poll, and a
    /// chat whose composer is not there keeps the words it was given back
    /// with. The rules are the window's own: a chat on the shelf is described
    /// by the same [`Snapshot`].
    pub(super) fn saved(&self, text: &str, now_ms: u64) -> Option<draft_store::Record> {
        Snapshot {
            attachments: &self.attachments,
            draft: self.draft.as_deref(),
            epoch: self.epoch,
            now_ms,
            outbox: &self.outbox,
            parked: &self.parked,
            recall: self.recall.as_ref(),
            target: &self.target,
            text,
        }
        .record()
    }

    /// Whether it holds nothing a person could lose: no composer, no saved
    /// words, no files beside them, and no prompt waiting for an answer. A
    /// composer's text cannot be read here, so an entry holding one is never
    /// taken as empty.
    fn empty(&self) -> bool {
        // Even a cleared chat may still owe the store its deletion.
        self.draft_revision.is_none()
            && self.composer.is_none()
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
/// One place belongs to one target, so a chat shelved twice stands here once.
pub(super) fn shelve(shelf: &mut Vec<Retained>, leaving: Retained) {
    if leaving.empty() {
        return;
    }
    if let Some(index) = shelf.iter().position(|held| held.target == leaving.target) {
        shelf.remove(index);
    }
    if shelf.len() >= MAX_RETAINED {
        shelf.remove(0);
    }
    shelf.push(leaving);
}
