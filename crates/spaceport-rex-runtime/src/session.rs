// ABOUTME: Hold one Rex device's connection record: its generation, health, retry place and streams.
// ABOUTME: End a connection in one place, so a lost device drops its streams and waits on its own curve.
use crate::{
    device::DeviceKey,
    epoch::Epoch,
    operation::Ledger,
    recovery::{Disposition, Schedule},
    subscription::Feed,
};
use serde::{Deserialize, Serialize};
use spaceport_control_protocol::protocol::rex::Failure;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::sync::Arc;
use std::time::Instant;

/// Complete rosters the window may skip between two takes before a device
/// reports itself overloaded. A take happens once per wake, so this is about
/// one roster per 10 ms of a device's output: faster than that is an intake
/// that is behind, whatever its transport is doing.
pub const SUPERSEDED_ROSTERS: usize = 8;

/// How one device's connection is doing, as the window reports and renders it.
/// The spelling is the wire's: the control socket's answer and the fleet watch
/// both carry these words, so a renamed variant is a broken reader.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Health {
    /// An attempt is open, or one has yet to verify a roster.
    #[default]
    Connecting,
    /// The last complete roster stood on a verified connection.
    Live,
    /// A connection that verified a roster was lost; the roster stands as stale.
    Stale,
    /// The device answered as another server, or refused this client.
    Denied,
    /// Nothing could be opened or read.
    Error,
}

/// One device's connection: everything about reaching it that is not the
/// window's to hold. The device owns its own record, so one host failing to
/// reach its peer costs that host alone.
///
/// A connection begins with [`Session::connect`] on the generation the runtime
/// minted, stands with [`Session::verified`], and ends only through
/// [`Session::ended`]: clearing the generation, dropping the guard, recording
/// the loss on the curve and mapping the health all happen there, so no caller
/// can leave half a connection behind. Nothing here touches a window, an
/// executor or a socket.
pub struct Session {
    /// The address this connection was opened on. A record without a live
    /// connection still names the device it belongs to.
    device: DeviceKey,
    /// The generation of the connection this device holds, minted by the
    /// runtime when the attempt began. A roster or diagnosis stamped with any
    /// other generation is dropped before it changes state, and a device with
    /// no connection holds none.
    epoch: Option<Epoch>,
    health: Health,
    /// The one diagnosis that stopped this device, cleared by the next
    /// verified roster.
    failure: Option<Failure>,
    /// Whether a roster stood on this device at all, which is what makes a
    /// later loss the app's to retry. A first attempt that verified nothing is
    /// the user's to repeat from the picker.
    stood: bool,
    /// Where this device is in the retry curve after a loss, and the one
    /// attempt it may still be waiting on.
    schedule: Schedule,
    /// Complete rosters this device published while the window held one it had
    /// not taken yet: what its intake was behind by at the last take.
    coalesced: usize,
    /// What this device asked Rex for: the one request it is waiting on and
    /// the receipt it last reported. The pending request dies with the epoch;
    /// the last report stands, because the CLI quotes it.
    pub(crate) ledger: Ledger,
    /// Every stream the live connection opened, and the one setup deadline
    /// that covers them. Dropping it revokes writes, so it lives exactly as
    /// long as the connection does.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    guard: Option<spaceport_rex_client::ssh::Guard>,
    /// The identity this connection verified, checked again on every attempt.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pin: Option<Arc<spaceport_rex_client::control::Pin>>,
}

impl Default for Session {
    /// A record before a connection names its device: the preview surface and
    /// the window that holds no destination live here. Nothing routes by this
    /// key, because a delivery is matched by epoch and a registry by the view's
    /// own device.
    fn default() -> Self {
        Self::new(DeviceKey::new(""))
    }
}

impl Session {
    /// One device's connection record, held before anything is opened for it.
    pub fn new(device: DeviceKey) -> Self {
        Self {
            device,
            epoch: None,
            health: Health::Connecting,
            failure: None,
            stood: false,
            schedule: Schedule::default(),
            coalesced: 0,
            ledger: Ledger::default(),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            guard: None,
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            pin: None,
        }
    }

    /// The device this record belongs to.
    pub fn device(&self) -> &DeviceKey {
        &self.device
    }

    /// The generation of the connection this device holds now, if it holds
    /// one. A caller compares a delivery against this through
    /// [`Session::accept`] rather than reading it.
    pub fn epoch(&self) -> Option<&Epoch> {
        self.epoch.as_ref()
    }

    /// How the connection is doing.
    pub fn health(&self) -> Health {
        self.health
    }

    /// The diagnosis that stopped this device, if one did.
    pub fn failure(&self) -> Option<Failure> {
        self.failure
    }

    /// Where this device is in the retry curve.
    pub fn schedule(&self) -> &Schedule {
        &self.schedule
    }

    /// The retry curve as the one executor that waits on it reads it: it arms
    /// one task, spends a wait on a wake and disarms when the task is dropped.
    /// The curve itself, and supervision, are the runtime's.
    pub fn schedule_mut(&mut self) -> &mut Schedule {
        &mut self.schedule
    }

    /// Puts the health a view reports without a connection ending.
    ///
    /// A fixture seam for cross-crate test setup that renders a state no
    /// network reaches: nothing in the app calls it, and the app changes health
    /// through [`Session::connect`], [`Session::verified`] and
    /// [`Session::ended`] only.
    #[doc(hidden)]
    pub fn set_health(&mut self, health: Health) {
        self.health = health;
    }

    /// Opens this device's connection on `epoch`: the generation the runtime
    /// minted, which the device names from here on. The record's device follows
    /// the connection's, so the curve scatters a retry by the address the
    /// attempt was opened on even when the window holds no target string.
    ///
    /// End the connection you still hold through [`Session::ended`] before
    /// opening another: this replaces the epoch, and a pending operation dies
    /// with it, so a guard still held is only swapped by `hold_guard` or
    /// dropped with the session.
    pub fn connect(&mut self, epoch: Epoch) {
        self.device = epoch.device().clone();
        self.epoch = Some(epoch);
        self.health = Health::Connecting;
        self.coalesced = 0;
        self.ledger.release();
    }

    /// A complete roster stood on this connection: the device is live, the
    /// diagnosis that stopped it is gone, and the curve starts over.
    pub fn verified(&mut self) {
        self.health = Health::Live;
        self.failure = None;
        self.stood = true;
        self.schedule.verified();
    }

    /// The app is opening this device again: the curve moves on, and any wait
    /// this device had belongs to the attempt that began.
    pub fn attempting(&mut self) {
        self.schedule.began();
    }

    /// Ends the connection this device held, whatever the diagnosis. The
    /// generation is cleared before the curve is read, so nothing stamped with
    /// it can change state after this and a delivery taken from its feed is
    /// refused; a pending operation dies with the epoch, while the last
    /// reported receipt stands; the guard is dropped, which revokes every
    /// stream the connection opened; the curve records the loss and the health
    /// maps it.
    ///
    /// Returns the [`Disposition`] of the loss, which the view takes as its
    /// edge to release its own half: its tasks, its input attachment and its
    /// parked streams. A lost device never keeps a live attachment.
    ///
    /// The view must also drop its [`Feed`] and the publisher that filled it:
    /// dropping the publisher is what makes [`Feed::closed`] true, and a worker
    /// that finds the handoff closed synthesizes the end the connection never
    /// reported.
    pub fn ended(&mut self, failure: Failure) -> Disposition {
        // The connection this device held is over: nothing stamped with its
        // generation may change state after this.
        self.epoch = None;
        self.ledger.release();
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.guard.take();
        // A channel lost under a standing roster is a stale roster rather than
        // an unreachable device, so its panes keep the last verified state.
        let failure = if self.stood && failure == Failure::Unreachable {
            Failure::StaleRoster
        } else {
            failure
        };
        // Only a device that answered before is opened again by the app: a
        // first attempt that verified nothing is the user's to retry from the
        // picker. The epoch names the device it was minted for, so the retry is
        // scattered by the address the connection was opened on even when the
        // window holds no target string.
        let disposition = if self.stood {
            self.schedule.failed(failure, &self.device, Instant::now())
        } else {
            crate::recovery::disposition(failure)
        };
        // A connection that ended cannot keep a supervisor task for the wait it
        // had: the attempt is over, and the next loss arms its own.
        self.schedule.disarm();
        self.failure = Some(failure);
        self.health = match failure {
            _ if self.stood => Health::Stale,
            Failure::AuthorizationDenied | Failure::ChangedIdentity => Health::Denied,
            _ => Health::Error,
        };
        disposition
    }

    /// Whether a delivery taken from `feed` belongs to the connection this
    /// device holds now. A delivery stamped with a generation the device has
    /// left is refused before it can change a cell, a selection or a receipt
    /// (RX04), and the depth the intake was behind by is taken with it.
    pub fn accept<T, E>(&mut self, feed: &Feed<T, E>) -> bool {
        if feed.stale(self.epoch.as_ref()) {
            return false;
        }
        self.coalesced = feed.superseded();
        true
    }

    /// Whether the window has fallen past its budget of complete rosters behind
    /// this device. The newest complete roster still stands, so this names an
    /// intake that is behind and never a cell that is stale.
    pub fn overloaded(&self) -> bool {
        self.coalesced > SUPERSEDED_ROSTERS
    }

    /// Holds the streams a live connection opened, so they die with it.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub fn hold_guard(&mut self, guard: spaceport_rex_client::ssh::Guard) {
        self.guard = Some(guard);
    }

    /// Drops the guard before a diagnosis names the loss: a revoked write never
    /// reaches the server, and a guard that is gone cannot keep a stream open.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub fn release_guard(&mut self) {
        self.guard.take();
    }

    /// Records the identity this connection verified.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub fn hold_pin(&mut self, pin: Arc<spaceport_rex_client::control::Pin>) {
        self.pin = Some(pin);
    }

    /// The identity this connection verified, if one did.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub fn pin(&self) -> Option<&spaceport_rex_client::control::Pin> {
        self.pin.as_deref()
    }

    /// A second handle on the verified identity, which a request carries so it
    /// can only reach the server that answered it.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub fn identity(&self) -> Option<Arc<spaceport_rex_client::control::Pin>> {
        self.pin.clone()
    }
}

#[cfg(test)]
mod tests;
