//! What a confirmed action binds, and what ends it before it is written.

use super::*;
use spaceport_chat_protocol::{
    Answer, FieldAnswer, QuestionField, QuestionKind, QuestionOption, QuestionValue,
};
use spaceport_client::session_key::Location;

mod cleared;
mod edit_revision;
mod request;
mod session;

/// The revision of the fixture draft: the edits the fixture caller has accepted
/// to it so far.
const REVISION: u64 = 3;

/// The stream epoch the fixture session was read in.
fn epoch() -> Uuid {
    Uuid::from_u128(1)
}

/// The provider process the fixture review was made in.
fn incarnation() -> Incarnation {
    Incarnation::Observed {
        pid: 9,
        started_ticks: 0,
    }
}

/// Another provider process holding the same conversation.
fn other_incarnation() -> Incarnation {
    Incarnation::Observed {
        pid: 10,
        started_ticks: 0,
    }
}

/// The provider session, stream epoch and process the fixture review was made
/// in.
fn provider() -> ProviderIdentity {
    ProviderIdentity::new("c0ffee", epoch(), incarnation())
        .expect("the fixture conversation names a provider session")
}

/// The fixture session on `host-1`.
fn session(pane: &str, conversation: Option<&str>) -> Session {
    session_on("host-1", pane, conversation)
}

/// The fixture session: pane `pane` of boot `boot-1` on `host`, holding
/// `conversation` when one is named.
fn session_on(host: &str, pane: &str, conversation: Option<&str>) -> Session {
    let place = Location::herdr(Host::Ssh(host.into()), "boot-1", pane)
        .expect("the fixture pane names a place");
    SessionKey::new(place, conversation.map(str::to_owned))
        .expect("the fixture key names a session")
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

/// The request the person read: the fixture survey, read in generation 4.
fn request() -> BriefingRequest {
    request_read(QuestionId(7), 4)
}

/// The fixture survey held as `id`, read in `generation`.
fn request_read(id: QuestionId, generation: u64) -> BriefingRequest {
    let mut question = survey();
    question.id = id;
    BriefingRequest::new(question, generation).expect("the fixture survey fits")
}

/// The fixture request after the source rewrote its message, without changing
/// its identity.
fn request_rewritten() -> BriefingRequest {
    let mut question = survey();
    question.message = "Fixture survey, revised".into();
    BriefingRequest::new(question, 4).expect("the revised survey fits")
}

/// The confirmation of a submit with the fixture answer, for `request`.
fn confirm(request: BriefingRequest) -> Confirmation {
    confirm_at(request, REVISION)
}

/// The confirmation of a submit with the fixture answer, for `request` read at
/// draft revision `edit_revision`.
fn confirm_at(request: BriefingRequest, edit_revision: u64) -> Confirmation {
    Confirmation::new(
        session("pane-1", Some("c0ffee")),
        ConnectionGeneration::new(4),
        provider(),
        request,
        Outcome::Submit,
        answered(),
        edit_revision,
    )
    .expect("the fixture request was read in the fixture generation")
}

/// The confirmation of the fixture request.
fn confirmation() -> Confirmation {
    confirm(request())
}

/// What the client reads now, owned by the test so each case changes one fact
/// and leaves the rest agreeing with [`confirmation`].
struct Live {
    action: Outcome,
    edit_revision: u64,
    epoch: Uuid,
    generation: ConnectionGeneration,
    incarnation: Incarnation,
    key: Session,
    payload: Answer,
    question: Option<Question>,
    request: Option<BriefingRequest>,
    session_id: Option<&'static str>,
}

impl Live {
    /// The reading that agrees with [`confirmation`] on every fact.
    fn agreeing() -> Self {
        Self {
            action: Outcome::Submit,
            edit_revision: REVISION,
            epoch: epoch(),
            generation: ConnectionGeneration::new(4),
            incarnation: incarnation(),
            key: session("pane-1", Some("c0ffee")),
            payload: answered(),
            question: Some(survey()),
            request: Some(request()),
            session_id: Some("c0ffee"),
        }
    }

    fn current(&self) -> Current<'_> {
        Current {
            action: &self.action,
            edit_revision: self.edit_revision,
            epoch: self.epoch,
            generation: self.generation,
            incarnation: &self.incarnation,
            key: &self.key,
            payload: &self.payload,
            question: self.question.as_ref(),
            request: self.request.as_ref(),
            session_id: self.session_id,
        }
    }
}

/// The answer to `held` asked against `live`.
fn check(held: Confirmation, live: &Live) -> Result<Confirmed, Refusal> {
    held.check(live.current())
}
