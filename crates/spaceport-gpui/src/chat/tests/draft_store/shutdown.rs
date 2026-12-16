// ABOUTME: Exercises the boundary between GPUI shutdown and the drafts worker.
// ABOUTME: Holds the worker before its first write instead of racing a timeout.
use super::*;
use std::{cell::Cell, rc::Rc};

/// GPUI normally disallows a wake from a real worker. Its shutdown budget
/// still applies; only the post-loop join establishes that the file is ready.
pub(super) fn install(store: Store, cx: &TestAppContext) -> draft_store::Drain {
    let drain = store.drain();
    cx.executor().allow_parking();
    cx.update(|cx| store.install(cx));
    drain
}

const STUCK: Duration = Duration::from_secs(10);

struct Gate {
    exited: mpsc::Receiver<()>,
    release: mpsc::Sender<()>,
}

impl Gate {
    fn open_and_wait(self) {
        self.release.send(()).unwrap();
        // The worker drops this sender after both GPUI wake signals. A stuck
        // retry loop fails here, not in an unbounded join.
        assert_eq!(
            self.exited.recv_timeout(STUCK),
            Err(mpsc::RecvTimeoutError::Disconnected)
        );
    }
}

fn gated(path: &Path) -> (Store, Gate) {
    let (release, gate) = mpsc::channel();
    let (lifetime, exited) = mpsc::channel();
    let store = Store::with_writer(path.to_owned(), move || {
        gate.recv_timeout(STUCK).unwrap();
        lifetime
    });
    (store, Gate { exited, release })
}

#[gpui::test]
fn dropping_the_quit_future_cannot_abandon_the_last_edit(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let (store, gate) = gated(&path);
    let drain = install(store, cx);
    let _window = removal::edited_window(cx);
    // Run the synchronous observers, but drop their futures without a poll.
    cx.executor().set_block_on_ticks(0..=0);
    cx.update(|cx| cx.shutdown());
    cx.read(|cx| {
        let store = Store::of(cx).unwrap();
        assert!(store.is_quitting());
        assert_eq!(
            store.record(&target("p1", A)).unwrap().draft,
            "Half a thought"
        );
    });
    assert!(!path.exists());
    gate.release.send(()).unwrap();
    drain.finish();
    assert_eq!(
        gate.exited.try_recv(),
        Err(mpsc::TryRecvError::Disconnected)
    );
    assert_eq!(
        restored(&path, now_ms()),
        [(target("p1", A), "Half a thought".into(), vec![])]
    );
}

#[gpui::test]
fn preflight_defers_out_of_the_command_and_quits_once_after_the_write(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let (store, gate) = gated(&path);
    let drain = install(store, cx);
    let window = removal::edited_window(cx);
    let quits = Rc::new(Cell::new(0));
    window
        .update(cx, |_, window, cx| {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            assert!(focus.is_focused(window));
            for _ in 0..2 {
                let quits = quits.clone();
                Store::preflight(cx, move |_| quits.set(quits.get() + 1));
            }
            assert!(!Store::of(cx).unwrap().is_quitting());
        })
        .unwrap();
    cx.run_until_parked();
    assert_eq!(quits.get(), 0);
    let fits = window
        .update(cx, |view, window, cx| {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            assert!(!focus.is_focused(window));
            let store = Store::of_mut(cx).unwrap();
            assert!(store.is_quitting());
            let fits = store.fit_count;
            let chat = target("p1", A);
            view.chats
                .save_drafts(store, &[drafted(&chat, "late poll")], now_ms())
                .unwrap();
            assert_eq!(store.record(&chat).unwrap().draft, "Half a thought");
            fits
        })
        .unwrap();
    gate.open_and_wait();
    cx.run_until_parked();
    assert_eq!(quits.get(), 1);
    cx.update(|cx| cx.shutdown());
    drain.finish();
    assert_eq!(cx.read(|cx| Store::of(cx).unwrap().fit_count), fits);
    assert_eq!(
        restored(&path, now_ms()),
        [(target("p1", A), "Half a thought".into(), vec![])]
    );
}

#[gpui::test]
fn last_close_releases_the_composer_before_preflight_stops_the_writer(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let (store, gate) = gated(&path);
    let drain = install(store, cx);
    cx.update(|cx| {
        cx.set_quit_mode(gpui::QuitMode::Explicit);
        cx.on_window_closed(|cx, _| Store::preflight(cx, |_| {}))
            .detach();
    });
    removal::edited_window(cx)
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    assert!(cx.read(|cx| Store::of(cx).unwrap().is_quitting()));
    gate.open_and_wait();
    cx.run_until_parked();
    cx.update(|cx| cx.shutdown());
    drain.finish();
    assert_eq!(
        restored(&path, now_ms()),
        [(target("p1", A), "Half a thought".into(), vec![])]
    );
}

#[gpui::test]
fn startup_failure_without_windows_or_a_writer_still_quits(cx: &mut TestAppContext) {
    let store = Store::default();
    let drain = store.drain();
    let quit = Rc::new(Cell::new(false));
    cx.update(|cx| {
        store.install(cx);
        let quit = quit.clone();
        Store::preflight(cx, move |_| quit.set(true));
    });
    cx.run_until_parked();
    assert!(quit.get());
    cx.update(|cx| cx.shutdown());
    drain.finish();
}

#[gpui::test]
fn a_permanent_write_failure_still_releases_preflight(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("not-a-directory");
    fs::write(&folder, b"keep").unwrap();
    let (store, gate) = gated(&folder.join("chat-drafts.json"));
    let drain = install(store, cx);
    let _window = removal::edited_window(cx);
    let quit = Rc::new(Cell::new(false));
    cx.update(|cx| {
        let quit = quit.clone();
        Store::preflight(cx, move |_| quit.set(true));
    });
    cx.run_until_parked();
    assert!(!quit.get());
    gate.open_and_wait();
    cx.run_until_parked();
    assert!(quit.get());
    cx.update(|cx| cx.shutdown());
    drain.finish();
    assert_eq!(fs::read(folder).unwrap(), b"keep");
}

#[gpui::test]
fn draining_rejects_composer_actions_and_late_uploads(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let (store, gate) = gated(&path);
    let drain = install(store, cx);
    let edited = removal::edited_window(cx);
    let original = PathBuf::from("original.txt");
    let work = edited
        .update(cx, |view, window, cx| {
            view.attach_chat_files("p1", vec![original.clone()], window, cx);
            let pane = view.chats.pane_mut("p1").unwrap();
            assert_eq!(pane.attachments, std::slice::from_ref(&original));
            pane.error = None;
            pane.begin_files(1)
        })
        .unwrap();
    cx.update(|cx| Store::preflight(cx, |_| {}));
    edited
        .update(cx, |view, window, cx| {
            assert!(view.chats.pane_mut("p1").is_none());
            view.detach_chat_file("p1", 0, cx);
            view.attach_chat_files("p1", vec!["late.txt".into()], window, cx);
            view.complete_chat_command("p1", "late", window, cx);
            view.send_chat_composer("p1", cx);
            // A stale completion must return false so the uploader cleans up.
            assert!(!view.finish_chat_upload(
                "p1",
                &work,
                &Ok(vec!["late.txt".into()]),
                window,
                cx
            ));
            let pane = view.chats.pane("p1").unwrap();
            assert!(pane.error.is_none());
            assert_eq!(pane.attachments, std::slice::from_ref(&original));
            assert_eq!(
                pane.composer.as_ref().unwrap().read(cx).text(),
                "Half a thought"
            );
        })
        .unwrap();
    // A window opened after the snapshot must not attach a fresh composer.
    let (late, _peer, late_cx) = open(cx, ConnectTarget::Local);
    late_cx.update(|window, cx| {
        late.update(cx, |view, cx| {
            view.poll_chats_with(&mut |_, _| panic!("late connection"), window, cx);
            assert!(view.chats.panes().next().is_none());
        });
    });
    gate.open_and_wait();
    late_cx.run_until_parked();
    late_cx.cx.update(|cx| cx.shutdown());
    drain.finish();
    let records = draft_store::parse(&fs::read(path).unwrap(), now_ms()).unwrap();
    assert_eq!(records[0].draft, "Half a thought");
    assert_eq!(records[0].attachments, [original]);
}
