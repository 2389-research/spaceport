//! The answer a person confirmed on its way to the session it was read for,
//! from `error-chat.ftl`: the one fact that ended the review, or the one
//! failure that kept the session from taking the answer.
//!
//! A refusal that wraps another error calls that error's own `localize()`, so a
//! failure has one message as it has one definition: the confirmation says
//! which fact ended the review, and the session why it takes no write. An
//! answer that does not fit the form is worded once, as the request words it.
//! No variant puts its ids in a message.

use crate::briefing_delivery::Error;
use spaceport_i18n::{Localize, fl};

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            // keep-sorted start
            Self::Answer(_) => fl!("error-chat-briefing-answer"),
            Self::Confirmation(refusal) => refusal.localize(),
            Self::Epoch { .. } => fl!("error-chat-handoff-epoch"),
            Self::Identity(_) => fl!("error-chat-handoff-identity"),
            Self::Session(error) => error.localize(),
            Self::Uncorrelated => fl!("error-chat-handoff-uncorrelated"),
            Self::Waiting { .. } => fl!("error-chat-handoff-waiting"),
            Self::Withdrawn { .. } => fl!("error-chat-handoff-withdrawn"),
            // keep-sorted end
        }
    }
}
