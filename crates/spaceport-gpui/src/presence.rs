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
mod counts;
mod error;
mod key;
mod owner;
mod publisher;

pub(crate) use app::install;
pub(crate) use error::Error;

/// The directory under this instance's state where presence records sit:
/// `share list` reads this same one.
pub(crate) const SHARE_DIR: &str = "share";
/// The private state file this instance's signing key and newest sequence
/// live in.
pub(crate) const KEY_FILE: &str = "presence.key";

#[cfg(test)]
mod tests;
