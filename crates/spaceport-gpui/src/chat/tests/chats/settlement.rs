// ABOUTME: Exercises which owner a session's conclusion settles, and once.
// ABOUTME: Covers a handed answer beside a prompt, the draft it names, and what
// ABOUTME: a returning chat keeps.
//!
//! A conclusion belongs to the owner that made it: an answer this chat handed
//! to its session, or the payload the outbox kept for a prompt. These cases
//! read both from one drain, read the outcome an answer keeps against the draft
//! it was reviewed from rather than a draft asked again under the same id, and
//! read what a chat that comes back to the window keeps of the session it left —
//! which is nothing, because a command id is the session's own.

use super::*;
use crate::chat::question_form::{Outcome, Review};
use crate::chat::session::{Delivery, Session};
use gpui::TestAppContext;
use spaceport_chat_core::{
    briefing_confirmation::Confirmation,
    briefing_delivery::{ProviderIdentity, Target as Reading},
    briefing_request::BriefingRequest,
};
use spaceport_chat_protocol::{
    Answer, CommandId, FieldAnswer, Question, QuestionField, QuestionId, QuestionKind,
    QuestionOption, QuestionValue, Rejection, SessionInfo,
};
use spaceport_client::session_key::{ConnectionGeneration, Location, SessionKey};
use spaceport_settings::{Config, Theme};

/// The provider process a review was made in, which no case reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Incarnation(u64);

/// The one action a review of a question confirms, which no case reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Answer,
}

const ACTION: Action = Action::Answer;
const INCARNATION: Incarnation = Incarnation(9);
/// The provider conversation the fixture transcript names.
const CONVERSATION: &str = "c0ffee";
/// The draft revision the fixture review was made at.
const REVISION: u64 = 3;

type Key = SessionKey<&'static str, u32, &'static str>;
type Provider = ProviderIdentity<Incarnation>;
type Held = Confirmation<&'static str, u32, &'static str, Provider, Action, Answer>;

/// The connection generation the fixture request was read in.
fn generation() -> ConnectionGeneration {
    ConnectionGeneration::new(4)
}

/// The review's reading of the provider conversation: the epoch the fixture
/// snapshot opens in, and the fixture process.
fn identity() -> Provider {
    ProviderIdentity::new(CONVERSATION, epoch(1), INCARNATION)
        .expect("the fixture conversation names a provider session")
}

/// The key of the fixture conversation: pane `p1` of boot `boot-1` on
/// `host-1`, holding [`CONVERSATION`].
fn session_key() -> Key {
    let place = Location::herdr("host-1", "boot-1", "p1").expect("the fixture pane names a place");
    SessionKey::new(place, Some(CONVERSATION)).expect("the fixture key names a conversation")
}

/// One required choice, as the program asks it.
fn survey() -> Question {
    Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "scope".into(),
            kind: QuestionKind::Select {
                options: vec![
                    QuestionOption {
                        description: None,
                        id: "painter".into(),
                        label: "The painter".into(),
                    },
                    QuestionOption {
                        description: None,
                        id: "parser".into(),
                        label: "The parser".into(),
                    },
                ],
            },
            label: "Which scope?".into(),
            required: true,
        }],
        id: QuestionId(7),
        message: "Fixture survey".into(),
    }
}

/// The fixture survey answered with the option it offers first.
fn answered() -> Answer {
    Answer::Submit {
        answers: vec![FieldAnswer {
            field: "scope".into(),
            value: QuestionValue::Choice {
                id: "painter".into(),
            },
        }],
    }
}

/// The request the fixture review was made of, in [`generation`].
fn request() -> BriefingRequest {
    BriefingRequest::new(survey(), 4, None).expect("the fixture survey fits")
}

/// The snapshot the fixture chat reads: the survey waiting, and the provider
/// conversation it belongs to.
fn asking() -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.questions = vec![survey()];
    transcript.session = Some(SessionInfo {
        cwd: None,
        id: CONVERSATION.into(),
        title: None,
    });
    ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    }
}

/// The session a chat reads after attaching to a program that asks the fixture
/// survey: welcomed, with the snapshot naming the conversation.
fn waited() -> Session {
    let mut session = Session::default();
    session.begin();
    session
        .receive(welcome())
        .expect("a welcome of the version this client reads");
    session
        .receive(asking())
        .expect("a snapshot at the start of an epoch");
    session
}

/// A window whose one chat reads what a program asking the fixture survey sent,
/// without a connection of its own.
fn chat() -> Chats {
    let mut chats = Chats::default();
    let mut refusing =
        |_: &Target, _: Option<Cursor>| Err(Error::Attach(spaceport_chat_core::Error::Closed));
    chats.reconcile(vec![target("p1", A)], Instant::now(), &mut refusing);
    chats
        .pane_mut("p1")
        .expect("the chat attached to its target")
        .session = waited();
    chats
}

/// Hands the fixture answer to `p1`'s chat as a reviewed confirmation does, and
/// answers with the command the session correlated it with.
fn hand(chats: &mut Chats) -> CommandId {
    let request = request();
    let answer = answered();
    let key = session_key();
    let held: Held = Confirmation::new(
        key.clone(),
        generation(),
        identity(),
        request.clone(),
        ACTION,
        answer.clone(),
        REVISION,
    )
    .expect("the fixture request was read in the fixture generation");
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    let message = pane
        .answers
        .answer(
            &mut pane.session,
            held,
            Reading {
                action: &ACTION,
                edit_revision: REVISION,
                generation: generation(),
                incarnation: INCARNATION,
                key: &key,
                payload: &answer,
                request: Some(&request),
            },
            10,
        )
        .expect("the session waits on the reviewed question");
    match message {
        ClientMessage::Command { id, .. } => id,
        ClientMessage::Hello { .. } => panic!("an answer is a command"),
    }
}

#[test]
fn one_drain_settles_an_answer_and_a_prompt_to_their_own_owners() {
    let mut chats = chat();
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    pane.send(Command::Prompt {
        text: "Keep me".into(),
        attachments: Vec::new(),
    })
    .expect("a transcript holding a cursor takes a prompt");
    let prompt = pane
        .outbox
        .submissions
        .front()
        .expect("the prompt keeps its payload")
        .id;
    assert_eq!(
        pane.answers.answering(QuestionId(7)),
        None,
        "no answer is in flight yet"
    );
    let answer = hand(&mut chats);
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    assert_eq!(pane.answers.answering(QuestionId(7)), Some(answer));
    // The program refused the prompt, and no writer took the answer before the
    // connection ended, so both conclude together.
    pane.session
        .receive(ServerMessage::Ack {
            id: prompt,
            rejected: Some(Rejection::NotReady),
        })
        .expect("the prompt waited for its acknowledgement");
    pane.session.lost(&spaceport_chat_core::Error::Closed);
    pane.settle_concluded();
    // The prompt keeps its payload, with the outcome the program gave it.
    let kept = pane
        .outbox
        .submissions
        .front()
        .expect("a refused prompt keeps its payload");
    assert_eq!(kept.id, prompt);
    assert_eq!(
        kept.delivery,
        Delivery::Refused(Refusal::Remote(Rejection::NotReady))
    );
    // The answer settled once, so its question is free for a fresh review and
    // its loss is no refusal of the prompt beside it.
    assert_eq!(pane.answers.answering(QuestionId(7)), None);
    assert_eq!(
        pane.session.rejection(),
        Some(Refusal::Remote(Rejection::NotReady))
    );
    // Nothing settles twice: a second drain leaves both owners as they were.
    pane.settle_concluded();
    assert_eq!(pane.outbox.submissions.len(), 1);
    assert_eq!(
        pane.outbox.submissions.front().map(|held| held.delivery),
        Some(Delivery::Refused(Refusal::Remote(Rejection::NotReady)))
    );
    assert_eq!(pane.answers.answering(QuestionId(7)), None);
}

#[test]
fn a_chat_keeps_what_became_of_each_answer_apart() {
    let mut chats = chat();
    // The connection ends before any writer took the answer, so it never left.
    let unsent = hand(&mut chats);
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    pane.session.lost(&spaceport_chat_core::Error::Closed);
    pane.settle_concluded();
    assert_eq!(
        pane.answers.take_settled(),
        vec![(QuestionId(7), Delivery::NotSent)],
        "an answer no writer took is kept as unsent, never as one that may have run"
    );
    // The same question is reviewed again on the session the chat comes back
    // with, and this time a writer took the answer.
    pane.session = waited();
    let fresh = hand(&mut chats);
    assert_ne!(fresh, unsent, "a new review is a new command");
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    assert_eq!(pane.session.resend().len(), 1, "the answer is written once");
    pane.session.lost(&spaceport_chat_core::Error::Closed);
    pane.settle_concluded();
    assert_eq!(
        pane.answers.take_settled(),
        vec![(QuestionId(7), Delivery::Uncertain)],
        "an answer a writer took may have run, and is kept apart from an unsent one"
    );
    assert!(
        pane.answers.take_settled().is_empty(),
        "an outcome is said once, and a stale conclusion keeps none"
    );
    assert!(
        pane.session.take_concluded().is_empty(),
        "nothing concludes the answer a second time"
    );
}

#[test]
fn a_chat_that_comes_back_takes_no_answer_back_with_it() {
    let mut chats = chat();
    let old = hand(&mut chats);
    // The session wrote the answer once, and no acknowledgement reported it
    // before the pane left the window.
    let written = chats
        .pane_mut("p1")
        .expect("the chat attached to its target")
        .session
        .resend()
        .len();
    assert_eq!(written, 1, "an answer is written once");
    assert_eq!(
        chats
            .pane("p1")
            .expect("the chat attached")
            .answers
            .answering(QuestionId(7)),
        Some(old)
    );
    // The pane leaves the window while the program still waits on the question,
    // and the same target comes back.
    let mut refusing =
        |_: &Target, _: Option<Cursor>| Err(Error::Attach(spaceport_chat_core::Error::Closed));
    chats.reconcile(Vec::new(), Instant::now(), &mut refusing);
    chats.reconcile(vec![target("p1", A)], Instant::now(), &mut refusing);
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    // The session that carried the answer left with the pane, so no command of
    // it is held here: the question is not stuck behind an answer nothing can
    // settle, and the old command's late conclusion settles nothing.
    assert_eq!(pane.answers.answering(QuestionId(7)), None);
    assert_eq!(
        pane.answers.settle(old, Delivery::Uncertain),
        None,
        "a command of the session that left names no answer here"
    );
    // Nothing is written in the old answer's place, and nothing is taken as
    // proof the program ran it.
    assert!(pane.session.resend().is_empty());
    assert!(pane.session.take_concluded().is_empty());
    assert!(pane.outbox.submissions.is_empty());
    // A fresh review of the same question is a fresh command, handed to the
    // session the chat came back with.
    pane.session = waited();
    let fresh = hand(&mut chats);
    assert_ne!(fresh, old);
    assert_eq!(
        chats
            .pane("p1")
            .expect("the chat attached")
            .answers
            .answering(QuestionId(7)),
        Some(fresh)
    );
}

/// Syncs the survey the fixture program waits on into the chat's form, in the
/// epoch the fixture review names, as a poll beside the transcript does.
fn synced(chats: &mut Chats, cx: &mut TestAppContext) {
    let font = Config::default().ui;
    let theme = Theme::default();
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    cx.update(|cx| {
        pane.questions
            .sync(&[survey()], Some(epoch(1)), &font, &theme, cx);
    });
}

/// The chat's one draft of the fixture survey, ticked with the choice
/// [`answered`] names, and the review a write records from it.
fn drafted(chats: &mut Chats, cx: &mut TestAppContext) -> Review {
    synced(chats, cx);
    let card = chats
        .pane_mut("p1")
        .expect("the chat attached to its target")
        .questions
        .card_mut(0)
        .expect("the survey is the form's one draft");
    card.choose(0, 0);
    card.review().expect("a draft in a known epoch is reviewed")
}

fn reconnect_for_prompts(session: &mut Session) {
    session.lost(&spaceport_chat_core::Error::Closed);
    session.begin();
    session
        .receive(welcome())
        .expect("a welcome of the version this client reads");
    session
        .receive(asking())
        .expect("a snapshot at the start of an epoch");
}

#[gpui::test]
fn one_drain_settles_an_answer_before_the_prompts_it_keeps_in_order(cx: &mut TestAppContext) {
    let mut chats = chat();
    let stamp = drafted(&mut chats, cx);
    // The answer goes out before two prompts, and the connection that carried
    // it ends, so one drain reports the answer first and the prompts after it.
    let answer = hand(&mut chats);
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    pane.receipts.handed(answer, stamp);
    pane.send(Command::Prompt {
        text: "First".into(),
        attachments: Vec::new(),
    })
    .expect("a transcript holding a cursor takes a prompt");
    let first = pane
        .outbox
        .submissions
        .front()
        .expect("the first prompt keeps its payload")
        .id;
    pane.send(Command::Prompt {
        text: "Second".into(),
        attachments: Vec::new(),
    })
    .expect("a transcript holding a cursor takes a prompt");
    let second = pane
        .outbox
        .submissions
        .back()
        .expect("the second prompt keeps its payload")
        .id;
    // The answer was written once and no writer took it, so the connection
    // ending settles it unsent. An ordinary prompt is written again on the next
    // connection, so both wait for the program's own word there.
    reconnect_for_prompts(&mut pane.session);
    for (id, rejected) in [
        (first, Rejection::NotReady),
        (second, Rejection::UnknownPermission),
    ] {
        pane.session
            .receive(ServerMessage::Ack {
                id,
                rejected: Some(rejected),
            })
            .expect("an acknowledgement is a protocol message");
    }
    // One drain settles all three, each with the one owner it belongs to.
    pane.settle_concluded();
    // Each prompt keeps the refusal the program gave it, in submission order,
    // and the answer's conclusion is no prompt payload beside them.
    let kept: Vec<_> = pane
        .outbox
        .submissions
        .iter()
        .map(|held| (held.id, held.delivery))
        .collect();
    assert_eq!(
        kept,
        vec![
            (
                first,
                Delivery::Refused(Refusal::Remote(Rejection::NotReady))
            ),
            (
                second,
                Delivery::Refused(Refusal::Remote(Rejection::UnknownPermission))
            ),
        ],
        "the prompts stay in submission order with their own outcomes"
    );
    assert!(
        pane.outbox.submissions.iter().all(|held| held.id != answer),
        "an answer's conclusion is not a prompt this chat owes an answer for"
    );
    // The answer settled once, in `Answers`, and its outcome stays bound to the
    // draft it was reviewed from.
    assert_eq!(pane.answers.answering(QuestionId(7)), None);
    assert_eq!(
        pane.answers.take_settled(),
        vec![(QuestionId(7), Delivery::NotSent)],
        "an answer no writer took is kept as unsent"
    );
    let card = pane
        .questions
        .card(0)
        .expect("the survey's draft is still in the form");
    let receipt = pane
        .receipts
        .receipt(card)
        .expect("the answer settled against the draft it was reviewed from");
    assert_eq!(receipt.command(), answer);
    assert_eq!(receipt.delivery(), Delivery::NotSent);
    assert!(
        !receipt.clears(card),
        "an answer that never left leaves the draft with the person"
    );
    // Settling clears no draft: the choice the person ticked is still there.
    let still = cx
        .update(|cx| card.answer(Outcome::Submit, cx))
        .expect("the ticked choice still answers the request");
    assert_eq!(still, answered());
    // One drain, and no second one: nothing is left to conclude, and neither
    // owner changed.
    pane.settle_concluded();
    assert!(pane.session.take_concluded().is_empty());
    assert_eq!(pane.outbox.submissions.len(), 2);
    assert_eq!(pane.receipts.len(), 1);
}

#[gpui::test]
fn a_settled_answer_tells_nothing_to_the_draft_asked_again_under_the_same_id(
    cx: &mut TestAppContext,
) {
    let mut chats = chat();
    let stamp = drafted(&mut chats, cx);
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    pane.send(Command::Prompt {
        text: "Keep me".into(),
        attachments: Vec::new(),
    })
    .expect("a transcript holding a cursor takes a prompt");
    let prompt = pane
        .outbox
        .submissions
        .front()
        .expect("the prompt keeps its payload")
        .id;
    // The program refuses the prompt, and the answer beside it is still on its
    // way as the form takes up the same request asked again.
    pane.session
        .receive(ServerMessage::Ack {
            id: prompt,
            rejected: Some(Rejection::NotReady),
        })
        .expect("an acknowledgement is a protocol message");
    let answer = hand(&mut chats);
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    pane.receipts.handed(answer, stamp.clone());
    assert!(
        pane.questions.resolve(QuestionId(7)),
        "the program resolved the request the answer was reviewed from"
    );
    synced(&mut chats, cx);
    let pane = chats
        .pane_mut("p1")
        .expect("the chat attached to its target");
    pane.session.lost(&spaceport_chat_core::Error::Closed);
    pane.settle_concluded();
    // The draft in hand is a later one, so the outcome behind that id reaches
    // neither it nor its words.
    let card = pane
        .questions
        .card(0)
        .expect("the request asked again has its draft");
    assert!(
        !stamp.names(card),
        "the draft in hand is not the one the answer was reviewed from"
    );
    assert!(
        pane.receipts.receipt(card).is_none(),
        "an outcome for another draft is never reported for this one"
    );
    assert_eq!(
        pane.receipts.len(),
        1,
        "the older outcome is still kept, and reaches no draft"
    );
    assert!(
        cx.update(|cx| card.answer(Outcome::Submit, cx)).is_err(),
        "settling wrote nothing into the draft the program asked again"
    );
    // The prompt beside the answer kept its own outcome from the same drain,
    // and the answer's conclusion is no payload of its own.
    let kept: Vec<_> = pane
        .outbox
        .submissions
        .iter()
        .map(|held| (held.id, held.delivery))
        .collect();
    assert_eq!(
        kept,
        vec![(
            prompt,
            Delivery::Refused(Refusal::Remote(Rejection::NotReady))
        )]
    );
    assert_eq!(
        pane.answers.take_settled(),
        vec![(QuestionId(7), Delivery::NotSent)]
    );
}
