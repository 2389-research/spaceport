// ABOUTME: Answers a pending structured question and walks its controls.
// ABOUTME: Keeps the answer, the shared validation, and the form keyboard local.
//! The question form's window half: sending one of its outcomes, and the keys
//! that move among its controls. The draft state lives in
//! [`super::super::question_form`]; this only acts on it.

use super::super::question_form::{Card, Control, Outcome};
use crate::SpaceportWindow;
use crate::i18n::Localize;
use gpui::{Context, KeyDownEvent, Window};
use spaceport_chat_protocol::Command;

/// What one key does in the form the keyboard is on.
enum Step {
    Advance(bool),
    Move { field: usize, delta: isize },
    Newline(usize),
    Toggle { field: usize, option: usize },
    Answer(Outcome),
    Ignore,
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
    /// Answers the pending question shown at `card` in `pane_id`: submitted,
    /// declined, or cancelled. A submit the shared model refuses leaves the
    /// form editable, says which field is wrong, and puts the keyboard there.
    pub(crate) fn answer_question(
        &mut self,
        pane_id: &str,
        card: usize,
        outcome: Outcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        // A disconnected chat keeps the draft but sends nothing, which would
        // otherwise replay the answer on reconnect.
        if !pane.attached() {
            return;
        }
        let answer = {
            let Some(draft) = pane.questions.card_mut(card) else {
                return;
            };
            if draft.sending() {
                return;
            }
            match draft.answer(outcome, cx) {
                Ok(answer) => answer,
                Err(error) => {
                    let field = error.field().to_owned();
                    draft.refuse(error);
                    draft.focus_field(&field, window, cx);
                    cx.notify();
                    return;
                }
            }
        };
        let Some(draft) = pane.questions.card_mut(card) else {
            return;
        };
        let question = draft.question().id;
        draft.mark_sending();
        // A command the session refuses never reaches the program, so the
        // form goes back to editable rather than waiting on an answer.
        if let Err(error) = pane.send(Command::AnswerQuestion { answer, question }) {
            if let Some(draft) = pane.questions.card_mut(card) {
                draft.stop_sending();
            }
            pane.error = Some(error.localize());
        }
        cx.notify();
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
        if draft.composing(control, cx) {
            return false;
        }
        let step = question_step(draft, control, event);
        match step {
            Step::Ignore => return false,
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
