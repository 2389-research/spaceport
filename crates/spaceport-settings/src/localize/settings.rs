//! Settings and themes: the one sentence whose words differ from its
//! `Display`, from `error-palette.ftl`. Every other failure shows the
//! `Display`, which carries the loader's, the parser's and the system's own
//! words as they are.

use crate::Error;
use spaceport_i18n::{Localize, fl};

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            // The config table and its limits are the person's words for the
            // problem; the log line names the value that failed to parse.
            Self::InvalidProjectRoots => fl!("error-palette-project-roots"),
            other => other.to_string(),
        }
    }
}
