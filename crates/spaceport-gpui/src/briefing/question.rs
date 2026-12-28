// ABOUTME: Draws the pending question a chosen Briefing row waits on.
// ABOUTME: Keeps its draft in memory, enforces the model's limits and sends nothing.
//! The original question one agent session waits on, drawn inside that session's
//! Briefing detail: the message the source sent, each field's label and whether
//! it is required, and one control per field kind the window can show.
//!
//! The question is the chat's own transcript reading
//! ([`spaceport_chat_core::briefing_pending::Pending`]), shown verbatim as the
//! source wrote it. Briefing keeps its own draft of the answer ([`Draft`]), held
//! by the window so it outlives the Briefing surface across a trip to the
//! chosen row's terminal and comes back while the endpoint, row and question
//! still match. Leaving the draft unsubmitted keeps it, and nothing here
//! answers: an edit changes only Briefing's presentation state, never a chat
//! draft, a question form, an outbox, a command, a delivery or a review marker.
//! The native question form in the chat owns answering, its Submit, Decline and
//! Cancel, and the review that confirms once before sending.
//!
//! A [`QuestionKind::Select`] field draws radio rows, a
//! [`QuestionKind::MultiSelect`] field draws checkbox rows and refuses a tick
//! past its limit as the native form does, and a [`QuestionKind::Text`] or
//! [`QuestionKind::Editor`] field draws the tree's own single-line or
//! multi-line input, kept as typed and checked against the shared model's UTF-8
//! byte limit. A field of a kind this window cannot show says so in its own
//! words. [`Draft::answerable`] states whether the draft as it stands answers
//! the question: false while a field is unsupported, a required field is empty
//! or a value breaks the model's limits. Every text piece is bounded the way
//! the native form bounds it ([`safe_text`]), so a long or control-filled
//! message cannot draw unbounded or unsafe characters.
//!
//! The draft is held by the endpoint, the row and the question it was made on.
//! When any of them changes, or the question stops being pending, [`Draft::show`]
//! forgets it, so an edit never carries to another row or another question.

mod draft;

use draft::TextControl;
pub(crate) use draft::{Act, Draft, Pick};

use super::selection::Key;
use crate::{
    SpaceportWindow,
    chat::{Chats, Surface, route},
    config::{FontConfig, Theme, corners},
    endpoint::Endpoint,
    i18n::fl,
    notifications::safe_text,
    state::LiveState,
};
use gpui::{prelude::*, *};
use spaceport_chat_core::briefing_pending::{Pending, Request as PendingRequest};
use spaceport_chat_protocol::{AnswerError, Question, QuestionField, QuestionKind, QuestionOption};
use spaceport_client::session_key::Place;
use spaceport_widgets::toggles;

/// The most characters of a question's message this block draws, as the native
/// form bounds it.
const MESSAGE_LIMIT: usize = 400;
/// The most characters of a field's label this block draws.
pub(super) const FIELD_LABEL_LIMIT: usize = 200;
/// The most characters of a choice's label this block draws.
const OPTION_LABEL_LIMIT: usize = 200;
/// The most characters of a choice's description this block draws.
const DESCRIPTION_LIMIT: usize = 300;
/// The most characters of an unsupported kind's name this block draws.
const KIND_LIMIT: usize = 60;

/// One pending question for the Briefing row it belongs to.
pub(crate) struct Block {
    /// The Briefing row whose chosen chat waits on `question`.
    pub(crate) row: Key,
    /// The chat session that asked `question`, when the transcript names one:
    /// a draft is kept only while the same session asks the same question, so
    /// a new session in the same pane cannot inherit an old answer.
    pub(crate) session: Option<String>,
    /// The question, exactly as the transcript holds it.
    pub(crate) question: Question,
}

/// What the block draws with: the app's theme and UI face.
pub(crate) struct Look<'a> {
    pub(crate) theme: &'a Theme,
    pub(crate) ui: &'a FontConfig,
}

/// The pending question the chosen row's chat waits on, when `endpoint` is the
/// selected device and the surface draws one of its own Herdr rows through a
/// chat attached on that endpoint's route.
///
/// The chat's target names no daemon boot, so the row's key boot must match the
/// snapshot this window displays (`LiveState::snapshot`, the reading the chats
/// were built from — one revision behind the roster's newest when a boot is
/// changing); the chat's route must match the route this endpoint's target has,
/// and its surface must be the Herdr row. An unattached or unavailable chat,
/// another row, and a surface showing another endpoint all answer no question:
/// only the selected endpoint's chats are reconciled here, so a Briefing opened
/// for another host shows the normal detail and no block.
///
/// The first pending question in transcript order is the one drawn; a
/// transcript may hold more than one (`MAX_PENDING_QUESTIONS`), and nothing
/// here picks or answers among them.
pub(crate) fn pending(
    endpoint: &Endpoint,
    selected: bool,
    key: Option<&Key>,
    chats: &Chats,
    live: &LiveState,
) -> Option<Block> {
    if !selected {
        return None;
    }
    let key = key?;
    let Some(Place::Herdr { boot, pane }) = key.location().place() else {
        return None;
    };
    if key.location().host() != endpoint.briefing_attachment().host() {
        return None;
    }
    if live.snapshot.as_ref()?.boot_id != *boot {
        return None;
    }
    let route = route(&endpoint.connection.target, live)?;
    let chat = chats.pane(pane)?;
    if chat.target.route != route || chat.target.surface != Surface::Herdr {
        return None;
    }
    if !chat.attached() || !chat.available() {
        return None;
    }
    let pending = Pending::read(chat.generation(), chat.session.transcript());
    let request = pending
        .requests()
        .iter()
        .find_map(|request| match request {
            PendingRequest::Question(request) => Some(request),
            PendingRequest::Permission(_) => None,
        })?;
    Some(Block {
        row: key.clone(),
        session: pending.session().map(str::to_owned),
        question: request.question().clone(),
    })
}

/// Draws `block`, the question for `block.row`, marking `draft`'s answers and
/// handing each act on a choice to `on_act`.
pub(crate) fn render<H: 'static>(
    block: &Block,
    draft: &Draft,
    look: &Look<'_>,
    on_act: impl Fn(&mut H, Act, &mut Window, &mut Context<H>) + Clone + 'static,
    cx: &mut Context<H>,
) -> impl IntoElement {
    let theme = look.theme;
    let message = safe_text(&block.question.message, MESSAGE_LIMIT);
    let question_label = fl!("briefing-question-label");
    let heading = fl!("briefing-question-heading");
    let mut block_view = div()
        .id("briefing-question")
        .debug_selector(|| "briefing-question".into())
        .role(Role::Group)
        .aria_label(question_label)
        .flex()
        .flex_col()
        .gap(px(6.))
        .px(px(8.))
        .py(px(6.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(theme.active))
        .bg(rgb(theme.surface))
        .child(
            div()
                .id("briefing-question-heading")
                .debug_selector(|| "briefing-question-heading".into())
                .role(Role::Label)
                .aria_label(heading.clone())
                .text_size(px(look.ui.size - 1.))
                .text_color(rgb(theme.subtext()))
                .child(heading),
        )
        .child(
            div()
                .id("briefing-question-message")
                .debug_selector(|| "briefing-question-message".into())
                .role(Role::Label)
                .aria_label(message.clone())
                .font_weight(FontWeight::SEMIBOLD)
                .child(message),
        );
    for (field_index, field) in block.question.fields.iter().enumerate() {
        block_view = block_view.child(field_block(
            block,
            draft,
            look,
            field_index,
            field,
            on_act.clone(),
            cx,
        ));
    }
    block_view
}

/// One field of the question: its label, required marker and the control its
/// kind draws in Briefing.
fn field_block<H: 'static>(
    block: &Block,
    draft: &Draft,
    look: &Look<'_>,
    field_index: usize,
    field: &QuestionField,
    on_act: impl Fn(&mut H, Act, &mut Window, &mut Context<H>) + Clone + 'static,
    cx: &mut Context<H>,
) -> impl IntoElement {
    let theme = look.theme;
    let label = safe_text(&field.label, FIELD_LABEL_LIMIT);
    let name = if field.required {
        fl!("briefing-question-required", field = label.clone())
    } else {
        label.clone()
    };
    let mut section = div()
        .id(("briefing-question-field", field_index as u64))
        .debug_selector(move || format!("briefing-question-field-{field_index}"))
        .role(Role::Group)
        .aria_label(name)
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .text_size(px(look.ui.size - 1.))
                .text_color(rgb(theme.subtext()))
                .child(label.clone())
                .when(field.required, |row| {
                    row.child(div().text_color(rgb(theme.primary())).child("*"))
                }),
        );
    match &field.kind {
        QuestionKind::Select { options } => {
            let picked = draft.picked(&field.id);
            let mut rows = div().flex().flex_col().gap(px(1.));
            for (option_index, option) in options.iter().enumerate() {
                rows = rows.child(option_row(
                    block,
                    look,
                    field_index,
                    field,
                    option_index,
                    option,
                    picked == Some(option.id.as_str()),
                    false,
                    on_act.clone(),
                    cx,
                ));
            }
            section = section.child(rows);
        }
        QuestionKind::MultiSelect { options, max } => {
            if let Some(max) = *max {
                section = section.child(limit_note(
                    look,
                    field_index,
                    fl!("chat-question-limit", max = max),
                ));
            }
            let mut rows = div().flex().flex_col().gap(px(1.));
            for (option_index, option) in options.iter().enumerate() {
                rows = rows.child(option_row(
                    block,
                    look,
                    field_index,
                    field,
                    option_index,
                    option,
                    draft.checked(field_index, option_index),
                    true,
                    on_act.clone(),
                    cx,
                ));
            }
            section = section.child(rows);
            if let Some(error) = draft.field_error(field_index, cx)
                && let Some(text) = error_text(&label, &error)
            {
                section = section.child(error_note(look, field_index, text));
            }
        }
        QuestionKind::Text { .. } | QuestionKind::Editor { .. } => {
            let editor = matches!(field.kind, QuestionKind::Editor { .. });
            if let Some(control) = draft.text_control(field_index) {
                section = section.child(text_input(control, look, field_index, editor, cx));
            }
            if let Some(error) = draft.field_error(field_index, cx)
                && let Some(text) = error_text(&label, &error)
            {
                section = section.child(error_note(look, field_index, text));
            }
        }
        QuestionKind::Unsupported { kind } => {
            section = section.child(note(
                look,
                field_index,
                fl!(
                    "briefing-question-unsupported",
                    kind = safe_text(kind, KIND_LIMIT)
                ),
            ));
        }
    }
    section
}

/// Why a field's value is refused, in the chat form's own words for the field.
fn error_text(label: &str, error: &AnswerError) -> Option<String> {
    match error {
        AnswerError::TooManyChoices { max, .. } => Some(fl!(
            "chat-question-error-too-many",
            field = label.to_owned(),
            max = *max
        )),
        AnswerError::TextTooLong { max, .. } => Some(fl!(
            "chat-question-error-too-long",
            field = label.to_owned(),
            max = *max
        )),
        _ => None,
    }
}

/// One choice option: a radio row for a single select, a checkbox row for a
/// multi-select, with its label and optional description, chosen or toggled by
/// a simple click or by Enter or Space while focused.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-28: one option row needs its field, its position and the draft's state"
)]
fn option_row<H: 'static>(
    block: &Block,
    look: &Look<'_>,
    field_index: usize,
    field: &QuestionField,
    option_index: usize,
    option: &QuestionOption,
    chosen: bool,
    multi: bool,
    on_act: impl Fn(&mut H, Act, &mut Window, &mut Context<H>) + Clone + 'static,
    cx: &mut Context<H>,
) -> impl IntoElement {
    let theme = look.theme;
    let label = safe_text(&option.label, OPTION_LABEL_LIMIT);
    let description = option
        .description
        .as_deref()
        .map(|text| safe_text(text, DESCRIPTION_LIMIT));
    let pick = Pick {
        row: block.row.clone(),
        question: block.question.id,
        field: field.id.clone(),
        option: option.id.clone(),
    };
    let act = if multi {
        Act::Toggle(pick.clone())
    } else {
        Act::Choose(pick.clone())
    };
    let key_act = act.clone();
    let key_on_act = on_act.clone();
    let ring = spaceport_widgets::focus::ring(theme);
    div()
        .id((
            "briefing-question-option",
            (field_index as u64) * 1_000 + option_index as u64,
        ))
        .debug_selector(move || format!("briefing-question-option-{field_index}-{option_index}"))
        .role(if multi {
            Role::CheckBox
        } else {
            Role::RadioButton
        })
        .aria_label(label.clone())
        .when_some(description.clone(), |row, description| {
            row.aria_description(description)
        })
        .when(multi, |row| {
            row.aria_toggled(if chosen {
                Toggled::True
            } else {
                Toggled::False
            })
        })
        .when(!multi, |row| row.aria_selected(chosen))
        .tab_index(0)
        .focus_visible(move |style| style.shadow(ring))
        .flex()
        .items_start()
        .gap(px(8.))
        .px(px(6.))
        .py(px(3.))
        .rounded(px(corners::SMALL))
        .cursor_pointer()
        .when(chosen, |row| row.bg(rgb(theme.active)))
        .hover(move |row| row.bg(rgb(theme.active)))
        .child(if multi {
            toggles::checkbox(theme, 14., chosen)
        } else {
            toggles::radio(theme, 14., chosen)
        })
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(label)
                .children(description.map(|description| {
                    div()
                        .text_size(px(look.ui.size - 1.))
                        .text_color(rgb(theme.muted))
                        .child(description)
                })),
        )
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_key_down(cx.listener(move |host, event: &KeyDownEvent, window, cx| {
            let acts = event.keystroke.modifiers == Modifiers::default()
                && matches!(event.keystroke.key.as_str(), "enter" | "space");
            if acts {
                cx.stop_propagation();
                window.prevent_default();
                if !event.is_held {
                    key_on_act(host, key_act.clone(), window, cx);
                }
            }
        }))
        .on_click(cx.listener(move |host, event: &ClickEvent, window, cx| {
            cx.stop_propagation();
            if event.modifiers() == Modifiers::default() {
                on_act(host, act.clone(), window, cx);
            }
        }))
}

/// A text or editor field's framed input, focusing the input when its frame
/// is clicked.
fn text_input<H: 'static>(
    control: &TextControl,
    look: &Look<'_>,
    field_index: usize,
    editor: bool,
    cx: &mut Context<H>,
) -> impl IntoElement {
    let theme = look.theme;
    let focus = control.focus(cx);
    let area = match control {
        TextControl::Area(input) => Some(input.clone()),
        TextControl::Line(_) => None,
    };
    let input = match control {
        TextControl::Line(input) => input.clone().into_any_element(),
        TextControl::Area(input) => input.clone().into_any_element(),
    };
    div()
        .debug_selector(move || format!("briefing-question-input-{field_index}"))
        .min_h(px(if editor {
            look.ui.size * 3.2
        } else {
            look.ui.size * 1.8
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
        .when_some(area, |wrapper, area| {
            // The editor's field leaves Enter to its owner, as the chat form
            // does, so the block writes the line break itself.
            wrapper.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let modifiers = event.keystroke.modifiers;
                let plain = !modifiers.modified();
                let shift_only =
                    modifiers.shift && !modifiers.control && !modifiers.alt && !modifiers.platform;
                if event.keystroke.key != "enter" || event.is_held || !(plain || shift_only) {
                    return;
                }
                cx.stop_propagation();
                window.prevent_default();
                area.update(cx, |input, cx| {
                    input.replace_text_in_range(None, "\n", window, cx);
                });
            })
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |_, _, window, cx| {
                window.focus(&focus, cx);
                cx.stop_propagation();
            }),
        )
}

/// A sentence the question block states for a field it draws no control for.
fn note(look: &Look<'_>, field_index: usize, text: String) -> impl IntoElement {
    field_note(look, "briefing-question-note", field_index, text)
}

/// A multi-select field's stated limit, as the chat form states it.
fn limit_note(look: &Look<'_>, field_index: usize, text: String) -> impl IntoElement {
    field_note(look, "briefing-question-limit", field_index, text)
}

/// Why a field's value was refused, stated beside that field.
fn error_note(look: &Look<'_>, field_index: usize, text: String) -> impl IntoElement {
    field_note(look, "briefing-question-error", field_index, text)
        .text_color(rgb(look.theme.ink(look.theme.palette[1])))
}

/// A labelled note for `field_index`, located by `prefix` and its index.
fn field_note(
    look: &Look<'_>,
    prefix: &'static str,
    field_index: usize,
    text: String,
) -> Stateful<Div> {
    div()
        .id((prefix, field_index as u64))
        .debug_selector(move || format!("{prefix}-{field_index}"))
        .role(Role::Label)
        .aria_label(text.clone())
        .text_size(px(look.ui.size - 1.))
        .text_color(rgb(look.theme.muted))
        .child(text)
}

/// The question block drawn in the chosen row's detail, with Briefing's draft
/// synced to that row and question, or `None` when its chat waits on no
/// question.
pub(crate) fn window_block(
    window: &mut SpaceportWindow,
    cx: &mut Context<SpaceportWindow>,
) -> Option<AnyElement> {
    let (endpoint_id, block) = {
        let surface = window.briefing_surface.as_ref()?;
        let endpoint_index = window
            .endpoints
            .iter()
            .position(|each| each.id == surface.endpoint)?;
        let endpoint = &window.endpoints[endpoint_index];
        let block = pending(
            endpoint,
            endpoint_index == window.selected_endpoint,
            surface.selected_key(),
            &window.chats,
            &window.live,
        );
        (surface.endpoint.clone(), block)
    };
    window.briefing_draft.show(&endpoint_id, block.as_ref());
    let block = block?;
    window
        .briefing_draft
        .prepare(&window.theme, &window.config.ui, cx);
    let look = Look {
        theme: &window.theme,
        ui: &window.config.ui,
    };
    Some(
        render(
            &block,
            &window.briefing_draft,
            &look,
            |host: &mut SpaceportWindow, act, _window, cx| {
                host.act_on_briefing_question(act, cx);
            },
            cx,
        )
        .into_any_element(),
    )
}

impl SpaceportWindow {
    /// Applies one act to the open question's draft: a single choice, a
    /// multi-select tick, or a refusal past the field's limit. It touches no
    /// chat draft, sends nothing and advances no review marker.
    fn act_on_briefing_question(&mut self, act: Act, cx: &mut Context<Self>) {
        if self.briefing_draft.act(&act) {
            cx.notify();
        }
    }
}
