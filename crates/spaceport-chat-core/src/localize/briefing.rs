//! The briefing request a window holds, from `error-chat.ftl`: the answer it
//! takes and the reasons it takes none.

use crate::briefing_request;
use spaceport_i18n::{Localize, fl};

impl Localize for briefing_request::Error {
    fn localize(&self) -> String {
        match self {
            Self::Answer(_) => fl!("error-chat-briefing-answer"),
            // Generations as exact decimal text, so no placeable rounds a
            // `u64`.
            Self::Generation { read, now } => fl!(
                "error-chat-briefing-generation",
                read = format!("{read}"),
                now = format!("{now}")
            ),
            Self::Unsupported { field } => {
                fl!("error-chat-briefing-unsupported", field = field.as_str())
            }
        }
    }
}
