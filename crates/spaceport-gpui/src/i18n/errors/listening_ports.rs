//! Listening ports' failures, from `error-listening-ports.ftl`.

use super::Localize;
use crate::{i18n::fl, listening_ports::Error};

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            Self::Scan(_) => fl!("error-listening-ports-scan"),
            Self::Tool => fl!("error-listening-ports-tool"),
            Self::Unsupported => fl!("error-listening-ports-unsupported"),
        }
    }
}
