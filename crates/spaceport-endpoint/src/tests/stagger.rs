//! Hosts that came up or dropped together must not do their work on one frame:
//! the retry curve spreads per host, and the periodic interval a host is read
//! at is its own.
use super::*;
use crate::stagger::{period, share};
use spaceport_live::ConnectionStatus;
use std::sync::Arc;
use std::time::{Duration, Instant};

const DIALING: Transport = Transport {
    handled: true,
    alive: true,
    can_restart: true,
};

/// `count` saved hosts that all dropped on `now`, on their first failed
/// attempt: one second of backoff, before any host has proved itself.
fn dropped_together(count: u32, now: Instant) -> Vec<Host> {
    (0..count)
        .map(|index| {
            let mut host = Host::new(&format!("ssh:build-{index:02}"), true);
            host.enter(Transition::Connect);
            host.enter(Transition::Lost {
                now,
                lost: "connection lost".into(),
            });
            host
        })
        .collect()
}

#[test]
fn a_key_keeps_its_share() {
    assert_eq!(share("ssh:build-01"), share("ssh:build-01"));
    assert!((0.0..1.0).contains(&share("ssh:build-01")));
}

#[test]
fn a_period_stays_within_a_quarter() {
    let interval = Duration::from_secs(120);
    for index in 0..40 {
        let period = period(&format!("ssh:host-{index}"), interval);
        assert!(
            period >= interval.mul_f32(0.75) && period < interval.mul_f32(1.25),
            "{period:?}"
        );
    }
}

#[test]
fn hosts_that_dropped_together_retry_apart() {
    let dropped = Instant::now();
    // Every host of a fleet that lost the network at once.
    let mut at: Vec<Instant> = dropped_together(24, dropped)
        .iter()
        .map(Host::retry_at)
        .collect();
    // The first retry is one second, and a host takes up to a quarter off it.
    let base = Duration::from_secs(1);
    let quarter = base / 4;
    at.sort();
    let earliest = *at.first().unwrap();
    let latest = *at.last().unwrap();
    assert!(earliest > dropped + base - quarter, "{earliest:?}");
    assert!(latest <= dropped + base, "{latest:?}");
    assert!(
        latest.duration_since(earliest) >= quarter / 2,
        "they fall apart, not on one tick: {at:?}"
    );
    at.dedup();
    assert!(at.len() >= 20, "no tick takes most hosts: {at:?}");
}

#[test]
fn one_recovered_host_resumes_on_its_own_schedule() {
    let dropped = Instant::now();
    let mut hosts = dropped_together(2, dropped);
    // Whichever host is due first dials without waiting for the other's turn.
    let (first, second) = if hosts[0].retry_at() <= hosts[1].retry_at() {
        (0, 1)
    } else {
        (1, 0)
    };
    let turn = hosts[first].retry_at();
    let other_turn = hosts[second].retry_at();
    assert!(turn < other_turn, "the two keep their own turns");
    assert!(hosts[first].may_dial(true));

    hosts[first].enter(Transition::Connect);
    hosts[first].live_mut().status = ConnectionStatus::Connected;
    hosts[first].live_mut().snapshot = Some(Arc::new(snapshot()));
    hosts[first].enter(Transition::Observe {
        now: turn,
        transport: DIALING,
    });
    assert_eq!(hosts[first].phase(), Phase::Online);
    assert_eq!(
        hosts[second].retry_at(),
        other_turn,
        "the other keeps its turn"
    );

    // Its next drop is timed from its own recovery, on the second rung of its
    // own curve, and the other host keeps the turn it already had.
    let again = turn + Duration::from_secs(5);
    hosts[first].enter(Transition::Lost {
        now: again,
        lost: "connection lost".into(),
    });
    assert!(
        hosts[first].retry_at() > again + Duration::from_millis(1500)
            && hosts[first].retry_at() <= again + Duration::from_secs(2),
        "{:?}",
        hosts[first].retry_at()
    );
    assert_eq!(hosts[second].retry_at(), other_turn);
}
