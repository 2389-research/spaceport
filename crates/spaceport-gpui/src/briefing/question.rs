// ABOUTME: Draws the pending question a chosen Briefing row waits on, reviews and submits it.
// ABOUTME: Keeps its draft in memory, enforces the model's limits and shows what became of it.
//! The original question one agent session waits on, drawn inside that session's
//! Briefing detail: the message the source sent, each field's label and whether
//! it is required, and one control per field kind the window can show.
//!
//! The question is the chat's own transcript reading
//! ([`spaceport_chat_core::briefing_pending::Pending`]), shown verbatim as the
//! source wrote it. Briefing keeps its own draft of the answer ([`Draft`]), held
//! by the window so it outlives the Briefing surface across a trip to the
//! chosen row's terminal and comes back while the endpoint, row and question
//! still match. Leaving the draft unsubmitted keeps it and sends nothing: an
//! edit changes only Briefing's presentation state, never a chat draft, a
//! question form, an outbox, a command, a delivery or a review marker.
//!
//! The question block offers Submit, Decline and Cancel. Any of the three opens
//! a review that shows the exact target, action and payload before the person
//! confirms; the confirmation is spent before the shared core hands one answer
//! to the chat session that owns the conversation. A refused check returns to
//! editing with the draft kept, and the outcome the session later reports is
//! drawn beside the draft with no control that retries it. Later stays local:
//! closing or leaving Briefing sends nothing and keeps the draft.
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
//! While the chat cannot be read (the connection dropped or the pane is away),
//! [`Draft::hold`] keeps the draft and its outcome drawn from what it last read.

mod draft;
mod review;
mod submit;

use draft::TextControl;
pub(crate) use draft::{Act, Draft, Pick};
pub(crate) use spaceport_chat_core::briefing_confirmation::Outcome;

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

/// What the block draws with: the app's theme and UI face, the agent and host
/// the review names as its exact target, and whether the surface may act now.
pub(crate) struct Look<'a> {
    pub(crate) theme: &'a Theme,
    pub(crate) ui: &'a FontConfig,
    /// The agent's own row name, as the Briefing rows show it.
    pub(crate) name: String,
    /// The device label the Briefing surface shows.
    pub(crate) host: String,
    /// Whether the chat reads this question attached now and no answer for it
    /// is already in flight.
    pub(crate) can_answer: bool,
}

/// One thing the question block asks its window to do.
pub(crate) enum Intent {
    /// Change the draft's selection or ticks.
    Edit(Act),
    /// Open the review for the action the person pressed.
    Review(Outcome),
    /// Confirm the held review and write its answer once.
    Confirm,
    /// Return to editing, keeping the draft unsent.
    Back,
}

/// What the chosen row's chat says about its question now.
pub(crate) enum PendingQuestion {
    /// The chat is attached and waits on this question.
    Asked(Box<Block>),
    /// The chat waits on no question for this row.
    None,
    /// The chat cannot be read now (detached or unavailable), so the draft is
    /// kept as it stands and the retained block draws what it last held.
    Unreadable,
}

/// The pending question the chosen row's chat waits on, when `endpoint` is the
/// selected device and the surface draws one of its own Herdr rows through a
/// chat attached on that endpoint's route.
///
/// The chat's target names no daemon boot, so the row's key boot must match the
/// snapshot this window displays (`LiveState::snapshot`, the reading the chats
/// were built from — one revision behind the roster's newest when a boot is
/// changing); the chat's route must match the route this endpoint's target has,
/// and its surface must be the Herdr row. An unattached or unavailable chat
/// answers [`PendingQuestion::Unreadable`] so a draft it once had is kept, and
/// another row, another host, another boot and a surface showing another
/// endpoint answer [`PendingQuestion::None`]: only the selected endpoint's
/// chats are reconciled here, so a Briefing opened for another host shows the
/// normal detail and no block.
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
) -> PendingQuestion {
    let Some(block) = asked(endpoint, selected, key, chats, live) else {
        return if key.is_some_and(|key| {
            selected
                && key.location().host() == endpoint.briefing_attachment().host()
                && matches!(key.location().place(), Some(Place::Herdr { .. }))
        }) && is_unreadable(endpoint, key, chats, live)
        {
            PendingQuestion::Unreadable
        } else {
            PendingQuestion::None
        };
    };
    PendingQuestion::Asked(Box::new(block))
}

/// The pending question `key` names, when the chat can be read and waits on
/// one.
fn asked(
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

/// Whether `key`'s chat pane is the one this endpoint and boot name but cannot
/// be read now, so a draft it held is kept rather than cleared.
fn is_unreadable(endpoint: &Endpoint, key: Option<&Key>, chats: &Chats, live: &LiveState) -> bool {
    let Some(key) = key else {
        return false;
    };
    let Some(Place::Herdr { boot, pane }) = key.location().place() else {
        return false;
    };
    if live
        .snapshot
        .as_ref()
        .is_none_or(|snapshot| snapshot.boot_id != *boot)
    {
        return false;
    }
    let Some(route) = route(&endpoint.connection.target, live) else {
        return false;
    };
    let Some(chat) = chats.pane(pane) else {
        return false;
    };
    chat.target.route == route
        && chat.target.surface == Surface::Herdr
        && (!chat.attached() || !chat.available())
}

/// Draws `block`, the question for `block.row`, marking `draft`'s answers,
/// offering its actions and drawing the review or delivery result it holds.
pub(crate) fn render<H: 'static>(
    block: &Block,
    draft: &Draft,
    look: &Look<'_>,
    on_intent: impl Fn(&mut H, Intent, &mut Window, &mut Context<H>) + Clone + 'static,
    cx: &mut Context<H>,
) -> impl IntoElement {
    let theme = look.theme;
    let message = safe_text(&block.question.message, MESSAGE_LIMIT);
    let question_label = fl!("briefing-question-label");
    let heading = fl!("briefing-question-heading");
    let focus = draft.focus().cloned();
    let key_intent = on_intent.clone();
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
        .bg(rgb(theme.surface));
    if let Some(focus) = focus {
        block_view = block_view.track_focus(&focus);
    }
    let mut block_view = block_view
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
    if draft.review_held() {
        // While the review stands, the block holds Enter to confirm and Escape
        // to return to editing, ignoring held keys and modified chords.
        block_view =
            block_view.on_key_down(cx.listener(move |host, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers != Modifiers::default() {
                    return;
                }
                let intent = match event.keystroke.key.as_str() {
                    "escape" => Intent::Back,
                    "enter" => Intent::Confirm,
                    _ => return,
                };
                cx.stop_propagation();
                window.prevent_default();
                if !event.is_held {
                    key_intent(host, intent, window, cx);
                }
            }));
    }
    if let Some(confirmation) = draft.review() {
        return block_view.child(review::review_panel(confirmation, look, on_intent, cx));
    }
    for (field_index, field) in block.question.fields.iter().enumerate() {
        block_view = block_view.child(field_block(
            block,
            draft,
            look,
            field_index,
            field,
            on_intent.clone(),
            cx,
        ));
    }
    block_view = block_view.child(review::actions(block, draft, look, on_intent, cx));
    if let Some(text) = draft.refusal() {
        block_view = block_view.child(review::refusal_notice(look, text.to_owned()));
    }
    if let Some(delivery) = draft.outcome()
        && let Some(result) = review::delivery_result(look, delivery)
    {
        block_view = block_view.child(result);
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
    on_intent: impl Fn(&mut H, Intent, &mut Window, &mut Context<H>) + Clone + 'static,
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
                    on_intent.clone(),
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
                    on_intent.clone(),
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
    on_intent: impl Fn(&mut H, Intent, &mut Window, &mut Context<H>) + Clone + 'static,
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
    let key_on_intent = on_intent.clone();
    let can_answer = look.can_answer;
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
                if can_answer && !event.is_held {
                    key_on_intent(host, Intent::Edit(key_act.clone()), window, cx);
                }
            }
        }))
        .on_click(cx.listener(move |host, event: &ClickEvent, window, cx| {
            cx.stop_propagation();
            if can_answer && event.modifiers() == Modifiers::default() {
                on_intent(host, Intent::Edit(act.clone()), window, cx);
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

/// The block a frame draws and whether the fresh reading still asks it, when
/// the held review or refusal keeps the draft on the row the person chose.
fn shown_question(
    window: &SpaceportWindow,
    endpoint_id: &str,
    selected_key: Option<&Key>,
    pending: PendingQuestion,
    holding: bool,
) -> Option<(Block, bool)> {
    let retained = window.briefing_draft.retained(endpoint_id, selected_key);
    let readable = match &pending {
        PendingQuestion::Asked(asked) => match &retained {
            Some(block) if holding => asked.row == block.row && asked.question == block.question,
            _ => true,
        },
        PendingQuestion::None | PendingQuestion::Unreadable => false,
    };
    let block = if holding {
        retained
    } else {
        match pending {
            PendingQuestion::Asked(block) => Some(*block),
            PendingQuestion::None => None,
            PendingQuestion::Unreadable => retained,
        }
    };
    Some((block?, readable))
}

/// A refusal that stood for the chosen row when no question block is left to
/// draw it beside, so the person reads why nothing was sent.
fn refusal_only(
    window: &SpaceportWindow,
    endpoint_id: &str,
    selected_key: Option<&Key>,
    name: String,
    host: String,
) -> Option<AnyElement> {
    let notice = selected_key
        .and_then(|key| window.briefing_draft.refusal_for(endpoint_id, key))
        .map(str::to_owned)?;
    let look = Look {
        theme: &window.theme,
        ui: &window.config.ui,
        name,
        host,
        can_answer: false,
    };
    Some(review::refusal_notice(&look, notice))
}

/// What the open surface is drawing for: the endpoint's id and label, the
/// chosen row's name and key, and the question that row waits on now.
fn block_scope(
    window: &SpaceportWindow,
) -> Option<(String, String, String, Option<Key>, PendingQuestion)> {
    let surface = window.briefing_surface.as_ref()?;
    let endpoint_index = window
        .endpoints
        .iter()
        .position(|each| each.id == surface.endpoint)?;
    let endpoint = &window.endpoints[endpoint_index];
    let selected_key = surface.selected_key().cloned();
    let name = selected_key
        .as_ref()
        .map(|key| endpoint.briefing_name(key))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| fl!("briefing-row-unnamed"));
    let pending = pending(
        endpoint,
        endpoint_index == window.selected_endpoint,
        selected_key.as_ref(),
        &window.chats,
        &window.live,
    );
    Some((
        surface.endpoint.clone(),
        endpoint.label.clone(),
        name,
        selected_key,
        pending,
    ))
}

/// Whether the block is held for a review or a refusal, syncing the draft to
/// what the row asks now when it is not.
///
/// A review holds the block; a refusal holds it only while the same question
/// is still asked (or the chat cannot be read). Once the source rewords or
/// withdraws the question the block syncs to what is asked now, so a refusal
/// can never wedge the detail behind controls it disabled.
fn hold_or_sync(
    window: &mut SpaceportWindow,
    endpoint_id: &str,
    selected_key: Option<&Key>,
    pending: &PendingQuestion,
) -> bool {
    let same_row = selected_key.is_some_and(|key| {
        window
            .briefing_draft
            .scope()
            .is_some_and(|(endpoint, row, _)| endpoint == endpoint_id && row == key)
    });
    let review_held = window.briefing_draft.review_held();
    let refusing = window.briefing_draft.refusal().is_some();
    let same_question = match pending {
        PendingQuestion::Asked(asked) => window
            .briefing_draft
            .retained(endpoint_id, selected_key)
            .is_some_and(|held| asked.row == held.row && asked.question == held.question),
        PendingQuestion::Unreadable => true,
        PendingQuestion::None => false,
    };
    let holding = same_row && (review_held || (refusing && same_question));
    if !holding {
        match pending {
            PendingQuestion::Asked(block) => {
                window
                    .briefing_draft
                    .show(endpoint_id, Some(block.as_ref()));
            }
            PendingQuestion::None => window.briefing_draft.show(endpoint_id, None),
            PendingQuestion::Unreadable => window.briefing_draft.hold(endpoint_id, selected_key),
        }
    }
    holding
}

/// The question block drawn in the chosen row's detail, with Briefing's draft
/// synced to that row and question, or `None` when its chat waits on no
/// question and no draft is retained.
pub(crate) fn window_block(
    window: &mut SpaceportWindow,
    cx: &mut Context<SpaceportWindow>,
) -> Option<AnyElement> {
    let (endpoint_id, endpoint_label, name, selected_key, pending) = block_scope(window)?;
    let holding = hold_or_sync(window, &endpoint_id, selected_key.as_ref(), &pending);
    window.sync_briefing_delivery();
    let Some((block, readable)) = shown_question(
        window,
        &endpoint_id,
        selected_key.as_ref(),
        pending,
        holding,
    ) else {
        return refusal_only(
            window,
            &endpoint_id,
            selected_key.as_ref(),
            name,
            endpoint_label,
        );
    };
    let answering = match block.row.location().place() {
        Some(Place::Herdr { pane, .. }) => window
            .chats
            .pane(pane)
            .is_some_and(|chat| chat.answers.answering(block.question.id).is_some()),
        _ => false,
    };
    let can_answer = if window.briefing_draft.review_held() {
        !answering
    } else {
        readable && !answering
    };
    window
        .briefing_draft
        .prepare(&window.theme, &window.config.ui, cx);
    let look = Look {
        theme: &window.theme,
        ui: &window.config.ui,
        name,
        host: endpoint_label,
        can_answer,
    };
    Some(
        render(
            &block,
            &window.briefing_draft,
            &look,
            |host: &mut SpaceportWindow, intent, window, cx| {
                host.apply_briefing_intent(intent, window, cx);
            },
            cx,
        )
        .into_any_element(),
    )
}

impl SpaceportWindow {
    /// Applies one intent to the open question's draft: a single choice, a
    /// multi-select tick, a review, a confirmation or a return to editing.
    /// Every write goes through the shared core from the confirmation path.
    fn apply_briefing_intent(
        &mut self,
        intent: Intent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match intent {
            Intent::Edit(act) => {
                if self.briefing_draft.act(&act) {
                    cx.notify();
                }
            }
            Intent::Review(outcome) => self.review_briefing_question(outcome, window, cx),
            Intent::Confirm => self.confirm_briefing_question(cx),
            Intent::Back => self.edit_briefing_question(cx),
        }
    }
}
