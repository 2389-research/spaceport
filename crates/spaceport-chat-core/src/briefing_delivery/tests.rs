//! Fixtures for a cleared answer, the reading it was reviewed in, and the
//! session it is handed to.
//!
//! Each case gets its own confirmation, because a review clears one write: the
//! value is moved into the adapter and cannot be asked again.

use super::*;
use crate::briefing_confirmation::Confirmation;
use crate::briefing_request::BriefingRequest;
use spaceport_chat_protocol::{
    Cursor, FieldAnswer, Question, QuestionField, QuestionKind, QuestionOption, QuestionValue,
    ServerMessage, SessionInfo, Transcript, VERSION,
};
use spaceport_client::session_key::{ConnectionGeneration, Location, SessionKey};

mod expiry;
mod handoff;
mod outcome;
mod replay;
mod revision;
mod settle;
mod target;

/// The connection generation the fixture session was read in.
fn generation() -> ConnectionGeneration {
    ConnectionGeneration::new(4)
}

/// The stream epoch the fixture session was read in.
fn epoch() -> uuid::Uuid {
    uuid::Uuid::from_u128(1)
}

/// The provider session id the fixture transcript names.
const SESSION_ID: &str = "c0ffee";

/// One provider process, named by the caller's own type, which no case reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Incarnation(u64);

/// The one action a review of a question confirms, which no case reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Answer,
    Other,
}

/// The provider process and action the fixture review was made in.
const ACTION: Action = Action::Answer;
const INCARNATION: Incarnation = Incarnation(9);

/// The provider identity the fixture review holds.
type Provider = ProviderIdentity<Incarnation>;

/// The key of the fixture session.
type Key = SessionKey<&'static str, u32, &'static str>;

/// The fixture confirmation: one answer, and every fact the review rested on.
type Held = Confirmation<&'static str, u32, &'static str, Provider, Action, Answer>;

/// The draft revision the fixture review was made at.
const REVISION: u64 = 3;

/// One required choice, whose options are deliberately out of alphabetical
/// order so that a kept order can be told from a sorted one.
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

/// The fixture survey after the program asked a kind this client cannot show.
fn unshowable() -> Question {
    Question {
        fields: vec![QuestionField {
            id: "colour".into(),
            kind: QuestionKind::Unsupported {
                kind: "colour-picker".into(),
            },
            label: "Which colour?".into(),
            required: false,
        }],
        ..survey()
    }
}

/// The request the person read: the fixture survey, read in generation 4, with
/// no deadline.
fn request() -> BriefingRequest {
    BriefingRequest::new(survey(), 4, None).expect("the fixture survey fits")
}

/// The request for the form this program cannot show.
fn unshowable_request() -> BriefingRequest {
    BriefingRequest::new(unshowable(), 4, None).expect("the unshowable form fits")
}

/// The key of the fixture session: pane `pane-1` of boot `boot-1` on `host-1`,
/// holding the conversation `c0ffee`.
fn session_key() -> Key {
    session_key_on("host-1", "pane-1")
}

/// The key of the same conversation in pane `pane` on `host`.
fn session_key_on(host: &'static str, pane: &str) -> Key {
    let place = Location::herdr(host, "boot-1", pane).expect("the fixture pane names a place");
    SessionKey::new(place, Some(SESSION_ID)).expect("the fixture key names a conversation")
}

/// The key of the fixture terminal holding the conversation `conversation`.
fn session_key_naming(conversation: &'static str) -> Key {
    let place =
        Location::herdr("host-1", "boot-1", "pane-1").expect("the fixture pane names a place");
    SessionKey::new(place, Some(conversation)).expect("the named conversation identifies a session")
}

/// The provider identity of the fixture session read in `epoch`, held by
/// [`INCARNATION`].
fn identity_at(epoch: uuid::Uuid) -> Provider {
    ProviderIdentity::new(SESSION_ID, epoch, INCARNATION)
        .expect("the fixture session names a provider session")
}

/// The provider identity the fixture review was made in.
fn reviewed_identity() -> Provider {
    identity_at(epoch())
}

/// The confirmation of `answer` for `request`, about the fixture session at
/// draft revision [`REVISION`].
fn held(request: BriefingRequest, answer: Answer) -> Held {
    held_in(reviewed_identity(), REVISION, request, answer)
}

/// The confirmation of `answer` for `request`, made about the provider `identity`
/// at draft revision `edit_revision`.
fn held_in(
    identity: Provider,
    edit_revision: u64,
    request: BriefingRequest,
    answer: Answer,
) -> Held {
    Confirmation::new(
        session_key(),
        generation(),
        identity,
        request,
        ACTION,
        answer,
        edit_revision,
    )
    .expect("the fixture request was read in the fixture generation")
}

/// The target reading that agrees with [`held`] on every fact.
fn target<'a>(
    key: &'a Key,
    request: Option<&'a BriefingRequest>,
    answer: &'a Answer,
) -> Target<'a, &'static str, u32, &'static str, Incarnation, Action> {
    Target {
        action: &ACTION,
        edit_revision: REVISION,
        generation: generation(),
        incarnation: INCARNATION,
        key,
        payload: answer,
        request,
    }
}

/// Hands `answer` to `session` through the reading the fixture confirmation
/// agrees with.
fn hand(
    answers: &mut Answers,
    session: &mut Session,
    answer: Answer,
) -> Result<ClientMessage, Refusal> {
    let request = request();
    let key = session_key();
    answers.answer(
        session,
        held(request.clone(), answer.clone()),
        target(&key, Some(&request), &answer),
        10,
    )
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

/// The message [`Session::submit`] handed back, identified by the command the
/// session correlated it with.
fn command_id(message: &ClientMessage) -> CommandId {
    match message {
        ClientMessage::Command { id, .. } => *id,
        ClientMessage::Hello { .. } => panic!("an answer is a command"),
    }
}

/// A welcomed session whose transcript waits on `question` and names the
/// fixture conversation.
fn chat(question: Question) -> Session {
    opened(chat_transcript(question))
}

/// A welcomed session whose transcript waits on `question` and names
/// `session` as its provider conversation.
fn chat_naming(question: Question, session: Option<&str>) -> Session {
    opened(Transcript {
        session: session.map(|id| SessionInfo {
            cwd: None,
            id: id.into(),
            title: None,
        }),
        ..chat_transcript(question)
    })
}

/// The transcript the fixture chat reads.
fn chat_transcript(question: Question) -> Transcript {
    Transcript {
        questions: vec![question],
        session: Some(SessionInfo {
            cwd: None,
            id: SESSION_ID.into(),
            title: None,
        }),
        ..Transcript::new("Claude")
    }
}

/// A welcomed session reading `transcript`.
fn opened(transcript: Transcript) -> Session {
    let mut session = Session::default();
    session.begin();
    session
        .receive(welcome())
        .expect("a welcome of the version this client reads");
    session
        .receive(snapshot(transcript))
        .expect("a snapshot at the start of an epoch");
    session
}

/// The greeting the fixture session reads.
fn welcome() -> ServerMessage {
    ServerMessage::Welcome {
        agent: "Claude".into(),
        pane: Some("pane-1".into()),
        questions: None,
        version: VERSION,
    }
}

/// The snapshot of `transcript` at the start of the fixture epoch.
fn snapshot(transcript: Transcript) -> ServerMessage {
    ServerMessage::Snapshot {
        cursor: Cursor {
            epoch: epoch(),
            seq: 0,
        },
        transcript: Box::new(transcript),
    }
}

/// Whether the session holds no command at all, so a refused answer left
/// nothing behind to send.
fn nothing_queued(session: &mut Session) -> bool {
    session.take_concluded().is_empty() && session.resend().is_empty()
}
