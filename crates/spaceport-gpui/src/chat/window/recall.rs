// ABOUTME: Steps through earlier prompts and ends the browse over the draft.
// ABOUTME: Keeps the draft's own files out of every prompt a browse shows.
//! Up and Down show earlier prompts in place of the draft, each with the files
//! it went out with. The draft's own files wait beside them for as long as a
//! browse or an edit of what it showed holds the composer, so no send ever
//! carries a file the person cannot see; the send that clears the composer
//! gives them back.

use super::super::chats::{ChatPane, Recall};
use crate::SpaceportWindow;
use crate::multiline_input::MultilineInput;
use gpui::{Context, Entity, Window};
use spaceport_chat_protocol::MAX_ATTACHMENTS;

impl SpaceportWindow {
    /// Steps through earlier prompts: Up brings the one before the prompt
    /// shown, Down the one after it, and past the newest none at all.
    pub(super) fn recall_chat_prompt(
        &mut self,
        pane_id: &str,
        input: &Entity<MultilineInput>,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let edited = self.chats.pane(pane_id).is_some_and(|pane| {
            pane.recall
                .as_ref()
                .is_some_and(|recall| recall.text != input.read(cx).text())
        });
        if edited {
            // Words the browse did not put there are the person's own: they
            // become their draft instead of another step replacing them.
            self.take_chat_recall(pane_id, cx);
            return;
        }
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        let stepped = if key == "up" {
            pane.history.older(pane.session.transcript())
        } else {
            pane.history.newer()
        };
        let Some(stepped) = stepped else {
            return;
        };
        if pane.history.recalling() {
            // A prompt this window still owes an answer for is recalled whole:
            // its words through the history, and the files it went out with in
            // place of those another step brought, never those of the prompt
            // before it. The files come from the exact submit the step names,
            // so two prompts with the same words keep their own.
            if pane.recall.is_none() {
                Self::park_draft(pane);
            }
            let payload = stepped
                .id
                .and_then(|id| pane.outbox.recalled(&pane.target, id));
            pane.recall = Some(Recall {
                payload: payload.as_ref().map(|recalled| recalled.id),
                text: stepped.text.clone(),
            });
            pane.attachments = payload.map_or_else(Vec::new, |recalled| recalled.files);
        } else {
            // Past the newest prompt the browse is over, and the files the
            // draft holds come back.
            pane.recall = None;
            pane.attachments.clear();
            Self::release_parked(pane);
        }
        self.set_chat_prompt(input, &stepped.text, window, cx);
    }

    /// Ends the browse over `pane_id`, keeping the prompt it showed as the
    /// person's draft.
    pub(super) fn take_chat_recall(&mut self, pane_id: &str, cx: &mut Context<Self>) {
        let ended = self
            .chats
            .pane_mut(pane_id)
            .is_some_and(Self::end_chat_recall);
        if ended {
            self.redraw_terminal(cx);
            cx.notify();
        }
    }

    /// Ends a browse over `pane` with the prompt it showed as the person's own
    /// draft: the payload that was on screen is spent once, and the files it
    /// kept out of sight wait beside it. Writing in it, attaching to it, and
    /// sending it all make it theirs. Says whether a browse ended.
    pub(super) fn end_chat_recall(pane: &mut ChatPane) -> bool {
        let Some(recall) = pane.recall.take() else {
            return false;
        };
        pane.history.stop();
        // Only the payload the browse showed is spent, by the exact submit it
        // came from. One refused after the browse began was never on screen,
        // so it stays the chat's to give back.
        if let Some(id) = recall.payload {
            pane.outbox.discard(id);
            pane.history.discard_restored(id);
        }
        true
    }

    /// Takes the draft's files out of the composer for as long as a browse
    /// shows another prompt's, so no send carries a file the prompt it shows
    /// never held.
    fn park_draft(pane: &mut ChatPane) {
        for path in std::mem::take(&mut pane.attachments) {
            if !pane.parked.contains(&path) {
                pane.parked.push(path);
            }
        }
    }

    /// Gives the files a browse kept out of sight back to the composer, as
    /// many as one prompt may carry. Any beyond that wait for the next send
    /// that clears the composer, so the limit never loses one.
    pub(super) fn release_parked(pane: &mut ChatPane) {
        let mut waiting = Vec::new();
        for path in std::mem::take(&mut pane.parked) {
            if pane.attachments.contains(&path) {
                continue;
            }
            if pane.attachments.len() >= MAX_ATTACHMENTS {
                waiting.push(path);
            } else {
                pane.attachments.push(path);
            }
        }
        pane.parked = waiting;
    }
}
