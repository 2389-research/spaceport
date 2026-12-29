// ABOUTME: Reviews, confirms and delivers one Briefing answer through the shared core.
// ABOUTME: Re-reads the target in the moment, spends the review once and settles its outcome.

//! The window half of Briefing's answer delivery: reviewing one action, spending
//! that review once, handing the confirmed answer to the chat session that owns
//! the conversation, and recording what became of it.
//!
//! The draft keeps its own review and delivery state
//! ([`super::Draft`]); nothing here turns it into a chat form card or touches a
//! chat draft, a question form, an outbox or a review marker. The write goes
//! through the pane's session — the sole writer — after the shared core's
//! [`Confirmation`] and [`Target`] check the reviewed facts against a fresh
//! reading. A refused check writes nothing and spends the review as surely as an
//! accepted one; the draft stays exactly as the person left it, and a fresh
//! explicit review is needed to try again.
//!
//! A second activation adds no command: the review is taken before the call, a
//! write in flight marks the draft and disables its controls, and an answer
//! another surface is already carrying for the same question is left alone.
//! Nothing here retries, replays, clears a draft or advances a review marker.

use super::{FIELD_LABEL_LIMIT, Outcome};
use crate::{
    SpaceportWindow,
    briefing::selection::Key,
    chat::{Reading, Surface, route},
    i18n::fl,
    notifications::safe_text,
};
use gpui::{Context, Window};
use spaceport_chat_core::briefing_confirmation::{Confirmation, Error as ConfirmationError};
use spaceport_chat_core::briefing_delivery::Target;
use spaceport_chat_protocol::{ClientMessage, Question};
use spaceport_client::session_key::Place;

impl SpaceportWindow {
    /// Opens the review for `outcome` on the open Briefing question, or refuses
    /// beside the draft and writes nothing.
    ///
    /// A review already held, a write in flight, or an answer another surface
    /// is already carrying for this question leaves the block as it was.
    pub(crate) fn review_briefing_question(
        &mut self,
        outcome: Outcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((endpoint_id, row)) = self.briefing_surface_scope() else {
            return;
        };
        let Some((draft_endpoint, draft_row, question)) = self.draft_scope() else {
            return;
        };
        if draft_endpoint != endpoint_id || draft_row != row {
            return;
        }
        if self.briefing_draft.review_held() || self.briefing_draft.sending() {
            return;
        }
        if let Some(pane_name) = row_pane(&row)
            && self
                .chats
                .pane(pane_name)
                .is_some_and(|pane| pane.answers.answering(question.id).is_some())
        {
            return;
        }
        let Some(payload) = self.briefing_draft.answer(outcome, cx) else {
            let text = question_refusal(&question);
            self.refuse_briefing_answer(text, cx);
            return;
        };
        let Some(Place::Herdr { boot, .. }) = row.location().place() else {
            self.refuse_briefing_answer(fl!("chat-question-review-unavailable"), cx);
            return;
        };
        let Some(reading) =
            self.briefing_reading_on(&endpoint_id, &row, &question, Some(boot.as_str()))
        else {
            self.refuse_briefing_answer(fl!("chat-question-review-unavailable"), cx);
            return;
        };
        if reading.request.question() != &question {
            self.refuse_briefing_answer(fl!("chat-question-review-unavailable"), cx);
            return;
        }
        let Some(revision) = self.briefing_draft.edit_revision() else {
            self.refuse_briefing_answer(fl!("chat-question-review-unavailable"), cx);
            return;
        };
        let Some(confirmation) = Confirmation::new(
            reading.key,
            reading.generation,
            reading.provider,
            reading.request,
            outcome,
            payload,
            revision,
        ) else {
            self.refuse_briefing_answer(ConfirmationError::Generation.to_string(), cx);
            return;
        };
        if !self.briefing_draft.hold_review(confirmation) {
            return;
        }
        if let Some(focus) = self.briefing_draft.focus().cloned() {
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    /// Confirms the review the Briefing draft holds, spending it before the
    /// shared core re-reads the live target and writes one answer.
    pub(crate) fn confirm_briefing_question(&mut self, cx: &mut Context<Self>) {
        let Some((endpoint_id, row, question)) = self.draft_scope() else {
            return;
        };
        let Some(held) = self.briefing_draft.review() else {
            return;
        };
        let action = *held.action();
        if self.briefing_draft.sending() {
            return;
        }
        let pane_name = row_pane(&row).map(str::to_owned);
        if let Some(pane_name) = &pane_name
            && self
                .chats
                .pane(pane_name)
                .is_some_and(|pane| pane.answers.answering(question.id).is_some())
        {
            return;
        }
        // The review is spent before anything is read or written, so a second
        // activation cannot write the same answer twice.
        let Some(confirmation) = self.briefing_draft.take_review() else {
            return;
        };
        let Some(pane_name) = pane_name else {
            self.refuse_briefing_answer(fl!("chat-question-review-unavailable"), cx);
            return;
        };
        if !self.briefing_surface_names(&endpoint_id, &row) {
            self.refuse_briefing_answer(fl!("chat-question-review-unavailable"), cx);
            return;
        }
        let Some(reading) = self.briefing_reading_on(&endpoint_id, &row, &question, None) else {
            self.refuse_briefing_answer(fl!("chat-question-review-unavailable"), cx);
            return;
        };
        let Some(revision) = self.briefing_draft.edit_revision() else {
            self.refuse_briefing_answer(fl!("chat-question-review-unavailable"), cx);
            return;
        };
        let Some(payload) = self.briefing_draft.payload(action, cx) else {
            self.refuse_briefing_answer(fl!("chat-question-review-unavailable"), cx);
            return;
        };
        let target = Target {
            action: &action,
            edit_revision: revision,
            generation: reading.generation,
            incarnation: reading.incarnation.clone(),
            key: &reading.key,
            payload: &payload,
            request: Some(&reading.request),
        };
        let answered = {
            let Some(pane) = self.chats.pane_mut(&pane_name) else {
                return;
            };
            pane.answers.answer(&mut pane.session, confirmation, target)
        };
        match answered {
            Ok(message) => {
                let ClientMessage::Command { id, .. } = message else {
                    self.refuse_briefing_answer(fl!("chat-question-review-unavailable"), cx);
                    return;
                };
                self.briefing_draft.sent(id, revision);
                cx.notify();
                if let Some(pane) = self.chats.pane_mut(&pane_name) {
                    pane.dispatch();
                    pane.settle_concluded();
                }
                self.sync_briefing_delivery();
                cx.notify();
            }
            Err(refusal) => {
                self.refuse_briefing_answer(refusal.to_string(), cx);
            }
        }
    }

    /// Returns the held review to editing, keeping the draft and sending
    /// nothing.
    pub(crate) fn edit_briefing_question(&mut self, cx: &mut Context<Self>) {
        if self.briefing_draft.edit() {
            cx.notify();
        }
    }

    /// States why a review or confirmation was refused beside the draft, which
    /// stays editable and untouched.
    pub(super) fn refuse_briefing_answer(&mut self, text: String, cx: &mut Context<Self>) {
        self.briefing_draft.refuse(text);
        cx.notify();
    }

    /// Takes what became of the answer this draft handed over, once, from the
    /// session's own conclusion, and lets the band go when the connection
    /// failed before any outcome reached it.
    pub(super) fn sync_briefing_delivery(&mut self) {
        let Some((row, command)) = self.briefing_draft.sent_scope() else {
            return;
        };
        let Some(pane_name) = row_pane(&row) else {
            self.briefing_draft.clear_sending(command);
            return;
        };
        let settled = self.chats.pane_mut(pane_name).map(|pane| {
            pane.settle_concluded();
            let settled = pane
                .answers
                .take_settled_for(command)
                .map(|(_question, delivery)| delivery);
            let waiting = pane.answers.in_flight(command);
            (settled, !pane.attached(), waiting)
        });
        let Some((settled, detached, waiting)) = settled else {
            self.briefing_draft.clear_sending(command);
            return;
        };
        match settled {
            Some(delivery) => {
                self.briefing_draft.settle(command, delivery);
            }
            // No outcome to read and the session holds the write no longer:
            // the connection failed, or the record of the outcome is gone, so
            // the band lets go instead of wedging the block in sending.
            None if detached || !waiting => {
                self.briefing_draft.clear_sending(command);
            }
            None => {}
        }
    }

    /// The open Briefing surface's endpoint and selected row, while a surface
    /// is open and a row is chosen.
    fn briefing_surface_scope(&self) -> Option<(String, Key)> {
        let surface = self.briefing_surface.as_ref()?;
        Some((surface.endpoint.clone(), surface.selected_key()?.clone()))
    }

    /// Whether the open surface still draws `row` for `endpoint_id` as its
    /// chosen row.
    fn briefing_surface_names(&self, endpoint_id: &str, row: &Key) -> bool {
        self.briefing_surface.as_ref().is_some_and(|surface| {
            surface.endpoint == endpoint_id && surface.selected_key() == Some(row)
        })
    }

    /// The endpoint, row and question the Briefing draft belongs to.
    fn draft_scope(&self) -> Option<(String, Key, Question)> {
        let (endpoint, row, question) = self.briefing_draft.scope()?;
        Some((endpoint.to_owned(), row.clone(), question.clone()))
    }

    /// The fresh reading of `question` for `row` on `endpoint_id`, when the
    /// surface, endpoint attachment, route and transcript still name it.
    ///
    /// `boot` is the row's daemon boot a review must still read, or `None` when
    /// the shared core should compare the boot the reading carries now.
    fn briefing_reading_on(
        &self,
        endpoint_id: &str,
        row: &Key,
        question: &Question,
        boot: Option<&str>,
    ) -> Option<Reading> {
        if !self.briefing_surface_names(endpoint_id, row) {
            return None;
        }
        let index = self
            .endpoints
            .iter()
            .position(|each| each.id == endpoint_id)?;
        if index != self.selected_endpoint {
            return None;
        }
        let endpoint = &self.endpoints[index];
        if row.location().host() != endpoint.briefing_attachment().host() {
            return None;
        }
        let route = route(&endpoint.connection.target, &self.live)?;
        let Place::Herdr {
            boot: row_boot,
            pane,
        } = row.location().place()?
        else {
            return None;
        };
        if let Some(boot) = boot {
            if row_boot.as_str() != boot {
                return None;
            }
            if self.live.snapshot.as_ref().map(|s| s.boot_id.as_str()) != Some(boot) {
                return None;
            }
        }
        let chat = self.chats.pane(pane)?;
        if chat.target.route != route || chat.target.surface != Surface::Herdr {
            return None;
        }
        if !chat.attached() {
            return None;
        }
        self.chat_reading(chat, question)
    }
}

/// The pane a Briefing row names, when it names a Herdr row.
fn row_pane(row: &Key) -> Option<&str> {
    match row.location().place()? {
        Place::Herdr { pane, .. } => Some(pane.as_str()),
        _ => None,
    }
}

/// Why an action on `question` could not be reviewed, in the form's own words
/// for the field it names.
fn question_refusal(question: &Question) -> String {
    if let Some(field) = question.unsupported() {
        return fl!(
            "chat-question-error-unsupported",
            field = safe_text(&field.label, FIELD_LABEL_LIMIT)
        );
    }
    fl!("chat-question-error-invalid")
}
