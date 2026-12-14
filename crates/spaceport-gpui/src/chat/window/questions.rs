// ABOUTME: Answers a pending structured question and walks its controls.
// ABOUTME: Keeps the answer, the shared validation, and the form keyboard local.
//! The question form's window half: sending one of its outcomes, and the keys
//! that move among its controls. The draft state lives in
//! [`super::super::question_form`]; this only acts on it.

use super::super::question_form::{Control, Outcome};
use crate::SpaceportWindow;
use gpui::{Context, KeyDownEvent, Window};
use spaceport_chat_protocol::Command;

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
        let Some(draft) = pane.questions.card_mut(card) else {
            return;
        };
        if draft.sending() {
            return;
        }
        let answer = match draft.answer(outcome, cx) {
            Ok(answer) => answer,
            Err(error) => {
                let field = error.field().to_owned();
                draft.refuse(error);
                draft.focus_field(&field, window, cx);
                cx.notify();
                return;
            }
        };
        let question = draft.question().id;
        draft.mark_sending();
        cx.notify();
        self.chat_send(pane_id, Command::AnswerQuestion { answer, question }, cx);
    }

    /// Keys the focused question form takes: Tab between its controls, the
    /// arrows across a choice, Space on a multi-select, Enter to act, and
    /// Escape to cancel. Returns whether it took the key.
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
        let modifiers = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let plain = !modifiers.modified();
        let shift_only =
            modifiers.shift && !modifiers.control && !modifiers.alt && !modifiers.platform;
        enum Step {
            Advance(bool),
            Move { field: usize, delta: isize },
            Toggle { field: usize, option: usize },
            Answer(Outcome),
            Ignore,
        }
        let step = match key {
            "tab" => Step::Advance(!modifiers.shift),
            "escape" if plain => Step::Answer(Outcome::Cancel),
            // Enter writes a line in an editor, as the field itself does.
            "enter" if draft.editor(control) => Step::Ignore,
            "enter" if plain || shift_only => match control {
                Control::Field(field) if draft.multi_select(control).is_some() => Step::Toggle {
                    field,
                    option: draft.cursor(field),
                },
                Control::Field(_) | Control::Submit => Step::Answer(Outcome::Submit),
                Control::Decline => Step::Answer(Outcome::Decline),
                Control::Cancel => Step::Answer(Outcome::Cancel),
            },
            "space" if plain => match control {
                Control::Field(field) if draft.multi_select(control).is_some() => Step::Toggle {
                    field,
                    option: draft.cursor(field),
                },
                Control::Submit => Step::Answer(Outcome::Submit),
                Control::Decline => Step::Answer(Outcome::Decline),
                Control::Cancel => Step::Answer(Outcome::Cancel),
                Control::Field(_) => Step::Ignore,
            },
            "up" | "left" if plain && draft.steppable(control) => {
                let Control::Field(field) = control else {
                    return false;
                };
                Step::Move { field, delta: -1 }
            }
            "down" | "right" if plain && draft.steppable(control) => {
                let Control::Field(field) = control else {
                    return false;
                };
                Step::Move { field, delta: 1 }
            }
            _ => Step::Ignore,
        };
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
