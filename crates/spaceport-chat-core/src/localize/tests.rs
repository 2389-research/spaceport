//! Every variant of this crate's failures words itself for a window.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::{
    Error, briefing_confirmation, briefing_delivery, briefing_request, briefing_search, env,
    session::Refusal, widgets,
};
use spaceport_chat_protocol::{AnswerError, ByeReason, CommandId, Cursor, QuestionId, Rejection};
use spaceport_client::{briefing_ranges::Refusal as RangeRefusal, session_key::Match};
use spaceport_i18n::assertions::assert_localized;
use std::io;

fn protocol() -> spaceport_chat_protocol::Error {
    spaceport_chat_protocol::Error::EmptyFrame
}

fn cursor(seq: u64) -> Cursor {
    Cursor {
        epoch: uuid::Uuid::nil(),
        seq,
    }
}

#[test]
fn every_chat_variant_has_a_message() {
    let mut errors = vec![
        Error::Apply(protocol()),
        Error::BriefingConfirmation(briefing_confirmation::Error::Generation),
        Error::BriefingDelivery(briefing_delivery::Error::Uncorrelated),
        Error::BriefingRequest(briefing_request::Error::Generation { read: 4, now: 5 }),
        Error::BriefingSearch(briefing_search::Refused::EmptyTerm),
        Error::Busy,
        Error::Closed,
        Error::Connect(io::Error::other("refused")),
        Error::Environment(env::Error::Name {
            name: "HERDR=1".into(),
        }),
        Error::Environment(env::Error::Size),
        Error::Handshake,
        Error::NoEndpointDir,
        Error::NotAttached,
        Error::Overflow,
        Error::Read(protocol()),
        Error::ReadOnly,
        Error::Remote(spaceport_client::Error::Disconnected),
        Error::Spawn(io::Error::other("no threads")),
        Error::Stream {
            after: Some(cursor(4)),
            got: cursor(6),
        },
        Error::Stream {
            after: None,
            got: cursor(2),
        },
        Error::Version(7),
    ];
    errors.extend(
        [
            ByeReason::Exiting,
            ByeReason::Handshake,
            ByeReason::Version { supported: 2 },
        ]
        .map(Error::Bye),
    );
    assert_localized(&errors);
}

#[test]
fn every_permission_answer_refusal_has_a_message() {
    assert_localized(&[
        Rejection::EmptyPrompt,
        Rejection::PromptTooLong,
        Rejection::NotReady,
        Rejection::NotWorking,
        Rejection::UnknownPermission,
        Rejection::UnknownOption,
        Rejection::UnknownMode,
        Rejection::UnknownSetting,
        Rejection::UnknownQueued,
        Rejection::AgentUnavailable,
        Rejection::TooManyAttachments,
        Rejection::QueueFull,
        Rejection::UnknownFile,
        Rejection::Unsupported,
        Rejection::Other,
    ]);
}

#[test]
fn every_delivery_refusal_has_an_honest_localized_message() {
    assert_localized(&[
        Refusal::DeliveryUnconfirmed,
        Refusal::Remote(Rejection::Unsupported),
        Refusal::SessionChanged,
    ]);
}

#[test]
fn every_briefing_request_refusal_has_a_message() {
    assert_localized(&[
        briefing_request::Error::Answer(AnswerError::MissingField {
            field: "scope".into(),
        }),
        briefing_request::Error::Expired {
            expires_at_ms: 1_000,
        },
        briefing_request::Error::Generation { read: 4, now: 5 },
        briefing_request::Error::Unsupported {
            field: "attachment".into(),
        },
    ]);
}

#[test]
fn every_briefing_confirmation_refusal_has_a_message() {
    assert_localized(&[
        briefing_confirmation::Error::Action,
        briefing_confirmation::Error::Edited,
        briefing_confirmation::Error::Expired {
            expires_at_ms: 1_000,
        },
        briefing_confirmation::Error::Generation,
        briefing_confirmation::Error::Incarnation,
        briefing_confirmation::Error::Payload,
        briefing_confirmation::Error::Replaced,
        briefing_confirmation::Error::Session(Match::Stale),
        briefing_confirmation::Error::Session(Match::Terminal),
        briefing_confirmation::Error::Withdrawn,
    ]);
}

#[test]
fn every_briefing_delivery_refusal_has_a_message() {
    assert_localized(&[
        briefing_delivery::Error::Answer(AnswerError::MissingField {
            field: "scope".into(),
        }),
        briefing_delivery::Error::Confirmation(briefing_confirmation::Error::Edited),
        briefing_delivery::Error::Epoch {
            live: uuid::Uuid::from_u128(2),
            reviewed: uuid::Uuid::from_u128(1),
        },
        briefing_delivery::Error::Identity(Match::Stale),
        briefing_delivery::Error::Identity(Match::Terminal),
        briefing_delivery::Error::Session(Box::new(Error::ReadOnly)),
        briefing_delivery::Error::Uncorrelated,
        briefing_delivery::Error::Waiting {
            id: CommandId(uuid::Uuid::nil()),
        },
        briefing_delivery::Error::Withdrawn {
            request: QuestionId(7),
        },
    ]);
}

#[test]
fn every_search_refusal_has_a_message() {
    assert_localized(&[
        briefing_search::Refused::EmptyTerm,
        briefing_search::Refused::LongTerm {
            chars: briefing_search::MAX_TERM_CHARS + 1,
        },
        briefing_search::Refused::Range(RangeRefusal::Boot),
        briefing_search::Refused::Range(RangeRefusal::Conversation),
        briefing_search::Refused::Range(RangeRefusal::Elsewhere),
        briefing_search::Refused::Range(RangeRefusal::EmptyRange),
        briefing_search::Refused::Range(RangeRefusal::Generation),
    ]);
}

#[test]
fn every_interactive_card_variant_has_a_message() {
    assert_localized(&[
        widgets::Error::ActionGone,
        widgets::Error::Component,
        widgets::Error::ComponentCount,
        widgets::Error::FieldId,
        widgets::Error::FormValue,
        widgets::Error::Json(serde_json::from_str::<u8>("x").unwrap_err()),
        widgets::Error::Title,
        widgets::Error::TooLarge,
        widgets::Error::TooManyFields,
    ]);
}
