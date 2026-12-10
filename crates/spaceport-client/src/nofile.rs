//! The limit on open files, raised once at startup so every chat's socket
//! fits.
//!
//! A chat link is one descriptor, and a program attached to hundreds of chats
//! reaches the soft limit macOS gives a process, 256, long before it runs out
//! of anything else. [`raise`] lifts the soft limit toward [`TARGET`], never
//! past the hard limit, which only root may change.

#[cfg(unix)]
use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};

/// The soft limit on open files the programs ask for: forty times what macOS
/// allows a process by default, and far past any number of chats one user
/// opens.
const TARGET: u64 = 10_240;

/// Raises the soft limit on open files toward [`TARGET`]. Call it once, at
/// startup, before anything opens a connection.
///
/// A refusal is logged rather than fatal: a process whose hard limit stays
/// low still runs, with fewer chats open.
#[cfg(unix)]
pub fn raise() {
    let Some(limit) = raised(getrlimit(Resource::Nofile)) else {
        return;
    };
    if let Err(error) = setrlimit(Resource::Nofile, limit) {
        tracing::warn!(category = "nofile", %error, "open-file limit not raised");
    }
}

/// Windows has no per-process ceiling of this kind to raise.
#[cfg(windows)]
pub fn raise() {}

/// The limit [`raise`] sets, or `None` when the soft limit already reaches
/// [`TARGET`] or the hard limit stops it there. A limit of `None` is
/// infinity, so it is never lowered to a number.
#[cfg(unix)]
fn raised(limit: Rlimit) -> Option<Rlimit> {
    let maximum = limit.maximum;
    let target = maximum.map_or(TARGET, |maximum| TARGET.min(maximum));
    if limit.current.is_none_or(|current| current >= target) {
        return None;
    }
    Some(Rlimit {
        current: Some(target),
        maximum,
    })
}

#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;
