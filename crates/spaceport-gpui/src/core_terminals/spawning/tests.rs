// ABOUTME: Pins spawn queue bounds, target fencing, and uncertain completion semantics.
// ABOUTME: Coordinates real private Core connections without daemon lifecycle side effects.
use super::*;
use crate::browser::Scope;
#[cfg(unix)]
use crate::core_terminals::heal::spawn_worker;

fn purpose() -> Purpose {
    Purpose::Tab {
        scope: Scope::endpoint("fixture"),
        workspace: "w".into(),
    }
}

#[test]
fn a_full_queue_refuses_only_the_new_request() {
    let mut spawning = Spawning::default();
    for _ in 0..CAPACITY {
        assert!(matches!(
            spawning.transition(Event::Queue(purpose(), Box::default(), None, None)),
            Outcome::Accepted
        ));
    }
    assert!(matches!(
        spawning.transition(Event::Queue(purpose(), Box::default(), None, None)),
        Outcome::Full
    ));
    assert!(matches!(&spawning, Spawning::Queued(queued) if queued.len() == CAPACITY));
    assert!(matches!(
        spawning.transition(Event::Unavailable),
        Outcome::Cleared
    ));
    assert!(matches!(spawning, Spawning::Idle));
    assert!(matches!(
        spawning.transition(Event::Unavailable),
        Outcome::None
    ));
}

#[cfg(unix)]
#[test]
fn queued_work_cannot_move_to_another_core() {
    let (backend, _peer) = crate::core_terminals::tests::scripted_core::connect("core-b");
    let mut spawning = Spawning::default();
    spawning.transition(Event::Queue(
        purpose(),
        Box::default(),
        Some("core-a".into()),
        None,
    ));
    assert!(matches!(
        spawning.transition(Event::Start(&backend, &Infos::default(), spawn_worker)),
        Outcome::Stale
    ));
    assert!(matches!(spawning, Spawning::Idle));
}

#[cfg(unix)]
#[test]
fn connection_failure_discards_waiting_work_but_consumes_the_running_request_once() {
    let (backend, peer) = crate::core_terminals::tests::scripted_core::connect("core-a");
    let mut spawning = Spawning::default();
    let infos = Infos::default();
    spawning.transition(Event::Queue(purpose(), Box::default(), None, None));
    spawning.transition(Event::Start(&backend, &infos, spawn_worker));
    spawning.transition(Event::Queue(purpose(), Box::default(), None, None));
    assert!(matches!(
        spawning.transition(Event::Unavailable),
        Outcome::Cleared
    ));
    assert!(matches!(&spawning, Spawning::Running { queued, .. } if queued.is_empty()));
    drop(peer);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        match spawning.transition(Event::Poll) {
            Outcome::Finished(_, _, outcome, _) if outcome.result.is_err() => break,
            Outcome::None => {}
            _ => panic!("lost connection must finish with an error"),
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert!(matches!(spawning, Spawning::Idle));
    assert!(matches!(spawning.transition(Event::Poll), Outcome::None));
    assert!(matches!(
        spawning.transition(Event::Start(&backend, &infos, spawn_worker)),
        Outcome::None
    ));
    assert!(matches!(spawning, Spawning::Idle));
}

#[cfg(unix)]
#[test]
fn a_worker_launch_error_preserves_its_typed_io_source_until_completion() {
    fn fail(
        _: CoreBackend,
        _: Spawn,
        _: Option<String>,
        _: mpsc::SyncSender<Spawned>,
    ) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "fixture launch refusal",
        ))
    }
    let (backend, _peer) = crate::core_terminals::tests::scripted_core::connect("core-a");
    let mut spawning = Spawning::default();
    spawning.transition(Event::Queue(purpose(), Box::default(), None, None));
    spawning.transition(Event::Start(&backend, &Infos::default(), fail));
    let Outcome::Finished(_, _, outcome, _) = spawning.transition(Event::Poll) else {
        panic!("failed launch must finish through the normal completion path");
    };
    let error = outcome.result.unwrap_err();
    assert!(
        matches!(&error, super::super::Error::Worker(source) if source.kind() == std::io::ErrorKind::PermissionDenied)
    );
    assert_eq!(
        std::error::Error::source(&error).unwrap().to_string(),
        "fixture launch refusal"
    );
    assert!(matches!(spawning, Spawning::Idle));
    assert!(matches!(spawning.transition(Event::Poll), Outcome::None));
}

#[cfg(unix)]
#[test]
fn repair_is_pinned_for_core_tabs_and_all_splits_but_not_new_legacy_tabs() {
    fn pinned(
        _: CoreBackend,
        _: Spawn,
        target: Option<String>,
        _: mpsc::SyncSender<Spawned>,
    ) -> std::io::Result<()> {
        assert_eq!(target.as_deref(), Some("hub-a"));
        Ok(())
    }
    fn local(
        _: CoreBackend,
        _: Spawn,
        target: Option<String>,
        _: mpsc::SyncSender<Spawned>,
    ) -> std::io::Result<()> {
        assert!(target.is_none());
        Ok(())
    }
    let (backend, _peer) = crate::core_terminals::tests::scripted_core::connect("hub-a");
    let (scope, workspace) =
        crate::browser::CoreGroupKey::new("hub-a", None, "spaceport", uuid::Uuid::from_u128(71))
            .unwrap()
            .parts();
    let split = Purpose::Split {
        tab: 7.into(),
        at: spaceport_backend::TerminalId::new("t1").unwrap(),
        axis: spaceport_panes::Axis::Row,
    };
    for (purpose, launch) in [
        (Purpose::Tab { scope, workspace }, pinned as SpawnWorker),
        (split, pinned),
        (purpose(), local),
    ] {
        let mut spawning = Spawning::default();
        spawning.transition(Event::Queue(
            purpose,
            Box::default(),
            Some("hub-a".into()),
            None,
        ));
        spawning.transition(Event::Start(&backend, &Infos::default(), launch));
        assert!(matches!(spawning, Spawning::Running { .. }));
    }
}
