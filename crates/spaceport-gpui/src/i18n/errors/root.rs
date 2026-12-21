//! The app's root `Error`: the variants whose words differ from their
//! `Display`, and every other failure as its `Display` text.

use super::Localize;
use crate::Error;

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            // keep-sorted start
            // The catalog's own messages, which name the state in the
            // sidebar's words rather than the error's.
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            Self::RexWorkspace(error) => super::rex_workspace::message(error),
            // Settings names the config keys the person edits, which the
            // error's `Display` does not.
            Self::Settings(error) => error.localize(),
            // An update failure names the check before the updater's own words.
            Self::Updates(error) => error.localize(),
            // keep-sorted end
            other => other.to_string(),
        }
    }
}
