// ABOUTME: Holds Briefing's answer draft for one row's pending question.
// ABOUTME: Keeps choices and typed text in memory and checks them by the shared model.
//! Briefing's own answer draft for one row's one pending question.
//!
//! It holds one answer per field, in the order the question asks them: the
//! single option chosen in a select, the options ticked in a multi-select, and
//! the typed text of a text or editor field. A multi-select refuses a tick past
//! its limit the way the native form does, so the field never holds more
//! choices than the model allows. Text and an editor keep what the person typed
//! and are checked against the shared model's UTF-8 byte limit when the draft
//! states whether it can be submitted.
//!
//! The draft belongs to the endpoint, the row and the question it was started
//! on. [`Draft::show`] keeps it only while all three still match: another row,
//! another question, or a question that stopped waiting clears every answer, so
//! an edit never carries to another question. The draft lives on the window,
//! outside the Briefing surface it is drawn in, so opening the chosen row's
//! terminal and returning keeps the edits while the row and question still
//! match. It stays in memory only: nothing here saves, sends, replays, or
//! touches a chat draft, a question form, an outbox or a review marker.
//!
//! [`Draft::answerable`] is the completeness check the delivery step will ask:
//! it is false while the question holds a field this window cannot show, while
//! a required field is empty, or while a field's value breaks the shared
//! model's limits. A question this window cannot fully show is refused whole,
//! never partly answered.

use super::{Block, FIELD_LABEL_LIMIT};
use crate::{
    SpaceportWindow,
    briefing::selection::Key,
    config::{FontConfig, Theme},
    notifications::safe_text,
};
use gpui::{App, AppContext as _, Context, Entity, FocusHandle, Subscription};
use spaceport_chat_protocol::{
    Answer, AnswerError, FieldAnswer, Question, QuestionField, QuestionId, QuestionKind,
    QuestionValue,
};
use spaceport_textfield::{
    multiline_input::{Changed as AreaChanged, MultilineInput},
    search_input::{Changed as LineChanged, SearchInput},
};

/// One option a person's act names in Briefing's question draft.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Pick {
    /// The row bounds the act to the question its frame drew.
    pub(crate) row: Key,
    /// The question the frame asked for that row.
    pub(crate) question: QuestionId,
    /// The field the option belongs to.
    pub(crate) field: String,
    /// The option chosen or toggled.
    pub(crate) option: String,
}

/// One act on a field of the question Briefing shows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Act {
    /// Choose one option of a single-select field.
    Choose(Pick),
    /// Tick or clear one option of a multi-select field.
    Toggle(Pick),
}

/// A free-text field's input: a single-line field or a multi-line editor.
pub(crate) enum TextControl {
    Line(Entity<SearchInput>),
    Area(Entity<MultilineInput>),
}

impl TextControl {
    pub(crate) fn text(&self, cx: &App) -> String {
        match self {
            Self::Line(input) => input.read(cx).text().to_owned(),
            Self::Area(input) => input.read(cx).text().to_owned(),
        }
    }

    pub(crate) fn focus(&self, cx: &App) -> FocusHandle {
        match self {
            Self::Line(input) => input.read(cx).focus.clone(),
            Self::Area(input) => input.read(cx).focus.clone(),
        }
    }
}

/// Briefing's own draft of one row's one question, kept on the window so a
/// terminal trip does not drop it.
#[derive(Default)]
pub(crate) struct Draft {
    shown: Option<Shown>,
}

/// The endpoint, row and question a draft belongs to, and its fields in the
/// question's order.
struct Shown {
    endpoint: String,
    row: Key,
    session: Option<String>,
    question: Question,
    fields: Vec<FieldDraft>,
}

/// One field's answers, parallel to `question.fields`.
struct FieldDraft {
    /// The option chosen in a single select, by its id.
    selected: Option<String>,
    /// One flag per offered option, in the field's option order.
    checked: Vec<bool>,
    /// The typed answer of a text or editor field, once its input exists.
    text: Option<TextControl>,
    /// Kept so a typed answer reaches the window that draws its notice; a
    /// dropped subscription would stop redrawing on an edit.
    changed: Option<Subscription>,
    /// Why the last edit to this field was refused, until an edit it takes
    /// clears it.
    refusal: Option<AnswerError>,
}

impl FieldDraft {
    fn new(field: &QuestionField) -> Self {
        let checked = match &field.kind {
            QuestionKind::MultiSelect { options, .. } => vec![false; options.len()],
            _ => Vec::new(),
        };
        Self {
            selected: None,
            checked,
            text: None,
            changed: None,
            refusal: None,
        }
    }

    /// What this field holds now, when it holds anything, shaped as the shared
    /// model's answer value. An empty text is no answer, as in the chat form.
    fn value(&self, field: &QuestionField, cx: &App) -> Option<QuestionValue> {
        match &field.kind {
            QuestionKind::Select { options } => self
                .selected
                .as_deref()
                .and_then(|id| options.iter().find(|option| option.id == id))
                .map(|option| QuestionValue::Choice {
                    id: option.id.clone(),
                }),
            QuestionKind::MultiSelect { options, .. } => {
                let ids: Vec<String> = options
                    .iter()
                    .zip(&self.checked)
                    .filter(|(_, checked)| **checked)
                    .map(|(option, _)| option.id.clone())
                    .collect();
                (!ids.is_empty()).then_some(QuestionValue::Choices { ids })
            }
            QuestionKind::Text { .. } | QuestionKind::Editor { .. } => {
                let text = self.text.as_ref()?.text(cx);
                (!text.trim().is_empty()).then_some(QuestionValue::Text { text })
            }
            QuestionKind::Unsupported { .. } => None,
        }
    }
}

impl Shown {
    fn locate(&self, pick: &Pick) -> Option<usize> {
        if self.row != pick.row || self.question.id != pick.question {
            return None;
        }
        self.question
            .fields
            .iter()
            .position(|field| field.id == pick.field)
    }

    fn choose(&mut self, pick: &Pick) -> bool {
        let Some(index) = self.locate(pick) else {
            return false;
        };
        let Some(field) = self.question.fields.get(index) else {
            return false;
        };
        let QuestionKind::Select { options } = &field.kind else {
            return false;
        };
        if !options.iter().any(|option| option.id == pick.option) {
            return false;
        }
        let draft = &mut self.fields[index];
        draft.selected = Some(pick.option.clone());
        draft.refusal = None;
        true
    }

    fn toggle(&mut self, pick: &Pick) -> bool {
        let Some(index) = self.locate(pick) else {
            return false;
        };
        let Some(field) = self.question.fields.get(index) else {
            return false;
        };
        let field_id = field.id.clone();
        let QuestionKind::MultiSelect { options, max } = &field.kind else {
            return false;
        };
        let max = *max;
        let Some(option) = options.iter().position(|option| option.id == pick.option) else {
            return false;
        };
        let draft = &mut self.fields[index];
        let checked_count = draft.checked.iter().filter(|it| **it).count();
        let at_limit = max.is_some_and(|max| checked_count >= max);
        if !draft.checked[option] && at_limit {
            draft.refusal = Some(AnswerError::TooManyChoices {
                field: field_id,
                max: max.unwrap_or(0),
            });
            return true;
        }
        draft.checked[option] = !draft.checked[option];
        draft.refusal = None;
        true
    }

    /// One field's answer each, in the question's field order, leaving out a
    /// field left empty.
    fn answers(&self, cx: &App) -> Vec<FieldAnswer> {
        self.question
            .fields
            .iter()
            .enumerate()
            .filter_map(|(index, field)| {
                let value = self.fields.get(index)?.value(field, cx)?;
                Some(FieldAnswer {
                    field: field.id.clone(),
                    value,
                })
            })
            .collect()
    }
}

impl Draft {
    /// Keeps the draft only while `block` asks the same row the same question
    /// on the same endpoint.
    ///
    /// A different endpoint, a different row, a question whose wording, fields
    /// or options changed, and a question that is no longer pending all clear
    /// it. `None` is no question pending for the chosen row.
    pub(crate) fn show(&mut self, endpoint: &str, block: Option<&Block>) {
        let Some(block) = block else {
            self.shown = None;
            return;
        };
        let same = self.shown.as_ref().is_some_and(|shown| {
            shown.endpoint == endpoint
                && shown.row == block.row
                && shown.session == block.session
                && shown.question == block.question
        });
        if !same {
            self.shown = Some(Shown {
                endpoint: endpoint.to_owned(),
                row: block.row.clone(),
                session: block.session.clone(),
                question: block.question.clone(),
                fields: block.question.fields.iter().map(FieldDraft::new).collect(),
            });
        }
    }

    /// Makes sure every text and editor field has its input entity, styled with
    /// the window's look and reporting changes to the window.
    ///
    /// A kept draft keeps the entities it already has, so its typed text
    /// survives a terminal trip; a draft that was cleared builds them again on
    /// its next frame.
    pub(crate) fn prepare(
        &mut self,
        theme: &Theme,
        ui: &FontConfig,
        cx: &mut Context<SpaceportWindow>,
    ) {
        let Some(shown) = self.shown.as_mut() else {
            return;
        };
        for (index, field) in shown.question.fields.iter().enumerate() {
            let Some(draft) = shown.fields.get_mut(index) else {
                continue;
            };
            if let Some(control) = &draft.text {
                match control {
                    TextControl::Line(input) => input.update(cx, |input, cx| {
                        input.set_appearance(ui.clone(), theme.clone(), cx)
                    }),
                    TextControl::Area(input) => input.update(cx, |input, cx| {
                        input.set_appearance(ui.clone(), theme.clone(), cx)
                    }),
                }
                continue;
            }
            let label = safe_text(&field.label, FIELD_LABEL_LIMIT);
            let (control, changed) = match &field.kind {
                QuestionKind::Text { .. } => {
                    let input = cx.new(SearchInput::new);
                    input.update(cx, |input, cx| {
                        input.set_label(&label, cx);
                        input.set_frameless(cx);
                        input.set_appearance(ui.clone(), theme.clone(), cx);
                        // A tab stop so the Briefing surface's own Tab reaches
                        // the field, as it reaches the option rows.
                        input.focus = input.focus.clone().tab_stop(true);
                    });
                    let changed = cx.subscribe(
                        &input,
                        |_window: &mut SpaceportWindow,
                         _input: Entity<SearchInput>,
                         _: &LineChanged,
                         cx: &mut Context<SpaceportWindow>| cx.notify(),
                    );
                    (TextControl::Line(input), changed)
                }
                QuestionKind::Editor { .. } => {
                    let input = cx.new(MultilineInput::new);
                    input.update(cx, |input, cx| {
                        input.set_label(&label, cx);
                        input.set_appearance(ui.clone(), theme.clone(), cx);
                        // A tab stop so the Briefing surface's own Tab reaches
                        // the editor, as it reaches the option rows.
                        input.focus = input.focus.clone().tab_stop(true);
                    });
                    let changed = cx.subscribe(
                        &input,
                        |_window: &mut SpaceportWindow,
                         _input: Entity<MultilineInput>,
                         _: &AreaChanged,
                         cx: &mut Context<SpaceportWindow>| cx.notify(),
                    );
                    (TextControl::Area(input), changed)
                }
                QuestionKind::Select { .. }
                | QuestionKind::MultiSelect { .. }
                | QuestionKind::Unsupported { .. } => continue,
            };
            draft.text = Some(control);
            draft.changed = Some(changed);
        }
    }

    /// Applies one act to the draft, answering whether it changed anything the
    /// frame draws. A refused tick past a multi-select's limit changes only the
    /// field's refusal notice, which the frame draws beside it.
    pub(crate) fn act(&mut self, act: &Act) -> bool {
        let Some(shown) = self.shown.as_mut() else {
            return false;
        };
        match act {
            Act::Choose(pick) => shown.choose(pick),
            Act::Toggle(pick) => shown.toggle(pick),
        }
    }

    /// The option this draft marks for `field` in a single select, or `None`
    /// while none is picked.
    pub(crate) fn picked(&self, field: &str) -> Option<&str> {
        let shown = self.shown.as_ref()?;
        let index = shown
            .question
            .fields
            .iter()
            .position(|each| each.id == field)?;
        shown.fields.get(index)?.selected.as_deref()
    }

    /// Whether the option at `option_index` is ticked in the multi-select at
    /// `field_index`.
    pub(crate) fn checked(&self, field_index: usize, option_index: usize) -> bool {
        self.shown
            .as_ref()
            .and_then(|shown| shown.fields.get(field_index))
            .and_then(|draft| draft.checked.get(option_index))
            .copied()
            .unwrap_or(false)
    }

    /// The input entity of the text or editor field at `field_index`.
    pub(crate) fn text_control(&self, field_index: usize) -> Option<&TextControl> {
        self.shown.as_ref()?.fields.get(field_index)?.text.as_ref()
    }

    /// Why the field at `field_index` does not accept what the draft holds
    /// now, in the shared model's own terms, when it does not.
    pub(crate) fn field_error(&self, field_index: usize, cx: &App) -> Option<AnswerError> {
        let shown = self.shown.as_ref()?;
        let field = shown.question.fields.get(field_index)?;
        let draft = shown.fields.get(field_index)?;
        match &field.kind {
            QuestionKind::Text { .. } | QuestionKind::Editor { .. } => {
                let value = draft.value(field, cx)?;
                field.accepts(&value).err()
            }
            QuestionKind::MultiSelect { .. } => draft.refusal.clone(),
            QuestionKind::Select { .. } | QuestionKind::Unsupported { .. } => None,
        }
    }

    /// Whether the draft as it stands answers the question: every required
    /// field filled, every value within the shared model's choices and UTF-8
    /// byte limits, and no field of a kind this window cannot show.
    #[allow(
        dead_code,
        reason = "2026-12-28: Briefing's delivery step (#782) gates Submit on this predicate; this slice only exposes it"
    )]
    pub(crate) fn answerable(&self, cx: &App) -> bool {
        let Some(shown) = self.shown.as_ref() else {
            return false;
        };
        if shown.question.unsupported().is_some() {
            return false;
        }
        let answer = Answer::Submit {
            answers: shown.answers(cx),
        };
        shown.question.validate(&answer).is_ok()
    }

    /// The ids of the options ticked in `field`'s multi-select, in the field's
    /// option order, for a test to read what a click or key ticked.
    #[cfg(test)]
    pub(crate) fn checked_ids_for_test(&self, field: &str) -> Vec<String> {
        let Some(shown) = self.shown.as_ref() else {
            return Vec::new();
        };
        let Some(index) = shown
            .question
            .fields
            .iter()
            .position(|each| each.id == field)
        else {
            return Vec::new();
        };
        let Some(field) = shown.question.fields.get(index) else {
            return Vec::new();
        };
        let Some(draft) = shown.fields.get(index) else {
            return Vec::new();
        };
        match &field.kind {
            QuestionKind::MultiSelect { options, .. } => options
                .iter()
                .zip(&draft.checked)
                .filter(|(_, checked)| **checked)
                .map(|(option, _)| option.id.clone())
                .collect(),
            _ => Vec::new(),
        }
    }

    /// What the text or editor field `field` holds, for a test to read the
    /// answer the frame drew.
    #[cfg(test)]
    pub(crate) fn text_for_test(&self, field: &str, cx: &App) -> Option<String> {
        let shown = self.shown.as_ref()?;
        let index = shown
            .question
            .fields
            .iter()
            .position(|each| each.id == field)?;
        shown
            .fields
            .get(index)?
            .text
            .as_ref()
            .map(|text| text.text(cx))
    }

    /// The keyboard handle of the text or editor field `field`'s input, for a
    /// test to prove Tab reaches it.
    #[cfg(test)]
    pub(crate) fn focus_for_test(&self, field: &str, cx: &App) -> Option<FocusHandle> {
        let shown = self.shown.as_ref()?;
        let index = shown
            .question
            .fields
            .iter()
            .position(|each| each.id == field)?;
        match shown.fields.get(index)?.text.as_ref()? {
            TextControl::Line(input) => Some(input.read(cx).focus.clone()),
            TextControl::Area(input) => Some(input.read(cx).focus.clone()),
        }
    }

    /// Replaces the text of `field`'s input, as typing it would, for a test to
    /// reach a UTF-8 byte boundary exactly.
    #[cfg(test)]
    pub(crate) fn set_text_for_test(&mut self, field: &str, value: &str, cx: &mut App) {
        let Some(shown) = self.shown.as_mut() else {
            return;
        };
        let Some(index) = shown
            .question
            .fields
            .iter()
            .position(|each| each.id == field)
        else {
            return;
        };
        let Some(draft) = shown.fields.get_mut(index) else {
            return;
        };
        match draft.text.as_mut() {
            Some(TextControl::Line(input)) => {
                input.update(cx, |input, cx| input.set_text_at(value, value.len(), cx))
            }
            Some(TextControl::Area(input)) => {
                input.update(cx, |input, cx| input.set_text_at(value, value.len(), cx))
            }
            None => {}
        }
    }

    /// The ids of the fields the draft would answer, in the question's field
    /// order, for a test to pin that order in every state.
    #[cfg(test)]
    pub(crate) fn answered_fields_for_test(&self, cx: &App) -> Vec<String> {
        let Some(shown) = self.shown.as_ref() else {
            return Vec::new();
        };
        shown
            .answers(cx)
            .into_iter()
            .map(|answer| answer.field)
            .collect()
    }
}
