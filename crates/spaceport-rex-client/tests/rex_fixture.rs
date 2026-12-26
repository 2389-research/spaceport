// ABOUTME: Run the #1053 fixture-restart scenario against one isolated real Rex server.
// ABOUTME: Cut an open observation at the restart, then reconcile what the server holds.
#![cfg(any(target_os = "macos", target_os = "linux"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../test-support/rex.rs"]
mod rex;

use rex::RexFixture;
use spaceport_rex_client::{
    Error, Roster,
    control::{self, Observed, create_session},
    device, local,
};
use std::{
    io::{Read, Write},
    net::Shutdown,
    os::unix::net::UnixStream,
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

fn create(fixture: &RexFixture, pin: &[u8], key: &str) -> control::CreatedSession {
    create_session(
        local::connect(&fixture.socket()).unwrap(),
        pin,
        Some("fixture"),
        Some(key),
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
    let created = create(&fixture, &pin, "created");
    let (sessions, _) = observe(&fixture, &pending);
    assert_eq!(
        sessions,
        vec![(created.session_id.clone(), vec![created.block_id.clone()])],
        "the created session must be listed once with the one block it asked for"
    );

    // Hold one observation open, then cut the server under it.
    let connection = device::connect_pending(&fixture.address(), Arc::downgrade(&pending)).unwrap();
    let pin = connection.pin.clone();
    let before_restart = pin.clone();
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
    let (after, restarted) = observe(&fixture, &pending);
    assert_ne!(
        restarted, before_restart,
        "a restart must change the verified identity, so no request is repeated across it"
    );
    let pin = restarted;
    eprintln!("sessions_after_restart={}", after.len());
    assert!(
        after.is_empty(),
        "a restarted fixture with --restore=false must hold no session, listed {after:?}"
    );

    // Reconcile: one creation request against the restarted server yields
    // exactly one new session, and a second connection agrees with the first.
    let again = create(&fixture, &pin, "again");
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
    let ended = create(&fixture, &pin, "ended");
    let kept = create(&fixture, &pin, "kept");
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

/// Whether `chunk` completes a creation receipt. A read can end inside the
/// marker, so `seen` carries the end of the last one.
fn holds_receipt(seen: &mut Vec<u8>, chunk: &[u8]) -> bool {
    const MARKER: &[u8] = b"initial_windows";
    seen.extend_from_slice(chunk);
    let found = seen.windows(MARKER.len()).any(|word| word == MARKER);
    seen.drain(..seen.len().saturating_sub(MARKER.len() - 1));
    found
}

#[test]
fn a_receipt_split_between_reads_is_found_once() {
    let receipt = br#"{"initial_windows":[]}"#;
    for cut in 0..=receipt.len() {
        let mut seen = Vec::new();
        let found = [&receipt[..cut], &receipt[cut..]].map(|part| holds_receipt(&mut seen, part));
        assert_eq!(
            found.iter().filter(|found| **found).count(),
            1,
            "cut at {cut}"
        );
    }
    assert!(!holds_receipt(&mut Vec::new(), b"initial_window"));
}

/// Ask for a workspace through a relay that cuts the connection when the
/// server's receipt arrives, so the server acted and the client never learns.
fn create_with_lost_receipt(fixture: &RexFixture, pin: &[u8], key: &str) {
    let (client, relay) = UnixStream::pair().unwrap();
    let server = UnixStream::connect(fixture.socket()).unwrap();
    let (mut requests, mut forward) = (relay.try_clone().unwrap(), server.try_clone().unwrap());
    let upstream = std::thread::spawn(move || {
        let _ = std::io::copy(&mut requests, &mut forward);
    });
    let downstream = std::thread::spawn(move || {
        let (mut replies, mut back) = (server, relay);
        let mut chunk = [0; 65536];
        let (mut acted, mut seen) = (false, Vec::new());
        while let Ok(read @ 1..) = replies.read(&mut chunk) {
            acted = holds_receipt(&mut seen, &chunk[..read]);
            if acted || back.write_all(&chunk[..read]).is_err() {
                break;
            }
        }
        let _ = back.shutdown(Shutdown::Both);
        let _ = replies.shutdown(Shutdown::Both);
        acted
    });
    let outcome = create_session(client, pin, Some("fixture"), Some(key), || false);
    assert!(
        matches!(
            outcome,
            Err(Error::Control(control::Error::CreationUnknown(_)))
        ),
        "a cut receipt must leave the creation unknown"
    );
    assert!(
        downstream.join().unwrap(),
        "the server never answered the creation"
    );
    upstream.join().unwrap();
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn repeating_a_key_after_a_lost_receipt_names_the_first_workspace() {
    let pending = Arc::new(());
    let mut fixture = RexFixture::new();
    fixture.start();
    eprintln!("{}", fixture.scenario().line());

    let (_, pin) = observe(&fixture, &pending);
    create_with_lost_receipt(&fixture, &pin, "ours");
    let (before, _) = observe(&fixture, &pending);
    let [ours] = before.as_slice() else {
        panic!("the lost receipt must leave one workspace, not {before:?}")
    };
    // Another client's workspace appears before the repeat.
    let theirs = create(&fixture, &pin, "theirs");
    let repeated = create(&fixture, &pin, "ours");
    assert_eq!(&(repeated.session_id, vec![repeated.block_id]), ours);
    let (after, _) = observe(&fixture, &pending);
    assert_eq!(
        after,
        vec![ours.clone(), (theirs.session_id, vec![theirs.block_id])],
        "the repeat must create nothing"
    );
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn one_key_sent_twice_at_once_creates_one_workspace() {
    let pending = Arc::new(());
    let mut fixture = RexFixture::new();
    fixture.start();
    let (_, pin) = observe(&fixture, &pending);
    let socket = fixture.socket();
    let (ready, arrivals) = mpsc::channel();
    let named: Vec<_> = std::thread::scope(|scope| {
        let asks: Vec<_> = (0..4)
            .map(|_| {
                let (socket, pin, ready) = (&socket, &pin, ready.clone());
                scope.spawn(move || {
                    // The last check before the request leaves lines them up.
                    create_session(
                        local::connect(socket).unwrap(),
                        pin,
                        Some("fixture"),
                        Some("same"),
                        || {
                            let (start, wait) = mpsc::channel();
                            let sent = ready.send(start);
                            drop(ready);
                            sent.is_err() || wait.recv_timeout(Duration::from_secs(15)).is_err()
                        },
                    )
                    .unwrap()
                    .session_id
                })
            })
            .collect();
        drop(ready);
        assert!(
            release_when_ready(asks.len(), arrivals),
            "a worker failed before creation"
        );
        asks.into_iter().map(|ask| ask.join().unwrap()).collect()
    });
    let (sessions, _) = observe(&fixture, &pending);
    let [(only, _)] = sessions.as_slice() else {
        panic!("one key made {sessions:?}")
    };
    assert_eq!(named, vec![only.clone(); 4], "every reply names it");
}

/// If a worker fails during setup, drop the start signals so its peers cancel.
fn release_when_ready(count: usize, arrivals: mpsc::Receiver<mpsc::Sender<()>>) -> bool {
    let mut waiting = Vec::with_capacity(count);
    for _ in 0..count {
        let Ok(start) = arrivals.recv_timeout(Duration::from_secs(15)) else {
            return false;
        };
        waiting.push(start);
    }
    waiting.into_iter().all(|start| start.send(()).is_ok())
}

#[test]
fn a_failed_worker_cancels_the_others_before_creation() {
    let (ready, arrivals) = mpsc::channel();
    let (start, wait) = mpsc::channel();
    ready.send(start).unwrap();
    drop(ready);
    assert!(!release_when_ready(2, arrivals));
    assert_eq!(wait.try_recv(), Err(mpsc::TryRecvError::Disconnected));
}

/// Whether process `pid` still runs.
fn runs(pid: &str) -> bool {
    spaceport_client::new_command("/bin/ps")
        .args(["-p", pid])
        .output()
        .unwrap()
        .status
        .success()
}

/// The shells the fixture's server runs, by process ID.
fn shells(fixture: &RexFixture) -> Vec<String> {
    let listing = spaceport_client::new_command("/bin/ps")
        .args(["-axo", "pid=,ppid=,command="])
        .output()
        .unwrap();
    let listing = String::from_utf8_lossy(&listing.stdout).into_owned();
    let rows: Vec<Vec<&str>> = listing
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();
    let root = fixture.dir.display().to_string();
    let server = rows
        .iter()
        .find(|row| {
            row.windows(2).any(|pair| pair == ["server", "run"])
                && row.iter().any(|word| word.contains(&root))
        })
        .expect("the fixture's server is not listed")[0];
    rows.iter()
        .filter(|row| row.len() > 2 && row[1] == server)
        .map(|row| row[0].to_owned())
        .collect()
}

fn end_held(fixture: &RexFixture, pin: &[u8], session: &str) -> control::Held {
    control::end_undoable(
        local::connect(&fixture.socket()).unwrap(),
        pin,
        session,
        || false,
    )
    .unwrap()
    .expect("this build is not known to hold an ended workspace")
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn an_ended_workspace_comes_back_while_its_connection_is_held() {
    let pending = Arc::new(());
    let mut fixture = RexFixture::new();
    fixture.start();
    eprintln!("{}", fixture.scenario().line());
    let (_, pin) = observe(&fixture, &pending);
    let first = create(&fixture, &pin, "first");
    let second = create(&fixture, &pin, "second");
    let (before, _) = observe(&fixture, &pending);
    let running = shells(&fixture);
    assert_eq!(running.len(), 2, "{running:?}");

    // Two held ends on two connections: each undo reaches its own workspace.
    let mut one = end_held(&fixture, &pin, &first.session_id);
    let two = end_held(&fixture, &pin, &second.session_id);
    let (hidden, _) = observe(&fixture, &pending);
    assert!(hidden.is_empty(), "a held workspace is hidden: {hidden:?}");
    one.tend().unwrap();
    one.undo().unwrap();
    let (after, _) = observe(&fixture, &pending);
    assert_eq!(after, before[..1], "only the first may return, unchanged");
    assert_eq!(shells(&fixture), running, "no program was restarted");

    // Letting go ends the other for good.
    drop(two);
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while shells(&fixture).len() > 1 {
        assert!(std::time::Instant::now() < deadline, "still running");
    }
}

/// Reports how long this build holds an ended workspace, for the time an offer
/// may stand. Takes over a minute.
#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn an_ended_workspace_is_held_longer_than_an_undo_is_offered() {
    let pending = Arc::new(());
    let mut fixture = RexFixture::new();
    fixture.start();
    eprintln!("{}", fixture.scenario().line());
    let (_, pin) = observe(&fixture, &pending);
    let created = create(&fixture, &pin, "timed");
    let shell = shells(&fixture).remove(0);
    let began = std::time::Instant::now();
    let mut held = end_held(&fixture, &pin, &created.session_id);
    while runs(&shell) {
        assert!(began.elapsed() < Duration::from_secs(90), "never freed");
        held.tend().unwrap();
    }
    let lasted = began.elapsed();
    eprintln!("held_ms={}", lasted.as_millis());
    assert!(lasted > control::Held::OFFER, "held only {lasted:?}");
    assert!(matches!(
        held.undo(),
        Err(Error::Control(control::Error::UndoExpired))
    ));
}
