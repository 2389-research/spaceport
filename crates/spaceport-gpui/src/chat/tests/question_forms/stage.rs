// ABOUTME: Proves a form holds one review at a time and writes it once, from the draft it was read.
// ABOUTME: Checks an edit, a replacement, a deadline and a refusal all end it without a receipt.
//!
//! These cases drive [`Stage`] beside one real draft, a synthetic chat session
//! and the window's own receipts, so every handoff goes the way the window's
//! write will. None of them starts an agent or opens a connection: the session
//! is greeted and snapshotted in memory, and what it would write is read from
//! its own resend list.

use super::*;
use crate::chat::question_form::handoff::{self, Live};
use crate::chat::question_form::receipts::Receipts;
use crate::chat::question_form::reviewed::{Authority, Refusal as ReviewRefusal};
use crate::chat::question_form::stage::{Refusal, Stage};
use crate::chat::question_form::{Card, CardError, Empty, Forms, Outcome};
use crate::chat::session::{Delivery, Session};
use spaceport_chat_core::briefing_confirmation::Error as ConfirmationRefusal;
use spaceport_chat_core::briefing_delivery::{Answers, Error as DeliveryRefusal, ProviderIdentity};
use spaceport_chat_core::briefing_request::BriefingRequest;
use spaceport_chat_protocol::SessionInfo;
use spaceport_client::session_key::{ConnectionGeneration, Location, SessionKey};
use spaceport_settings::{Config, Theme};

/// The provider process the fixture review was made in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Incarnation(u64);

/// The provider conversation the fixture transcript names.
const CONVERSATION: &str = "c0ffee";
/// The connection generation the fixture request was read in.
const GENERATION: u64 = 4;

type Key = SessionKey<&'static str, u32, &'static str>;
type Fixture = Stage<&'static str, u32, &'static str, Incarnation>;
type Facts = Authority<&'static str, u32, &'static str, Incarnation>;

/// Syncs `questions` into `forms` in `epoch`, as the chat does for the pending
/// requests a snapshot lists.
fn sync(
    forms: &mut Forms,
    questions: &[Question],
    epoch: Option<uuid::Uuid>,
    cx: &mut TestAppContext,
) {
    let font = Config::default().ui;
    let theme = Theme::default();
    cx.update(|cx| forms.sync(questions, epoch, &font, &theme, cx));
}

/// The form's `index`th draft, panicking when it holds fewer.
fn draft(forms: &Forms, index: usize) -> &Card {
    forms
        .card(index)
        .unwrap_or_else(|| panic!("the form holds no draft {index}"))
}

/// The form's `index`th draft, for an edit.
fn draft_mut(forms: &mut Forms, index: usize) -> &mut Card {
    forms
        .card_mut(index)
        .unwrap_or_else(|| panic!("the form holds no draft {index}"))
}

/// A form whose one draft answers the fixture request with its first choice.
fn answered(cx: &mut TestAppContext) -> Forms {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    draft_mut(&mut forms, 0).toggle(0, 0);
    forms
}

/// The answer of the one field the fixture request requires, ticked with its
/// first choice.
fn lint_only() -> Answer {
    Answer::Submit {
        answers: vec![FieldAnswer {
            field: "checks".into(),
            value: QuestionValue::Choices {
                ids: vec!["lint".into()],
            },
        }],
    }
}

/// The request the fixture review was made of, read in [`GENERATION`], with
/// `deadline` as its deadline.
fn request(deadline: Option<u64>) -> BriefingRequest {
    BriefingRequest::new(two_fields(), GENERATION, deadline).expect("the fixture request fits")
}

/// The session facts a review is recorded in: the pane `host-1`/`boot-1`/`p1`
/// in [`CONVERSATION`], read in [`GENERATION`], held by
/// [`Incarnation(9)`](Incarnation), waiting on the request with `deadline`.
fn authority(deadline: Option<u64>) -> Facts {
    let place = Location::herdr("host-1", "boot-1", "p1").expect("the fixture pane names a place");
    let key: Key =
        SessionKey::new(place, Some(CONVERSATION)).expect("the fixture key names a conversation");
    Facts {
        generation: ConnectionGeneration::new(GENERATION),
        key,
        provider: ProviderIdentity::new(CONVERSATION, epoch(1), Incarnation(9))
            .expect("the fixture conversation names a provider session"),
        request: request(deadline),
    }
}

/// The caller's reading of the moment, naming the draft `card` and the
/// `payload` the form would send for `action`.
///
/// Every case starts from the reading that agrees with the review, so only the
/// fact a case is about is moved afterwards.
fn live<'a>(
    card: &Card,
    action: Outcome,
    payload: &'a Answer,
    deadline: Option<u64>,
) -> Live<'a, &'static str, u32, &'static str, Incarnation> {
    let place = Location::herdr("host-1", "boot-1", "p1").expect("the fixture pane names a place");
    let key: Key =
        SessionKey::new(place, Some(CONVERSATION)).expect("the fixture key names a conversation");
    Live {
        action,
        edit_revision: card
            .edit_revision()
            .expect("a reviewed draft names a revision"),
        generation: ConnectionGeneration::new(GENERATION),
        incarnation: Incarnation(9),
        key,
        payload,
        request: Some(request(deadline)),
    }
}

/// The fixture transcript: the conversation, and the requests it waits on.
fn transcript(questions: Vec<Question>) -> Transcript {
    let mut transcript = Transcript::new("Claude");
    transcript.questions = questions;
    transcript.session = Some(SessionInfo {
        cwd: None,
        id: CONVERSATION.into(),
        title: None,
    });
    transcript
}

/// The session a chat reads after attaching to a program that asks the fixture
/// request in the epoch the review names.
fn waiting() -> Session {
    let mut session = Session::default();
    session.begin();
    session
        .receive(welcome())
        .expect("a welcome of the version this client reads");
    session
        .receive(ServerMessage::Snapshot {
            cursor: cursor(1, 0),
            transcript: Box::new(transcript(vec![two_fields()])),
        })
        .expect("a snapshot at the start of an epoch");
    session
}

/// The window's own pieces of one reviewed write: the answers in flight, the
/// receipts it keeps, and the session they reach.
struct Writes {
    answers: Answers,
    receipts: Receipts,
    session: Session,
}

impl Writes {
    fn new() -> Self {
        Self {
            answers: Answers::default(),
            receipts: Receipts::default(),
            session: waiting(),
        }
    }
}

/// Hands the form's one draft to the window's own session through `stage`.
fn hand(
    stage: &mut Fixture,
    forms: &Forms,
    writes: &mut Writes,
    action: Outcome,
    payload: &Answer,
    deadline: Option<u64>,
) -> Result<ClientMessage, Refusal> {
    let card = draft(forms, 0);
    stage.handoff(
        &mut writes.answers,
        &mut writes.session,
        card,
        live(card, action, payload, deadline),
        10,
        &mut writes.receipts,
    )
}

/// Takes what the session concluded and applies it, as the window's own drain
/// does after every poll it applies.
fn drain(writes: &mut Writes) {
    let Writes {
        answers,
        receipts,
        session,
    } = writes;
    let concluded = session.take_concluded();
    assert!(
        receipts.apply(answers, concluded).is_empty(),
        "an answer this window handed over claims every conclusion"
    );
}

#[gpui::test]
fn a_reviewed_answer_reaches_the_session_with_the_stamp_it_was_read_from(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut stage = Fixture::default();
    let mut writes = Writes::new();
    let card = draft(&forms, 0);
    cx.update(|cx| stage.review(card, Outcome::Submit, authority(None), cx))
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"));

    let message = hand(
        &mut stage,
        &forms,
        &mut writes,
        Outcome::Submit,
        &lint_only(),
        None,
    )
    .unwrap_or_else(|refusal| panic!("the session waits on the reviewed question: {refusal:?}"));
    let ClientMessage::Command { command, id } = message else {
        panic!("an answer is a command, not a greeting");
    };
    assert_eq!(
        command,
        Command::AnswerQuestion {
            answer: lint_only(),
            question: QuestionId(1),
        },
        "the answer the person reviewed, for the request they read"
    );
    assert_eq!(
        writes.session.resend().len(),
        1,
        "the session writes the answer once"
    );
    assert!(stage.held().is_none(), "handing the review over spends it");

    assert!(
        writes
            .session
            .receive(ServerMessage::Ack { id, rejected: None })
            .is_ok(),
        "an acknowledgement is a protocol message"
    );
    drain(&mut writes);
    let card = draft(&forms, 0);
    let receipt = writes
        .receipts
        .receipt(card)
        .expect("the program took the answer this draft carried");
    assert_eq!(receipt.command(), id, "the command the session correlated");
    assert_eq!(receipt.delivery(), Delivery::Accepted);
    assert!(
        receipt.clears(card),
        "the receipt names the draft the person reviewed, so it spends it"
    );
}

#[gpui::test]
fn a_second_activation_reviews_nothing_while_one_is_held(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut stage = Fixture::default();
    let mut writes = Writes::new();
    let card = draft(&forms, 0);
    cx.update(|cx| stage.review(card, Outcome::Decline, authority(None), cx))
        .unwrap_or_else(|refusal| panic!("a decline carries no field: {refusal:?}"));

    // A second activation, as a second click before the answer leaves, reviews
    // nothing: the review the person took first is the one the stage holds.
    assert!(
        matches!(
            cx.update(|cx| stage.review(card, Outcome::Submit, authority(None), cx)),
            Err(Refusal::AlreadyReviewed)
        ),
        "a held review is not replaced by a second activation"
    );
    assert!(stage.held().is_some(), "the first review is still held");

    let message = hand(
        &mut stage,
        &forms,
        &mut writes,
        Outcome::Decline,
        &Answer::Decline,
        None,
    )
    .unwrap_or_else(|refusal| panic!("the session waits on the reviewed question: {refusal:?}"));
    let ClientMessage::Command { command, .. } = message else {
        panic!("an answer is a command, not a greeting");
    };
    assert_eq!(
        command,
        Command::AnswerQuestion {
            answer: Answer::Decline,
            question: QuestionId(1),
        },
        "the answer the person took, and not the one they did not"
    );
}

#[gpui::test]
fn a_second_activation_after_the_handoff_writes_nothing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut stage = Fixture::default();
    let mut writes = Writes::new();
    let card = draft(&forms, 0);
    cx.update(|cx| stage.review(card, Outcome::Submit, authority(None), cx))
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"));
    hand(
        &mut stage,
        &forms,
        &mut writes,
        Outcome::Submit,
        &lint_only(),
        None,
    )
    .unwrap_or_else(|refusal| panic!("the session waits on the reviewed question: {refusal:?}"));
    assert_eq!(writes.session.resend().len(), 1, "the answer is written");

    // The form is still drawn and the person activates it again while the first
    // answer is on its way: one question takes one answer at a time, so the
    // second handoff hands nothing over and keeps no receipt.
    cx.update(|cx| stage.review(card, Outcome::Submit, authority(None), cx))
        .unwrap_or_else(|refusal| panic!("the draft is unchanged: {refusal:?}"));
    let refusal = hand(
        &mut stage,
        &forms,
        &mut writes,
        Outcome::Submit,
        &lint_only(),
        None,
    );
    assert!(
        matches!(
            refusal,
            Err(Refusal::Handoff(handoff::Refusal::Delivery(
                DeliveryRefusal::Waiting { .. }
            )))
        ),
        "the answer already on its way stands: {refusal:?}"
    );
    assert!(stage.held().is_none(), "the refused handoff spends it");
    assert!(
        writes.session.resend().is_empty(),
        "nothing more is written"
    );
    assert!(
        writes.receipts.receipt(draft(&forms, 0)).is_none(),
        "an answer that was never handed over keeps no receipt"
    );
}

#[gpui::test]
fn an_edit_invalidates_the_held_review(cx: &mut TestAppContext) {
    let mut forms = answered(cx);
    let mut stage = Fixture::default();
    let card = draft(&forms, 0);
    cx.update(|cx| stage.review(card, Outcome::Submit, authority(None), cx))
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"));

    assert!(
        !stage.invalidate(card, 10),
        "the draft in hand is the one the review names"
    );
    assert!(stage.held().is_some(), "so the review stays held");

    draft_mut(&mut forms, 0).toggle(0, 1);
    assert!(
        stage.invalidate(draft(&forms, 0), 10),
        "another tick is an edit the review did not see"
    );
    assert!(stage.held().is_none(), "the review was let go");

    // Letting it go wrote nothing: the form is editable again and there is no
    // answer to hand over.
    let mut writes = Writes::new();
    assert!(
        matches!(
            hand(
                &mut stage,
                &forms,
                &mut writes,
                Outcome::Submit,
                &lint_only(),
                None
            ),
            Err(Refusal::Nothing)
        ),
        "an invalidated review hands nothing over"
    );
    assert!(writes.session.resend().is_empty());
}

#[gpui::test]
fn a_replaced_request_invalidates_the_held_review(cx: &mut TestAppContext) {
    let mut forms = answered(cx);
    let mut stage = Fixture::default();
    cx.update(|cx| stage.review(draft(&forms, 0), Outcome::Decline, authority(None), cx))
        .unwrap_or_else(|refusal| panic!("a decline carries no field: {refusal:?}"));

    // The source re-asks under the same id with other words, so the draft in
    // hand asks a request the person never reviewed.
    let mut reworded = two_fields();
    reworded.message = "Pick the checks only.".into();
    sync(
        &mut forms,
        std::slice::from_ref(&reworded),
        Some(epoch(1)),
        cx,
    );
    assert!(
        stage.invalidate(draft(&forms, 0), 10),
        "another question under the same id ends the review"
    );
    assert!(stage.held().is_none());
}

#[gpui::test]
fn a_deadline_invalidates_the_held_review(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut stage = Fixture::default();
    let card = draft(&forms, 0);
    cx.update(|cx| stage.review(card, Outcome::Submit, authority(Some(20)), cx))
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"));

    assert!(
        !stage.invalidate(card, 19),
        "the request is alive until its deadline"
    );
    assert!(stage.held().is_some());
    assert!(
        stage.invalidate(card, 20),
        "the deadline itself ends the review"
    );
    assert!(stage.held().is_none());
}

#[gpui::test]
fn back_to_editing_releases_the_review(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut stage = Fixture::default();
    let card = draft(&forms, 0);
    cx.update(|cx| stage.review(card, Outcome::Submit, authority(None), cx))
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"));

    assert!(stage.edit(), "the person left the review");
    assert!(stage.held().is_none(), "and it was released");
    assert!(!stage.edit(), "there is no review left to release");

    // The draft is untouched, so the person reviews the form they left.
    assert!(
        cx.update(|cx| stage.review(card, Outcome::Submit, authority(None), cx))
            .is_ok(),
        "leaving the review spent no draft"
    );
}

#[gpui::test]
fn a_refused_handoff_spends_the_review_and_keeps_no_receipt(cx: &mut TestAppContext) {
    let mut forms = answered(cx);
    let mut stage = Fixture::default();
    let mut writes = Writes::new();
    cx.update(|cx| stage.review(draft(&forms, 0), Outcome::Submit, authority(None), cx))
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"));

    // The draft is edited after the review, so the answer the stage holds is not
    // the one the form in hand would send.
    draft_mut(&mut forms, 0).toggle(0, 1);
    let refusal = hand(
        &mut stage,
        &forms,
        &mut writes,
        Outcome::Submit,
        &lint_only(),
        None,
    );
    assert!(
        matches!(
            refusal,
            Err(Refusal::Handoff(handoff::Refusal::Reviewed(
                ReviewRefusal::Stale
            )))
        ),
        "a draft edited since the review is not the one the person read: {refusal:?}"
    );
    assert!(stage.held().is_none(), "a refusal spends the review");
    assert_eq!(
        writes.answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(writes.session.resend().is_empty(), "and nothing is written");
    assert!(
        writes.receipts.receipt(draft(&forms, 0)).is_none(),
        "and no receipt is kept"
    );
    assert!(
        matches!(
            hand(
                &mut stage,
                &forms,
                &mut writes,
                Outcome::Submit,
                &lint_only(),
                None
            ),
            Err(Refusal::Nothing)
        ),
        "a review is handed over once"
    );
}

#[gpui::test]
fn a_reading_the_review_never_named_ends_it_without_a_receipt(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut stage = Fixture::default();
    let mut writes = Writes::new();
    let card = draft(&forms, 0);
    cx.update(|cx| stage.review(card, Outcome::Submit, authority(None), cx))
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"));

    // The caller reads a count of edits the review did not record, as a caller
    // whose draft moved under it would. The live facts are its own and the stage
    // supplies none of them.
    let answer = lint_only();
    let mut reading = live(card, Outcome::Submit, &answer, None);
    reading.edit_revision += 1;
    let refusal = stage.handoff(
        &mut writes.answers,
        &mut writes.session,
        card,
        reading,
        10,
        &mut writes.receipts,
    );
    assert!(
        matches!(
            refusal,
            Err(Refusal::Handoff(handoff::Refusal::Delivery(
                DeliveryRefusal::Confirmation(ConfirmationRefusal::Edited)
            )))
        ),
        "the revision the core compares is the reading's, not the review's: {refusal:?}"
    );
    assert!(stage.held().is_none(), "the refused handoff spends it");
    assert_eq!(writes.answers.answering(QuestionId(1)), None);
    assert!(writes.session.resend().is_empty());
    assert!(
        writes.receipts.receipt(draft(&forms, 0)).is_none(),
        "and no receipt is kept"
    );
}

#[gpui::test]
fn a_submit_the_model_refuses_holds_no_review(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let mut stage = Fixture::default();

    // The required field holds no choice, so the shared model refuses the
    // submission: nothing is reviewed, and the form is the one that says why.
    assert!(
        matches!(
            cx.update(|cx| stage.review(draft(&forms, 0), Outcome::Submit, authority(None), cx)),
            Err(Refusal::Review(ReviewRefusal::Answer(
                CardError::Required {
                    empty: Empty::Choices,
                    ..
                }
            )))
        ),
        "a refused answer is not a reviewed one"
    );
    assert!(
        stage.held().is_none(),
        "the form is editable, holding no review"
    );
}
