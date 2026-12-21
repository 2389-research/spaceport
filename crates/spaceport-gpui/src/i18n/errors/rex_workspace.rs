//! Rex mutation refusals: the busy, gone and unverified states are the
//! sidebar's own warnings, and the pending state comes from
//! `error-rex-workspace.ftl`.
//!
//! The enum belongs to the runtime's operation ledger, which words nothing for
//! the window, so the app words it here.

use crate::{i18n::fl, rex::workspace::Error};

/// The message for a New Workspace or an end this window refused before asking
/// Rex.
pub(crate) fn message(error: &Error) -> String {
    match error {
        Error::Busy => fl!("sidebar-rex-workspace-busy"),
        Error::Gone => fl!("sidebar-rex-end-gone"),
        Error::Pending => fl!("error-rex-workspace-pending"),
        Error::Unverified => fl!("sidebar-rex-workspace-reconnect"),
    }
}
