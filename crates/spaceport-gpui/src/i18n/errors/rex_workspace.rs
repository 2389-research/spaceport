//! Rex mutation refusals: the busy, gone and unverified states are the
//! sidebar's own warnings, and the pending state is the runtime's `Display`.
//!
//! The enum belongs to the runtime's operation ledger; the sidebar names its
//! own states, and the ledger's pending sentence is shown as written.

use crate::{i18n::fl, rex::workspace::Error};

/// The message for a New Workspace or an end this window refused before asking
/// Rex.
pub(crate) fn message(error: &Error) -> String {
    match error {
        Error::Busy => fl!("sidebar-rex-workspace-busy"),
        Error::Gone => fl!("sidebar-rex-end-gone"),
        Error::Pending => error.to_string(),
        Error::Unverified => fl!("sidebar-rex-workspace-reconnect"),
    }
}
