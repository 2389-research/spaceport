//! This instance's own presence record: what it publishes about itself while
//! sharing is on, and the private key it signs that record with.
//!
//! A peer lists this instance from the signed counts-only record it leaves in
//! this user's share directory (`share list` reads the same directory). The
//! publisher runs on its own worker thread, so the UI thread only copies counts
//! from the snapshots the windows already hold and turns the switch on or off;
//! every signature and file operation stays off it.
//!
//! Nothing unshared is written at all: while `share_enabled` is off, the state
//! directory and share directory are left alone. While it is on, the instance
//! generates one Ed25519 key the first time and keeps it in a private state
//! file, publishes a signed claim for the counts it holds, renews it on a
//! bounded cadence and withdraws it when sharing turns off or the app quits.
//!
//! One state directory has one publisher at a time: a second app on the same
//! state directory (a `--socket` window running beside the first) waits on the
//! publisher lock and writes nothing until the first one lets it go.

mod app;
mod cadence;
mod counts;
mod error;
mod key;
mod owner;
mod peers;
mod publisher;

use gpui::App;
use spaceport_client::LocalNetworkAccess;
use spaceport_control_protocol::presence::{Counts, InstanceKey};

pub(crate) use app::install;
pub(crate) use error::Error;

/// The peer-claim snapshot the Settings Sharing page draws: this instance's
/// ticket and local-network answer, the claims standing now, and the claims
/// that lapsed since the last poll.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PeersView {
    pub sharing: bool,
    pub instance: InstanceKey,
    pub ticket: Option<String>,
    pub connectivity: LocalNetworkAccess,
    pub claims: Vec<ClaimRow>,
    pub lapsed: Vec<LapsedRow>,
    pub unreachable: usize,
    pub unreadable: usize,
    pub skipped: usize,
}

/// One peer's standing claim: its counts and the seconds until it lapses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ClaimRow {
    pub instance: InstanceKey,
    pub counts: Counts,
    pub renews_in: u64,
}

/// One peer's claim that lapsed: the seconds since its last record expired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LapsedRow {
    pub instance: InstanceKey,
    pub claimed_ago: u64,
}

/// The latest peer snapshot, or `None` before the worker's first tick.
#[allow(
    dead_code,
    reason = "2026-12-22: the Settings Sharing page calls this in the next g1257 slice"
)]
pub(crate) fn peers_view(cx: &App) -> Option<PeersView> {
    app::peers_view(cx)
}

/// The directory under this instance's state where presence records sit:
/// `share list` reads this same one.
pub(crate) const SHARE_DIR: &str = "share";
/// The private state file this instance's signing key and newest sequence
/// live in.
pub(crate) const KEY_FILE: &str = "presence.key";

#[cfg(test)]
mod tests;
