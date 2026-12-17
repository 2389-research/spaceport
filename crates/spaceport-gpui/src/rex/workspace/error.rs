//! Why New Workspace did not ask Rex for a workspace.

/// The checks that run before Rex is asked, one variant per state that
/// refuses the request. A refusal leaves Rex and the device untouched, so
/// there is nothing to undo and no receipt to follow.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The worker pool that sets up terminals is full.
    #[error("Rex is busy. Try again after the terminals connect.")]
    Busy,
    /// A creation is already in flight for this device.
    #[error("A Rex workspace is already being created. Wait for it to appear before asking again.")]
    Pending,
    /// The selected device is stale, unverified, or has no device selected.
    #[error("Reconnect the Rex device before creating a workspace.")]
    Unverified,
}
