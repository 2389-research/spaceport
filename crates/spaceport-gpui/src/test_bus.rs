// ABOUTME: Gate and polling helpers for checks that need an isolated D-Bus bus.
// ABOUTME: Refuses to run unless SPACEPORT_TEST_PRIVATE_BUS=1 opts in on one private bus.
#![allow(clippy::unwrap_used)]

use std::{
    sync::{Mutex, MutexGuard},
    time::Duration,
};

/// How long a blocking channel wait may stay silent before the check fails.
pub(crate) const WAIT: Duration = Duration::from_secs(10);

/// How many scheduler polls a wait tolerates before failing a stuck run.
const POLLS: usize = 10_000_000;

static BUS: Mutex<()> = Mutex::new(());

/// Refuses to run unless the check was launched on one isolated bus.
///
/// Run under `dbus-run-session` with `SPACEPORT_TEST_PRIVATE_BUS=1`, and point
/// both `DBUS_SESSION_BUS_ADDRESS` and `DBUS_SYSTEM_BUS_ADDRESS` at that same
/// private daemon, so a check never reaches a user's real session or system
/// bus. Never run one of these checks on a real desktop session's bus.
pub(crate) fn require_private_bus() {
    assert!(
        std::env::var("SPACEPORT_TEST_PRIVATE_BUS").as_deref() == Ok("1"),
        "set SPACEPORT_TEST_PRIVATE_BUS=1 under dbus-run-session to run this check; never on a real session bus"
    );
    let address = |name: &str| std::env::var(name).unwrap_or_default();
    let session = address("DBUS_SESSION_BUS_ADDRESS");
    let system = address("DBUS_SYSTEM_BUS_ADDRESS");
    assert!(
        !session.is_empty(),
        "DBUS_SESSION_BUS_ADDRESS must name the private bus; run this check under dbus-run-session"
    );
    assert_eq!(
        session, system,
        "DBUS_SYSTEM_BUS_ADDRESS must name the same private bus as DBUS_SESSION_BUS_ADDRESS, never the real system bus"
    );
}

/// Serializes checks that own the same well-known bus names.
pub(crate) fn lock() -> MutexGuard<'static, ()> {
    BUS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Polls `ready` until it reports the awaited signal.
///
/// The bound only fails a stuck run; progress comes from the scheduler or a bus
/// peer, never from elapsed wall time.
pub(crate) fn wait_for(what: &str, mut ready: impl FnMut() -> bool) {
    for _ in 0..POLLS {
        if ready() {
            return;
        }
        std::thread::yield_now();
    }
    panic!("timed out waiting for {what}");
}
