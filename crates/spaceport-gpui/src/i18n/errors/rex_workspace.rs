//! Rex workspace refusals: two are the sidebar's own warnings, and the third
//! comes from `error-rex-workspace.ftl`.
//!
//! The enum belongs to the runtime's operation ledger, which words nothing for
//! the window, so the app words it here.

use crate::{i18n::fl, rex::workspace::Error};

/// The message for a New Workspace this window refused before asking Rex.
pub(crate) fn message(error: &Error) -> String {
    match error {
        Error::Busy => fl!("sidebar-rex-workspace-busy"),
        Error::Pending => fl!("error-rex-workspace-pending"),
        Error::Unverified => fl!("sidebar-rex-workspace-reconnect"),
    }
}
