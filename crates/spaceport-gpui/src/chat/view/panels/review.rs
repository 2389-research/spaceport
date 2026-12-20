// ABOUTME: Draws the answer a person reviewed, from the one review the form holds.
// ABOUTME: Names the agent's request, the exact choices and words held, the action, and a way back to editing.
//! The review of an answer, drawn from the review a form holds.
//!
//! [`Stage::held`] is the one
//! [`Reviewed`](crate::chat::question_form::reviewed::Reviewed) answer a person
//! recorded, and this panel draws that value and nothing else: not the draft's
//! controls, not a newer reading of the request, and not a field it can ask
//! again. What a person reads here is therefore what the review holds.
//!
//! # What it draws
//!
//! - The request as the source asked it, read from the review's own
//!   [`question`](crate::chat::question_form::reviewed::Reviewed::question):
//!   the agent's words, above each field in the order the request asks it,
//!   named as the agent wrote it and marked required when the source says so.
//! - The exact answer, read from the review's own
//!   [`payload`](crate::chat::question_form::reviewed::Reviewed::payload): a
//!   choice by the label the source gave it, several choices one line each in
//!   the order the answer names them, and free text as the person typed it. A
//!   field the answer leaves out draws as carrying no answer rather than
//!   vanishing, so an empty field is read rather than passed over.
//! - The one action, read from the review's own
//!   [`action`](crate::chat::question_form::reviewed::Reviewed::action):
//!   Submit, Decline and Cancel each name what confirming writes, and each
//!   label its own confirmation, so a person reads which of the three they
//!   reviewed instead of a shared `OK`. A decline and a cancel carry no field,
//!   so they say so rather than drawing the request's fields empty.
//!
//! # Two controls, and no write
//!
//! The panel carries two controls: the confirmation, which it hands to its
//! caller, and the return to editing, which it also hands to its caller
//! ([`Stage::edit`] releases the review and keeps the draft). Nothing here
//! sends, clears, spends, queues or replays anything: the review is read by
//! reference and never taken, so drawing the panel cannot spend the one write a
//! review allows, and a second click confirms what is still held rather than
//! writing twice. [`Stage::handoff`] is the one path an answer reaches a
//! session, and it is the caller's to take, not this panel's.
//!
//! # Untrusted text
//!
//! The request's words and labels are the agent's, and the answer's text is the
//! person's own characters, so each is drawn through
//! [`safe_text`](crate::notifications::safe_text): control and direction
//! override characters are dropped and the length is bounded, by the protocol's
//! own cap on one field's answer ([`MAX_ANSWER_SIZE`]) and by the caps this
//! window draws a label with. A choice the request no longer offers is drawn by
//! the id the answer carries, because naming it as anything else would be
//! inventing the words the person confirmed.
//!
//! # Drawn by the question form
//!
//! [`questions`](super::questions) draws this panel while the draft's [`Stage`]
//! holds a review, so what a person confirms is the answer they read here.
//! [`Stage::handoff`] is the one path an answer reaches a session, and it is
//! the caller's to take, not this panel's.

use super::super::Hues;
use crate::chat::question_form::Outcome;
use crate::chat::question_form::stage::Stage;
use crate::i18n::fl;
use crate::notifications::safe_text;
use crate::{SpaceportWindow, config::corners};
use gpui::{prelude::*, *};
use spaceport_chat_protocol::{Answer, MAX_ANSWER_SIZE, Question, QuestionField, QuestionValue};

/// Characters of the request's own words drawn above its fields.
const REQUEST: usize = spaceport_chat_protocol::MAX_QUESTION_SIZE;
/// Characters of one field's label, and of one choice's label, drawn.
const LABEL: usize = spaceport_chat_protocol::MAX_QUESTION_SIZE;

/// How one reviewed action reads: what a confirmation of it writes, what that
/// confirmation is called, the word its controls are named by, and the colour it
/// is drawn in.
struct Action {
    /// The label of the control that confirms the reviewed action.
    confirm: String,
    /// The word this action's controls are told by, as `chat-review-confirm-0`.
    selector: &'static str,
    /// What confirming the reviewed action writes.
    sentence: String,
    /// The colour the action and its confirmation are drawn in.
    tint: u32,
}

impl SpaceportWindow {
    /// The answer `stage` holds, drawn as the review a person confirms, or
    /// nothing while the stage holds none.
    ///
    /// `index` places the panel, so two reviews keep two sets of controls.
    /// `confirm` is the caller's confirmation of the reviewed action and `back`
    /// its return to editing; the panel calls them and writes nothing else.
    pub(in crate::chat) fn render_chat_review<H, T, C, I>(
        &self,
        stage: &Stage<H, T, C, I>,
        index: usize,
        confirm: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        back: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Option<AnyElement> {
        let reviewed = stage.held()?;
        let theme = &self.theme;
        let outcome = reviewed.action();
        let action = self.review_action(outcome);
        let question = reviewed.question();
        let payload = reviewed.payload();
        let selector = action.selector;
        let title = fl!("chat-question-review-title");
        // A submit draws one line per value it carries; a decline and a cancel
        // carry no field at all, so they say so instead of drawing the
        // request's fields empty.
        let fields: Vec<AnyElement> = if outcome == Outcome::Submit {
            question
                .fields
                .iter()
                .enumerate()
                .map(|(at, field)| {
                    let values = reviewed_values(question, payload, &field.id);
                    self.review_field(index, at, field, values)
                })
                .collect()
        } else {
            vec![self.review_line(index, (0, 3), fl!("chat-question-review-no-fields"))]
        };
        Some(
            div()
                .id(("chat-review", index as u64))
                .debug_selector(move || format!("chat-review-{index}-{selector}"))
                .role(Role::Group)
                .aria_label(title.clone())
                .aria_description(action.sentence.clone())
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(6.))
                .mx(px(12.))
                .mb(px(6.))
                .p(px(10.))
                .rounded(px(corners::CONTROL))
                .border_1()
                .border_color(rgb(action.tint))
                .bg(rgb(theme.surface))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(self.chat_text_size()))
                        .child(title),
                )
                .child(self.review_line(index, (0, 0), fl!("chat-question-review-not-sent")))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(action.tint))
                        .child(action.sentence),
                )
                .child(self.review_line(index, (0, 1), fl!("chat-question-review-request")))
                .child(self.review_line(index, (0, 2), safe_text(&question.message, REQUEST)))
                .children(fields)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .mt(px(4.))
                        .child(self.review_control(
                            index,
                            "confirm",
                            action.confirm,
                            action.tint,
                            true,
                            confirm,
                        ))
                        .child(self.review_control(
                            index,
                            "back",
                            fl!("chat-question-review-back"),
                            theme.muted,
                            false,
                            back,
                        )),
                )
                .into_any_element(),
        )
    }

    /// The words and colour one reviewed action stands under.
    fn review_action(&self, action: Outcome) -> Action {
        let hues = Hues::of(&self.theme);
        match action {
            Outcome::Submit => Action {
                confirm: fl!("chat-question-review-confirm-submit"),
                selector: "submit",
                sentence: fl!("chat-question-review-action-submit"),
                tint: hues.green,
            },
            Outcome::Decline => Action {
                confirm: fl!("chat-question-review-confirm-decline"),
                selector: "decline",
                sentence: fl!("chat-question-review-action-decline"),
                tint: hues.red,
            },
            Outcome::Cancel => Action {
                confirm: fl!("chat-question-review-confirm-cancel"),
                selector: "cancel",
                sentence: fl!("chat-question-review-action-cancel"),
                tint: self.theme.muted,
            },
        }
    }

    /// One field of the reviewed request, named as the agent wrote it, with the
    /// lines the answer carries for it.
    ///
    /// A field the answer leaves out is drawn as carrying no answer rather than
    /// left blank, so a reader can tell an unanswered optional field from one
    /// this window failed to draw.
    fn review_field(
        &self,
        index: usize,
        at: usize,
        field: &QuestionField,
        values: Vec<String>,
    ) -> AnyElement {
        let theme = &self.theme;
        let label = safe_text(&field.label, LABEL);
        let name = if field.required {
            fl!("chat-question-required", field = label.clone())
        } else {
            label.clone()
        };
        let lines = if values.is_empty() {
            vec![fl!("chat-question-review-empty")]
        } else {
            values
        };
        div()
            .id(SharedString::from(format!(
                "chat-review-field-{index}-{at}"
            )))
            .debug_selector(move || format!("chat-review-field-{index}-{at}"))
            .role(Role::Group)
            .aria_label(name)
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .text_size(self.chat_small_text())
                    .text_color(rgb(theme.foreground))
                    .child(label),
            )
            .children(
                lines.into_iter().enumerate().map(|(line, text)| {
                    self.review_line(index, (1 + at as u64, line as u64), text)
                }),
            )
            .into_any_element()
    }

    /// One line of the review that a screen reader reads on its own: a section's
    /// name, the request's words, one reviewed value, or what the answer carries
    /// instead of fields.
    ///
    /// `key` names the line within the panel, so two panels never share one: the
    /// panel's own lines are `(0, slot)`, and a field's values are
    /// `(1 + field, line)`.
    fn review_line(&self, index: usize, key: (u64, u64), text: String) -> AnyElement {
        let theme = &self.theme;
        div()
            .id(SharedString::from(format!(
                "chat-review-line-{index}-{}-{}",
                key.0, key.1
            )))
            .role(Role::Label)
            .aria_label(text.clone())
            .min_w_0()
            .text_size(px(self.chat_text_size()))
            .text_color(rgb(theme.subtext()))
            .child(text)
            .into_any_element()
    }

    /// One control of the review: what it is called, and what its caller is
    /// asked to do.
    ///
    /// The click is the caller's own listener, so this panel hands a
    /// confirmation on rather than acting on the review it drew. `primary`
    /// fills the control, so the confirmation the person reached for reads as
    /// the one action this panel offers and the way back does not.
    fn review_control(
        &self,
        index: usize,
        name: &'static str,
        label: String,
        tint: u32,
        primary: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let theme = &self.theme;
        div()
            .id(SharedString::from(format!(
                "chat-review-control-{index}-{name}"
            )))
            .debug_selector(move || format!("chat-review-{name}-{index}"))
            .role(Role::Button)
            .aria_label(label.clone())
            .flex_none()
            .px(px(10.))
            .py(px(3.))
            .rounded(px(corners::CONTROL))
            .border_1()
            .border_color(rgb(tint))
            .text_color(rgb(tint))
            .when(primary, |button| button.bg(rgb(theme.active)))
            .cursor_pointer()
            .hover(move |button| button.bg(rgb(theme.active)))
            .child(label)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(on_click)
    }
}

/// The lines one field's reviewed answer is drawn as: a choice by the label the
/// source gave it, several choices in the order the answer names them, and free
/// text as the person typed it.
///
/// A field the answer carries nothing for draws no line at all, so its caller
/// can say it carries no answer. Nothing here reads the draft: the payload is
/// the one the review holds.
fn reviewed_values(question: &Question, payload: &Answer, field: &str) -> Vec<String> {
    let Answer::Submit { answers } = payload else {
        return Vec::new();
    };
    let Some(answer) = answers.iter().find(|answer| answer.field == field) else {
        return Vec::new();
    };
    let options = question
        .field(field)
        .map_or(&[][..], |field| field.choices());
    let named = |id: &str| {
        options
            .iter()
            .find(|option| option.id == id)
            .map(|option| safe_text(&option.label, LABEL))
            .unwrap_or_else(|| safe_text(id, LABEL))
    };
    match &answer.value {
        QuestionValue::Choice { id } => vec![named(id.as_str())],
        QuestionValue::Choices { ids } => ids.iter().map(|id| named(id.as_str())).collect(),
        QuestionValue::Text { text } => vec![safe_text(text, MAX_ANSWER_SIZE)],
    }
}
