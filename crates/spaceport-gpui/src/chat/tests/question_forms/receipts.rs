// ABOUTME: Proves every outcome an answer settles stays bound to its own draft.
// ABOUTME: Checks a reused id and an edited draft clear nothing, and uncertainty stays uncertain.
//!
//! These cases drive [`Receipts`] beside a synthetic chat session and one real
//! draft, so every outcome comes from the session's own conclusion rather than
//! a guessed one. None of them starts an agent or opens a connection: the
//! session is greeted and snapshotted in memory, and what it writes is read
//! from its own resend list. The fixtures building that session, the draft and
//! the handoff are shared with the delivery result's own tests, which draw what
//! each conclusion says.

use super::*;
use crate::chat::question_form::handoff::{self, Live};
use crate::chat::question_form::receipts::{MAX_RECEIPTS, Receipts};
use crate::chat::question_form::reviewed::{Authority, Reviewed};
use crate::chat::question_form::{Card, Forms, Outcome};
use crate::chat::session::{Delivery, Session};
use spaceport_chat_core::briefing_delivery::{Answers, ProviderIdentity};
use spaceport_chat_core::briefing_request::BriefingRequest;
use spaceport_chat_protocol::{CommandId, SessionInfo};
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
pub(super) fn draft(forms: &Forms, index: usize) -> &Card {
    forms
        .card(index)
        .unwrap_or_else(|| panic!("the form holds no draft {index}"))
}

/// The form's `index`th draft, for an edit.
pub(super) fn draft_mut(forms: &mut Forms, index: usize) -> &mut Card {
    forms
        .card_mut(index)
        .unwrap_or_else(|| panic!("the form holds no draft {index}"))
}

/// A form whose one draft answers the fixture request with its first choice.
pub(super) fn answered(cx: &mut TestAppContext) -> Forms {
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

/// The request the fixture review was made of, read in [`GENERATION`], with no
/// deadline.
fn request() -> BriefingRequest {
    BriefingRequest::new(two_fields(), GENERATION, None).expect("the fixture request fits")
}

/// The session facts a review is recorded in: the pane `host-1`/`boot-1`/`p1`
/// in [`CONVERSATION`], read in [`GENERATION`], held by
/// [`Incarnation(9)`](Incarnation), waiting on the fixture request.
fn authority() -> Facts {
    let place = Location::herdr("host-1", "boot-1", "p1").expect("the fixture pane names a place");
    let key: Key =
        SessionKey::new(place, Some(CONVERSATION)).expect("the fixture key names a conversation");
    Facts {
        generation: ConnectionGeneration::new(GENERATION),
        key,
        provider: ProviderIdentity::new(CONVERSATION, epoch(1), Incarnation(9))
            .expect("the fixture conversation names a provider session"),
        request: request(),
    }
}

/// The form's one draft reviewed for `Outcome::Submit`, recorded in `facts`.
fn record(forms: &Forms, facts: Facts, cx: &mut TestAppContext) -> Recorded {
    cx.update(|cx| Reviewed::record(draft(forms, 0), Outcome::Submit, facts, cx))
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"))
}

/// The live reading of the reviewed session, naming the draft `card` and the
/// `payload` the form would send for it.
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
        request: Some(request()),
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
pub(super) fn waiting() -> Session {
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

/// Hands the ticked draft to `session` as a reviewed answer, writes down the
/// draft the person reviewed and answers with the command that carries it.
///
/// The stamp is taken before the review is handed over, because handing it over
/// spends it: the window records which draft a command answers as it writes the
/// command, not afterwards.
pub(super) fn hand(
    forms: &Forms,
    receipts: &mut Receipts,
    answers: &mut Answers,
    session: &mut Session,
    cx: &mut TestAppContext,
) -> CommandId {
    let reviewed = record(forms, authority(), cx);
    let stamp = reviewed.stamp();
    let card = draft(forms, 0);
    let answer = lint_only();
    let message = handoff::answer(answers, session, reviewed, card, live(card, &answer), 10)
        .unwrap_or_else(|refusal| {
            panic!("the session waits on the reviewed question: {refusal:?}")
        });
    let command = command_id(&message);
    receipts.handed(command, stamp);
    command
}

/// The message the session handed back, identified by the command it was
/// correlated with.
fn command_id(message: &ClientMessage) -> CommandId {
    match message {
        ClientMessage::Command { id, .. } => *id,
        ClientMessage::Hello { .. } => panic!("an answer is a command"),
    }
}

/// Takes what the session concluded and applies it, as the window's own drain
/// does after every poll it applies.
pub(super) fn drain(receipts: &mut Receipts, answers: &mut Answers, session: &mut Session) {
    let concluded = session.take_concluded();
    assert!(receipts.apply(answers, concluded).is_empty());
}

#[gpui::test]
fn an_answer_the_program_took_is_kept_against_the_draft_it_came_from(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut receipts = Receipts::default();
    let mut answers = Answers::default();
    let mut session = waiting();
    let command = hand(&forms, &mut receipts, &mut answers, &mut session, cx);
    assert_eq!(
        session.resend().len(),
        1,
        "the session writes the answer once"
    );
    assert!(
        session
            .receive(ServerMessage::Ack {
                id: command,
                rejected: None,
            })
            .is_ok(),
        "an acknowledgement is a protocol message"
    );
    drain(&mut receipts, &mut answers, &mut session);

    let card = draft(&forms, 0);
    let receipt = receipts
        .receipt(card)
        .expect("the program took the answer this draft carried");
    assert_eq!(receipt.command(), command);
    assert_eq!(receipt.delivery(), Delivery::Accepted);
    assert!(
        receipt.names(card),
        "the receipt names the draft it came from"
    );
    assert!(
        receipt.clears(card),
        "the draft whose answer the program took is spent"
    );
}

#[gpui::test]
fn an_answer_no_writer_took_is_kept_unsent_and_clears_nothing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut receipts = Receipts::default();
    let mut answers = Answers::default();
    let mut session = waiting();
    let command = hand(&forms, &mut receipts, &mut answers, &mut session, cx);
    // The connection ended before a writer took the write, so the answer never
    // left and nothing was or will be sent in its place.
    session.lost(&spaceport_chat_core::Error::Closed);
    drain(&mut receipts, &mut answers, &mut session);

    let card = draft(&forms, 0);
    let receipt = receipts
        .receipt(card)
        .expect("the answer settled as one no writer took");
    assert_eq!(receipt.command(), command);
    assert_eq!(
        receipt.delivery(),
        Delivery::NotSent,
        "an answer no writer took is unsent, never one that may have run"
    );
    assert!(
        !receipt.clears(card),
        "an answer that never left leaves the draft with the person"
    );
}

#[gpui::test]
fn an_answer_a_writer_took_may_have_run_and_is_kept_uncertain(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut receipts = Receipts::default();
    let mut answers = Answers::default();
    let mut session = waiting();
    let command = hand(&forms, &mut receipts, &mut answers, &mut session, cx);
    assert_eq!(session.resend().len(), 1, "the answer is written once");
    // No acknowledgement reported it before the connection ended, so the write
    // may have reached the program and nothing proves either way.
    session.lost(&spaceport_chat_core::Error::Closed);
    drain(&mut receipts, &mut answers, &mut session);

    let card = draft(&forms, 0);
    let receipt = receipts
        .receipt(card)
        .expect("the answer a writer took settled uncertain");
    assert_eq!(receipt.command(), command);
    assert_eq!(
        receipt.delivery(),
        Delivery::Uncertain,
        "nothing proves the program received it"
    );
    assert!(
        !receipt.clears(card),
        "an answer that may have run is not one the program took"
    );
    assert!(
        session.resend().is_empty(),
        "the connection that comes back writes nothing"
    );
}

#[gpui::test]
fn a_conclusion_for_a_command_this_window_never_handed_over_keeps_nothing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut receipts = Receipts::default();
    let mut answers = Answers::default();
    // Another surface's command, such as a prompt, concludes while this window
    // has handed over no answer at all.
    let prompts = vec![
        (CommandId::random(), Delivery::Accepted),
        (CommandId::random(), Delivery::Uncertain),
    ];
    assert_eq!(receipts.apply(&mut answers, prompts.clone()), prompts);
    assert_eq!(
        receipts.len(),
        0,
        "a command this window never handed over keeps no outcome"
    );
    assert!(
        receipts.receipt(draft(&forms, 0)).is_none(),
        "and the draft in hand is told nothing of it"
    );
}

#[gpui::test]
fn an_outcome_is_kept_once_and_a_later_conclusion_keeps_none(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut receipts = Receipts::default();
    let mut answers = Answers::default();
    let mut session = waiting();
    let command = hand(&forms, &mut receipts, &mut answers, &mut session, cx);
    assert!(
        session
            .receive(ServerMessage::Ack {
                id: command,
                rejected: None,
            })
            .is_ok(),
        "an acknowledgement is a protocol message"
    );
    drain(&mut receipts, &mut answers, &mut session);
    // A late conclusion for a command that already settled, as an
    // acknowledgement arriving after the connection came back would be.
    for delivery in [Delivery::Uncertain, Delivery::Accepted] {
        let late = vec![(command, delivery)];
        assert_eq!(receipts.apply(&mut answers, late.clone()), late);
    }

    let card = draft(&forms, 0);
    assert_eq!(receipts.len(), 1, "a command settles once");
    assert_eq!(
        receipts.receipt(card).map(|receipt| receipt.delivery()),
        Some(Delivery::Accepted),
        "the outcome kept is the one the session first concluded"
    );
}

#[gpui::test]
fn a_receipt_clears_no_draft_asked_again_under_the_same_id(cx: &mut TestAppContext) {
    let mut forms = answered(cx);
    let mut receipts = Receipts::default();
    let mut answers = Answers::default();
    let mut session = waiting();
    let command = hand(&forms, &mut receipts, &mut answers, &mut session, cx);
    assert!(
        session
            .receive(ServerMessage::Ack {
                id: command,
                rejected: None,
            })
            .is_ok(),
        "an acknowledgement is a protocol message"
    );
    drain(&mut receipts, &mut answers, &mut session);
    assert!(receipts.receipt(draft(&forms, 0)).is_some());
    // The program answered that request and asks it again under the same id, in
    // the same epoch and the same words, so the form holds another draft.
    assert!(
        forms.resolve(QuestionId(1)),
        "the program resolved the request this draft answered"
    );
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);

    let newer = draft(&forms, 0);
    assert_eq!(
        newer.question().id,
        QuestionId(1),
        "the newer request reuses the id the answer settled under"
    );
    assert!(
        receipts.receipt(newer).is_none(),
        "the answer behind that id was reviewed from another draft"
    );
    assert_eq!(
        receipts.len(),
        1,
        "the older outcome is still kept, and reaches no draft"
    );
}

#[gpui::test]
fn a_receipt_clears_no_draft_edited_after_the_review(cx: &mut TestAppContext) {
    let mut forms = answered(cx);
    let mut receipts = Receipts::default();
    let mut answers = Answers::default();
    let mut session = waiting();
    let command = hand(&forms, &mut receipts, &mut answers, &mut session, cx);
    assert!(
        session
            .receive(ServerMessage::Ack {
                id: command,
                rejected: None,
            })
            .is_ok(),
        "an acknowledgement is a protocol message"
    );
    drain(&mut receipts, &mut answers, &mut session);
    let receipt = receipts
        .receipt(draft(&forms, 0))
        .expect("the program took the answer this draft carried");
    assert_eq!(receipt.delivery(), Delivery::Accepted);
    // Another tick is an edit the review did not see, so the draft in hand is no
    // longer the one the person confirmed.
    draft_mut(&mut forms, 0).toggle(0, 1);

    let card = draft(&forms, 0);
    assert!(
        !receipt.clears(card),
        "the draft in hand is not the one the answer was reviewed from"
    );
    assert_eq!(receipt.command(), command);
    assert!(
        receipts.receipt(card).is_none(),
        "no outcome is reported for a draft edited past its review"
    );
}

#[gpui::test]
fn only_the_newest_outcomes_are_kept_past_the_bound(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let mut receipts = Receipts::default();
    let mut answers = Answers::default();
    let mut session = waiting();
    let mut commands = Vec::new();
    // A person answers, the connection ends before a writer takes the answer,
    // and the chat comes back to the program that still asks: one more outcome
    // than the record keeps.
    for _ in 0..MAX_RECEIPTS + 1 {
        let command = hand(&forms, &mut receipts, &mut answers, &mut session, cx);
        session.lost(&spaceport_chat_core::Error::Closed);
        drain(&mut receipts, &mut answers, &mut session);
        commands.push(command);
        session = waiting();
    }

    let card = draft(&forms, 0);
    assert_eq!(receipts.len(), MAX_RECEIPTS, "the record keeps its bound");
    assert_eq!(
        receipts.receipt(card).map(|receipt| receipt.command()),
        commands.last().copied(),
        "the newest outcome is the one that stands for the draft"
    );
    assert_ne!(
        commands.last().copied(),
        Some(commands[0]),
        "each review is another command"
    );
}
