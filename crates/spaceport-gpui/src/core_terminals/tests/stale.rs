// ABOUTME: Checks a stale core refusal tells the person to restart it.
// ABOUTME: Covers the mapping, untouched starts, lost replies, and attach-only sockets.
//! A core whose executable was replaced while it ran refuses every new
//! terminal until it restarts (`spaceport_core_client::Error::stale_core`).
//! Spaceport never restarts a runtime (decision D58): the refusal reaches the
//! person as [`Error::StaleCore`], whose message names the command that clears
//! it.

use crate::core_terminals::{Error, Start, hub::may_start};
#[cfg(unix)]
use crate::core_terminals::{
    Purpose,
    spawning::{self, Spawned},
};
#[cfg(unix)]
use crate::sidebar::layout_tests::fixture_core_window;
#[cfg(unix)]
use gpui::TestAppContext;
#[cfg(unix)]
use spaceport_backend::Spawn;
use spaceport_core_client::Method;
#[cfg(unix)]
use spaceport_core_client::frame::{self, Kind};
#[cfg(unix)]
use std::{
    io::Write,
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};

/// The refusal of a core whose executable was replaced under it.
fn stale() -> Error {
    Error::Core(spaceport_core_client::Error::Refused {
        method: Method::TerminalRun,
        kind: Some("unavailable".into()),
        message: "no holder: holder build 1:2:3:4 / login None is not current for core build \
            1:2:5:6 / login None (draining=false)"
            .into(),
        hint: None,
    })
}

#[test]
fn a_stale_refusal_tells_the_person_to_restart_the_core_and_try_again() {
    let error = Error::stale(stale());
    assert!(matches!(error, Error::StaleCore(_)), "{error:?}");
    let message = error.to_string();
    assert!(message.contains("herdr-core server restart"), "{message}");
    assert!(
        message.contains("running programs keep running"),
        "{message}"
    );
    assert!(message.contains("then try again"), "{message}");
}

#[test]
fn other_refusals_pass_through_unchanged() {
    let error = Error::stale(Error::Core(spaceport_core_client::Error::Busy));
    assert!(matches!(
        error,
        Error::Core(spaceport_core_client::Error::Busy)
    ));
}

/// Decision D58: an explicit socket is attach-only, since it may forward a
/// core on another machine, so the app never starts one there.
#[test]
fn an_explicit_socket_never_starts_a_core() {
    assert_eq!(may_start(Start::IfMissing, false), Start::Join);
    assert_eq!(may_start(Start::IfMissing, true), Start::IfMissing);
}

/// Waits for the spawn worker's answer, failing a stuck run.
#[cfg(unix)]
fn completed(started: &Receiver<Spawned>) -> Spawned {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match started.try_recv() {
            Ok(spawned) => return spawned,
            Err(TryRecvError::Empty) => {
                assert!(Instant::now() < deadline, "the spawn worker never answered");
                std::thread::yield_now();
            }
            Err(TryRecvError::Disconnected) => panic!("the spawn worker dropped its answer"),
        }
    }
}

/// Refuses `request` the way a core whose executable was replaced while it ran
/// refuses a `terminal.run`.
#[cfg(unix)]
fn refuse_stale(peer: &mut std::os::unix::net::UnixStream, request: &serde_json::Value) {
    let reply = serde_json::json!({
        "jsonrpc": "2.0", "id": request["id"],
        "error": {
            "code": -1,
            "message": "no holder: holder build 1:2:3:4 / login None is not current for core \
                build 1:2:5:6 / login None (draining=false)",
            "data": {"kind": "unavailable"}
        }
    });
    peer.write_all(&frame::encode(0, Kind::Data, &serde_json::to_vec(&reply).unwrap()).unwrap())
        .unwrap();
}

#[cfg(unix)]
#[test]
fn a_normal_start_is_untouched() {
    let (backend, mut peer) = super::scripted_core::connect("hub-a");
    // The spawn worker owns its clone; keep one open so the peer stays
    // connected: macOS refuses a read timeout on a socket whose peer closed.
    let joined = backend.clone();
    let (send, started) = mpsc::sync_channel(1);
    spawning::spawn_worker(backend, Spawn::default(), send).expect("the spawn worker starts");
    let called = super::scripted_core::request(&mut peer);
    assert_eq!(called["method"], "terminal.run");
    super::scripted_core::answer(
        &mut peer,
        &called,
        serde_json::json!({"address":"t1", "labels":{}, "argv":["sh"], "state":"live", "created_ms":1, "screen":"", "cols":80, "rows":24}),
    );
    let Spawned { result } = completed(&started);
    let info = result.expect("a normal start succeeds");
    assert_eq!(info.id.as_str(), "t1");
    assert!(!joined.core().is_lost(), "the core stays connected");
    assert!(
        super::scripted_core::maybe_request(&mut peer).is_none(),
        "a normal start is sent once"
    );
}

#[cfg(unix)]
#[test]
fn a_stale_refusal_keeps_the_core_and_sends_no_second_start() {
    let (backend, mut peer) = super::scripted_core::connect("hub-a");
    let joined = backend.clone();
    let (send, started) = mpsc::sync_channel(1);
    spawning::spawn_worker(backend, Spawn::default(), send).expect("the spawn worker starts");
    let called = super::scripted_core::request(&mut peer);
    assert_eq!(called["method"], "terminal.run");
    refuse_stale(&mut peer, &called);
    let Spawned { result } = completed(&started);
    let error = result.expect_err("a stale core starts no terminal");
    assert!(matches!(error, Error::StaleCore(_)), "{error:?}");
    let message = error.to_string();
    assert!(message.contains("herdr-core server restart"), "{message}");
    assert!(
        message.contains("running programs keep running"),
        "{message}"
    );
    assert!(
        super::scripted_core::maybe_request(&mut peer).is_none(),
        "the start is not sent again"
    );
    assert_eq!(joined.core().hello().core.id, "hub-a");
    assert!(!joined.core().is_lost(), "the stale core stays connected");
}

#[cfg(unix)]
#[test]
fn a_start_whose_reply_is_lost_is_never_resent() {
    let (backend, mut peer) = super::scripted_core::connect("hub-a");
    let (send, started) = mpsc::sync_channel(1);
    spawning::spawn_worker(backend, Spawn::default(), send).expect("the spawn worker starts");
    let called = super::scripted_core::request(&mut peer);
    assert_eq!(called["method"], "terminal.run");
    // The core ends before it answers: the program may have started, so the
    // request is over rather than sent again.
    drop(peer);
    let Spawned { result } = completed(&started);
    assert!(
        matches!(result, Err(Error::Core(spaceport_core_client::Error::Lost))),
        "{result:?}"
    );
}

#[cfg(unix)]
#[gpui::test]
fn two_stale_windows_ask_the_person_and_restart_nothing(cx: &mut TestAppContext) {
    let purpose = || Purpose::Tab {
        scope: crate::browser::Scope::endpoint("test"),
        workspace: "w".into(),
    };
    for _ in 0..2 {
        let window = cx.add_window(fixture_core_window);
        let (backend, mut peer) = super::scripted_core::connect("hub-a");
        let joined = backend.clone();
        let receipt = window
            .update(cx, |view, _, cx| {
                view.core_terminals.hub.set_backend_for_test(backend);
                view.start_core_program(purpose(), Spawn::default(), cx)
            })
            .unwrap()
            .unwrap();
        let called = super::scripted_core::request(&mut peer);
        assert_eq!(called["method"], "terminal.run");
        refuse_stale(&mut peer, &called);
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let idle = window
                .update(cx, |view, window, cx| {
                    view.place_started_core_terminal(window, cx);
                    matches!(view.core_terminals.spawning, spawning::Spawning::Idle)
                })
                .unwrap();
            if idle {
                break;
            }
            assert!(Instant::now() < deadline, "the stale start never finished");
            std::thread::yield_now();
        }
        assert!(
            matches!(receipt.try_recv(), Ok(Err(Error::StaleCore(_)))),
            "a stale refusal reaches the person as StaleCore"
        );
        let (flash, core) = window
            .update(cx, |view, _, _| {
                (
                    view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                    view.core_terminals
                        .hub
                        .backend()
                        .map(|backend| backend.core().hello().core.id.clone()),
                )
            })
            .unwrap();
        let flash = flash.expect("a stale refusal shows the warning");
        assert!(flash.contains("herdr-core server restart"), "{flash}");
        assert!(flash.contains("running programs keep running"), "{flash}");
        assert_eq!(core.as_deref(), Some("hub-a"), "the window keeps its core");
        assert_eq!(joined.core().hello().core.id, "hub-a");
        assert!(!joined.core().is_lost(), "the stale core stays connected");
        assert!(
            super::scripted_core::maybe_request(&mut peer).is_none(),
            "the stale core is neither retried nor restarted"
        );
    }
}
