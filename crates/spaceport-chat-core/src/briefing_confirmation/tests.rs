//! What a confirmed action binds, and what ends it before it is written.

use super::*;
use spaceport_chat_protocol::{Question, QuestionField, QuestionKind, QuestionOption};
use spaceport_client::session_key::Location;

mod cleared;
mod edit_revision;
mod expiry;
mod request;
mod session;

/// The revision of the fixture draft: the edits the fixture caller has accepted
/// to it so far.
const REVISION: u64 = 3;

/// One provider process, named by the caller's own type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Incarnation(u64);

/// What a person may ask the agent for, named by the caller's own type. The
/// module never reads which action this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Message,
    Steer,
}

/// The key of a fixture session.
type Key = SessionKey<&'static str, u32, &'static str>;

/// The fixture confirmation: one steer, its payload, and every fact the
/// review rested on.
type Held = Confirmation<&'static str, u32, &'static str, Incarnation, Step, String>;

/// The fixture session on `host-1`, holding `conversation`.
fn session(pane: &str, conversation: Option<&'static str>) -> Key {
    session_on("host-1", pane, conversation)
}

/// The fixture session: pane `pane` of boot `boot-1` on `host`, holding
/// `conversation` when one is named.
fn session_on(host: &'static str, pane: &str, conversation: Option<&'static str>) -> Key {
    let place = Location::herdr(host, "boot-1", pane).expect("the fixture pane names a place");
    SessionKey::new(place, conversation).expect("the fixture key names a session")
}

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

/// The request the person read: the fixture survey, read in generation 4, with
/// no deadline.
fn request() -> BriefingRequest {
    request_read(QuestionId(7), 4, None)
}

/// The fixture survey held as `id`, read in `generation`, with `expires_at_ms`
/// as its deadline.
fn request_read(id: QuestionId, generation: u64, expires_at_ms: Option<u64>) -> BriefingRequest {
    let mut question = survey();
    question.id = id;
    BriefingRequest::new(question, generation, expires_at_ms).expect("the fixture survey fits")
}

/// The fixture request with a deadline.
fn request_expiring(expires_at_ms: u64) -> BriefingRequest {
    request_read(QuestionId(7), 4, Some(expires_at_ms))
}

/// The fixture request after the source rewrote its message, without changing
/// its identity.
fn request_rewritten() -> BriefingRequest {
    let mut question = survey();
    question.message = "Fixture survey, revised".into();
    BriefingRequest::new(question, 4, None).expect("the revised survey fits")
}

/// The confirmation of a steer with the fixture payload, for `request`.
fn confirm(request: BriefingRequest) -> Held {
    confirm_at(request, REVISION)
}

/// The confirmation of a steer with the fixture payload, for `request` read at
/// draft revision `edit_revision`.
fn confirm_at(request: BriefingRequest, edit_revision: u64) -> Held {
    Confirmation::new(
        session("pane-1", Some("c0ffee")),
        ConnectionGeneration::new(4),
        Incarnation(9),
        request,
        Step::Steer,
        "go on".to_owned(),
        edit_revision,
    )
    .expect("the fixture request was read in the fixture generation")
}

/// The confirmation of the fixture request.
fn confirmation() -> Held {
    confirm(request())
}

/// What the client reads now, owned by the test so each case changes one fact
/// and leaves the rest agreeing with [`confirmation`].
struct Live {
    action: Step,
    edit_revision: u64,
    generation: ConnectionGeneration,
    incarnation: Incarnation,
    key: Key,
    payload: String,
    request: Option<BriefingRequest>,
}

impl Live {
    /// The reading that agrees with [`confirmation`] on every fact.
    fn agreeing() -> Self {
        Self {
            action: Step::Steer,
            edit_revision: REVISION,
            generation: ConnectionGeneration::new(4),
            incarnation: Incarnation(9),
            key: session("pane-1", Some("c0ffee")),
            payload: "go on".to_owned(),
            request: Some(request()),
        }
    }

    /// The reading that agrees with a confirmation of `request`.
    fn holding(request: BriefingRequest) -> Self {
        Self {
            request: Some(request),
            ..Self::agreeing()
        }
    }

    fn current(&self) -> Current<'_, &'static str, u32, &'static str, Incarnation, Step, String> {
        Current {
            action: &self.action,
            edit_revision: self.edit_revision,
            generation: self.generation,
            incarnation: &self.incarnation,
            key: &self.key,
            payload: &self.payload,
            request: self.request.as_ref(),
        }
    }
}

/// The answer to `held` asked against `live` at `now_ms`.
fn check(held: Held, live: &Live, now_ms: u64) -> Result<Confirmed<Step, String>, Refusal> {
    held.check(live.current(), now_ms)
}
