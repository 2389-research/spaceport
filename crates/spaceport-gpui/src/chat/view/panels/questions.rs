//! A pending structured question as a native form: one control per field,
//! its reason when an answer is refused, and Submit, Decline and Cancel. The
//! action enters the review panel, confirms once through the reviewed stage,
//! and draws what became of the answer beside the draft.
//! A draft is the chat's, keyed by the request it answers; the shared controls
//! only draw it.

use super::super::{ChatPane, Hues};
use crate::chat::question_form::{Card, Control, Outcome, TextControl};
use crate::i18n::fl;
use crate::notifications::safe_text;
use crate::{SpaceportWindow, config::corners};
use gpui::{prelude::*, *};
use spaceport_chat_protocol::{QuestionField, QuestionKind, QuestionOption};
use spaceport_widgets::toggles;

impl SpaceportWindow {
    /// Every question the agent is waiting on, oldest first.
    pub(crate) fn render_chat_questions(
        &self,
        chat: &ChatPane,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = &self.theme;
        let hues = Hues::of(theme);
        let identity = chat.identity();
        let target = match identity.folder.as_deref() {
            Some(folder) => fl!(
                "chat-question-target-folder",
                agent = safe_text(&identity.agent, 60),
                host = crate::chat::identity::host_label(&identity.host),
                folder = safe_text(folder, 120)
            ),
            None => fl!(
                "chat-question-target",
                agent = safe_text(&identity.agent, 60),
                host = crate::chat::identity::host_label(&identity.host)
            ),
        };
        let can_answer = chat.attached();
        let pane_id = chat.target.pane_id.clone();
        let mut rendered = Vec::with_capacity(chat.questions.cards().len());
        for (index, card) in chat.questions.cards().iter().enumerate() {
            if card.stage().held().is_some() {
                let confirm_pane = pane_id.clone();
                let confirm = cx.listener(move |this: &mut Self, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    this.confirm_question(&confirm_pane, index, window, cx);
                });
                let back_pane = pane_id.clone();
                let back = cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.edit_question(&back_pane, index, cx);
                });
                if let Some(review) = self.render_chat_review(card.stage(), index, confirm, back) {
                    rendered.push(
                        div()
                            .id(("chat-review-focus", index as u64))
                            .debug_selector(move || format!("chat-review-focus-{index}"))
                            .track_focus(card.focus())
                            .flex()
                            .flex_col()
                            .child(review)
                            .into_any_element(),
                    );
                }
                continue;
            }
            let form = self.render_question_card(chat, index, card, &target, can_answer, &hues, cx);
            let delivery = self.render_chat_delivery(&chat.receipts, card, index);
            rendered.push(match delivery {
                Some(delivery) => div()
                    .flex()
                    .flex_col()
                    .child(form)
                    .child(delivery)
                    .into_any_element(),
                None => form,
            });
        }
        rendered
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "2026-12-05: one card needs its identity, its state, and the theme"
    )]
    fn render_question_card(
        &self,
        chat: &ChatPane,
        index: usize,
        card: &Card,
        target: &str,
        can_answer: bool,
        hues: &Hues,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = &self.theme;
        let pane_id = chat.target.pane_id.clone();
        let question = card.question();
        let mut fields = Vec::new();
        for (field_index, field) in question.fields.iter().enumerate() {
            let show_error = card
                .error()
                .filter(|error| error.field() == field.id)
                .map(|error| error.message(question));
            fields.push(self.render_question_field(
                &pane_id,
                index,
                field_index,
                card,
                field,
                show_error,
                can_answer,
                cx,
            ));
        }
        let message = card
            .error()
            .filter(|error| question.field(error.field()).is_none())
            .map(|error| error.message(question));
        let unsupported = card.question().unsupported().map(|field| {
            fl!(
                "chat-question-unsupported",
                kind = safe_text(&unsupported_kind(field), 60)
            )
        });
        div()
            .id(("chat-question", index as u64))
            .debug_selector(move || format!("chat-question-{index}"))
            .role(Role::Group)
            .aria_label(safe_text(&question.message, 400))
            .track_focus(card.focus())
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(8.))
            .mx(px(12.))
            .mb(px(6.))
            .p(px(10.))
            .rounded(px(corners::CONTROL))
            .border_1()
            .border_color(rgb(hues.yellow))
            .bg(rgb(theme.surface))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .text_size(self.chat_small_text())
                    .text_color(rgb(theme.subtext()))
                    .child(safe_text(target, 240))
                    .child("·")
                    .child(fl!("chat-question-number", number = index + 1))
                    .child("·")
                    .child(fl!("chat-question-request", id = question.id.0)),
            )
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(safe_text(&question.message, 400)),
            )
            .children(unsupported.map(|notice| {
                div()
                    .debug_selector(move || format!("chat-question-unsupported-{index}"))
                    .text_size(self.chat_small_text())
                    .text_color(rgb(hues.red))
                    .child(notice)
            }))
            .children(message.map(|message| {
                div()
                    .debug_selector(move || format!("chat-question-error-{index}"))
                    .text_size(self.chat_small_text())
                    .text_color(rgb(hues.red))
                    .child(message)
            }))
            .child(div().flex().flex_col().gap(px(8.)).children(fields))
            .when(!can_answer, |card| {
                card.child(
                    div()
                        .debug_selector(move || format!("chat-question-offline-{index}"))
                        .text_size(self.chat_small_text())
                        .text_color(rgb(theme.muted))
                        .child(fl!("chat-question-offline")),
                )
            })
            .child(self.render_question_actions(&pane_id, index, card, can_answer, cx))
            .into_any_element()
    }

    /// The three actions, disabled while the request is disconnected, a
    /// submission waits for its outcome, or the question cannot be shown.
    fn render_question_actions(
        &self,
        pane_id: &str,
        index: usize,
        card: &Card,
        can_answer: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let idle = !card.sending() && can_answer && !card.unsupported();
        div()
            .flex()
            .flex_wrap()
            .gap(px(6.))
            .when(!idle, |row| row.opacity(0.6))
            .child(self.question_button(pane_id, index, Outcome::Submit, idle, cx))
            .child(self.question_button(pane_id, index, Outcome::Decline, idle, cx))
            .child(self.question_button(pane_id, index, Outcome::Cancel, idle, cx))
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "2026-12-05: one field needs its card, its value, and its reason"
    )]
    fn render_question_field(
        &self,
        pane_id: &str,
        card_index: usize,
        field_index: usize,
        card: &Card,
        field: &QuestionField,
        error: Option<String>,
        can_answer: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = &self.theme;
        let hues = Hues::of(theme);
        let label = safe_text(&field.label, 200);
        let control = match &field.kind {
            QuestionKind::Select { options } => Some(self.question_options(
                pane_id,
                card_index,
                field_index,
                card,
                options,
                false,
                can_answer,
                cx,
            )),
            QuestionKind::MultiSelect { options, max } => {
                let limit = max.map(|max| fl!("chat-question-limit", max = max));
                let rows = self.question_options(
                    pane_id,
                    card_index,
                    field_index,
                    card,
                    options,
                    true,
                    can_answer,
                    cx,
                );
                Some(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .children(limit.map(|limit| {
                            div()
                                .text_size(self.chat_small_text())
                                .text_color(rgb(theme.muted))
                                .child(limit)
                        }))
                        .child(rows)
                        .into_any_element(),
                )
            }
            QuestionKind::Text { .. } | QuestionKind::Editor { .. } => {
                card.text(field_index).map(|text| {
                    self.question_text(
                        pane_id,
                        card_index,
                        field_index,
                        text,
                        matches!(field.kind, QuestionKind::Editor { .. }),
                        cx,
                    )
                })
            }
            QuestionKind::Unsupported { .. } => None,
        };
        let name = if field.required {
            fl!("chat-question-required", field = label.clone())
        } else {
            label.clone()
        };
        div()
            .id((
                "chat-question-field",
                (card_index as u64) * 1_000 + field_index as u64,
            ))
            .debug_selector(move || format!("chat-question-field-{card_index}-{field_index}"))
            .role(Role::Group)
            .aria_label(name)
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .text_size(self.chat_small_text())
                    .text_color(rgb(theme.subtext()))
                    .child(label)
                    .when(field.required, |row| {
                        row.child(div().text_color(rgb(hues.red)).child("*"))
                    }),
            )
            .children(control)
            .children(error.map(|error| {
                div()
                    .debug_selector(move || {
                        format!("chat-question-error-{card_index}-{field_index}")
                    })
                    .text_size(self.chat_small_text())
                    .text_color(rgb(hues.red))
                    .child(error)
            }))
            .into_any_element()
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "2026-12-14: one option needs its card, its field, and the theme"
    )]
    fn question_options(
        &self,
        pane_id: &str,
        card_index: usize,
        field_index: usize,
        card: &Card,
        options: &[QuestionOption],
        multi: bool,
        can_answer: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = &self.theme;
        let rows: Vec<AnyElement> = options
            .iter()
            .enumerate()
            .map(|(option_index, option)| {
                let chosen = if multi {
                    card.checked(field_index, option_index)
                } else {
                    card.selected(field_index) == Some(option_index)
                };
                let focus = card.cursor(field_index) == option_index;
                let pane = pane_id.to_owned();
                div()
                    .id((
                        "chat-question-option",
                        (card_index as u64) * 100_000
                            + (field_index as u64) * 1_000
                            + option_index as u64,
                    ))
                    .debug_selector(move || {
                        format!("chat-question-option-{card_index}-{field_index}-{option_index}")
                    })
                    .role(if multi {
                        Role::CheckBox
                    } else {
                        Role::RadioButton
                    })
                    .aria_label(safe_text(&option.label, 200))
                    .when_some(option.description.as_deref(), |row, description| {
                        row.aria_description(safe_text(description, 300))
                    })
                    .when(multi, |row| {
                        row.aria_toggled(if chosen {
                            Toggled::True
                        } else {
                            Toggled::False
                        })
                    })
                    .when(!multi, |row| row.aria_selected(chosen))
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .px(px(6.))
                    .py(px(3.))
                    .rounded(px(corners::SMALL))
                    .cursor_pointer()
                    .when(focus, |row| row.bg(rgb(theme.active)))
                    .hover(|row| row.bg(rgb(theme.active)))
                    .child(if multi {
                        toggles::checkbox(theme, 14., chosen)
                    } else {
                        toggles::radio(theme, 14., chosen)
                    })
                    .child(self.option_text(theme, option))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        cx.stop_propagation();
                        this.focus_question(
                            &pane,
                            card_index,
                            Control::Field(field_index),
                            window,
                            cx,
                        );
                        if !can_answer {
                            return;
                        }
                        if let Some(draft) = this
                            .chats
                            .pane_mut(&pane)
                            .and_then(|pane| pane.questions.card_mut(card_index))
                        {
                            if multi {
                                draft.toggle(field_index, option_index);
                            } else {
                                draft.choose(field_index, option_index);
                            }
                        }
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(1.))
            .children(rows)
            .into_any_element()
    }

    /// A choice's label and the explanation the agent gave for it, which a
    /// screen reader reads from the row's description.
    fn option_text(&self, theme: &crate::config::Theme, option: &QuestionOption) -> Div {
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(safe_text(&option.label, 200))
            .children(option.description.as_deref().map(|description| {
                div()
                    .text_size(self.chat_small_text())
                    .text_color(rgb(theme.muted))
                    .child(safe_text(description, 300))
            }))
    }

    fn question_text(
        &self,
        pane_id: &str,
        card_index: usize,
        field_index: usize,
        text: &TextControl,
        editor: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = &self.theme;
        let pane = pane_id.to_owned();
        let input = match text {
            TextControl::Line(input) => input.clone().into_any_element(),
            TextControl::Area(input) => input.clone().into_any_element(),
        };
        div()
            .debug_selector(move || format!("chat-question-input-{card_index}-{field_index}"))
            .min_h(px(if editor {
                self.chat_text_size() * 3.2
            } else {
                self.chat_text_size() * 1.8
            }))
            .flex()
            .items_start()
            .px(px(8.))
            .py(px(4.))
            .rounded(px(corners::CONTROL))
            .border_1()
            .border_color(rgb(theme.active))
            .bg(rgb(theme.background))
            .child(input)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.focus_question(&pane, card_index, Control::Field(field_index), window, cx);
                }),
            )
            .into_any_element()
    }

    fn question_button(
        &self,
        pane_id: &str,
        card_index: usize,
        outcome: Outcome,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let theme = &self.theme;
        let pane = pane_id.to_owned();
        let hues = Hues::of(theme);
        let (label, color, name) = match outcome {
            Outcome::Submit => (fl!("chat-question-submit"), hues.green, "submit"),
            Outcome::Decline => (fl!("chat-question-decline"), hues.red, "decline"),
            Outcome::Cancel => (fl!("chat-question-cancel"), theme.muted, "cancel"),
        };
        let aria = label.clone();
        div()
            .id((
                "chat-question-action",
                card_index as u64 * 4 + outcome_index(outcome),
            ))
            .debug_selector(move || format!("chat-question-{name}-{card_index}"))
            .role(Role::Button)
            .aria_label(aria)
            .flex_none()
            .px(px(10.))
            .py(px(3.))
            .rounded(px(corners::CONTROL))
            .border_1()
            .border_color(rgb(if enabled { color } else { theme.muted }))
            .text_color(rgb(if enabled { color } else { theme.muted }))
            .when(enabled, |button| {
                button
                    .cursor_pointer()
                    .hover(move |button| button.bg(rgb(theme.active)))
            })
            .child(label)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when(enabled, |button| {
                button.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    this.answer_question(&pane, card_index, outcome, window, cx);
                }))
            })
    }
}

/// What a field of a kind this window cannot show calls itself.
fn unsupported_kind(field: &QuestionField) -> String {
    match &field.kind {
        QuestionKind::Unsupported { kind } => kind.clone(),
        QuestionKind::Select { .. }
        | QuestionKind::MultiSelect { .. }
        | QuestionKind::Text { .. }
        | QuestionKind::Editor { .. } => field.label.clone(),
    }
}

fn outcome_index(outcome: Outcome) -> u64 {
    match outcome {
        Outcome::Submit => 0,
        Outcome::Decline => 1,
        Outcome::Cancel => 2,
    }
}
