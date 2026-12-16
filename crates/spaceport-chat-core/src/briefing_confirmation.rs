// ABOUTME: Holds the action one person confirmed, bound to the session, request, payload and draft revision they reviewed.
// ABOUTME: Clears it once, immediately before the write, or names the one fact that ended it.
//! The action a person confirmed, held between the review and the write.
//!
//! A Briefing detail is a review, not a button: what a person confirmed there
//! may be written only to the session they were reading, only while the source
//! still asks that request, and only as the words or choices they saw. This
//! value is that judgement written down, so the write that follows cannot widen
//! it.
//!
//! # The seven facts a confirmation names
//!
//! Each one is held apart because each one can change on its own, and a
//! confirmation that lost one of them would send something nobody reviewed:
//!
//! - The session's key ([`Confirmation::key`]) and the reading it was taken in
//!   ([`Confirmation::generation`]). A [`SessionKey`] names the conversation and
//!   the terminal it lives in; the counter beside it says which start of the
//!   connection produced that reading, so a restart of the link ends every
//!   confirmation instead of letting one pass as a fresh reading.
//! - The provider's own process ([`Confirmation::incarnation`]), in the
//!   caller's type. A conversation id that outlived a restart of the agent is
//!   not the process that holds it now, and an instruction composed for the old
//!   one is not carried to the new one.
//! - The source's request ([`Confirmation::request`]), whole and unmodified,
//!   with the connection that read it and the deadline it carries.
//! - The action ([`Confirmation::action`]) and the payload
//!   ([`Confirmation::payload`]): one action, and the exact words or choices
//!   the person confirmed, in the caller's own types.
//! - The revision of the draft they edited
//!   ([`Confirmation::edit_revision`]): the caller's own count of the edits it
//!   accepted to that draft, so a change and the undo of it are two edits and
//!   not none.
//!
//! A confirmation reaches one conversation and no other. Another host, another
//! pane, another daemon boot or a conversation replaced in the same terminal is
//! not the review the person made — [`SessionKey::revalidate`] answers how far
//! a fresh reading still agrees, and only [`Match::Conversation`] is cleared.
//!
//! # What ends a confirmation
//!
//! [`Confirmation::check`] is the one gate, and the caller asks it immediately
//! before it writes. It answers with the action and payload to send, or with
//! the one fact that ended the review, in the order the gates are asked:
//!
//! 1. Another connection generation reads now ([`Error::Generation`]): a
//!    counter counts starts inside one link, so a restart leaves every
//!    recording unknown.
//! 2. The fresh reading is not the reviewed conversation
//!    ([`Error::Session`]): another host or place ([`Match::Stale`]), or the
//!    same terminal with no proof of the conversation ([`Match::Terminal`]),
//!    which opens that terminal but carries no draft and no answer.
//! 3. Another provider process holds the session ([`Error::Incarnation`]).
//! 4. The request is dead at its deadline ([`Error::Expired`]): the deadline
//!    itself is already past, and no action of any kind goes out.
//! 5. The source no longer carries the request ([`Error::Withdrawn`]).
//! 6. Another request stands where this one stood
//!    ([`Error::Replaced`]): a different id, or the same id read again in
//!    another connection.
//! 7. The draft or its request changed since the person read it
//!    ([`Error::Edited`]): the caller advanced the draft's revision
//!    ([`Current::edit_revision`]), or the request's wording, its fields, its
//!    choices or its deadline are not the ones read.
//! 8. The detail offers another action now ([`Error::Action`]).
//! 9. The payload is not the one that was confirmed ([`Error::Payload`]).
//!
//! A refusal is whole and names one fact, so the caller can say what changed
//! instead of guessing. Expiry is asked before the request is compared, because
//! a dead request takes nothing whatever else moved.
//!
//! # The edit an undone change leaves
//!
//! Comparing the payload, the action and the request cannot see a draft that
//! was edited and put back: every one of them agrees with the review again, and
//! the write would carry words that were, for a moment, something else. So the
//! caller keeps a revision of the draft and advances it on every edit it
//! accepts — a change, the undo of one, a request it replaced, a review it
//! discarded before the draft is wrapped — and hands that count to this value
//! both times. It is never derived from the payload, because a number computed
//! from the words moves when the words come back.
//!
//! # Once, and never by this module
//!
//! The check takes the confirmation by value and hands back a [`Confirmed`],
//! and neither type is [`Clone`]: one review clears one write, and a refused
//! check ends the review as surely as an accepted one — the person confirms
//! again rather than retrying a value that was composed for something else.
//!
//! Nothing here writes, queues, retries, replays or schedules anything, and it
//! reads no clock, terminal, store or connection: the time is the caller's
//! ([`Confirmation::expired`], [`Confirmation::check`]), the reading is the
//! caller's, and the caller dispatches what it clears over the path it already
//! has. Checking early and writing later is the hazard this value removes, so
//! the two belong in one step.

mod error;
pub use error::Error;
/// A refused confirmation, under the name this module's tests and a caller
/// wrapping it in its own refusal use; [`Error`] is the one definition.
pub use error::Error as Refusal;

use crate::briefing_request::BriefingRequest;
use spaceport_chat_protocol::QuestionId;
use spaceport_client::session_key::{ConnectionGeneration, Match, SessionKey};

/// The action and payload a person confirmed, held with every fact the review
/// rested on.
///
/// `H`, `T` and `C` are the session key's own types: the host, the caller's
/// terminal identity and the caller's conversation identity. `I` is the
/// caller's provider-process identity, and `A` and `P` the action and payload
/// it reviewed. None of the caller's types is inspected here; each is compared
/// with the reading the caller hands to [`Self::check`].
#[derive(Debug, Eq, PartialEq)]
pub struct Confirmation<H, T, C, I, A, P> {
    action: A,
    edit_revision: u64,
    generation: ConnectionGeneration,
    incarnation: I,
    key: SessionKey<H, T, C>,
    payload: P,
    request: BriefingRequest,
}

impl<H, T, C, I, A, P> Confirmation<H, T, C, I, A, P> {
    /// Holds the `action` and `payload` a person confirmed for `request`, about
    /// the session `key` names, read in `generation` and held by the provider
    /// process `incarnation`, at draft revision `edit_revision`.
    ///
    /// `edit_revision` is the caller's count of the edits it accepted to the
    /// draft this payload came from, which the caller advances on every one of
    /// them as [`Current::edit_revision`] describes. It is the one fact here
    /// that remembers an edit the person undid.
    ///
    /// `None` when `request` was read in another connection generation than
    /// `generation`: one review stands in one reading of one connection, and a
    /// request from another generation is not the form the person was shown.
    /// The caller validates the payload against the request before the person
    /// confirms; what is held here is exactly what they confirmed.
    pub fn new(
        key: SessionKey<H, T, C>,
        generation: ConnectionGeneration,
        incarnation: I,
        request: BriefingRequest,
        action: A,
        payload: P,
        edit_revision: u64,
    ) -> Option<Self> {
        (ConnectionGeneration::new(request.generation()) == generation).then_some(Self {
            action,
            edit_revision,
            generation,
            incarnation,
            key,
            payload,
            request,
        })
    }

    /// The one action the person confirmed.
    pub fn action(&self) -> &A {
        &self.action
    }

    /// The revision of the draft they reviewed.
    pub fn edit_revision(&self) -> u64 {
        self.edit_revision
    }

    /// Whether the request is dead at `now_ms`, so no confirmation of it is
    /// worth offering. A request dies at its deadline rather than after it, and
    /// one with no deadline never does.
    pub fn expired(&self, now_ms: u64) -> bool {
        self.request.expired(now_ms)
    }

    /// The connection generation that read the request and the session.
    pub fn generation(&self) -> ConnectionGeneration {
        self.generation
    }

    /// The provider process the person was reading.
    pub fn incarnation(&self) -> &I {
        &self.incarnation
    }

    /// The session the confirmation belongs to: the conversation and the
    /// terminal the person reviewed.
    pub fn key(&self) -> &SessionKey<H, T, C> {
        &self.key
    }

    /// The exact payload the person confirmed.
    pub fn payload(&self) -> &P {
        &self.payload
    }

    /// The source's request, as the person read it.
    pub fn request(&self) -> &BriefingRequest {
        &self.request
    }

    /// The one action and payload to write, or the one fact that ended the
    /// review, asked against what the caller reads now.
    ///
    /// `current` is the caller's own reading — a session key revalidated in the
    /// live connection, the provider process holding it now, the request the
    /// source carries now, the revision of the draft it holds now, and the
    /// action and payload the detail holds now — and it belongs to the moment
    /// the caller is about to write in. This takes the confirmation by value: a
    /// review clears one write, and a refusal ends it as surely as an
    /// acceptance does.
    pub fn check(
        self,
        current: Current<'_, H, T, C, I, A, P>,
        now_ms: u64,
    ) -> Result<Confirmed<A, P>, Error>
    where
        A: PartialEq,
        C: PartialEq,
        H: PartialEq,
        I: PartialEq,
        P: PartialEq,
        T: PartialEq,
    {
        if current.generation != self.generation {
            return Err(Error::Generation);
        }
        let matched = self
            .key
            .revalidate(self.generation, current.key, current.generation);
        if matched != Match::Conversation {
            return Err(Error::Session(matched));
        }
        if *current.incarnation != self.incarnation {
            return Err(Error::Incarnation);
        }
        // The request dies at its deadline, so the deadline itself is already
        // past.
        if let Some(expires_at_ms) = self
            .request
            .expires_at_ms()
            .filter(|expires_at_ms| now_ms >= *expires_at_ms)
        {
            return Err(Error::Expired { expires_at_ms });
        }
        let Some(request) = current.request else {
            return Err(Error::Withdrawn);
        };
        if request.id() != self.request.id() || request.generation() != self.request.generation() {
            return Err(Error::Replaced);
        }
        // An accepted edit moves the revision, so a draft that was changed and
        // put back is still a draft this person did not confirm.
        if current.edit_revision != self.edit_revision {
            return Err(Error::Edited);
        }
        if *request != self.request {
            return Err(Error::Edited);
        }
        if *current.action != self.action {
            return Err(Error::Action);
        }
        if *current.payload != self.payload {
            return Err(Error::Payload);
        }
        Ok(Confirmed {
            action: self.action,
            payload: self.payload,
            request: self.request.id(),
        })
    }
}

/// What the caller reads now, immediately before it writes.
///
/// The caller fills each field from the source that owns it and hands it to
/// [`Confirmation::check`] once the person has confirmed. A reading taken
/// earlier describes an older moment, which is the mistake a confirmation
/// exists to catch. The revision ([`Self::edit_revision`]) is the one field the
/// caller counts itself rather than reading from a source.
#[derive(Debug)]
pub struct Current<'a, H, T, C, I, A, P> {
    /// The action the detail offers now.
    pub action: &'a A,
    /// The caller's revision of the draft now: a count it advances on every
    /// edit it accepts — a change, the undo of one, a request it replaced, a
    /// review it discarded before the draft was wrapped — and never one it
    /// derives from the payload, which cannot see words put back as they were.
    pub edit_revision: u64,
    /// The connection reading now.
    pub generation: ConnectionGeneration,
    /// The provider process that holds the session now.
    pub incarnation: &'a I,
    /// A fresh reading of the session.
    pub key: &'a SessionKey<H, T, C>,
    /// The payload the caller would write now.
    pub payload: &'a P,
    /// The request the source carries now, or `None` when it withdrew it.
    pub request: Option<&'a BriefingRequest>,
}

/// The action and payload a confirmation cleared, for the caller to write over
/// the path it already has.
///
/// Holding this is not sending it: nothing in this module writes anything.
#[derive(Debug, Eq, PartialEq)]
pub struct Confirmed<A, P> {
    action: A,
    payload: P,
    request: QuestionId,
}

impl<A, P> Confirmed<A, P> {
    /// The action the person confirmed.
    pub fn action(&self) -> &A {
        &self.action
    }

    /// The payload they confirmed, unmodified.
    pub fn payload(&self) -> &P {
        &self.payload
    }

    /// The identity of the request this answers or acts on, which is what the
    /// write correlates with.
    pub fn request(&self) -> QuestionId {
        self.request
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests;
