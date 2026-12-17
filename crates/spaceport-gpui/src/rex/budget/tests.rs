// ABOUTME: Check which device gives up a parked stream and when a device lags.
// ABOUTME: Keep the pool's room, its rotation and the foreground device's reservation.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-18: fixture counts and assertions must fail on an unexpected answer"
)]
use super::*;

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn the_largest_holder_gives_up_a_stream_first() {
    // One device parked three tabs while its peers parked one each.
    assert_eq!(evict(&[1, 3, 1], None), Some(1));
    assert_eq!(evict(&[2, 1], None), Some(0));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn the_device_the_user_opens_is_charged_only_when_it_holds_the_pool_alone() {
    // A key in device 0 asks for a stream: its quiet peer gives one up instead.
    assert_eq!(evict(&[2, 2], Some(0)), Some(1));
    // Nothing else is parked, so the requesting device gives up its own.
    assert_eq!(evict(&[3, 0], Some(0)), Some(0));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn equal_holders_take_turns_as_their_counts_change() {
    // The last of equal holders is charged, which leaves the peer the larger
    // one, so the next decision charges that peer rather than the same device.
    assert_eq!(evict(&[2, 2], None), Some(1));
    assert_eq!(evict(&[2, 1], None), Some(0));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_pool_with_nothing_parked_charges_nobody() {
    assert_eq!(evict(&[], None), None);
    assert_eq!(evict(&[0, 0], None), None);
    assert_eq!(evict(&[0], Some(0)), None);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_third_device_still_finds_room_in_the_pool() {
    // The pool is charged per device as well as together, so two devices at
    // their own budget leave the room a device that parked nothing needs, and
    // an attachment that is still detaching never eats the parked pool.
    const {
        assert!(PARKED_PER_DEVICE * 2 <= PARKED_STREAMS);
        assert!(INPUT_WORKERS > PARKED_STREAMS);
    }
    let full = [PARKED_PER_DEVICE, PARKED_PER_DEVICE, 0];
    assert_eq!(evict(&full, Some(2)), Some(1));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn the_pool_keeps_four_recent_streams_across_devices() {
    // The Rex contract keeps up to four recent streams while a device remains
    // live. Four devices holding one each fill the pool, so a fifth request
    // charges a holder instead of growing it, and only the two attachments the
    // window is using or finishing sit beside the pool.
    const {
        assert!(PARKED_STREAMS == 4);
        assert!(INPUT_WORKERS == PARKED_STREAMS + 2);
    }
    let full = [1; PARKED_STREAMS];
    assert_eq!(full.iter().sum::<usize>(), PARKED_STREAMS);
    assert_eq!(evict(&full, Some(PARKED_STREAMS)), Some(PARKED_STREAMS - 1));
}

#[test]
fn a_device_is_overloaded_only_past_the_rosters_it_may_skip() {
    let coalescing = Monitor {
        coalesced: SUPERSEDED_ROSTERS,
        ..Monitor::default()
    };
    assert!(
        !coalescing.overloaded(),
        "the budget itself is coalescing, not overload"
    );
    let behind = Monitor {
        coalesced: SUPERSEDED_ROSTERS + 1,
        ..Monitor::default()
    };
    assert!(behind.overloaded());
}
