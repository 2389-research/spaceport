//! Rex mutation refusals: the gone and unverified states are the sidebar's
//! own warnings, and the busy and pending states are the runtime's `Display`.
//!
//! The enum belongs to the runtime's operation ledger; the sidebar names its
//! own states, and the ledger's busy and pending sentences are shown as
//! written.

use crate::{i18n::fl, rex::workspace::Error};

/// The message for a New Workspace or an end this window refused before asking
/// Rex.
pub(crate) fn message(error: &Error) -> String {
    match error {
        Error::Busy => error.to_string(),
        // New Workspace and an end both name a workspace, and both treat a tab
        // they never hold as the same connection refusal: neither asks Rex
        // about a tab.
        Error::Gone | Error::NoDestination | Error::TabGone => fl!("sidebar-rex-end-gone"),
        Error::Pending => error.to_string(),
        Error::Unverified => fl!("sidebar-rex-workspace-reconnect"),
    }
}
