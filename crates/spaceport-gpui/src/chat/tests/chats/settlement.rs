// ABOUTME: Exercises which owner a session's conclusion settles, and once.
// ABOUTME: Covers a handed answer beside a prompt, and what a returning chat keeps.
//!
//! A conclusion belongs to the owner that made it: an answer this chat handed
//! to its session, or the payload the outbox kept for a prompt. These cases
//! read both from one drain, and read what a chat that comes back to the window
//! keeps of the session it left — which is nothing, because a command id is the
//! session's own.

use super::*;
use crate::chat::session::{Delivery, Session};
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
