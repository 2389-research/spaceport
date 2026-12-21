//! A confirmed briefing action a write may not take, from `error-chat.ftl`:
//! the one fact that ended the review, said to the person who made it.

use crate::briefing_confirmation::Error;
use spaceport_i18n::{Localize, fl};

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            Self::Action => fl!("error-chat-confirmation-action"),
            Self::Edited => fl!("error-chat-confirmation-edited"),
            Self::Epoch { .. } => fl!("error-chat-handoff-epoch"),
            Self::Generation => fl!("error-chat-confirmation-generation"),
            Self::Identity(_) => fl!("error-chat-handoff-identity"),
            Self::Incarnation => fl!("error-chat-confirmation-incarnation"),
            Self::Payload => fl!("error-chat-confirmation-payload"),
            Self::Replaced => fl!("error-chat-confirmation-replaced"),
            // Another host or place and the same terminal without the reviewed
            // conversation are one sentence here: the person is told the
            // session is not the one they read, and the variant says which.
            Self::Session(_) => fl!("error-chat-confirmation-session"),
            Self::Withdrawn => fl!("error-chat-confirmation-withdrawn"),
        }
    }
}
