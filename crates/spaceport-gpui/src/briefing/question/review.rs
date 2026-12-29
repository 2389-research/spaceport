// ABOUTME: Draws Briefing's answer actions, the review that confirms one and its delivery result.
// ABOUTME: Names the exact target, action and payload, and gives a refusal its own words.

//! What a pending question offers after its fields are filled: submitting,
//! declining or cancelling, the one reviewed answer a confirmation names, and
//! what became of the answer that was sent.
//!
//! [# The three actions] The question block offers all three controls. Submit
//! waits on [`Draft::answerable`](super::Draft::answerable), so a question with
//! an unfilled required field or a field this window cannot show sends nothing.
//! A question holding an unsupported field disables every action, as the shared
//! core refuses every action to it. A write in flight also disables them, so a
//! second activation adds no command.
//!
//! [# The review] A review draws the exact target the draft belongs to (the
//! agent's row name and device label), the action it names, and the payload the
//! shared core holds for it: each field's label and the choice or text it
//! carries. One confirmation writes that one answer; the way back keeps the
//! draft. Nothing here writes, clears, retries or replays anything: the caller's
//! confirmation runs the shared core's check.
//!
//! [# The result] A delivery result says one ending per outcome from
//! [`Delivery`], in the same words the chat's form uses, and carries no control
//! that could send again. A refusal states the core's own reason beside the
//! draft, keeping every word the person typed.

use super::{Block, Draft, Intent, Look, Outcome};
use crate::config::Theme;
use crate::config::corners;
use crate::i18n::fl;
use crate::notifications::safe_text;
use gpui::{prelude::*, *};
use spaceport_chat_core::briefing_confirmation::Confirmation;
use spaceport_chat_core::session::Delivery;
use spaceport_chat_protocol::{Answer, MAX_ANSWER_SIZE, Question, QuestionField, QuestionValue};

/// Characters of one field's label, and of one choice's label, drawn.
const LABEL: usize = spaceport_chat_protocol::MAX_QUESTION_SIZE;
/// Characters of the device label the review names.
const HOST: usize = 80;
/// Characters of the agent's row name the review names.
const NAME: usize = 60;

/// The theme's red, green and yellow as this surface writes them.
fn tints(theme: &Theme) -> (u32, u32, u32) {
    (
        theme.ink(theme.palette[1]),
        theme.ink(theme.palette[2]),
        theme.ink(theme.palette[3]),
    )
}

/// One reviewed action: what confirming writes, what its confirm control is
/// called, the selector it draws under, and the colour it is drawn in.
struct ActionLook {
    confirm: String,
    sentence: String,
    selector: &'static str,
    tint: u32,
}

fn action_look(action: Outcome, look: &Look<'_>) -> ActionLook {
    let (red, green, _yellow) = tints(look.theme);
    match action {
        Outcome::Submit => ActionLook {
            confirm: fl!("chat-question-review-confirm-submit"),
            sentence: fl!("chat-question-review-action-submit"),
            selector: "submit",
            tint: green,
        },
        Outcome::Decline => ActionLook {
            confirm: fl!("chat-question-review-confirm-decline"),
            sentence: fl!("chat-question-review-action-decline"),
            selector: "decline",
            tint: red,
        },
        Outcome::Cancel => ActionLook {
            confirm: fl!("chat-question-review-confirm-cancel"),
            sentence: fl!("chat-question-review-action-cancel"),
            selector: "cancel",
            tint: look.theme.muted,
        },
    }
}

/// The three actions the block offers, disabled while the chat cannot be read,
/// a write is in flight, the question holds an unsupported field or a submit
/// would not answer it.
pub(super) fn actions<H: 'static>(
    block: &Block,
    draft: &Draft,
    look: &Look<'_>,
    on_intent: impl Fn(&mut H, Intent, &mut Window, &mut Context<H>) + Clone + 'static,
    cx: &mut Context<H>,
) -> impl IntoElement {
    let idle = look.can_answer && !draft.sending() && !draft.review_held();
    let unsupported = block.question.unsupported().is_some();
    let other = idle && !unsupported;
    let submit = other && draft.answerable(cx);
    div()
        .id("briefing-question-actions")
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .child(action_button(
            Outcome::Submit,
            submit,
            look,
            on_intent.clone(),
            cx,
        ))
        .child(action_button(
            Outcome::Decline,
            other,
            look,
            on_intent.clone(),
            cx,
        ))
        .child(action_button(Outcome::Cancel, other, look, on_intent, cx))
}

/// One action control, named and drawn by the action it takes.
fn action_button<H: 'static>(
    outcome: Outcome,
    enabled: bool,
    look: &Look<'_>,
    on_intent: impl Fn(&mut H, Intent, &mut Window, &mut Context<H>) + Clone + 'static,
    cx: &mut Context<H>,
) -> Stateful<Div> {
    let theme = look.theme;
    let (red, green, _yellow) = tints(theme);
    let (label, color, name) = match outcome {
        Outcome::Submit => (fl!("chat-question-submit"), green, "submit"),
        Outcome::Decline => (fl!("chat-question-decline"), red, "decline"),
        Outcome::Cancel => (fl!("chat-question-cancel"), theme.muted, "cancel"),
    };
    let tint = if enabled { color } else { theme.muted };
    let aria = label.clone();
    let ring = spaceport_widgets::focus::ring(theme);
    let key_on_intent = on_intent.clone();
    div()
        .id(("briefing-question-action", outcome_index(outcome)))
        .debug_selector(move || format!("briefing-question-{name}"))
        .role(Role::Button)
        .aria_label(aria)
        .tab_index(0)
        .focus_visible(move |style| style.shadow(ring))
        .flex_none()
        .px(px(10.))
        .py(px(3.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(tint))
        .text_color(rgb(tint))
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .hover(move |button| button.border_color(rgb(tint)).bg(rgb(theme.active)))
        })
        .child(label)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_key_down(cx.listener(move |host, event: &KeyDownEvent, window, cx| {
            let acts = event.keystroke.modifiers == Modifiers::default()
                && matches!(event.keystroke.key.as_str(), "enter" | "space");
            if !acts {
                return;
            }
            cx.stop_propagation();
            window.prevent_default();
            if !event.is_held && enabled {
                key_on_intent(host, Intent::Review(outcome), window, cx);
            }
        }))
        .on_click(cx.listener(move |host, event: &ClickEvent, window, cx| {
            cx.stop_propagation();
            if event.modifiers() == Modifiers::default() && enabled {
                on_intent(host, Intent::Review(outcome), window, cx);
            }
        }))
}

fn outcome_index(outcome: Outcome) -> u64 {
    match outcome {
        Outcome::Submit => 0,
        Outcome::Decline => 1,
        Outcome::Cancel => 2,
    }
}

/// The one reviewed answer a person confirms, drawn from the review the draft
/// holds and nothing else.
pub(super) fn review_panel<H: 'static>(
    confirmation: &Confirmation,
    look: &Look<'_>,
    on_intent: impl Fn(&mut H, Intent, &mut Window, &mut Context<H>) + Clone + 'static,
    cx: &mut Context<H>,
) -> AnyElement {
    let theme = look.theme;
    let action = *confirmation.action();
    let action_look = action_look(action, look);
    let question = confirmation.request().question();
    let payload = confirmation.payload();
    let target = fl!(
        "chat-question-target",
        agent = safe_text(&look.name, NAME),
        host = safe_text(&look.host, HOST)
    );
    let title = fl!("chat-question-review-title");
    let selector = action_look.selector;
    let fields: Vec<AnyElement> = if action == Outcome::Submit {
        question
            .fields
            .iter()
            .enumerate()
            .map(|(at, field)| {
                let values = reviewed_values(question, payload, &field.id);
                review_field(look, at, field, values)
            })
            .collect()
    } else {
        vec![review_line(
            look,
            (0, 3),
            fl!("chat-question-review-no-fields"),
        )]
    };
    div()
        .id("briefing-question-review")
        .debug_selector(move || format!("briefing-question-review-{selector}"))
        .role(Role::Group)
        .aria_label(title.clone())
        .aria_description(action_look.sentence.clone())
        .flex()
        .flex_col()
        .gap(px(4.))
        .p(px(8.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(action_look.tint))
        .bg(rgb(theme.surface))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(look.ui.size))
                .child(title),
        )
        .child(review_line(
            look,
            (0, 0),
            fl!("chat-question-review-not-sent"),
        ))
        .child(review_line_named(
            look,
            (0, 4),
            "briefing-question-review-target",
            target,
        ))
        .child(
            div()
                .id("briefing-question-review-action")
                .debug_selector(|| "briefing-question-review-action".into())
                .role(Role::Label)
                .aria_label(action_look.sentence.clone())
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(action_look.tint))
                .child(action_look.sentence.clone()),
        )
        .children(fields)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .mt(px(2.))
                .child(review_confirm(
                    &action_look,
                    look.can_answer,
                    look,
                    on_intent.clone(),
                    cx,
                ))
                .child(review_back(look, on_intent, cx)),
        )
        .into_any_element()
}

/// The control that confirms the reviewed action and writes it once.
fn review_confirm<H: 'static>(
    action: &ActionLook,
    enabled: bool,
    look: &Look<'_>,
    on_intent: impl Fn(&mut H, Intent, &mut Window, &mut Context<H>) + Clone + 'static,
    cx: &mut Context<H>,
) -> Stateful<Div> {
    let theme = look.theme;
    let tint = if enabled { action.tint } else { theme.muted };
    let label = action.confirm.clone();
    let ring = spaceport_widgets::focus::ring(theme);
    let key_on_intent = on_intent.clone();
    div()
        .id("briefing-question-review-confirm")
        .debug_selector(|| "briefing-question-review-confirm".into())
        .role(Role::Button)
        .aria_label(label.clone())
        .tab_index(0)
        .focus_visible(move |style| style.shadow(ring))
        .flex_none()
        .px(px(10.))
        .py(px(3.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(tint))
        .text_color(rgb(tint))
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .hover(move |button| button.border_color(rgb(tint)).bg(rgb(theme.active)))
        })
        .child(label)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_key_down(cx.listener(move |host, event: &KeyDownEvent, window, cx| {
            let acts = event.keystroke.modifiers == Modifiers::default()
                && matches!(event.keystroke.key.as_str(), "enter" | "space");
            if !acts {
                return;
            }
            cx.stop_propagation();
            window.prevent_default();
            if !event.is_held && enabled {
                key_on_intent(host, Intent::Confirm, window, cx);
            }
        }))
        .on_click(cx.listener(move |host, event: &ClickEvent, window, cx| {
            cx.stop_propagation();
            if event.modifiers() == Modifiers::default() && enabled {
                on_intent(host, Intent::Confirm, window, cx);
            }
        }))
}

/// The control that returns to editing, keeping the reviewed answer unsent.
fn review_back<H: 'static>(
    look: &Look<'_>,
    on_intent: impl Fn(&mut H, Intent, &mut Window, &mut Context<H>) + Clone + 'static,
    cx: &mut Context<H>,
) -> Stateful<Div> {
    let theme = look.theme;
    let label = fl!("chat-question-review-back");
    let aria = label.clone();
    let ring = spaceport_widgets::focus::ring(theme);
    let key_on_intent = on_intent.clone();
    div()
        .id("briefing-question-review-back")
        .debug_selector(|| "briefing-question-review-back".into())
        .role(Role::Button)
        .aria_label(aria)
        .tab_index(0)
        .focus_visible(move |style| style.shadow(ring))
        .flex_none()
        .px(px(10.))
        .py(px(3.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(theme.muted))
        .text_color(rgb(theme.muted))
        .cursor_pointer()
        .hover(move |button| button.bg(rgb(theme.active)))
        .child(label)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_key_down(cx.listener(move |host, event: &KeyDownEvent, window, cx| {
            let acts = event.keystroke.modifiers == Modifiers::default()
                && matches!(event.keystroke.key.as_str(), "enter" | "space");
            if !acts {
                return;
            }
            cx.stop_propagation();
            window.prevent_default();
            if !event.is_held {
                key_on_intent(host, Intent::Back, window, cx);
            }
        }))
        .on_click(cx.listener(move |host, event: &ClickEvent, window, cx| {
            cx.stop_propagation();
            if event.modifiers() == Modifiers::default() {
                on_intent(host, Intent::Back, window, cx);
            }
        }))
}

/// One field of the reviewed request, named as the agent wrote it, with the
/// lines the reviewed answer carries for it.
fn review_field(
    look: &Look<'_>,
    at: usize,
    field: &QuestionField,
    values: Vec<String>,
) -> AnyElement {
    let theme = look.theme;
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
        .id(SharedString::from(format!("briefing-review-field-{at}")))
        .debug_selector(move || format!("briefing-question-review-field-{at}"))
        .role(Role::Group)
        .aria_label(name)
        .flex()
        .flex_col()
        .gap(px(1.))
        .child(
            div()
                .text_size(px(look.ui.size - 1.))
                .text_color(rgb(theme.subtext()))
                .child(label),
        )
        .children(
            lines
                .into_iter()
                .enumerate()
                .map(|(line, text)| review_line(look, (1 + at as u64, line as u64), text)),
        )
        .into_any_element()
}

/// One line of the review that a screen reader reads on its own.
fn review_line(look: &Look<'_>, key: (u64, u64), text: String) -> AnyElement {
    review_line_named(
        look,
        key,
        &format!("briefing-question-review-line-{}-{}", key.0, key.1),
        text,
    )
}

/// One review line with a fixed selector, for the lines a test reads by name.
fn review_line_named(look: &Look<'_>, key: (u64, u64), debug: &str, text: String) -> AnyElement {
    let theme = look.theme;
    let debug = debug.to_owned();
    div()
        .id(SharedString::from(format!(
            "briefing-review-line-{}-{}",
            key.0, key.1
        )))
        .debug_selector(move || debug.clone())
        .role(Role::Label)
        .aria_label(text.clone())
        .min_w_0()
        .text_size(px(look.ui.size - 1.))
        .text_color(rgb(theme.subtext()))
        .child(text)
        .into_any_element()
}

/// The lines one field's reviewed answer is drawn as: a choice by the label the
/// source gave it, several choices in the answer's order, and free text as the
/// person typed it.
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

/// What became of the answer this draft sent, drawn beside it, or nothing while
/// no outcome settled for the draft in hand.
pub(super) fn delivery_result(look: &Look<'_>, delivery: Delivery) -> Option<AnyElement> {
    let theme = look.theme;
    let (red, green, yellow) = tints(theme);
    let (name, role, title, detail, tint) = match delivery {
        Delivery::Accepted => (
            "accepted",
            Role::Status,
            fl!("chat-question-delivery-accepted"),
            fl!("chat-question-delivery-accepted-detail"),
            green,
        ),
        Delivery::Uncertain => (
            "uncertain",
            Role::Status,
            fl!("chat-question-delivery-uncertain"),
            fl!("chat-question-delivery-uncertain-detail"),
            yellow,
        ),
        Delivery::NotSent => (
            "not-sent",
            Role::Status,
            fl!("chat-question-delivery-not-sent"),
            fl!("chat-question-delivery-not-sent-detail"),
            yellow,
        ),
        Delivery::Refused(refusal) => (
            "refused",
            Role::Alert,
            fl!("chat-question-delivery-refused"),
            refusal.to_string(),
            red,
        ),
        Delivery::Pending => return None,
    };
    Some(
        div()
            .id("briefing-question-delivery")
            .debug_selector(move || format!("briefing-question-delivery-{name}"))
            .role(role)
            .aria_label(title.clone())
            .aria_description(detail.clone())
            .flex()
            .flex_col()
            .gap(px(2.))
            .p(px(8.))
            .rounded(px(corners::CONTROL))
            .border_1()
            .border_color(rgb(tint))
            .bg(rgb(theme.surface))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(look.ui.size))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(look.ui.size - 1.))
                    .text_color(rgb(theme.subtext()))
                    .child(detail),
            )
            .into_any_element(),
    )
}

/// Why a review or confirmation was refused, beside the draft that stays.
pub(super) fn refusal_notice(look: &Look<'_>, text: String) -> AnyElement {
    let (red, _green, _yellow) = tints(look.theme);
    div()
        .id("briefing-question-refusal")
        .debug_selector(|| "briefing-question-refusal".into())
        .role(Role::Alert)
        .aria_label(text.clone())
        .text_size(px(look.ui.size - 1.))
        .text_color(rgb(red))
        .child(text)
        .into_any_element()
}
