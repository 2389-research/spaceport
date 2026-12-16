// ABOUTME: Projects the requests one chat waits on, keyed by exact session and request.
// ABOUTME: Keeps a permission a permission, and withdraws only what a reading no longer names.
//! What the desktop shows of the requests a chat is waiting on, read from the
//! transcript it already holds.
//!
//! A chat waits on two kinds of request, and they are not interchangeable: a
//! tool [`Permission`] asks whether the agent may run what it named, while a
//! structured question asks the person to fill in a form. The transcript keeps
//! them in two lists, and [`Key`] keeps the kind inside each request's
//! identity, so a permission is never matched with a question that carries the
//! same number and neither is ever drawn as the other. Nothing here writes into
//! the conversation: a projected request adds no entry, no text and no reply,
//! and a permission's options never become a question's choices. A request the
//! transcript stops holding leaves the projection, and does not settle into a
//! reply saying it was answered, because this client was never told how it
//! ended.
//!
//! # Read only
//!
//! This projection answers nothing. It holds what the source wrote and gives no
//! route to send it: the desktop draws the request where it waits, and a person
//! answers it in the terminal the request came from. A read-only transcript and
//! an attachable one project the same way, because what separates them is who
//! may submit, and nothing here submits.
//!
//! # What is kept, never rewritten
//!
//! A permission travels whole: its title, its options in their order and the
//! call the agent named. A question travels inside the crate's own
//! [`BriefingRequest`], so its wording, fields and choices stay exactly as the
//! source sent them, beside the connection generation that read them. A
//! question larger than the transcript's own bounds is not held at all, because
//! part of a form is not the form a person was asked; a transcript refuses to
//! carry one in the first place.
//!
//! The deadline beside a question is `None` here. A deadline comes from the
//! route that carried the request, not from the transcript, and this reading
//! invents none.
//!
//! # The order a view draws
//!
//! Permissions first, then questions, each in the order the transcript keeps
//! it. The source keeps those two lists apart, so it has no single order that
//! joins them and none is invented here: a replacement is drawn where the
//! transcript puts the request now, not where it first appeared.
//!
//! # What a later reading replaces and withdraws
//!
//! [`Pending::reread`] reads the projection again from a later reading of the
//! same chat, and says whether anything changed. It rebuilds from that reading
//! instead of patching the list it held, because a patch has to decide which
//! held request a new one replaces, and pairing by position, by count, by tool
//! call or by wording can each attach one request's identity to another's text.
//! Rebuilding makes the rule exact: a request carries into the new projection
//! only when the reading names the same session ([`Pending::session`]) under
//! the same [`Key`], and it then carries that reading's own generation.
//! Everything else starts afresh rather than continuing an earlier request: one
//! the reading no longer holds is withdrawn, and one under a key the old reading
//! did not have is new, however alike their wording. Only a question carries a
//! generation ([`BriefingRequest`]); a permission carries none, so a reading
//! that moves the generation alone leaves a permissions-only projection exactly
//! as it was, and infers no authority for the permission from the change.
//!
//! A transcript that names no session, or names one with an id that is empty or
//! all whitespace, proves nothing about which conversation its requests belong
//! to. The projection then reports no session, and a caller must not read two
//! such readings as the same conversation. An id with any other content is an
//! opaque name the program chose, so it is kept exactly as sent rather than
//! trimmed into another id.
//!
//! # What it never holds
//!
//! No status, turn or activity makes a request here: a chat whose agent waits
//! carries a request only when its transcript holds one, and an agent being
//! blocked on its own is never drawn as a question. No answer, draft, deadline,
//! delivery or reviewed state is kept either; those belong to the routes that
//! own them.

use crate::briefing_request::BriefingRequest;
use spaceport_chat_protocol::{Permission, PermissionId, QuestionId, Transcript};

/// The identity of one request a chat waits on: which kind it is, and the id
/// the program gave it.
///
/// The program numbers permissions and questions apart, so permission 3 and
/// question 3 can be waiting at once. The kind stays in the identity to keep
/// them apart, and to keep a permission from ever answering a question.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    Permission(PermissionId),
    Question(QuestionId),
}

/// One request, exactly as the source wrote it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Request {
    /// A tool permission, whole.
    Permission(Permission),
    /// A structured question, with the connection generation that read it.
    Question(BriefingRequest),
}

impl Request {
    /// Which request this is: its kind, and the id the program assigned it.
    pub fn key(&self) -> Key {
        match self {
            Self::Permission(permission) => Key::Permission(permission.id),
            Self::Question(question) => Key::Question(question.id()),
        }
    }
}

/// The requests one chat waits on, as one reading of its transcript showed
/// them.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Pending {
    requests: Vec<Request>,
    /// The session the reading named, which every request above belongs to, or
    /// `None` when the transcript named none.
    session: Option<String>,
}

impl Pending {
    /// The requests `transcript`, read in connection generation `generation`,
    /// holds for the session it names.
    ///
    /// `transcript` is the one a chat already holds
    /// ([`Session::transcript`](crate::session::Session::transcript)), so
    /// nothing here reads a connection of its own.
    /// Permissions come first, then questions, each in the transcript's own
    /// order; the two lists have no shared order to follow. A question the
    /// transcript holds beyond its own bounds is left out whole rather than
    /// shown in part.
    pub fn read(generation: u64, transcript: &Transcript) -> Self {
        let session = transcript
            .session
            .as_ref()
            .map(|session| session.id.as_str())
            .filter(|id| !id.trim().is_empty())
            .map(str::to_owned);
        let permissions = transcript
            .permissions
            .iter()
            .cloned()
            .map(Request::Permission);
        let questions = transcript
            .questions
            .iter()
            .filter_map(|question| BriefingRequest::new(question.clone(), generation, None))
            .map(Request::Question);
        Self {
            requests: permissions.chain(questions).collect(),
            session,
        }
    }

    /// Reads the projection again from a later reading of the same chat, and
    /// says whether anything shown changed.
    ///
    /// A request the reading still holds for the same session under the same
    /// key is replaced by this reading, with its generation; one it no longer
    /// holds is withdrawn; one whose key it holds for another session is that
    /// session's request and not this one's.
    pub fn reread(&mut self, generation: u64, transcript: &Transcript) -> bool {
        let read = Self::read(generation, transcript);
        if *self == read {
            return false;
        }
        *self = read;
        true
    }

    /// The session every request here belongs to, or `None` when the transcript
    /// named none or named one with an id that is empty or all whitespace. Any
    /// other id is handed back exactly as the transcript wrote it.
    pub fn session(&self) -> Option<&str> {
        self.session.as_deref()
    }

    /// The requests, oldest first within each kind: permissions, then
    /// questions.
    pub fn requests(&self) -> &[Request] {
        &self.requests
    }

    /// The request with this exact key, while this chat waits on it.
    pub fn get(&self, key: Key) -> Option<&Request> {
        self.requests.iter().find(|request| request.key() == key)
    }

    pub fn len(&self) -> usize {
        self.requests.len()
    }

    pub fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests;
