// ABOUTME: Run the #1053 fixture-restart scenario against one isolated real Rex server.
// ABOUTME: Cut an open observation at the restart, then reconcile what the server holds.
#![cfg(any(target_os = "macos", target_os = "linux"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../test-support/rex.rs"]
mod rex;

use rex::RexFixture;
use spaceport_rex_client::{
    Roster,
    control::{self, Observed, create_session},
    device, local,
};
use std::{
    sync::{Arc, mpsc},
    time::Duration,
};

/// What one settled observation names: every session and the blocks it holds.
type Sessions = Vec<(String, Vec<String>)>;

fn summary(roster: &Roster) -> Sessions {
    roster
        .sessions
        .iter()
        .map(|session| {
            (
                session.session_id.clone(),
                session
                    .blocks
                    .iter()
                    .map(|block| block.block_id.clone())
                    .collect(),
            )
        })
        .collect()
}

/// Connect to the fixture and return its first complete observation and its pin.
/// A partial replay, a duplicate request or a reused sequence surfaces here as an
/// error, because the client refuses to publish an epoch that does not settle.
fn observe(fixture: &RexFixture, pending: &Arc<()>) -> (Sessions, Vec<u8>) {
    let connection = device::connect_pending(&fixture.address(), Arc::downgrade(pending)).unwrap();
    let pin = connection.pin.clone();
    let mut settled = None;
    control::observe(connection.observer, &pin, |frame| {
        if let Observed::Settled(roster) = frame {
            settled = Some(summary(roster));
            return Ok(false);
        }
        Ok(true)
    })
    .unwrap();
    (
        settled.expect("the fixture published no settled roster"),
        pin,
    )
}

fn create(fixture: &RexFixture, pin: &[u8]) -> control::CreatedSession {
    create_session(
        local::connect(&fixture.socket()).unwrap(),
        pin,
        Some("fixture"),
        || false,
    )
    .unwrap()
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn restarting_the_fixture_reconciles_the_sessions_it_holds() {
    let pending = Arc::new(());
    let mut fixture = RexFixture::new();
    fixture.start();
    eprintln!("{}", fixture.scenario().line());
    eprintln!("private fixture dir={}", fixture.dir.display());

    // A fresh fixture lists nothing, and one creation is the only thing that
    // adds one session with one block.
    let (sessions, pin) = observe(&fixture, &pending);
    assert!(sessions.is_empty(), "a fresh fixture listed {sessions:?}");
    let created = create(&fixture, &pin);
    let (sessions, _) = observe(&fixture, &pending);
    assert_eq!(
        sessions,
        vec![(created.session_id.clone(), vec![created.block_id.clone()])],
        "the created session must be listed once with the one block it asked for"
    );

    // Hold one observation open, then cut the server under it.
    let connection = device::connect_pending(&fixture.address(), Arc::downgrade(&pending)).unwrap();
    let pin = connection.pin.clone();
    let (published, first) = mpsc::channel();
    let observer = std::thread::spawn(move || {
        let mut frames = 0;
        let outcome = control::observe(connection.observer, &pin, |frame| {
            if let Observed::Settled(_) = frame {
                frames += 1;
                let _ = published.send(());
            }
            Ok(true)
        });
        (outcome.is_err(), frames)
    });
    first
        .recv_timeout(Duration::from_secs(30))
        .expect("the fixture published no roster before the cut");
    fixture.stop();
    let (failed, frames) = observer.join().unwrap();
    assert!(
        failed,
        "the observation must end at the restart instead of reconnecting"
    );
    assert_eq!(frames, 1, "no frame is published after the fixture stops");

    // The fixture starts each server with `--restore=false`, so the restart
    // serves an empty root: nothing the client held is replayed or duplicated.
    fixture.restart();
    let (after, pin) = observe(&fixture, &pending);
    eprintln!("sessions_after_restart={}", after.len());
    assert!(
        after.is_empty(),
        "a restarted fixture with --restore=false must hold no session, listed {after:?}"
    );

    // Reconcile: one creation request against the restarted server yields
    // exactly one new session, and a second connection agrees with the first.
    let again = create(&fixture, &pin);
    assert_ne!(
        again.session_id, created.session_id,
        "the restarted server must mint a new session"
    );
    let (reconciled, _) = observe(&fixture, &pending);
    assert_eq!(
        reconciled,
        vec![(again.session_id.clone(), vec![again.block_id.clone()])],
        "the reconciled roster must hold exactly the session asked for after the restart"
    );
    let (independent, _) = observe(&fixture, &pending);
    assert_eq!(
        independent, reconciled,
        "two connections must agree on the roster after the restart"
    );
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn ending_one_workspace_leaves_the_other_running() {
    let pending = Arc::new(());
    let mut fixture = RexFixture::new();
    fixture.start();
    eprintln!("{}", fixture.scenario().line());

    let (_, pin) = observe(&fixture, &pending);
    let ended = create(&fixture, &pin);
    let kept = create(&fixture, &pin);
    let outcome = control::end_session(
        local::connect(&fixture.socket()).unwrap(),
        &pin,
        &ended.session_id,
        || false,
    );
    let (sessions, _) = observe(&fixture, &pending);
    assert!(
        outcome.is_ok(),
        "the end was not confirmed: {outcome:?}; the server still lists {sessions:?}"
    );
    assert_eq!(
        sessions,
        vec![(kept.session_id, vec![kept.block_id])],
        "only the ended workspace may leave the roster"
    );
}
