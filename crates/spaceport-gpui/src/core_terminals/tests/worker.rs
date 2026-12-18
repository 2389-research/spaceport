// ABOUTME: Check worker delivery, cancellation and bounds across terminal backends.
// ABOUTME: Drive the worker with explicit channels instead of scheduling delays.
//! The worker runs any `spaceport_backend::Backend`; a scripted one stands in
//! for herdr-core here.

use crate::core_terminals::worker::{self, Command};
use spaceport_backend::{
    Backend, ClientPaneInputEvent, FrameData, PaneSurfaceScrollMetrics, Refusal, Role, Size,
    SurfaceUpdate, Terminal, TerminalId,
};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Debug, thiserror::Error)]
#[error("scripted failure")]
struct Failure;

#[derive(Clone, Default)]
struct Scripted {
    /// What the terminal received, in order.
    received: Arc<Mutex<Vec<Command>>>,
    /// Updates for the terminal to hand out, one batch per `next`.
    updates: Arc<Mutex<Vec<Vec<SurfaceUpdate>>>>,
    fail_attach: bool,
    /// Whether a resize fails as a lost attachment does.
    fail_resize: bool,
    /// What the host turns a resize down with, while it stays attached.
    refusal: Arc<Mutex<Option<Refusal>>>,
    /// Rows of local history the terminal holds for a scroll to reach.
    history: Arc<Mutex<u64>>,
    defer: Option<String>,
    writing: Option<std::sync::mpsc::Sender<()>>,
    write: Option<std::sync::mpsc::SyncSender<()>>,
}

struct ScriptedTerminal(Scripted);

impl Backend for Scripted {
    type Error = Failure;
    type Terminal = ScriptedTerminal;

    fn attach(&self, _: &TerminalId, size: Size, _: Role) -> Result<ScriptedTerminal, Failure> {
        if self.fail_attach {
            return Err(Failure);
        }
        self.received.lock().unwrap().push(Command::Resize(size));
        Ok(ScriptedTerminal(self.clone()))
    }
}

impl Terminal for ScriptedTerminal {
    type Error = Failure;

    fn try_input(&mut self, input: &ClientPaneInputEvent) -> Result<bool, Failure> {
        if let ClientPaneInputEvent::TextCommit(text) = input
            && self.0.defer.as_ref() == Some(text)
        {
            self.0.defer = None;
            self.0
                .updates
                .lock()
                .unwrap()
                .push(vec![SurfaceUpdate::Title("ready".into())]);
            return Ok(false);
        }
        self.input(input).map(|()| true)
    }

    fn input(&mut self, input: &ClientPaneInputEvent) -> Result<(), Failure> {
        self.0
            .received
            .lock()
            .unwrap()
            .push(Command::Input(input.clone()));
        if let Some(writing) = &self.0.writing {
            writing.send(()).map_err(|_| Failure)?;
        }
        if let Some(write) = &self.0.write {
            write.send(()).map_err(|_| Failure)?;
        }
        Ok(())
    }

    fn resize(&mut self, size: Size) -> Result<(), Failure> {
        if self.0.fail_resize || self.0.refusal.lock().unwrap().is_some() {
            return Err(Failure);
        }
        self.0.received.lock().unwrap().push(Command::Resize(size));
        Ok(())
    }

    fn resize_refused(&self, _: &Failure) -> Option<Refusal> {
        *self.0.refusal.lock().unwrap()
    }

    fn scroll_metrics(&mut self) -> Option<PaneSurfaceScrollMetrics> {
        Some(PaneSurfaceScrollMetrics {
            offset_from_bottom: 0,
            max_offset_from_bottom: *self.0.history.lock().unwrap(),
            viewport_rows: 24,
        })
    }

    fn scroll_to(&mut self, offset: u64) {
        self.0
            .received
            .lock()
            .unwrap()
            .push(Command::ScrollTo(offset));
    }

    fn focus(&mut self, focused: bool) -> Result<(), Failure> {
        self.0
            .received
            .lock()
            .unwrap()
            .push(Command::Focus(focused));
        Ok(())
    }

    fn next(&mut self, timeout: Duration) -> Result<Vec<SurfaceUpdate>, Failure> {
        let batch = self.0.updates.lock().unwrap().pop();
        if batch.is_none() {
            std::thread::sleep(timeout);
        }
        Ok(batch.unwrap_or_default())
    }
}

fn until<T>(mut ready: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(value) = ready() {
            return value;
        }
        assert!(Instant::now() < deadline, "timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn size(cols: u16, rows: u16) -> Size {
    Size::new(cols, rows).unwrap()
}

#[test]
fn commands_reach_the_terminal_in_order_and_screens_come_back() {
    let backend = Scripted::default();
    let frame = FrameData {
        cells: Vec::new(),
        width: 0,
        height: 0,
        cursor: None,
        hyperlinks: Vec::new(),
        graphics: Vec::new(),
    };
    backend.updates.lock().unwrap().push(vec![
        SurfaceUpdate::Frame(frame.clone()),
        SurfaceUpdate::Title("sh".into()),
    ]);
    let link = worker::spawn(
        backend.clone(),
        TerminalId::new("t1").unwrap(),
        size(80, 24),
        Role::Active,
    )
    .unwrap();
    let screen = until(|| link.mailbox.take());
    assert_eq!(screen.frame.as_deref(), Some(&frame));
    assert_eq!(screen.title.as_deref(), Some("sh"));
    assert!(link.mailbox.take().is_none(), "a screen is taken once");

    link.send(Command::Focus(true));
    link.send(Command::Input(ClientPaneInputEvent::TextCommit(
        "ls".into(),
    )));
    link.send(Command::Resize(size(100, 30)));
    let received = until(|| {
        let received = backend.received.lock().unwrap().clone();
        (received.len() == 4).then_some(received)
    });
    assert_eq!(
        received,
        [
            Command::Resize(size(80, 24)),
            Command::Focus(true),
            Command::Input(ClientPaneInputEvent::TextCommit("ls".into())),
            Command::Resize(size(100, 30)),
        ]
    );
}

#[test]
fn a_terminal_that_cannot_attach_says_why() {
    let backend = Scripted {
        fail_attach: true,
        ..Scripted::default()
    };
    let link = worker::spawn(
        backend,
        TerminalId::new("t1").unwrap(),
        size(80, 24),
        Role::Active,
    )
    .unwrap();
    let screen = until(|| link.mailbox.take());
    assert_eq!(screen.failure.as_deref(), Some("scripted failure"));
    #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
    assert!(link.mailbox.stopped());
}

#[test]
fn cancellation_discards_input_waiting_behind_a_blocked_write() {
    let (write, started) = std::sync::mpsc::sync_channel(0);
    let backend = Scripted {
        write: Some(write),
        ..Default::default()
    };
    let received = backend.received.clone();
    let link = worker::spawn(
        backend,
        TerminalId::new("t1").unwrap(),
        size(80, 24),
        Role::Active,
    )
    .unwrap();
    assert!(link.send(Command::Input(ClientPaneInputEvent::TextCommit(
        "first".into()
    ))));
    until(|| (received.lock().unwrap().len() == 2).then_some(()));
    assert!(link.send(Command::Input(ClientPaneInputEvent::TextCommit(
        "late".into()
    ))));
    drop(link);
    started.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(
        started.recv_timeout(Duration::from_secs(5)),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
    );
    assert_eq!(received.lock().unwrap().len(), 2);
}

#[test]
fn dropping_the_link_stops_the_worker() {
    let backend = Scripted::default();
    let link = worker::spawn(
        backend.clone(),
        TerminalId::new("t1").unwrap(),
        size(80, 24),
        Role::Active,
    )
    .unwrap();
    until(|| (!backend.received.lock().unwrap().is_empty()).then_some(()));
    drop(link);
    // The worker's clones of the backend go when its thread ends.
    until(|| (Arc::strong_count(&backend.received) == 1).then_some(()));
}

#[test]
fn an_ended_terminal_keeps_its_screen_and_stops_its_worker() {
    let backend = Scripted::default();
    backend
        .updates
        .lock()
        .unwrap()
        .push(vec![SurfaceUpdate::Ended(spaceport_backend::Exit {
            code: Some(0),
        })]);
    let link = worker::spawn(
        backend.clone(),
        TerminalId::new("t1").unwrap(),
        size(80, 24),
        Role::Active,
    )
    .unwrap();
    let screen = until(|| link.mailbox.take());
    assert_eq!(
        screen.ended,
        Some(spaceport_backend::Exit { code: Some(0) })
    );
    // The link is still held: the worker ended on its own.
    #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
    assert!(link.mailbox.stopped());
    until(|| (Arc::strong_count(&backend.received) == 1).then_some(()));
    drop(link);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn hidden_input_is_refused_and_unsent_keys_prevent_reuse() {
    let (link, queue) = worker::Link::test_queue(2);
    let key = Command::Input(ClientPaneInputEvent::TextCommit("x".into()));
    assert!(link.mailbox.park());
    assert!(!link.send(key.clone()));
    assert!(queue.try_recv().is_err());
    link.mailbox.resume();
    assert!(link.send(key));
    assert!(!link.mailbox.park());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn grouped_writes_publish_output_and_cancel_the_pending_boundary() {
    let (writing, started) = std::sync::mpsc::channel();
    let (write, release) = std::sync::mpsc::sync_channel(0);
    let backend = Scripted {
        writing: Some(writing),
        write: Some(write),
        ..Default::default()
    };
    let received = backend.received.clone();
    let updates = backend.updates.clone();
    let link = worker::spawn_with(
        backend,
        TerminalId::new("t1").unwrap(),
        size(80, 24),
        Role::Active,
        worker::Writes::GroupText,
    )
    .unwrap();
    let text = |s: &str| Command::Input(ClientPaneInputEvent::TextCommit(s.into()));
    let limit = Duration::from_secs(5);
    assert!(link.send(text("first")));
    started.recv_timeout(limit).unwrap();
    updates
        .lock()
        .unwrap()
        .push(vec![SurfaceUpdate::Title("echo".into())]);
    for key in ["a", "b", "\r"] {
        assert!(link.send(text(key)));
    }
    release.recv_timeout(limit).unwrap();
    started.recv_timeout(limit).unwrap();
    assert_eq!(link.mailbox.take().unwrap().title.as_deref(), Some("echo"));
    assert!(!link.mailbox.park());
    drop(link);
    release.recv_timeout(limit).unwrap();
    assert_eq!(
        started.recv_timeout(limit),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
    );
    assert_eq!(&received.lock().unwrap()[1..], &[text("first"), text("ab")]);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_deferred_write_keeps_its_place_and_polls_output() {
    let (writing, started) = std::sync::mpsc::channel();
    let (write, release) = std::sync::mpsc::sync_channel(0);
    let backend = Scripted {
        writing: Some(writing),
        write: Some(write),
        defer: Some("ab".into()),
        ..Default::default()
    };
    let received = backend.received.clone();
    let link = worker::spawn_with(
        backend,
        TerminalId::new("t1").unwrap(),
        size(80, 24),
        Role::Active,
        worker::Writes::GroupText,
    )
    .unwrap();
    let text = |s: &str| Command::Input(ClientPaneInputEvent::TextCommit(s.into()));
    let limit = Duration::from_secs(5);
    assert!(link.send(text("first")));
    started.recv_timeout(limit).unwrap();
    for key in ["a", "b", "\r"] {
        assert!(link.send(text(key)));
    }
    release.recv_timeout(limit).unwrap();
    started.recv_timeout(limit).unwrap();
    assert_eq!(
        link.mailbox.take().and_then(|s| s.title),
        Some("ready".into())
    );
    release.recv_timeout(limit).unwrap();
    started.recv_timeout(limit).unwrap();
    drop(link);
    release.recv_timeout(limit).unwrap();
    assert_eq!(
        &received.lock().unwrap()[1..],
        &[text("first"), text("ab"), text("\r")]
    );
}

#[test]
fn a_scroll_past_the_history_says_those_rows_are_gone() {
    let backend = Scripted::default();
    *backend.history.lock().unwrap() = 12;
    let received = backend.received.clone();
    let link = worker::spawn(
        backend,
        TerminalId::new("t1").unwrap(),
        size(80, 24),
        Role::Active,
    )
    .unwrap();
    // A restart asks for the offset the last quit recorded, and the attachment
    // still receives it: it is the one that clamps.
    link.send(Command::ScrollTo(40));
    let screen = until(|| link.mailbox.take().filter(|screen| screen.history_expired));
    assert!(screen.history_expired);
    assert_eq!(
        received.lock().unwrap().last(),
        Some(&Command::ScrollTo(40))
    );
    // The oldest row the pane holds is a row it can still reach.
    link.send(Command::ScrollTo(12));
    let screen = until(|| link.mailbox.take().filter(|screen| !screen.history_expired));
    assert!(!screen.history_expired);
    // A scroll of the user's own leaves the note with the offset it described.
    link.send(Command::ScrollTo(40));
    until(|| link.mailbox.take().filter(|screen| screen.history_expired));
    link.send(Command::ScrollBy(-3));
    let screen = until(|| link.mailbox.take().filter(|screen| !screen.history_expired));
    assert!(!screen.history_expired);
}

#[test]
fn a_refused_resize_keeps_its_pane_and_typing() {
    let backend = Scripted {
        refusal: Arc::new(Mutex::new(Some(Refusal::Unsupported))),
        ..Default::default()
    };
    let received = backend.received.clone();
    let refusal = Arc::clone(&backend.refusal);
    let link = worker::spawn(
        backend,
        TerminalId::new("t1").unwrap(),
        size(80, 24),
        Role::Active,
    )
    .unwrap();
    link.send(Command::Resize(size(100, 30)));
    let screen = until(|| {
        link.mailbox
            .take()
            .filter(|screen| screen.refused.is_some())
    });
    assert_eq!(screen.refused, Some(Refusal::Unsupported));
    assert_eq!(screen.failure, None, "a refusal is not a lost attachment");

    // The keys the host does take still arrive.
    assert!(link.send(Command::Input(ClientPaneInputEvent::TextCommit(
        "ls".into()
    ))));
    until(|| (received.lock().unwrap().len() == 2).then_some(()));
    assert_eq!(
        &received.lock().unwrap()[..],
        &[
            Command::Resize(size(80, 24)),
            Command::Input(ClientPaneInputEvent::TextCommit("ls".into())),
        ]
    );

    // A size the host takes clears what it refused.
    *refusal.lock().unwrap() = None;
    assert!(link.send(Command::Resize(size(100, 30))));
    let screen = until(|| link.mailbox.take());
    assert_eq!(screen.refused, None);
    assert_eq!(
        received.lock().unwrap().last(),
        Some(&Command::Resize(size(100, 30)))
    );
}

#[test]
fn a_resize_that_loses_the_host_still_ends_the_pane() {
    let backend = Scripted {
        fail_resize: true,
        ..Default::default()
    };
    let received = backend.received.clone();
    let link = worker::spawn(
        backend,
        TerminalId::new("t1").unwrap(),
        size(80, 24),
        Role::Active,
    )
    .unwrap();
    assert!(link.send(Command::Resize(size(100, 30))));
    let screen = until(|| {
        link.mailbox
            .take()
            .filter(|screen| screen.failure.is_some())
    });
    assert_eq!(screen.failure.as_deref(), Some("scripted failure"));
    assert_eq!(screen.refused, None);
    assert!(!link.send(Command::Input(ClientPaneInputEvent::TextCommit(
        "ls".into()
    ))));
    assert_eq!(received.lock().unwrap().len(), 1);
}
