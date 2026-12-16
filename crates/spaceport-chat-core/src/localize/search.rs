//! A search of the copy this client retains of one conversation, from
//! `error-chat.ftl`: the terms it takes and the readings it refuses.

use crate::briefing_search::Refused;
use spaceport_client::briefing_ranges::Refusal;
use spaceport_i18n::{Localize, fl};

impl Localize for Refused {
    fn localize(&self) -> String {
        match self {
            // keep-sorted start
            Self::EmptyTerm => fl!("error-chat-search-empty-term"),
            // Characters as exact decimal text, so no placeable rounds a `usize`.
            Self::LongTerm { chars } => {
                fl!("error-chat-search-long-term", chars = format!("{chars}"))
            }
            Self::Range(refusal) => refusal_message(refusal),
            // keep-sorted end
        }
    }
}

/// The ranges module's own reason for refusing a copy, from `error-chat.ftl`.
///
/// The reason's type belongs to `spaceport-client`, so this crate words each of
/// its reasons rather than calling the type's own `localize()`.
fn refusal_message(refusal: &Refusal) -> String {
    match refusal {
        // keep-sorted start
        Refusal::Boot => fl!("error-chat-search-range-boot"),
        Refusal::Conversation => fl!("error-chat-search-range-conversation"),
        Refusal::Elsewhere => fl!("error-chat-search-range-elsewhere"),
        Refusal::EmptyRange => fl!("error-chat-search-range-empty"),
        Refusal::Generation => fl!("error-chat-search-range-generation"),
        // keep-sorted end
    }
}
