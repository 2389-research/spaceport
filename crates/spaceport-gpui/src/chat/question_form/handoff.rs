// ABOUTME: Hands one answer a person reviewed to the chat session that carries it.
// ABOUTME: Reads the moment apart from the review, then lets the core check and write once.
//! The one step between a reviewed answer and the session that writes it.
//!
//! A form's action records a [`Reviewed`], which holds the session facts the
//! person reviewed as the core's own
//! [`Confirmation`](spaceport_chat_core::briefing_confirmation::Confirmation);
//! the write that follows
//! asks it for that confirmation ([`Reviewed::clear`]) and hands it on with a
//! reading of the moment ([`Live`]). This module is that composition and
//! nothing else: [`Reviewed::clear`] is the draft's own gate, and then the
//! core's [`Answers::answer`] compares the review with the reading, checks the
//! confirmation and submits the one command. Neither gate is repeated here, and
//! neither is skipped.
//!
//! # Two readings, kept apart
//!
//! What the person reviewed was read when they reviewed it, and what stands now
//! is read when they write. This module keeps the two apart in its types:
//!
//! - The reviewed facts are frozen in the review ([`super::reviewed::Authority`]):
//!   the session key, the connection generation, the provider identity and the
//!   request with its deadline, all taken by value at record time. They reach
//!   this call only through [`Reviewed::clear`], which takes the review by
//!   value and hands back the confirmation.
//! - The live facts are the caller's [`Live`]: the session revalidated in the
//!   connection it reads now, the provider process holding the conversation,
//!   the request the source carries now, the draft's revision, and the action
//!   and answer the form would take. Each field is read from the source that
//!   owns it in the moment of the write.
//!
//! Nothing here copies the review into the reading or the reading into the
//! review, and [`Live`] has no field for the reviewed session, generation,
//! provider or request: a caller cannot restate them, so it cannot replace
//! them either. A session, generation, provider, deadline, revision or action
//! that moved after the person reviewed it is the reading's to report, and the
//! core refuses the answer rather than letting it inherit the review.
//!
//! # What it never does
//!
//! Nothing here infers a provider, a session or a request. It reads no clock
//! (the time is the caller's), no connection, no terminal and no store. It
//! writes nothing itself: the core queues one command and this module never
//! asks the session to resend it, so a refused handoff writes nothing and an
//! accepted one is written once and never replayed.

use super::reviewed::{Refusal as ReviewRefusal, Reviewed};
use super::{Card, Outcome};
use spaceport_chat_core::briefing_delivery::{Answers, Error as DeliveryRefusal, Target};
use spaceport_chat_core::briefing_request::BriefingRequest;
use spaceport_chat_core::session::Session;
use spaceport_chat_protocol::{Answer, ClientMessage};
use spaceport_client::session_key::{ConnectionGeneration, SessionKey};

/// The caller's reading of the session and of the draft, in the moment of the
/// handoff.
///
/// Every field belongs to that moment and comes from the source that owns it:
/// [`Self::key`] is the session revalidated in [`Self::generation`],
/// [`Self::incarnation`] the provider process holding the conversation now,
/// [`Self::request`] the request the source carries now, and [`Self::action`],
/// [`Self::payload`] and [`Self::edit_revision`] what the detail would send now.
/// The reviewed session id, stream epoch and request are deliberately absent:
/// they belong to the review, and the core compares this reading with them.
/// `H`, `T`, `C` and `I` are the caller's own types, and nothing here inspects
/// them.
pub(crate) struct Live<'a, H, T, C, I> {
    /// The action the detail takes now.
    pub(crate) action: Outcome,
    /// The draft's revision now: a count the caller advances on every edit it
    /// accepts, and never one it derives from the payload.
    pub(crate) edit_revision: u64,
    /// The connection generation read now.
    pub(crate) generation: ConnectionGeneration,
    /// The provider process holding the conversation now.
    pub(crate) incarnation: I,
    /// The session the person was reading, revalidated now.
    pub(crate) key: SessionKey<H, T, C>,
    /// The answer the form would send now.
    pub(crate) payload: &'a Answer,
    /// The request the source carries now, or `None` when it withdrew it.
    pub(crate) request: Option<BriefingRequest>,
}

/// Why a reviewed answer did not reach the session.
///
/// A refusal is a decision, not a fault: the person reviews a fresh draft rather
/// than retrying a value composed for another moment. Each variant is whole and
/// ends the review that produced it, and neither of them hands part of an
/// answer over.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// The core's own handoff refused the answer, and names the one fact that
    /// ended it: the reading names another connection generation, session,
    /// provider, request, deadline, draft revision, action or answer than the
    /// review.
    Delivery(DeliveryRefusal),
    /// The draft in hand is no longer the one the person read, so the review
    /// cleared nothing.
    Reviewed(ReviewRefusal),
}

/// Hands `reviewed` to `session` as `live` says the moment stands, and answers
/// with the message that sends it.
///
/// `card` is the draft in hand in the moment of the write, and `live` is read
/// in the same moment. The review supplies the confirmation the person cleared
/// and the reading supplies every fact the core compares it with, so a session,
/// generation, provider, request, deadline, revision or action that moved ends
/// the review instead of inheriting it. A refused handoff writes nothing, and
/// the answer an accepted one queues is written once by the session, never
/// replayed here.
pub(crate) fn answer<H, T, C, I>(
    answers: &mut Answers,
    session: &mut Session,
    reviewed: Reviewed<H, T, C, I>,
    card: &Card,
    live: Live<'_, H, T, C, I>,
    now_ms: u64,
) -> Result<ClientMessage, Refusal>
where
    C: PartialEq,
    H: PartialEq,
    I: PartialEq,
    T: PartialEq,
{
    let confirmation = reviewed.clear(card).map_err(Refusal::Reviewed)?;
    let Live {
        action,
        edit_revision,
        generation,
        incarnation,
        key,
        payload,
        request,
    } = live;
    let target = Target {
        action: &action,
        edit_revision,
        generation,
        incarnation,
        key: &key,
        payload,
        request: request.as_ref(),
    };
    answers
        .answer(session, confirmation, target, now_ms)
        .map_err(Refusal::Delivery)
}
