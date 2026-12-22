//! The worker's slower cadences: when the Local Network probe and peer poll
//! run, and how long a failed endpoint bind waits before retrying.
//!
//! Pure and counted in one-second worker ticks, so tests drive it without
//! sleeping or reading a clock.
use spaceport_client::LocalNetworkAccess;

/// How many one-second worker ticks pass between Local Network probes and
/// peer polls. Five seconds keeps a peer close to its 90-second window while
/// saving a multicast probe and a QUIC handshake on every one-second tick.
pub(crate) const PEER_POLL_TICKS: u64 = 5;
/// The first wait after a failed endpoint bind, in worker ticks.
pub(crate) const BIND_RETRY_FIRST_TICKS: u64 = 2;
/// The longest wait after a failed endpoint bind, before the wait is capped.
pub(crate) const BIND_RETRY_MAX_TICKS: u64 = 30;

/// What slower work is due at the start of one worker tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Due {
    pub peers: bool,
    pub bind: bool,
}

/// Which slower work a worker tick runs.
#[derive(Clone, Debug, Default)]
pub(crate) struct Schedule {
    tick: u64,
    next_peer: u64,
    next_bind: u64,
    bind_failures: u32,
}

impl Schedule {
    /// Starts one worker tick: the first tick, and every [`PEER_POLL_TICKS`]
    /// ticks after it, is due a peer poll and Local Network probe. A bind is
    /// due unless a failed bind is still inside its backoff wait.
    pub(crate) fn begin_tick(&mut self) -> Due {
        let tick = self.tick;
        let peers = tick >= self.next_peer;
        if peers {
            self.next_peer = tick.saturating_add(PEER_POLL_TICKS);
        }
        let bind = tick >= self.next_bind;
        self.tick = tick.saturating_add(1);
        Due { peers, bind }
    }

    /// The peer list changed: a bind can try at once, and a fresh failure
    /// starts its backoff over.
    pub(crate) fn bind_changed(&mut self) {
        self.bind_failures = 0;
        self.next_bind = self.tick;
    }

    /// A bind succeeded: the next failure starts its backoff over.
    pub(crate) fn bind_succeeded(&mut self) {
        self.bind_failures = 0;
        self.next_bind = self.tick;
    }

    /// A bind failed: wait a growing number of ticks before the next attempt.
    pub(crate) fn bind_failed(&mut self) {
        self.bind_failures = self.bind_failures.saturating_add(1);
        let wait = bind_wait(self.bind_failures);
        self.next_bind = self.tick.saturating_add(wait.saturating_sub(1));
    }

    /// The endpoint changed: poll configured peers again next tick instead
    /// of waiting for the cadence.
    pub(crate) fn peer_poll_soon(&mut self) {
        self.next_peer = self.tick;
    }

    /// Sharing turned off: start over when it turns on again.
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }
}

fn bind_wait(failures: u32) -> u64 {
    let exponent = failures.saturating_sub(1).min(16);
    BIND_RETRY_FIRST_TICKS
        .saturating_mul(1u64 << exponent)
        .min(BIND_RETRY_MAX_TICKS)
}

/// The local-network answer for one tick: probe again when peer work is due,
/// otherwise keep the last answer. A refused probe recovers on its own on a
/// later due tick.
pub(crate) fn connectivity(
    cached: &mut LocalNetworkAccess,
    due: bool,
    probe: impl FnOnce() -> LocalNetworkAccess,
) -> LocalNetworkAccess {
    if due {
        *cached = probe();
    }
    *cached
}
