// ABOUTME: Say why a Rex mutation did not ask Rex for a change.
// ABOUTME: Keep a busy pool, a request already out, a gone workspace and an unverified device apart.

/// Why a Rex mutation did not ask Rex for a change.
///
/// The checks that run before Rex is asked, one variant per state that
/// refuses the request. A refusal leaves Rex and the device untouched, so
/// there is nothing to undo and no receipt to follow.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The worker pool that sets up terminals is full.
    #[error("Rex is busy. Try again after the terminals connect.")]
    Busy,
    /// The workspace this mutation targets is no longer in the device’s roster.
    #[error("The Rex workspace is no longer listed on this device.")]
    Gone,
    /// The workspace a move asked for is no longer in the device’s roster.
    #[error("The destination Rex workspace is no longer listed on this device.")]
    NoDestination,
    /// A request is already in flight for this device, waiting on Rex’s
    /// answer or on the read that settles a lost reply.
    #[error(
        "A Rex workspace request is already in flight. Wait for Rex’s answer before asking again."
    )]
    Pending,
    /// The tab this mutation targets is no longer in its workspace: another
    /// client moved it away.
    #[error("The Rex tab is no longer in that workspace on this device.")]
    TabGone,
    /// The selected device is stale, unverified, or has no device selected.
    #[error("Reconnect the Rex device before changing a workspace.")]
    Unverified,
}
