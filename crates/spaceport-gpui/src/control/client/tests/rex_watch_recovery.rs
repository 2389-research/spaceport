// ABOUTME: Check the windowless watch recovery: an eligible device comes back, a review stops it.
// ABOUTME: Drive the recovery with a scripted opener and a scripted clock: no server, no sleep.
#![cfg(any(target_os = "macos", target_os = "linux"))]
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-21: scripted fixtures and joins must fail on unexpected errors"
)]

use crate::cli::control::Cursor;
use crate::control::client::rex::watch::{self, recover};
use crate::rex::Observation;
use crate::rex::fleet::{Device, Fleet, connection_word};
use crate::rex::hosts::Host;
use crate::rex::restore::tests::host;
use crate::rex::tests::sample;
use recover::{Attempt, Connection, Opener};
use spaceport_control_protocol::protocol::rex::Failure;
use spaceport_rex_client::Error;
use spaceport_rex_runtime::device::DeviceKey;
use spaceport_rex_runtime::epoch::Epoch;
use spaceport_rex_runtime::recovery::Disposition;
use spaceport_rex_runtime::subscription;
use spaceport_rex_runtime::supervisor::{Clock, Reading};
use std::collections::VecDeque;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// One scripted opening: the roster it verified with and the deliveries that
/// followed it, or the failure that ended the attempt before a roster stood.
enum Scripted {
    Live {
        first: Observation,
        rest: Vec<Result<Observation, Failure>>,
    },
    Failed(Failure),
}

/// An opener that answers with the scripted attempts, in order, and counts how
/// many it was asked for. A third call panics: nothing past the script runs.
struct Script {
    attempts: VecDeque<Scripted>,
    opened: usize,
}

impl Opener for Script {
    fn open(&mut self, _host: &Host, _stop: &AtomicBool) -> Option<Attempt> {
        self.opened += 1;
        Some(match self.attempts.pop_front() {
            Some(Scripted::Live { first, rest }) => Attempt::Live {
                epoch: mint(),
                first: Box::new(first),
                connection: Box::new(ScriptedLink(rest.into_iter().collect())),
            },
            Some(Scripted::Failed(failure)) => Attempt::Failed(failure),
            None => panic!("the opener was asked past its scripted attempts"),
        })
    }
}

/// The rest of one scripted connection: the deliveries it still has.
struct ScriptedLink(VecDeque<Result<Observation, Failure>>);

impl Connection for ScriptedLink {
    fn next(&mut self, _stop: &AtomicBool) -> Option<Result<Observation, Failure>> {
        self.0.pop_front()
    }
}

/// The generation a scripted connection carries: the runtime mints it from the
/// same seam every real connection uses.
fn mint() -> Epoch {
    let (epoch, _publish, _feed) =
        subscription::open::<Observation, Error>(DeviceKey::new("unix:///lab.sock"));
    epoch
}

/// A clock whose readings a test hands it, so a wait takes the next one the
/// test sent and never sleeps on the wall clock.
struct Handed(mpsc::Receiver<Reading>);

impl Clock for Handed {
    fn wait(&mut self) -> Reading {
        self.0.recv().unwrap()
    }
}

/// A reading past the longest wait the curve can set, so the wait is due.
fn due() -> Reading {
    Reading::at(Instant::now() + Duration::from_secs(60))
}

/// The lines the watch prints for `rows`, in the text a reader sees.
fn printed(rows: &[Device]) -> Vec<String> {
    let fleet = Fleet {
        devices: rows.to_vec(),
    };
    let cursor = Cursor {
        instance: Some(7),
        seq: 1,
    };
    watch::changes(None, &fleet)
        .iter()
        .map(|change| change.text(cursor))
        .collect()
}

#[test]
fn only_a_saved_automatic_device_is_eligible() {
    assert!(recover::eligible(&host("lab", true)));
    assert!(
        !recover::eligible(&host("lab", false)),
        "a device that does not connect by itself is not opened"
    );
    let mut unconfirmed = host("lab", true);
    unconfirmed.unconfirmed = true;
    assert!(
        !recover::eligible(&unconfirmed),
        "a moved address is the app's question, not the watch's"
    );
}

#[test]
fn an_eligible_device_reopens_after_a_lost_connection() {
    let saved = host("lab", true);
    let mut opener = Script {
        attempts: VecDeque::from([
            // It verified a roster and then its connection ended.
            Scripted::Live {
                first: sample(),
                rest: vec![Err(Failure::Unreachable)],
            },
            // The retry opened it again and verified another roster.
            Scripted::Live {
                first: sample(),
                rest: vec![],
            },
        ]),
        opened: 0,
    };
    let (sender, receiver) = mpsc::channel();
    sender.send(due()).unwrap();
    let stop = AtomicBool::new(false);
    let mut rows = Vec::new();
    recover::drive(
        saved,
        &mut opener,
        &mut Handed(receiver),
        &stop,
        &mut |row| {
            rows.push(row);
        },
    );

    assert_eq!(opener.opened, 2, "the lost device was opened again");
    let states: Vec<&'static str> = rows.iter().map(|row| connection_word(row.state)).collect();
    assert_eq!(states, ["connecting", "live", "stale", "stale", "live"]);
    // The loss keeps the last verified roster standing and says why it is stale.
    assert_eq!(rows[2].failure, Some(Failure::StaleRoster));
    assert!(rows[2].observed_at.is_some());
    assert_eq!(
        rows[4].failure, None,
        "a verified roster clears the diagnosis"
    );
    // The lines a reader sees carry the diagnosis and then the recovery.
    let lines = printed(&rows);
    assert!(
        lines
            .iter()
            .any(|line| line.contains("stale  stale_roster")),
        "{lines:?}"
    );
    assert!(lines.iter().any(|line| line.contains("live")), "{lines:?}");
}

#[test]
fn a_changed_identity_device_stops_on_review_and_prints_the_diagnosis() {
    let saved = host("lab", true);
    // It verified a roster once, lost the connection, and the retry found
    // another server answering at the saved address.
    let mut opener = Script {
        attempts: VecDeque::from([
            Scripted::Live {
                first: sample(),
                rest: vec![Err(Failure::Unreachable)],
            },
            Scripted::Failed(Failure::ChangedIdentity),
        ]),
        opened: 0,
    };
    let (sender, receiver) = mpsc::channel();
    sender.send(due()).unwrap();
    let stop = AtomicBool::new(false);
    let mut rows = Vec::new();
    recover::drive(
        saved,
        &mut opener,
        &mut Handed(receiver),
        &stop,
        &mut |row| {
            rows.push(row);
        },
    );

    assert_eq!(opener.opened, 2, "a device on review is never opened again");
    let last = rows.last().unwrap();
    assert_eq!(connection_word(last.state), "stale");
    assert_eq!(last.failure, Some(Failure::ChangedIdentity));
    let lines = printed(&rows);
    assert!(
        lines
            .iter()
            .any(|line| line.contains("stale  changed_identity")),
        "{lines:?}"
    );
}

#[test]
fn a_review_arms_no_wait() {
    let mut recovery = recover::Recovery::new(host("lab", true));
    recovery.attempting();
    recovery.live(mint(), sample());
    let disposition = recovery.ended(Failure::ChangedIdentity);
    assert_eq!(disposition, Disposition::Review);
    assert!(!recovery.waiting(), "a device on review waits on no retry");
}

#[test]
fn a_bad_device_does_not_stall_another() {
    // The bad device verified a roster, lost it, and waits on a clock the test
    // has not handed a reading. The good device opens and reports while that
    // wait is still standing.
    let (reporter, seen) = mpsc::channel();
    let (hand, clock) = mpsc::channel();
    let waiting = std::thread::spawn(move || {
        let mut opener = Script {
            attempts: VecDeque::from([
                Scripted::Live {
                    first: sample(),
                    rest: vec![Err(Failure::Unreachable)],
                },
                Scripted::Live {
                    first: sample(),
                    rest: vec![],
                },
            ]),
            opened: 0,
        };
        let stop = AtomicBool::new(false);
        recover::drive(
            host("lab", true),
            &mut opener,
            &mut Handed(clock),
            &stop,
            &mut |row| {
                let _ = reporter.send(row);
            },
        );
        opener.opened
    });

    // The bad device's loss is reported, and from there it is stuck in its
    // wait: nothing else waits on that device's clock.
    let mut bad: Vec<Device> = Vec::new();
    while bad
        .last()
        .is_none_or(|row| row.failure != Some(Failure::StaleRoster))
    {
        bad.push(seen.recv().unwrap());
    }
    assert!(
        !waiting.is_finished(),
        "the bad device waits on its own curve"
    );

    // The good device opens, reports its roster and stops on its own.
    let mut good = Vec::new();
    let mut opener = Script {
        attempts: VecDeque::from([Scripted::Live {
            first: sample(),
            rest: vec![],
        }]),
        opened: 0,
    };
    let quiet = mpsc::channel().1;
    recover::drive(
        host("studio", true),
        &mut opener,
        &mut Handed(quiet),
        &AtomicBool::new(false),
        &mut |row| good.push(row),
    );
    assert_eq!(opener.opened, 1);
    assert!(
        good.iter().any(|row| connection_word(row.state) == "live"),
        "the good device reported while the bad one waited"
    );
    assert!(
        !waiting.is_finished(),
        "the good device never needed the bad one's wait"
    );

    // Hand the bad device the reading its wait was due at, and it opens again.
    hand.send(due()).unwrap();
    assert_eq!(
        waiting.join().unwrap(),
        2,
        "the bad device opened again after its wait"
    );
}
