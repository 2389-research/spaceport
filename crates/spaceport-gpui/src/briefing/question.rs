// ABOUTME: Draws the pending question a chosen Briefing row waits on, read only.
// ABOUTME: Keeps the single choice in Briefing's own state and sends nothing.
//! The original question one agent session waits on, drawn inside that session's
//! Briefing detail: the message the source sent, each field's label and whether
//! it is required, and the single-choice options as radio rows.
//!
//! The question is the chat's own transcript reading
//! ([`spaceport_chat_core::briefing_pending::Pending`]), shown verbatim as the
//! source wrote it. This block never answers: a pick changes only Briefing's
//! presentation state ([`Choice`]), never a chat draft, a command, a delivery or
//! a review marker. The native question form in the chat owns answering, its
//! Submit, Decline and Cancel, and the review that confirms once before sending.
//!
//! Only a [`QuestionKind::Select`] field offers controls here. A field of
//! another kind keeps its label and states honestly that this block shows no
//! control for it: a multi-select, free-text or editor field points the person
//! to the chat, and a kind this window cannot show says so in its own words.
//! Every text piece is bounded the way the native form bounds it
//! ([`safe_text`]), so a long or control-filled message cannot draw unbounded
//! or unsafe characters.
//!
//! The pick is held by the row and the question it was made on. When either
//! changes, or the question stops being pending, [`Choice::show`] forgets it, so
//! a pick never carries to another row or another question.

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
use spaceport_chat_protocol::{Question, QuestionField, QuestionId, QuestionKind, QuestionOption};
use spaceport_client::session_key::Place;
use spaceport_widgets::toggles;

/// The most characters of a question's message this block draws, as the native
/// form bounds it.
const MESSAGE_LIMIT: usize = 400;
/// The most characters of a field's label this block draws.
const FIELD_LABEL_LIMIT: usize = 200;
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
        question: request.question().clone(),
    })
}

/// One single-choice pick a person made in Briefing's question block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Pick {
    /// The row bounds the pick to the question its frame drew.
    pub(crate) row: Key,
    /// The question the frame asked for that row.
    pub(crate) question: QuestionId,
    /// The field the option belongs to.
    pub(crate) field: String,
    /// The option chosen.
    pub(crate) option: String,
}

/// Briefing's own choice of one option per single-select field, for one row's
/// one question.
#[derive(Default)]
pub(crate) struct Choice {
    shown: Option<Shown>,
}

/// The row and question a pick belongs to, and the options picked so far.
struct Shown {
    row: Key,
    question: Question,
    picked: Vec<(String, String)>,
}

impl Choice {
    /// Keeps the pick only while `block` asks the same row the same question.
    ///
    /// A different row, a question whose wording, fields or options changed,
    /// and a question that is no longer pending all clear the pick. `None` is
    /// no question pending for the chosen row.
    pub(crate) fn show(&mut self, block: Option<&Block>) {
        let Some(block) = block else {
            self.shown = None;
            return;
        };
        let same = self
            .shown
            .as_ref()
            .is_some_and(|shown| shown.row == block.row && shown.question == block.question);
        if !same {
            self.shown = Some(Shown {
                row: block.row.clone(),
                question: block.question.clone(),
                picked: Vec::new(),
            });
        }
    }

    /// The option this Briefing block marks for `field`, or `None` while none
    /// is picked.
    pub(crate) fn picked(&self, field: &str) -> Option<&str> {
        let shown = self.shown.as_ref()?;
        shown
            .picked
            .iter()
            .find(|(id, _)| id == field)
            .map(|(_, option)| option.as_str())
    }

    /// Marks `pick`'s option for its field, and answers whether the pick still
    /// belongs to the question Briefing is showing.
    ///
    /// A pick naming another row, another question, a field that is not a
    /// single choice or an option the field does not offer changes nothing.
    pub(crate) fn pick(&mut self, pick: &Pick) -> bool {
        let Some(shown) = self.shown.as_mut() else {
            return false;
        };
        if shown.row != pick.row || shown.question.id != pick.question {
            return false;
        }
        let Some(field) = shown.question.field(&pick.field) else {
            return false;
        };
        let QuestionKind::Select { options } = &field.kind else {
            return false;
        };
        if !options.iter().any(|option| option.id == pick.option) {
            return false;
        }
        match shown.picked.iter_mut().find(|(id, _)| id == &pick.field) {
            Some((_, chosen)) => *chosen = pick.option.clone(),
            None => shown.picked.push((pick.field.clone(), pick.option.clone())),
        }
        true
    }
}

/// Draws `block`, the read-only question for `block.row`, marking `choice`'s
/// pick and handing each pick to `on_pick`.
pub(crate) fn render<H: 'static>(
    block: &Block,
    choice: &Choice,
    look: &Look<'_>,
    on_pick: impl Fn(&mut H, Pick, &mut Window, &mut Context<H>) + Clone + 'static,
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
            choice,
            look,
            field_index,
            field,
            on_pick.clone(),
            cx,
        ));
    }
    block_view
}

/// One field of the question: its label, required marker and whatever control
/// its kind honestly supports in Briefing.
fn field_block<H: 'static>(
    block: &Block,
    choice: &Choice,
    look: &Look<'_>,
    field_index: usize,
    field: &QuestionField,
    on_pick: impl Fn(&mut H, Pick, &mut Window, &mut Context<H>) + Clone + 'static,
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
                .child(label)
                .when(field.required, |row| {
                    row.child(div().text_color(rgb(theme.primary())).child("*"))
                }),
        );
    match &field.kind {
        QuestionKind::Select { options } => {
            let picked = choice.picked(&field.id);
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
                    on_pick.clone(),
                    cx,
                ));
            }
            section = section.child(rows);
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
        QuestionKind::MultiSelect { .. }
        | QuestionKind::Text { .. }
        | QuestionKind::Editor { .. } => {
            section = section.child(note(look, field_index, fl!("briefing-question-not-select")));
        }
    }
    section
}

/// One single-choice option: a radio row with its label and optional
/// description, picked by a simple click or by Enter or Space while focused.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-28: one option row needs its field, its position and the row's pick"
)]
fn option_row<H: 'static>(
    block: &Block,
    look: &Look<'_>,
    field_index: usize,
    field: &QuestionField,
    option_index: usize,
    option: &QuestionOption,
    chosen: bool,
    on_pick: impl Fn(&mut H, Pick, &mut Window, &mut Context<H>) + Clone + 'static,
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
    let key_pick = pick.clone();
    let key_on_pick = on_pick.clone();
    let ring = spaceport_widgets::focus::ring(theme);
    div()
        .id((
            "briefing-question-option",
            (field_index as u64) * 1_000 + option_index as u64,
        ))
        .debug_selector(move || format!("briefing-question-option-{field_index}-{option_index}"))
        .role(Role::RadioButton)
        .aria_label(label.clone())
        .when_some(description.clone(), |row, description| {
            row.aria_description(description)
        })
        .aria_selected(chosen)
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
        .child(toggles::radio(theme, 14., chosen))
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
            let chooses = event.keystroke.modifiers == Modifiers::default()
                && matches!(event.keystroke.key.as_str(), "enter" | "space");
            if chooses {
                cx.stop_propagation();
                window.prevent_default();
                if !event.is_held {
                    key_on_pick(host, key_pick.clone(), window, cx);
                }
            }
        }))
        .on_click(cx.listener(move |host, event: &ClickEvent, window, cx| {
            cx.stop_propagation();
            if event.modifiers() == Modifiers::default() {
                on_pick(host, pick.clone(), window, cx);
            }
        }))
}

/// A sentence the question block states for a field it draws no control for.
fn note(look: &Look<'_>, field_index: usize, text: String) -> impl IntoElement {
    div()
        .id(("briefing-question-note", field_index as u64))
        .debug_selector(move || format!("briefing-question-note-{field_index}"))
        .role(Role::Label)
        .aria_label(text.clone())
        .text_size(px(look.ui.size - 1.))
        .text_color(rgb(look.theme.muted))
        .child(text)
}

/// The question block drawn in the chosen row's detail, with Briefing's pick
/// synced to that row and question, or `None` when its chat waits on no
/// question.
pub(crate) fn window_block(
    window: &mut SpaceportWindow,
    cx: &mut Context<SpaceportWindow>,
) -> Option<AnyElement> {
    let SpaceportWindow {
        briefing_surface,
        endpoints,
        theme,
        config,
        chats,
        live,
        selected_endpoint,
        ..
    } = window;
    let selected_endpoint = *selected_endpoint;
    let surface = briefing_surface.as_mut()?;
    let endpoint_index = endpoints
        .iter()
        .position(|each| each.id == surface.endpoint)?;
    let endpoint = &endpoints[endpoint_index];
    let block = pending(
        endpoint,
        endpoint_index == selected_endpoint,
        surface.selected_key(),
        chats,
        live,
    );
    surface.question_choice.show(block.as_ref());
    block.map(|block| {
        render(
            &block,
            &surface.question_choice,
            &Look {
                theme: &*theme,
                ui: &config.ui,
            },
            |host: &mut SpaceportWindow, pick, _window, cx| {
                host.choose_briefing_option(pick, cx);
            },
            cx,
        )
        .into_any_element()
    })
}

impl SpaceportWindow {
    /// Marks one single-choice option in the open Briefing surface's own
    /// presentation state. It touches no chat draft, sends nothing and advances
    /// no review marker.
    fn choose_briefing_option(&mut self, pick: Pick, cx: &mut Context<Self>) {
        if let Some(surface) = self.briefing_surface.as_mut()
            && surface.question_choice.pick(&pick)
        {
            cx.notify();
        }
    }
}
