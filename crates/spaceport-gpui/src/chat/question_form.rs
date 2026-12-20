// ABOUTME: Drafts the chat's structured question answers, keyed to one request.
// ABOUTME: Tracks edits so the window can tell when a reviewed answer changes.
//! The answer a person is filling in to a structured question.
//!
//! A draft belongs to one request: the conversation epoch and the request
//! whole, its id, its words and its fields. It stays put while the connection
//! is lost or the pane is reconciled, and is never restored over a request the
//! source replaced under the same id. The chat owns drafts, not the shared
//! controls: only the chat sends [`Command::AnswerQuestion`].
//!
//! # The edits a review remembers
//!
//! A review of a draft is written down with the count of edits that draft had
//! accepted, so the write that follows cannot carry words or choices the person
//! did not read. The count is kept here, advanced on every edit the draft
//! accepts, and never computed from its answer: a change and the undo of it are
//! two edits and not none, a request the source replaced is a new draft with a
//! count of its own, and a count past its last value is [`Edits::Spent`] rather
//! than a number a later edit could hand back unchanged.
//!
//! # Checking a review
//!
//! Every draft starts at revision zero. Two drafts can therefore have the
//! same revision, even for the same question. [`Card::review`] records which
//! draft the person saw. [`Review::names`] checks that the card, request,
//! conversation epoch and revision still match. Undo counts as another edit.
//!
//! This record stays in the window. It does not authorize a send; [`reviewed`]
//! holds the one answer a person confirmed beside it, and is what a write
//! clears.
//!
//! [`Command::AnswerQuestion`]: spaceport_chat_protocol::Command::AnswerQuestion

use gpui::{
    App, AppContext as _, Entity, EntityInputHandler as _, FocusHandle, Subscription, Window,
};
use spaceport_chat_protocol::{
    Answer, AnswerError, FieldAnswer, Question, QuestionField, QuestionId, QuestionKind,
    QuestionValue,
};
use spaceport_settings::{FontConfig, Theme};
use spaceport_textfield::{
    multiline_input::{Changed as AreaChanged, MultilineInput},
    search_input::{Changed as LineChanged, SearchInput},
};
use std::{cell::Cell, rc::Rc};

use self::handoff::Live;
use self::receipts::Receipts;
use self::reviewed::{Authority, count_edit};
pub(crate) use self::reviewed::{Edits, Review};
use self::stage::Stage;
use super::identity::{Host, Incarnation, Provider, Session as ProviderSession};
use crate::i18n::fl;
use crate::notifications::safe_text;
use spaceport_backend::TerminalId;
use spaceport_chat_core::briefing_delivery::Answers;
use spaceport_chat_core::briefing_request::BriefingRequest;
use spaceport_chat_core::session::Session as ChatSession;
use spaceport_chat_protocol::ClientMessage;
use spaceport_client::session_key::ConnectionGeneration;

/// The stage one desktop draft stands in, between the form a person edits and
/// the one write its reviewed answer reaches.
pub(crate) type DraftStage = Stage<Host, TerminalId, String, Incarnation>;

/// The chat's session facts one desktop review or handoff reads in the moment,
/// from the window's own sources: the counted connection generation, the stable
/// key of host, place and provider conversation, the provider session and
/// stream epoch, the process or program holding it, and the request the
/// transcript still waits on.
pub(crate) struct Reading {
    pub(crate) generation: ConnectionGeneration,
    pub(crate) incarnation: Incarnation,
    pub(crate) key: ProviderSession,
    pub(crate) provider: Provider,
    pub(crate) request: BriefingRequest,
}

impl Reading {
    /// The session facts a review freezes, as the core holds them.
    pub(crate) fn authority(self) -> Authority<Host, TerminalId, String, Incarnation> {
        Authority {
            generation: self.generation,
            key: self.key,
            provider: self.provider,
            request: self.request,
        }
    }
}

/// One field's typed answer: a single-line input or an editor.
pub(crate) enum TextControl {
    Line(Entity<SearchInput>),
    Area(Entity<MultilineInput>),
}

impl TextControl {
    fn text(&self, cx: &App) -> String {
        match self {
            Self::Line(input) => input.read(cx).text().to_owned(),
            Self::Area(input) => input.read(cx).text().to_owned(),
        }
    }

    fn focus(&self, cx: &App) -> FocusHandle {
        match self {
            Self::Line(input) => input.read(cx).focus.clone(),
            Self::Area(input) => input.read(cx).focus.clone(),
        }
    }

    /// Whether an input method is still composing text into this field, so a
    /// key belongs to the composition rather than the form.
    pub(crate) fn is_composing(&self, cx: &App) -> bool {
        match self {
            Self::Line(input) => input.read(cx).is_composing(),
            Self::Area(input) => input.read(cx).is_composing(),
        }
    }

    /// The typed text and where the caret was, for a reconnect that kept the
    /// control alive: a kept entity already holds both.
    fn appearance(&self, font: &FontConfig, theme: &Theme, cx: &mut App) {
        match self {
            Self::Line(input) => input.update(cx, |input, cx| {
                input.set_appearance(font.clone(), theme.clone(), cx)
            }),
            Self::Area(input) => input.update(cx, |input, cx| {
                input.set_appearance(font.clone(), theme.clone(), cx)
            }),
        }
    }
}

/// One field's draft, in the order the question asks it.
pub(crate) struct FieldDraft {
    /// Kept so a typed answer reaches the draft's count; a dropped
    /// subscription would leave the field's edits uncounted.
    _changed: Option<Subscription>,
    /// Choices ticked, parallel to the field's options.
    checked: Vec<bool>,
    /// The choice arrowed to in a select or multi-select.
    cursor: usize,
    /// The choice chosen in a select.
    selected: Option<usize>,
    /// The typed answer of a text or editor field.
    text: Option<TextControl>,
}

impl FieldDraft {
    fn new(field: &QuestionField, edits: Rc<Cell<Edits>>, cx: &mut App) -> Self {
        let text = match &field.kind {
            QuestionKind::Text { .. } => {
                let input = cx.new(SearchInput::new);
                input.update(cx, |input, cx| {
                    input.set_label(&field.label, cx);
                    input.set_frameless(cx);
                });
                Some(TextControl::Line(input))
            }
            QuestionKind::Editor { .. } => {
                let input = cx.new(MultilineInput::new);
                input.update(cx, |input, cx| input.set_label(&field.label, cx));
                Some(TextControl::Area(input))
            }
            QuestionKind::Select { .. }
            | QuestionKind::MultiSelect { .. }
            | QuestionKind::Unsupported { .. } => None,
        };
        // Count each change the field reports. Deleting what was just typed
        // advances the revision again, even when the original text returns.
        let _changed = match &text {
            Some(TextControl::Line(input)) => {
                let counted = Rc::clone(&edits);
                Some(cx.subscribe(input, move |_, _: &LineChanged, _| count_edit(&counted)))
            }
            Some(TextControl::Area(input)) => {
                let counted = Rc::clone(&edits);
                Some(cx.subscribe(input, move |_, _: &AreaChanged, _| count_edit(&counted)))
            }
            None => None,
        };
        Self {
            _changed,
            checked: vec![false; field.choices().len()],
            cursor: 0,
            selected: None,
            text,
        }
    }

    /// What this field holds now, when it holds anything.
    fn value(&self, field: &QuestionField, cx: &App) -> Option<QuestionValue> {
        match &field.kind {
            QuestionKind::Select { options } => self
                .selected
                .and_then(|index| options.get(index))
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

/// Where the keyboard sits in one question's form.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Control {
    /// The field at this index.
    Field(usize),
    Submit,
    Decline,
    Cancel,
}

/// Why a draft cannot be submitted, with the field it names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CardError {
    /// A required field holds no answer yet.
    Required { empty: Empty, field: String },
    /// The shared model refused the answer.
    Invalid(AnswerError),
}

/// What a required field was left empty of, so its reason is specific.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Empty {
    Choice,
    Choices,
    Text,
}

impl CardError {
    /// The field the reason is about.
    pub(crate) fn field(&self) -> &str {
        match self {
            Self::Required { field, .. } => field,
            Self::Invalid(error) => match error {
                AnswerError::DuplicateField { field }
                | AnswerError::DuplicateOption { field, .. }
                | AnswerError::MissingField { field }
                | AnswerError::TooManyChoices { field, .. }
                | AnswerError::TextTooLong { field, .. }
                | AnswerError::UnknownField { field }
                | AnswerError::UnknownOption { field, .. }
                | AnswerError::Unsupported { field }
                | AnswerError::WrongKind { field } => field,
                AnswerError::TooManyFields => "",
            },
        }
    }

    /// What the form says beside the field, naming it as the agent wrote it.
    pub(crate) fn message(&self, question: &Question) -> String {
        let field = self.field();
        let label = question
            .field(field)
            .map(|field| safe_text(&field.label, 120))
            .unwrap_or_else(|| field.to_owned());
        match self {
            Self::Required { empty, .. } => match empty {
                Empty::Choice => fl!("chat-question-error-choice", field = label),
                Empty::Choices => fl!("chat-question-error-choices", field = label),
                Empty::Text => fl!("chat-question-error-text", field = label),
            },
            Self::Invalid(error) => match error {
                AnswerError::TooManyChoices { max, .. } => {
                    fl!("chat-question-error-too-many", field = label, max = *max)
                }
                AnswerError::TextTooLong { max, .. } => {
                    fl!("chat-question-error-too-long", field = label, max = *max)
                }
                AnswerError::Unsupported { .. } => {
                    fl!("chat-question-error-unsupported", field = label)
                }
                AnswerError::TooManyFields => fl!("chat-question-error-invalid"),
                AnswerError::DuplicateField { .. }
                | AnswerError::DuplicateOption { .. }
                | AnswerError::MissingField { .. }
                | AnswerError::UnknownField { .. }
                | AnswerError::UnknownOption { .. }
                | AnswerError::WrongKind { .. } => {
                    fl!("chat-question-error-field", field = label)
                }
            },
        }
    }
}

/// One pending question's draft, its controls, and its reason when an answer
/// cannot be sent.
pub(crate) struct Card {
    /// The control the keyboard is on, while the form holds it.
    active: Control,
    /// The edits this draft accepted, shared with the fields that report their
    /// own so one count names every change a review has to notice.
    edits: Rc<Cell<Edits>>,
    /// The conversation epoch it first appeared in, when one was known.
    epoch: Option<uuid::Uuid>,
    /// The last reason the form refused the answer.
    error: Option<CardError>,
    /// Choices and typed text, parallel to `question.fields`.
    fields: Vec<FieldDraft>,
    /// The card's handle for a control that is not a text input.
    focus: FocusHandle,
    /// The request this draft answers.
    question: Question,
    /// Submitted, waiting for the program to acknowledge it.
    sending: bool,
    /// The stage this draft stands in: editing, or the one reviewed answer it
    /// may still write.
    stage: DraftStage,
}

impl Card {
    fn new(question: &Question, epoch: Option<uuid::Uuid>, cx: &mut App) -> Self {
        let edits = Rc::new(Cell::new(Edits::Counted(0)));
        let fields = question
            .fields
            .iter()
            .map(|field| FieldDraft::new(field, Rc::clone(&edits), cx))
            .collect();
        Self {
            active: Control::Field(0),
            edits,
            epoch,
            error: None,
            fields,
            focus: cx.focus_handle(),
            question: question.clone(),
            sending: false,
            stage: DraftStage::editing(),
        }
    }

    /// Whether the pending `question` in `epoch` is this draft's request.
    /// A number alone may repeat, so the request whole must match in its own
    /// epoch: a request re-asked under the same id with other words or other
    /// fields is a replacement, and neither this draft nor the edits it
    /// accepted survive one. An unknown epoch cannot rule a draft out while a
    /// connection is lost.
    fn answers(&self, question: &Question, epoch: Option<uuid::Uuid>) -> bool {
        self.question == *question
            && match (self.epoch, epoch) {
                (Some(mine), Some(theirs)) => mine == theirs,
                _ => true,
            }
    }

    /// The card's own handle, which its element tracks, so a key pressed on
    /// one of its controls reaches the chat's key handlers.
    pub(crate) fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    /// The stage this draft stands in, holding the reviewed answer while one
    /// waits for its confirmation.
    pub(crate) fn stage(&self) -> &DraftStage {
        &self.stage
    }

    /// Records `action` on `card` as the review this draft holds, from the
    /// session facts `authority` read in the same moment.
    pub(crate) fn review_action(
        &mut self,
        action: Outcome,
        authority: Authority<Host, TerminalId, String, Incarnation>,
        cx: &App,
    ) -> Result<(), stage::Refusal> {
        let mut stage = std::mem::take(&mut self.stage);
        let outcome = stage.review(self, action, authority, cx);
        self.stage = stage;
        outcome
    }

    /// Lets the held review go when it no longer names this draft or its
    /// request's deadline has passed.
    pub(crate) fn invalidate_review(&mut self, now_ms: u64) -> bool {
        let mut stage = std::mem::take(&mut self.stage);
        let ended = stage.invalidate(self, now_ms);
        self.stage = stage;
        ended
    }

    /// Returns to editing the draft, letting go of its held review.
    pub(crate) fn edit_review(&mut self) -> bool {
        self.stage.edit()
    }

    /// Hands the held review to `session` as `reading` reads the moment, and
    /// writes down the command that carries it in `receipts`. A confirmation
    /// ends the held review whether the handoff is accepted or refused.
    pub(crate) fn confirm_review(
        &mut self,
        answers: &mut Answers,
        session: &mut ChatSession,
        receipts: &mut Receipts,
        reading: Reading,
        now_ms: u64,
        cx: &App,
    ) -> Result<ClientMessage, stage::Refusal> {
        let mut stage = std::mem::take(&mut self.stage);
        let outcome =
            self.handoff_review(&mut stage, answers, session, receipts, reading, now_ms, cx);
        let _ = stage.edit();
        self.stage = stage;
        if outcome.is_ok() {
            self.mark_sending();
        }
        outcome
    }

    /// The held review cleared against this draft and the live reading in it.
    #[allow(
        clippy::too_many_arguments,
        reason = "2026-12-16: one handoff needs the draft, the session reading, and the window's own records"
    )]
    fn handoff_review(
        &self,
        stage: &mut DraftStage,
        answers: &mut Answers,
        session: &mut ChatSession,
        receipts: &mut Receipts,
        reading: Reading,
        now_ms: u64,
        cx: &App,
    ) -> Result<ClientMessage, stage::Refusal> {
        let Some(reviewed) = stage.held() else {
            return Err(stage::Refusal::Nothing);
        };
        // The draft in hand must be the one the person reviewed before its answer
        // is read again: an edited draft, even one now invalid, is stale and not
        // a form the person should be told to correct.
        if !reviewed.names(self) {
            return Err(stage::Refusal::Review(reviewed::Refusal::Stale));
        }
        let action = reviewed.action();
        let payload = self
            .answer(action, cx)
            .map_err(|error| stage::Refusal::Review(reviewed::Refusal::Answer(error)))?;
        let Some(edit_revision) = self.edit_revision() else {
            return Err(stage::Refusal::Review(reviewed::Refusal::Unreviewed));
        };
        let live = Live {
            action,
            edit_revision,
            generation: reading.generation,
            incarnation: reading.incarnation,
            key: reading.key,
            payload: &payload,
            request: Some(reading.request),
        };
        stage.handoff(answers, session, self, live, now_ms, receipts)
    }

    /// The control holding the keyboard, even when a text input took it
    /// without the card's own handle.
    pub(crate) fn focused_control(&self, cx: &App, window: &Window) -> Option<Control> {
        self.control_focus(cx, window)
    }

    /// Gives a control the keyboard, as clicking it does.
    pub(crate) fn activate(&mut self, control: Control, window: &mut Window, cx: &mut App) {
        self.focus_control(control, window, cx);
    }

    /// Gives the keyboard to the field with this id, when the form has one.
    pub(crate) fn focus_field(&mut self, id: &str, window: &mut Window, cx: &mut App) {
        if let Some(index) = self.question.fields.iter().position(|field| field.id == id) {
            self.focus_control(Control::Field(index), window, cx);
        }
    }

    /// Whether the control can move between options.
    pub(crate) fn steppable(&self, control: Control) -> bool {
        let Control::Field(index) = control else {
            return false;
        };
        self.question.fields.get(index).is_some_and(|field| {
            matches!(
                field.kind,
                QuestionKind::Select { .. } | QuestionKind::MultiSelect { .. }
            )
        })
    }

    /// Whether the control is a multi-select whose options Space toggles.
    pub(crate) fn multi_select(&self, control: Control) -> Option<usize> {
        let Control::Field(index) = control else {
            return None;
        };
        self.question
            .fields
            .get(index)
            .filter(|field| matches!(field.kind, QuestionKind::MultiSelect { .. }))
            .map(|_| index)
    }

    /// Whether the control is a multi-line editor, where Enter writes a line.
    pub(crate) fn editor(&self, control: Control) -> bool {
        let Control::Field(index) = control else {
            return false;
        };
        self.question
            .fields
            .get(index)
            .is_some_and(|field| matches!(field.kind, QuestionKind::Editor { .. }))
    }

    /// The option the keyboard is on in a choice field.
    pub(crate) fn cursor(&self, field: usize) -> usize {
        self.fields.get(field).map_or(0, |draft| draft.cursor)
    }

    /// Whether a choice is ticked in a multi-select.
    pub(crate) fn checked(&self, field: usize, option: usize) -> bool {
        self.fields
            .get(field)
            .and_then(|draft| draft.checked.get(option))
            .copied()
            .unwrap_or(false)
    }

    /// The choice chosen in a single select.
    pub(crate) fn selected(&self, field: usize) -> Option<usize> {
        self.fields.get(field).and_then(|draft| draft.selected)
    }

    /// The typed field's input, for the view to draw.
    pub(crate) fn text(&self, field: usize) -> Option<&TextControl> {
        self.fields.get(field).and_then(|draft| draft.text.as_ref())
    }

    /// Whether the focused control's input method is composing, so its keys
    /// belong to the composition rather than the form.
    pub(crate) fn composing(&self, control: Control, cx: &App) -> bool {
        let Control::Field(field) = control else {
            return false;
        };
        self.text(field).is_some_and(|text| text.is_composing(cx))
    }

    /// Writes a line break into an editor field, as Enter does in its own
    /// field. Returns whether the field was an editor. The field reports the
    /// write as the edit it is, as it reports every other.
    pub(crate) fn insert_newline(&self, field: usize, window: &mut Window, cx: &mut App) -> bool {
        let Some(TextControl::Area(input)) = self.text(field) else {
            return false;
        };
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, "\n", window, cx)
        });
        true
    }

    /// What a text or editor field holds, as a test reads the draft.
    #[cfg(test)]
    pub(crate) fn typed(&self, field: usize, cx: &App) -> Option<String> {
        self.fields
            .get(field)
            .and_then(|draft| draft.text.as_ref())
            .map(|text| text.text(cx))
    }

    pub(crate) fn question(&self) -> &Question {
        &self.question
    }

    /// The count of edits this draft accepted, which a review of it records so
    /// the write that follows carries what the person read. `None` when the
    /// count ran out: a draft past its last revision cannot be reviewed, since
    /// no later edit could change the number a review would name.
    pub(crate) fn edit_revision(&self) -> Option<u64> {
        self.edits.get().revision()
    }

    /// Records the current draft unless its epoch is unknown or its edit
    /// counter has run out.
    pub(crate) fn review(&self) -> Option<Review> {
        Some(Review {
            card: Rc::clone(&self.edits),
            epoch: self.epoch?,
            question: self.question.clone(),
            revision: self.edit_revision()?,
        })
    }

    /// Moves the count to `edits`, so a test can reach its last value without
    /// typing two to the sixty-fourth edits into the form.
    #[cfg(test)]
    pub(crate) fn count_edits(&mut self, edits: Edits) {
        self.edits.set(edits);
    }

    pub(crate) fn active(&self) -> Control {
        self.active
    }

    pub(crate) fn error(&self) -> Option<&CardError> {
        self.error.as_ref()
    }

    pub(crate) fn sending(&self) -> bool {
        self.sending
    }

    /// Whether the question holds a field this window cannot show. Such a
    /// question is refused whole, never partly answered.
    pub(crate) fn unsupported(&self) -> bool {
        self.question.unsupported().is_some()
    }

    fn control_focus(&self, cx: &App, window: &Window) -> Option<Control> {
        if self.focus.is_focused(window) {
            return Some(self.active);
        }
        let index = self.fields.iter().position(|field| {
            field
                .text
                .as_ref()
                .is_some_and(|text| text.focus(cx).is_focused(window))
        })?;
        Some(Control::Field(index))
    }

    /// Whether any control of this card holds the keyboard.
    pub(crate) fn focused(&self, cx: &App, window: &Window) -> bool {
        self.control_focus(cx, window).is_some()
    }

    /// Gives the keyboard to a control: a text input takes it natively, and
    /// any other control takes it through the card's handle.
    fn focus_control(&mut self, control: Control, window: &mut Window, cx: &mut App) {
        self.active = control;
        let text = match control {
            Control::Field(index) => self
                .fields
                .get(index)
                .and_then(|field| field.text.as_ref())
                .map(|text| text.focus(cx)),
            Control::Submit | Control::Decline | Control::Cancel => None,
        };
        let focus = text.unwrap_or_else(|| self.focus.clone());
        window.focus(&focus, cx);
    }

    /// The controls the keyboard walks, in form order: every field, then
    /// the actions.
    fn controls(&self) -> Vec<Control> {
        let mut controls: Vec<Control> = (0..self.fields.len()).map(Control::Field).collect();
        controls.push(Control::Submit);
        controls.push(Control::Decline);
        controls.push(Control::Cancel);
        controls
    }

    /// Moves the keyboard one control forward or back from `from`, wrapping.
    pub(crate) fn advance(
        &mut self,
        from: Control,
        forward: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let controls = self.controls();
        let at = controls.iter().position(|control| *control == from);
        let next = match (at, forward) {
            (Some(at), true) => (at + 1) % controls.len(),
            (Some(0) | None, false) => controls.len() - 1,
            (Some(at), false) => at - 1,
            (None, true) => 0,
        };
        self.focus_control(controls[next], window, cx);
    }

    /// Moves between a select's choices: for a single select the choice
    /// follows the arrow, and for a multi-select the cursor does. Only the
    /// single select's arrow changes the answer, so only it is an edit.
    pub(crate) fn step(&mut self, field: usize, delta: isize) {
        let Some(QuestionField {
            kind,
            id: _,
            label: _,
            required: _,
        }) = self.question.fields.get(field)
        else {
            return;
        };
        let len = kind_length(kind);
        if len == 0 {
            return;
        }
        let chooses = matches!(kind, QuestionKind::Select { .. });
        let draft = &mut self.fields[field];
        let at = draft.cursor.min(len - 1);
        draft.cursor = (at as isize + delta).rem_euclid(len as isize) as usize;
        if chooses {
            draft.selected = Some(draft.cursor);
            count_edit(&self.edits);
        }
        let id = self.question.fields[field].id.clone();
        if self.error.as_ref().is_some_and(|error| error.field() == id) {
            self.error = None;
        }
    }

    /// Ticks or clears one choice of a multi-select, refusing a choice that
    /// would pass the field's limit.
    pub(crate) fn toggle(&mut self, field: usize, option: usize) {
        let Some(QuestionField { kind, .. }) = self.question.fields.get(field) else {
            return;
        };
        let QuestionKind::MultiSelect { options, max } = kind else {
            return;
        };
        let checked_count = self.fields[field].checked.iter().filter(|it| **it).count();
        let at_limit = max.is_some_and(|max| checked_count >= max);
        let Some(checked) = self.fields[field].checked.get_mut(option) else {
            return;
        };
        if !*checked && at_limit {
            self.error = Some(CardError::Invalid(AnswerError::TooManyChoices {
                field: self.question.fields[field].id.clone(),
                max: max.unwrap_or(0),
            }));
        } else {
            *checked = !*checked;
            // A tick the field took is an edit; the one it refused at its
            // limit changed nothing and so is not.
            count_edit(&self.edits);
            let id = &self.question.fields[field].id;
            if self.error.as_ref().is_some_and(|error| error.field() == id) {
                self.error = None;
            }
        }
        self.fields[field].cursor = option.min(options.len().saturating_sub(1));
    }

    /// Chooses one option of a single select.
    pub(crate) fn choose(&mut self, field: usize, option: usize) {
        let Some(QuestionField { kind, .. }) = self.question.fields.get(field) else {
            return;
        };
        if !matches!(kind, QuestionKind::Select { .. }) {
            return;
        }
        let options = kind_length(kind);
        if option >= options {
            return;
        }
        let draft = &mut self.fields[field];
        draft.cursor = option;
        draft.selected = Some(option);
        // A choice the field took is an edit, even one it already held: the
        // count is of what the person did to the draft, not of what differs.
        count_edit(&self.edits);
        if self
            .error
            .as_ref()
            .is_some_and(|error| error.field() == self.question.fields[field].id)
        {
            self.error = None;
        }
    }

    /// The whole answer this draft would send: submitted, declined, or
    /// cancelled. A submit is checked against the shared model first, and a
    /// question holding a field this window cannot show refuses every action.
    pub(crate) fn answer(&self, outcome: Outcome, cx: &App) -> Result<Answer, CardError> {
        if self.unsupported() {
            return Err(CardError::Invalid(AnswerError::Unsupported {
                field: self
                    .question
                    .unsupported()
                    .map(|field| field.id.clone())
                    .unwrap_or_default(),
            }));
        }
        match outcome {
            Outcome::Decline => return Ok(Answer::Decline),
            Outcome::Cancel => return Ok(Answer::Cancel),
            Outcome::Submit => {}
        }
        let answers = self.field_answers(cx)?;
        let answer = Answer::Submit { answers };
        self.question
            .validate(&answer)
            .map_err(CardError::Invalid)?;
        Ok(answer)
    }

    /// One field's answer each, leaving out an optional field left empty.
    fn field_answers(&self, cx: &App) -> Result<Vec<FieldAnswer>, CardError> {
        let mut answers = Vec::new();
        for (index, field) in self.question.fields.iter().enumerate() {
            match self.fields[index].value(field, cx) {
                Some(value) => answers.push(FieldAnswer {
                    field: field.id.clone(),
                    value,
                }),
                None if field.required => {
                    return Err(CardError::Required {
                        empty: empty_of(&field.kind),
                        field: field.id.clone(),
                    });
                }
                None => {}
            }
        }
        Ok(answers)
    }

    /// Marks the card submitted, so its actions do nothing until the
    /// question resolves.
    pub(crate) fn mark_sending(&mut self) {
        self.sending = true;
    }

    /// Clears the pending mark: the command never reached the program, or the
    /// connection it waited on ended, so the form is editable again.
    pub(crate) fn stop_sending(&mut self) {
        self.sending = false;
    }

    /// Shows why the answer did not go, clearing the pending mark.
    pub(crate) fn refuse(&mut self, error: CardError) {
        self.error = Some(error);
        self.sending = false;
    }

    /// Sets the theme and font on the typed fields.
    fn appearance(&self, font: &FontConfig, theme: &Theme, cx: &mut App) {
        for field in &self.fields {
            if let Some(text) = &field.text {
                text.appearance(font, theme, cx);
            }
        }
    }
}

/// What a form's actions ask for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Outcome {
    Submit,
    Decline,
    Cancel,
}

fn kind_length(kind: &QuestionKind) -> usize {
    match kind {
        QuestionKind::Select { options } | QuestionKind::MultiSelect { options, .. } => {
            options.len()
        }
        QuestionKind::Text { .. }
        | QuestionKind::Editor { .. }
        | QuestionKind::Unsupported { .. } => 0,
    }
}

fn empty_of(kind: &QuestionKind) -> Empty {
    match kind {
        QuestionKind::Select { .. } => Empty::Choice,
        QuestionKind::MultiSelect { .. } => Empty::Choices,
        QuestionKind::Text { .. } | QuestionKind::Editor { .. } => Empty::Text,
        QuestionKind::Unsupported { .. } => Empty::Text,
    }
}

/// Every pending question's draft, in the transcript's order.
#[derive(Default)]
pub(crate) struct Forms {
    cards: Vec<Card>,
}

impl Forms {
    pub(crate) fn cards(&self) -> &[Card] {
        &self.cards
    }

    pub(crate) fn card_mut(&mut self, index: usize) -> Option<&mut Card> {
        self.cards.get_mut(index)
    }

    pub(crate) fn card(&self, index: usize) -> Option<&Card> {
        self.cards.get(index)
    }

    /// Drops the draft of a request the program resolved. The program
    /// answered it, or another window did, so it is never sent again; a
    /// request that reuses the number starts blank.
    pub(crate) fn resolve(&mut self, question: QuestionId) -> bool {
        let before = self.cards.len();
        self.cards.retain(|card| card.question.id != question);
        self.cards.len() != before
    }

    /// Clears the pending mark after the program refused a submission, so
    /// the person can answer again.
    pub(crate) fn stop_sending(&mut self) -> bool {
        self.cards.iter_mut().fold(false, |changed, card| {
            let was = card.sending;
            card.stop_sending();
            changed || was
        })
    }

    /// The index of the card whose control holds the keyboard, when one
    /// does.
    pub(crate) fn focused_card(&self, cx: &App, window: &Window) -> Option<usize> {
        self.cards.iter().position(|card| card.focused(cx, window))
    }

    /// Keeps a draft for every pending question and drops the rest. A draft
    /// is kept across a lost connection and a reconcile; a request the source
    /// replaced under the same id, in another epoch or with other words,
    /// starts blank with a count of its own.
    pub(crate) fn sync(
        &mut self,
        questions: &[Question],
        epoch: Option<uuid::Uuid>,
        font: &FontConfig,
        theme: &Theme,
        cx: &mut App,
    ) -> bool {
        let mut changed = false;
        let before = self.cards.len();
        let mut kept = Vec::with_capacity(questions.len());
        for question in questions {
            match self
                .cards
                .iter_mut()
                .position(|card| card.answers(question, epoch))
            {
                Some(index) => kept.push(self.cards.swap_remove(index)),
                None => {
                    changed = true;
                    kept.push(Card::new(question, epoch, cx));
                }
            }
        }
        changed |= kept.len() != before;
        for card in &kept {
            card.appearance(font, theme, cx);
        }
        self.cards = kept;
        changed
    }

    /// Lets every held review whose draft or deadline ended go, and answers
    /// whether any was released.
    pub(crate) fn invalidate_reviews(&mut self, now_ms: u64) -> bool {
        let mut changed = false;
        for card in &mut self.cards {
            changed |= card.invalidate_review(now_ms);
        }
        changed
    }
}

// Hands a reviewed answer to the chat session once the window's own write
// asks for it.
pub(super) mod handoff;

// Holds the one answer a person reviewed, cleared once by the window's write.
pub(super) mod reviewed;

// The pane routes conclusions here and the result view reads them beside the
// draft they were reviewed from.
pub(super) mod receipts;

// The form stands in this stage between the draft it edits and the one write
// its answer reaches.
pub(super) mod stage;
