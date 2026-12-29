// ABOUTME: Reviews a pending structured answer, confirms it once, and walks the form's controls.
// ABOUTME: Keeps the live reading, the shared validation, and the form keyboard local.
//! The question form's window half: reviewing one of its outcomes, confirming
//! the review once, and the keys that move among its controls. The draft state
//! lives in [`super::super::question_form`]; this only acts on it.

use super::super::question_form::{
    Card, Control, Outcome, Reading, handoff, reviewed::Refusal as ReviewRefusal, stage,
};
use super::super::{
    Surface,
    chats::ChatPane,
    identity::{Host, Provider, Session as ProviderSession, incarnation},
};
use crate::SpaceportWindow;
use crate::i18n::fl;
use gpui::{Context, KeyDownEvent, Window};
use spaceport_chat_core::briefing_confirmation::Error as ConfirmationError;
use spaceport_chat_core::briefing_pending::{
    Key as PendingKey, Pending, Request as PendingRequest,
};
use spaceport_chat_protocol::Question;
use spaceport_client::session_key::{ConnectionGeneration, Location};

/// What one key does in the form the keyboard is on.
enum Step {
    Advance(bool),
    Move { field: usize, delta: isize },
    Newline(usize),
    Toggle { field: usize, option: usize },
    Answer(Outcome),
    ConfirmReview,
    BackToEditing,
    Ignore,
}

/// The step a key takes while the card holds a review: Enter confirms it, and
/// Escape returns to the draft without sending.
fn review_step(event: &KeyDownEvent) -> Step {
    if event.keystroke.modifiers.modified() {
        return Step::Ignore;
    }
    match event.keystroke.key.as_str() {
        "enter" => Step::ConfirmReview,
        "escape" => Step::BackToEditing,
        _ => Step::Ignore,
    }
}

/// The step a key takes in `card`, with `control` holding the keyboard.
fn question_step(card: &Card, control: Control, event: &KeyDownEvent) -> Step {
    let modifiers = event.keystroke.modifiers;
    let key = event.keystroke.key.as_str();
    let plain = !modifiers.modified();
    let shift_only = modifiers.shift && !modifiers.control && !modifiers.alt && !modifiers.platform;
    match key {
        "tab" => Step::Advance(!modifiers.shift),
        "escape" if plain => Step::Answer(Outcome::Cancel),
        "enter" if plain || shift_only => match control {
            // Enter writes a line in an editor; the field itself delegates it
            // to the owner, so the form writes the newline.
            Control::Field(field) if card.editor(control) => Step::Newline(field),
            Control::Field(field) if card.multi_select(control).is_some() => Step::Toggle {
                field,
                option: card.cursor(field),
            },
            Control::Field(_) | Control::Submit => Step::Answer(Outcome::Submit),
            Control::Decline => Step::Answer(Outcome::Decline),
            Control::Cancel => Step::Answer(Outcome::Cancel),
        },
        "space" if plain => match control {
            Control::Field(field) if card.multi_select(control).is_some() => Step::Toggle {
                field,
                option: card.cursor(field),
            },
            Control::Submit => Step::Answer(Outcome::Submit),
            Control::Decline => Step::Answer(Outcome::Decline),
            Control::Cancel => Step::Answer(Outcome::Cancel),
            Control::Field(_) => Step::Ignore,
        },
        "up" | "left" if plain && card.steppable(control) => {
            let Control::Field(field) = control else {
                return Step::Ignore;
            };
            Step::Move { field, delta: -1 }
        }
        "down" | "right" if plain && card.steppable(control) => {
            let Control::Field(field) = control else {
                return Step::Ignore;
            };
            Step::Move { field, delta: 1 }
        }
        _ => Step::Ignore,
    }
}

impl SpaceportWindow {
    /// Puts the pending question shown at `card` in `pane_id` into review, as
    /// `outcome` would answer it: submitted, declined, or cancelled. A submit
    /// the shared model refuses leaves the form editable, says which field is
    /// wrong, and puts the keyboard there.
    pub(crate) fn answer_question(
        &mut self,
        pane_id: &str,
        card: usize,
        outcome: Outcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let reading = {
            let Some(pane) = self.chats.pane(pane_id) else {
                return;
            };
            // A disconnected chat keeps the draft but reviews nothing, which
            // would otherwise send the answer on reconnect.
            if !pane.attached() {
                return;
            }
            let Some(draft) = pane.questions.card(card) else {
                return;
            };
            if draft.sending() || draft.stage().held().is_some() {
                return;
            }
            self.chat_reading(pane, draft.question())
        };
        let Some(reading) = reading else {
            if let Some(pane) = self.chats.pane_mut(pane_id) {
                pane.error = Some(fl!("chat-question-review-unavailable"));
            }
            cx.notify();
            return;
        };
        let authority = reading.authority();
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        let Some(draft) = pane.questions.card_mut(card) else {
            return;
        };
        match draft.review_action(outcome, authority, cx) {
            Ok(()) => {
                pane.error = None;
                window.focus(draft.focus(), cx);
            }
            Err(stage::Refusal::Review(ReviewRefusal::Answer(error))) => {
                let field = error.field().to_owned();
                draft.refuse(error);
                draft.focus_field(&field, window, cx);
                pane.error = None;
            }
            Err(refusal) => {
                pane.error = Some(review_refusal(&refusal));
            }
        }
        cx.notify();
    }

    /// Confirms the review the question shown at `card` in `pane_id` holds,
    /// clears it against the live session reading and writes the answer once.
    pub(crate) fn confirm_question(
        &mut self,
        pane_id: &str,
        card: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let reading = {
            let Some(pane) = self.chats.pane(pane_id) else {
                return;
            };
            if !pane.attached() {
                return;
            }
            let Some(draft) = pane.questions.card(card) else {
                return;
            };
            if draft.stage().held().is_none() {
                return;
            }
            self.chat_reading(pane, draft.question())
        };
        let Some(reading) = reading else {
            if let Some(pane) = self.chats.pane_mut(pane_id) {
                pane.error = Some(fl!("chat-question-review-unavailable"));
            }
            cx.notify();
            return;
        };
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        let outcome = {
            let ChatPane {
                answers,
                questions,
                receipts,
                session,
                ..
            } = &mut *pane;
            let Some(draft) = questions.card_mut(card) else {
                return;
            };
            draft.confirm_review(answers, session, receipts, reading, cx)
        };
        match outcome {
            Ok(_) => {
                pane.error = None;
                pane.dispatch();
                pane.settle_concluded();
            }
            Err(stage::Refusal::Review(ReviewRefusal::Answer(error))) => {
                let field = error.field().to_owned();
                if let Some(draft) = pane.questions.card_mut(card) {
                    draft.refuse(error);
                    draft.focus_field(&field, window, cx);
                }
                pane.error = None;
            }
            Err(refusal) => {
                pane.error = Some(review_refusal(&refusal));
            }
        }
        cx.notify();
    }

    /// Returns the question shown at `card` in `pane_id` to editing, keeping
    /// its draft and sending nothing.
    pub(crate) fn edit_question(&mut self, pane_id: &str, card: usize, cx: &mut Context<Self>) {
        let edited = self
            .chats
            .pane_mut(pane_id)
            .and_then(|pane| pane.questions.card_mut(card))
            .is_some_and(Card::edit_review);
        if edited {
            cx.notify();
        }
    }

    /// What the chat's session reads in this moment, from the window's own
    /// sources: the counted connection, the host and place of the chat's
    /// target, the provider conversation its transcript names, the stream
    /// epoch its cursor carries, the process or program holding it, and the
    /// request that transcript still waits on.
    pub(crate) fn chat_reading(&self, chat: &ChatPane, question: &Question) -> Option<Reading> {
        let generation = chat.generation();
        let pending = Pending::read(generation, chat.session.transcript());
        let session_id = pending.session()?.to_owned();
        let Some(PendingRequest::Question(request)) =
            pending.get(PendingKey::Question(question.id))
        else {
            return None;
        };
        let request = request.clone();
        let epoch = chat.session.since()?.epoch;
        let host = Host::of(&chat.target.route);
        let location = match &chat.target.surface {
            Surface::Herdr => {
                let boot = self.live.snapshot.as_ref()?.boot_id.as_str();
                Location::herdr(host, boot, &chat.target.pane_id)?
            }
            Surface::Core(terminal) => Location::core(host, terminal.clone()),
        };
        let key = ProviderSession::new(location, Some(session_id.clone()))?;
        let incarnation = incarnation(&chat.target.source);
        let provider = Provider::new(session_id, epoch, incarnation.clone())?;
        Some(Reading {
            generation: ConnectionGeneration::new(generation),
            incarnation,
            key,
            provider,
            request,
        })
    }

    /// Keys the focused question form takes: Tab between its controls, the
    /// arrows across a choice, Space on a multi-select, Enter to act, and
    /// Escape to cancel. Returns whether it took the key.
    ///
    /// While an input method composes into a field, its keys belong to the
    /// composition: the form takes none of them.
    pub(crate) fn question_key(
        &mut self,
        pane_id: &str,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(pane) = self.chats.pane(pane_id) else {
            return false;
        };
        let Some(card_index) = pane.questions.focused_card(cx, window) else {
            return false;
        };
        let Some(draft) = pane.questions.card(card_index) else {
            return false;
        };
        let control = draft.focused_control(cx, window).unwrap_or(draft.active());
        if draft.sending() {
            return true;
        }
        let held = draft.stage().held().is_some();
        if !held && draft.composing(control, cx) {
            return false;
        }
        let step = if held {
            review_step(event)
        } else {
            question_step(draft, control, event)
        };
        match step {
            Step::Ignore => return false,
            Step::ConfirmReview => {
                self.confirm_question(pane_id, card_index, window, cx);
            }
            Step::BackToEditing => {
                self.edit_question(pane_id, card_index, cx);
            }
            Step::Advance(forward) => {
                if let Some(draft) = self
                    .chats
                    .pane_mut(pane_id)
                    .and_then(|pane| pane.questions.card_mut(card_index))
                {
                    draft.advance(control, forward, window, cx);
                }
            }
            Step::Move { field, delta } => {
                if let Some(draft) = self
                    .chats
                    .pane_mut(pane_id)
                    .and_then(|pane| pane.questions.card_mut(card_index))
                {
                    draft.step(field, delta);
                }
            }
            Step::Newline(field) => {
                if let Some(draft) = self
                    .chats
                    .pane_mut(pane_id)
                    .and_then(|pane| pane.questions.card_mut(card_index))
                {
                    draft.insert_newline(field, window, cx);
                }
            }
            Step::Toggle { field, option } => {
                if let Some(draft) = self
                    .chats
                    .pane_mut(pane_id)
                    .and_then(|pane| pane.questions.card_mut(card_index))
                {
                    draft.toggle(field, option);
                }
            }
            Step::Answer(outcome) => {
                self.answer_question(pane_id, card_index, outcome, window, cx);
            }
        }
        cx.stop_propagation();
        window.prevent_default();
        cx.notify();
        true
    }

    /// Gives one of a question's controls the keyboard, as a click does.
    pub(crate) fn focus_question(
        &mut self,
        pane_id: &str,
        card: usize,
        control: Control,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(draft) = self
            .chats
            .pane_mut(pane_id)
            .and_then(|pane| pane.questions.card_mut(card))
        {
            draft.activate(control, window, cx);
            cx.notify();
        }
    }
}

/// Why a question's review or handoff was refused, said once for the person.
fn review_refusal(refusal: &stage::Refusal) -> String {
    match refusal {
        stage::Refusal::AlreadyReviewed => fl!("chat-question-review-already"),
        stage::Refusal::Nothing => fl!("chat-question-review-nothing"),
        stage::Refusal::Handoff(handoff::Refusal::Delivery(error)) => error.to_string(),
        stage::Refusal::Handoff(handoff::Refusal::Reviewed(refusal)) => reviewed_refusal(refusal),
        stage::Refusal::Review(refusal) => reviewed_refusal(refusal),
    }
}

/// Why one draft's answer could not be recorded or cleared as a review.
fn reviewed_refusal(refusal: &ReviewRefusal) -> String {
    match refusal {
        ReviewRefusal::Answer(_) => fl!("chat-question-error-invalid"),
        ReviewRefusal::Generation => ConfirmationError::Generation.to_string(),
        ReviewRefusal::Request | ReviewRefusal::Unreviewed => {
            fl!("chat-question-review-unavailable")
        }
        ReviewRefusal::Stale => ConfirmationError::Edited.to_string(),
    }
}
