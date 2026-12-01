//! Told from the two clocks when the machine slept, and from the system's
//! network monitor when its network came back or changed.
//!
//! Sleep is told from the two clocks: the monotonic clock behind `Instant`
//! stops while macOS and Linux are suspended, and the wall clock does not. A
//! wall clock set forward looks the same, and costs only one extra ping.
//! Whether Windows' monotonic clock stops in sleep is unproven; SSH endpoints,
//! the links this matters for, are not supported there.
//!
//! The network after a wake is often not up yet: Wi-Fi joins seconds later,
//! and a dial made before then hangs until its timeout. On macOS the system's
//! network path monitor says when a usable path comes back, which recovers
//! connections as a wake does, and when a usable path changes, such as a VPN
//! coming up or the primary interface moving, which only live links
//! prove themselves: such reports also arrive for changes that matter to no
//! connection, so they must not abandon dials or start backoffs over.
//! Elsewhere only the clocks are watched.

use spaceport_client::Suspicion;
use std::time::{Duration, Instant, SystemTime};

#[cfg(target_os = "macos")]
mod network;

/// How far the wall clock must run ahead of the monotonic one to count as a
/// sleep. Long enough that scheduling jitter and small clock slews never do.
const SLEEP_GAP: Duration = Duration::from_secs(5);
/// The fewest seconds between recoveries a network change starts. A path
/// settling reports several changes in a burst; the first recovers at once,
/// and the rest wait out this gap and recover once more for the final path.
const NETWORK_SETTLE: Duration = Duration::from_secs(1);

/// What made connections suspect, weakest first: a stronger trigger does
/// everything a weaker one does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trigger {
    /// A usable path changed into another usable one.
    PathChanged,
    /// A usable path came back after there was none.
    NetworkRestored,
    Sleep,
}

impl Trigger {
    /// How suspect a live link is. A link that lived through a network change
    /// may still be retransmitting after the stall, so only a sleep asks for
    /// an answer within seconds.
    pub(crate) fn suspicion(self) -> Suspicion {
        match self {
            Self::PathChanged | Self::NetworkRestored => Suspicion::NetworkChanged,
            Self::Sleep => Suspicion::Slept,
        }
    }
}

/// How many network changes the monitor has reported, by kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NetworkChanges {
    pub restored: u64,
    pub changed: u64,
}

/// The two clocks and the network changes, read once per poll.
pub struct WakeClock {
    instant: Instant,
    wall: SystemTime,
    /// The network changes reported at the last reading.
    network: NetworkChanges,
    /// The strongest network change seen but not yet recovered from, held
    /// back by `NETWORK_SETTLE`.
    pending: Option<Trigger>,
    recovered: Option<Instant>,
}

impl WakeClock {
    pub fn new(instant: Instant, wall: SystemTime, network: NetworkChanges) -> Self {
        Self {
            instant,
            wall,
            network,
            pending: None,
            recovered: None,
        }
    }

    pub fn now() -> Self {
        Self::new(Instant::now(), SystemTime::now(), network_changes())
    }

    /// Whether the machine slept since the last reading. A wall clock set
    /// backwards is no sleep.
    pub fn woke(&mut self, instant: Instant, wall: SystemTime) -> bool {
        let awake = instant.saturating_duration_since(self.instant);
        let passed = wall.duration_since(self.wall).unwrap_or_default();
        self.instant = instant;
        self.wall = wall;
        passed.saturating_sub(awake) >= SLEEP_GAP
    }

    /// Whether connections should be recovered now, and why. `network` is the
    /// network changes reported so far. A sleep always recovers: the
    /// monotonic clock barely moved across it, so no settling gap can be
    /// measured against it.
    pub fn due(
        &mut self,
        instant: Instant,
        wall: SystemTime,
        network: NetworkChanges,
    ) -> Option<Trigger> {
        let slept = self.woke(instant, wall);
        let seen = if network.restored != self.network.restored {
            Some(Trigger::NetworkRestored)
        } else if network.changed != self.network.changed {
            Some(Trigger::PathChanged)
        } else {
            None
        };
        self.pending = self.pending.max(seen);
        self.network = network;
        // A change seen during the sleep is folded into the wake reading and
        // cleared with it: the sleep recovery that follows is a superset of
        // what the change's own would ask (a thorough reset and the stronger
        // probe), so it never needs its own settling gap.
        let trigger = if slept {
            Trigger::Sleep
        } else if let Some(pending) = self.pending
            && self
                .recovered
                .is_none_or(|at| instant.saturating_duration_since(at) >= NETWORK_SETTLE)
        {
            pending
        } else {
            return None;
        };
        self.pending = None;
        self.recovered = Some(instant);
        Some(trigger)
    }
}

/// Starts watching the network, once for the app rather than per window, so
/// test windows never start the system's monitor. Does nothing where no
/// monitor is available.
pub fn watch_network() {
    #[cfg(target_os = "macos")]
    network::watch();
}

/// The network changes reported since [`watch_network`]; always none before
/// it or where none is watched.
pub fn network_changes() -> NetworkChanges {
    #[cfg(target_os = "macos")]
    {
        network::changes()
    }
    #[cfg(not(target_os = "macos"))]
    {
        NetworkChanges::default()
    }
}
