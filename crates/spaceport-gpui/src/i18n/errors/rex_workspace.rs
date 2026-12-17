//! Rex workspace refusals: two are the sidebar's own warnings, and the third
//! comes from `error-rex-workspace.ftl`.

use super::Localize;
use crate::{i18n::fl, rex::workspace::Error};

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            Self::Busy => fl!("sidebar-rex-workspace-busy"),
            Self::Pending => fl!("error-rex-workspace-pending"),
            Self::Unverified => fl!("sidebar-rex-workspace-reconnect"),
        }
    }
}
