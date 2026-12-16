// ABOUTME: Proves a reviewed answer reaches its session once, and nothing replays it.
// ABOUTME: Checks a moved session, generation, provider, deadline or action hands nothing.
//!
//! These cases drive [`Reviewed`], [`handoff::answer`] and one synthetic chat
//! session directly, so each one holds the draft and the session it reads
//! instead of guessing from a drawn form. None of them starts an agent or opens
//! a connection: the session is greeted and snapshotted in memory, and what it
//! would write is read from its own resend list.
//!
//! Each case reads the live moment apart from the review: the review is recorded
//! in the fixture session, and the [`Live`] reading is built here and then
//! moved, so a fact that changed after the person reviewed it stands in the
//! reading alone. No case hands a review a session it was not recorded in.

use super::*;
use crate::chat::question_form::handoff::{self, Live, Refusal};
use crate::chat::question_form::reviewed::{Authority, Refusal as ReviewRefusal, Reviewed};
use crate::chat::question_form::{Card, Forms, Outcome};
use crate::chat::session::Session;
use spaceport_chat_core::briefing_confirmation::Error as ConfirmationRefusal;
use spaceport_chat_core::briefing_delivery::{Answers, Error as DeliveryRefusal, ProviderIdentity};
use spaceport_chat_core::briefing_request::BriefingRequest;
use spaceport_chat_protocol::SessionInfo;
use spaceport_client::session_key::{ConnectionGeneration, Location, Match, SessionKey};
use spaceport_settings::{Config, Theme};

/// The provider process the fixture review was made in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Incarnation(u64);

/// The provider conversation the fixture transcript names.
const CONVERSATION: &str = "c0ffee";
/// The connection generation the fixture request was read in.
const GENERATION: u64 = 4;

type Key = SessionKey<&'static str, u32, &'static str>;
type Recorded = Reviewed<&'static str, u32, &'static str, Incarnation>;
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

/// The form's one draft reviewed for `Outcome::Submit`, recorded in `facts`.
fn record(forms: &Forms, facts: Facts, cx: &mut TestAppContext) -> Recorded {
    cx.update(|cx| Reviewed::record(draft(forms, 0), Outcome::Submit, facts, cx))
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"))
}

/// The form's one draft reviewed against a request carrying `deadline`.
fn review(forms: &Forms, deadline: Option<u64>, cx: &mut TestAppContext) -> Recorded {
    record(forms, authority(deadline), cx)
}

/// The live reading of the reviewed session, naming the draft `card` and the
/// `payload` the form would send for it.
///
/// Every case starts from the reading that agrees with the review and then moves
/// the one fact it is about, so a refusal names that fact and nothing else.
fn live<'a>(
    card: &Card,
    payload: &'a Answer,
) -> Live<'a, &'static str, u32, &'static str, Incarnation> {
    let place = Location::herdr("host-1", "boot-1", "p1").expect("the fixture pane names a place");
    let key: Key =
        SessionKey::new(place, Some(CONVERSATION)).expect("the fixture key names a conversation");
    Live {
        action: Outcome::Submit,
        edit_revision: card
            .edit_revision()
            .expect("a reviewed draft names a revision"),
        generation: ConnectionGeneration::new(GENERATION),
        incarnation: Incarnation(9),
        key,
        payload,
        request: Some(request(None)),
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

#[gpui::test]
fn a_reviewed_answer_reaches_the_session_as_one_command(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();

    let message = handoff::answer(
        &mut answers,
        &mut session,
        reviewed,
        card,
        live(card, &answer),
        10,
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
        "the answer the person confirmed, for the request they read"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        Some(id),
        "the answer is in flight, by the command that carries it"
    );
    assert_eq!(
        session.resend().len(),
        1,
        "the session writes the answer once"
    );
    assert!(session.resend().is_empty(), "and never writes it again");
}

#[gpui::test]
fn an_edit_after_the_review_hands_nothing_to_the_session(cx: &mut TestAppContext) {
    let mut forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    // Another tick is an edit the review did not see, even though the answer it
    // reviewed is still one the request would take.
    draft_mut(&mut forms, 0).toggle(0, 1);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();

    let refusal = handoff::answer(
        &mut answers,
        &mut session,
        reviewed,
        card,
        live(card, &answer),
        10,
    );

    assert!(
        matches!(refusal, Err(Refusal::Reviewed(ReviewRefusal::Stale))),
        "a draft edited since the review is not the one the person read: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn a_draft_revision_the_review_never_named_hands_nothing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    // The reading reports a count of edits the review did not record, as a
    // caller whose draft moved under it would.
    let mut moved = live(card, &answer);
    moved.edit_revision += 1;

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, moved, 10);

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
                ConfirmationRefusal::Edited
            )))
        ),
        "the revision the core compares is the reading's, not the review's: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn a_request_reworded_after_the_review_hands_nothing_to_the_session(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let mut reading = live(card, &answer);
    reading.request = BriefingRequest::new(
        Question {
            message: "Pick the checks again.".into(),
            ..two_fields()
        },
        GENERATION,
        None,
    );

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 10);

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
                ConfirmationRefusal::Edited
            )))
        ),
        "the same id in other words is not the question the person read: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn another_request_in_the_reviewed_place_hands_nothing_to_the_session(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let mut reading = live(card, &answer);
    reading.request = BriefingRequest::new(
        Question {
            id: QuestionId(2),
            ..two_fields()
        },
        GENERATION,
        None,
    );

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 10);

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
                ConfirmationRefusal::Replaced
            )))
        ),
        "another id in the place of the request is a replacement: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn a_request_read_in_another_connection_hands_nothing_to_the_session(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let mut reading = live(card, &answer);
    reading.request = BriefingRequest::new(two_fields(), GENERATION + 1, None);

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 10);

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
                ConfirmationRefusal::Replaced
            )))
        ),
        "a request from another generation stands in no reading of this one: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn a_renewed_deadline_hands_nothing_to_the_session(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, Some(50), cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let mut reading = live(card, &answer);
    // The source renewed the request under the same id and words, and the person
    // reviewed it at the earlier deadline.
    reading.request = BriefingRequest::new(two_fields(), GENERATION, Some(90));

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 20);

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
                ConfirmationRefusal::Edited
            )))
        ),
        "a deadline that moved is not the one the person reviewed: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn a_request_past_its_deadline_hands_nothing_to_the_session(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, Some(10), cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let mut reading = live(card, &answer);
    reading.request = BriefingRequest::new(two_fields(), GENERATION, Some(10));

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 10);

    assert!(
        matches!(
            &refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
                ConfirmationRefusal::Expired { expires_at_ms }
            ))) if *expires_at_ms == 10
        ),
        "a request dead at its deadline takes no answer: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn another_session_reading_hands_nothing_to_the_session(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let mut reading = live(card, &answer);
    // The window now reads another pane. Nothing else moved: the provider, the
    // request and the draft are the ones the person reviewed.
    let place = Location::herdr("host-1", "boot-2", "p1").expect("the other pane names a place");
    reading.key =
        SessionKey::new(place, Some(CONVERSATION)).expect("the other key names a conversation");

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 10);

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
                ConfirmationRefusal::Session(Match::Stale)
            )))
        ),
        "another session is not the one the person reviewed: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn a_restarted_connection_hands_nothing_even_with_the_same_request(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let mut reading = live(card, &answer);
    // The link started again, and the source still asks the same request in the
    // same session, so the request reads exactly as it did. Only the generation
    // says the reading is another one.
    reading.generation = ConnectionGeneration::new(GENERATION + 1);

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 10);

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
                ConfirmationRefusal::Generation
            )))
        ),
        "a restart ends every review of the link it counted: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn a_review_of_another_provider_session_hands_nothing_to_the_session(cx: &mut TestAppContext) {
    let forms = answered(cx);
    // The review was recorded in another provider conversation than the one this
    // session names.
    let reviewed = record(
        &forms,
        Facts {
            provider: ProviderIdentity::new("beef", epoch(1), Incarnation(9))
                .expect("the other conversation names a provider session"),
            ..authority(None)
        },
        cx,
    );
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();

    let refusal = handoff::answer(
        &mut answers,
        &mut session,
        reviewed,
        card,
        live(card, &answer),
        10,
    );

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Identity(Match::Stale)))
        ),
        "the reviewed conversation is not the one the session names: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn a_provider_from_another_epoch_cannot_authorize_the_card(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut facts = authority(None);
    facts.provider = ProviderIdentity::new(CONVERSATION, epoch(2), Incarnation(9))
        .expect("the fixture conversation names a provider session");
    let result = cx.update(|cx| Reviewed::record(draft(&forms, 0), Outcome::Submit, facts, cx));
    assert_eq!(result.err(), Some(ReviewRefusal::Stale));
}

#[gpui::test]
fn a_review_from_another_stream_epoch_hands_nothing_to_the_session(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(2)), cx);
    draft_mut(&mut forms, 0).toggle(0, 0);
    // The review was recorded in another stream epoch of the same conversation.
    let reviewed = record(
        &forms,
        Facts {
            provider: ProviderIdentity::new(CONVERSATION, epoch(2), Incarnation(9))
                .expect("the fixture conversation names a provider session"),
            ..authority(None)
        },
        cx,
    );
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();

    let refusal = handoff::answer(
        &mut answers,
        &mut session,
        reviewed,
        card,
        live(card, &answer),
        10,
    );

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Epoch { .. }))
        ),
        "a review of another stream epoch names no session this one holds: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn another_provider_process_holding_the_session_hands_nothing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let mut reading = live(card, &answer);
    // The conversation outlived a restart of the agent, so another process holds
    // it now.
    reading.incarnation = Incarnation(10);

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 10);

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
                ConfirmationRefusal::Incarnation
            )))
        ),
        "a conversation a new process holds is not the one the person read: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn another_payload_for_the_same_action_hands_nothing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let changed = Answer::Submit {
        answers: Vec::new(),
    };
    let reading = live(card, &changed);
    let result = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 10);
    assert!(matches!(
        result,
        Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
            ConfirmationRefusal::Payload
        )))
    ));
    assert_eq!(answers.answering(QuestionId(1)), None);
    assert!(session.resend().is_empty());
}

#[gpui::test]
fn another_action_than_the_one_reviewed_hands_nothing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let mut reading = live(card, &answer);
    // The detail offers Decline now, while the person reviewed a Submit.
    reading.action = Outcome::Decline;

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 10);

    assert!(
        matches!(
            refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Confirmation(
                ConfirmationRefusal::Action
            )))
        ),
        "the action the core compares is the reading's, not the review's: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn a_second_answer_to_the_same_question_hands_nothing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let first = handoff::answer(
        &mut answers,
        &mut session,
        reviewed,
        card,
        live(card, &answer),
        10,
    )
    .unwrap_or_else(|refusal| panic!("the session waits on the reviewed question: {refusal:?}"));
    let ClientMessage::Command { id: first_id, .. } = first else {
        panic!("an answer is a command, not a greeting");
    };

    // The person reviews the same request again, and the session still holds the
    // answer the first review handed it.
    let again = review(&forms, None, cx);
    let refusal = handoff::answer(
        &mut answers,
        &mut session,
        again,
        card,
        live(card, &answer),
        20,
    );

    assert!(
        matches!(
            &refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Waiting { id })) if *id == first_id
        ),
        "one question takes one answer at a time: {refusal:?}"
    );
    assert_eq!(
        session.resend().len(),
        1,
        "the first answer still leaves, once"
    );
    assert!(
        session.resend().is_empty(),
        "and the second is never written"
    );
}

#[gpui::test]
fn a_request_the_program_no_longer_waits_on_hands_nothing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    // The program answered the request elsewhere, so the snapshot it sends waits
    // on nothing.
    session
        .receive(ServerMessage::Snapshot {
            cursor: cursor(1, 1),
            transcript: Box::new(transcript(Vec::new())),
        })
        .expect("a snapshot in the epoch the session reads");
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();

    let refusal = handoff::answer(
        &mut answers,
        &mut session,
        reviewed,
        card,
        live(card, &answer),
        10,
    );

    assert!(
        matches!(
            &refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Withdrawn { request }))
                if *request == QuestionId(1)
        ),
        "a request the source withdrew takes no answer: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}

#[gpui::test]
fn a_source_that_carries_no_request_now_hands_nothing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let reviewed = review(&forms, None, cx);
    let mut session = waiting();
    let mut answers = Answers::default();
    let card = draft(&forms, 0);
    let answer = lint_only();
    let mut reading = live(card, &answer);
    // The reading of the source found the request gone, while the session's
    // transcript has not caught up with it.
    reading.request = None;

    let refusal = handoff::answer(&mut answers, &mut session, reviewed, card, reading, 10);

    assert!(
        matches!(
            &refusal,
            Err(Refusal::Delivery(DeliveryRefusal::Withdrawn { request }))
                if *request == QuestionId(1)
        ),
        "a reading that carries no request withdraws it: {refusal:?}"
    );
    assert_eq!(
        answers.answering(QuestionId(1)),
        None,
        "no answer is in flight"
    );
    assert!(session.resend().is_empty(), "and nothing is written");
}
