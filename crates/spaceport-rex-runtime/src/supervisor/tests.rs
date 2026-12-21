// ABOUTME: Check the retry supervisor's loop, its wake recheck and its armed flag.
// ABOUTME: Drive it with scripted readings and a recording opener: no clock, no sleep, no timer.
use super::*;
use crate::device::DeviceKey;
use spaceport_control_protocol::protocol::rex::Failure;
use std::collections::VecDeque;

/// A reading `ms` milliseconds after the test's origin, never the wall clock.
fn reading(origin: Instant, ms: u64) -> Reading {
    Reading::at(origin + Duration::from_millis(ms))
}

/// A device that has failed `attempts` times since a roster last verified, and
/// lost it at `origin`.
fn failed(attempts: u32, device: &str, origin: Instant) -> Schedule {
    let mut schedule = Schedule::default();
    for _ in 0..attempts {
        schedule.began();
    }
    schedule.failed(Failure::Unreachable, &DeviceKey::new(device), origin);
    schedule
}

/// A clock that answers with the readings a test scripted, in order.
struct Script(VecDeque<Reading>);

impl Script {
    fn new(readings: impl IntoIterator<Item = Reading>) -> Self {
        Self(readings.into_iter().collect())
    }
}

impl Clock for Script {
    fn wait(&mut self) -> Reading {
        match self.0.pop_front() {
            Some(reading) => reading,
            None => panic!("the supervisor read past its scripted readings"),
        }
    }
}

/// An opener that counts its calls and answers as the test scripted.
struct Opener(VecDeque<Opened>, u32);

impl Opener {
    fn new(answers: impl IntoIterator<Item = Opened>) -> Self {
        Self(answers.into_iter().collect(), 0)
    }

    fn open(&mut self) -> Opened {
        self.1 += 1;
        match self.0.pop_front() {
            Some(opened) => opened,
            None => panic!("the opener was called past its scripted answers"),
        }
    }
}

#[test]
fn a_wait_keeps_waiting_until_it_is_due() {
    let origin = Instant::now();
    let mut schedule = failed(0, "studio", origin);
    assert_eq!(step(&mut schedule, reading(origin, 100)), Step::Wait);
    assert_eq!(step(&mut schedule, reading(origin, 300)), Step::Wait);
    // The first wait is half a second scattered by up to a quarter: by 700 ms
    // it is due whatever the device's scatter is.
    assert_eq!(step(&mut schedule, reading(origin, 700)), Step::Open);
}

#[test]
fn a_sleep_spends_the_wait_at_once_and_keeps_the_curve_place() {
    let origin = Instant::now();
    let mut schedule = failed(3, "studio", origin);
    // A wait earned while the machine could not answer is spent on the first
    // reading after it wakes.
    assert_eq!(
        step(&mut schedule, reading(origin, 100).slept()),
        Step::Open
    );
    // The attempt begins and fails again: the wait is the longer one for the
    // place the curve kept (four attempts: 8 s scattered by up to a quarter).
    let again = origin + Duration::from_secs(32);
    schedule.began();
    schedule.failed(Failure::Unreachable, &DeviceKey::new("studio"), again);
    assert_eq!(step(&mut schedule, reading(origin, 37_000)), Step::Wait);
    assert_eq!(step(&mut schedule, reading(origin, 42_500)), Step::Open);
}

#[test]
fn a_network_change_spends_the_wait_too() {
    let origin = Instant::now();
    let mut schedule = failed(0, "studio", origin);
    assert_eq!(
        step(&mut schedule, reading(origin, 100).moved()),
        Step::Open
    );
}

#[test]
fn the_opener_runs_once_when_the_wait_is_due() {
    let origin = Instant::now();
    let mut schedule = failed(0, "studio", origin);
    let mut clock = Script::new([reading(origin, 100), reading(origin, 700)]);
    let mut opener = Opener::new([Opened::Taken]);
    let end = supervise(&mut schedule, &mut clock, &mut || opener.open());
    assert_eq!(end, End::Opened);
    assert_eq!(opener.1, 1, "the due wait opened the device once");
}

#[test]
fn a_deferred_opener_keeps_the_supervisor_its_place() {
    let origin = Instant::now();
    let mut schedule = failed(0, "studio", origin);
    let mut clock = Script::new([reading(origin, 700), reading(origin, 900)]);
    let mut opener = Opener::new([Opened::Deferred, Opened::Taken]);
    let end = supervise(&mut schedule, &mut clock, &mut || opener.open());
    assert_eq!(end, End::Opened);
    assert_eq!(
        opener.1, 2,
        "a deferred attempt is tried again on the next reading"
    );
}

#[test]
fn a_device_a_person_must_settle_never_arms() {
    let origin = Instant::now();
    let mut schedule = failed(0, "studio", origin);
    schedule.require_review(Some(Failure::ChangedIdentity));
    assert!(
        !arm(&mut schedule),
        "a reviewed device is not retried by any task"
    );
    assert_eq!(step(&mut schedule, reading(origin, 700)), Step::Stop);
    let mut clock = Script::new([reading(origin, 700)]);
    let mut opening = false;
    let end = supervise(&mut schedule, &mut clock, &mut || {
        opening = true;
        Opened::Taken
    });
    assert_eq!(end, End::Idle);
    assert!(!opening, "no opener ran for a reviewed device");
}

#[test]
fn an_attempt_that_began_or_a_roster_that_verified_ends_the_task() {
    let origin = Instant::now();
    let mut began = failed(0, "studio", origin);
    began.began();
    assert_eq!(step(&mut began, reading(origin, 700)), Step::Stop);
    assert!(!arm(&mut began), "an attempt that began has nothing to arm");

    let mut verified = failed(0, "studio", origin);
    verified.verified();
    assert_eq!(step(&mut verified, reading(origin, 700)), Step::Stop);
    assert!(!arm(&mut verified), "a verified roster has nothing to arm");
}

#[test]
fn only_one_supervisor_holds_a_device() {
    let origin = Instant::now();
    let mut schedule = failed(0, "studio", origin);
    assert!(arm(&mut schedule), "the first task arms");
    assert!(
        !arm(&mut schedule),
        "a second task would retry the same device twice"
    );
    schedule.disarm();
    assert!(arm(&mut schedule), "a finished task frees the device");
}

#[test]
fn a_finished_wait_gives_the_armed_flag_back() {
    let origin = Instant::now();
    let mut schedule = failed(0, "studio", origin);
    let mut clock = Script::new([reading(origin, 700)]);
    let mut opener = Opener::new([Opened::Taken]);
    let end = supervise(&mut schedule, &mut clock, &mut || opener.open());
    assert_eq!(end, End::Opened);
    assert!(
        arm(&mut schedule),
        "the supervisor gave the armed flag back when it ended"
    );
}

#[test]
fn one_device_waiting_long_does_not_delay_another() {
    let origin = Instant::now();
    let mut stalled = failed(4, "stalled", origin);
    let mut ready = failed(0, "ready", origin);
    // The ready device's half-second wait is long due while the stalled
    // device's eight-second one is still running.
    assert_eq!(step(&mut ready, reading(origin, 700)), Step::Open);
    assert_eq!(step(&mut stalled, reading(origin, 700)), Step::Wait);
    assert_eq!(step(&mut stalled, reading(origin, 5_000)), Step::Wait);
    assert_eq!(step(&mut stalled, reading(origin, 12_000)), Step::Open);
}
