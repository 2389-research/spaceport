// ABOUTME: Check Rex typing that arrives before the stream's first frame.
// ABOUTME: Keep the attachment up and shut the shell's line until Ctrl-C.
use super::*;
use gpui::Entity;
use spaceport_backend::{ClientKeyCode, ClientKeyKind, FrameData};
use std::sync::Arc;

/// A pane of a shared stream, as Rex draws one: it types only once the
/// stream has painted a frame. The queue is the worker's, one command wide
/// per slot.
fn rex_pane(
    view: &mut crate::SpaceportWindow,
    capacity: usize,
    cx: &mut gpui::Context<crate::SpaceportWindow>,
) -> (
    Entity<CoreTerminalView>,
    crate::core_terminals::worker::Queue,
) {
    let (link, queue) = Link::test_queue(capacity);
    let pane = cx.new(|cx| {
        let mut pane = CoreTerminalView::new(
            TerminalId::new("term").unwrap(),
            link,
            view.core_look(),
            view.painter.clone(),
            false,
            cx,
        );
        pane.wait_for_frame = true;
        pane
    });
    (pane, queue)
}

/// A frame from the stream, of any grid.
fn frame(width: u16, height: u16) -> Arc<FrameData> {
    Arc::new(FrameData {
        width,
        height,
        cells: vec![],
        graphics: vec![],
        hyperlinks: vec![],
        cursor: None,
    })
}

/// Ctrl-C, which every terminal program reads as abandoning its line.
fn ctrl_c() -> ClientPaneInputEvent {
    ClientPaneInputEvent::Key {
        code: ClientKeyCode::Char('c'),
        modifiers: 0b10,
        kind: ClientKeyKind::Press,
        repeat_count: 1,
        shifted_codepoint: None,
        generated_text: None,
        tracks_release: false,
        physical_key_id: None,
        windows_record: None,
    }
}

/// A command handed to the worker, as opposed to one the pane held back.
fn delivered(queue: &crate::core_terminals::worker::Queue) -> bool {
    matches!(queue.try_recv(), Ok(Command::Input(_)))
}

#[gpui::test]
fn typing_before_attachment_never_submits_a_partial_command(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, _, cx| {
        let (pane, queue) = rex_pane(view, 4, cx);
        pane.update(cx, |pane, _| {
            pane.send(ClientPaneInputEvent::TextCommit("printf ".into()));
            // The stream stays verified, so the tab needs no reconnect, and
            // the keys that arrived too early never left the view.
            assert!(!pane.link.mailbox.stopped());
            assert!(!delivered(&queue));
            // Nothing is held back until there is a stream to type into.
            assert!(!pane.holds_input());
            assert_eq!(pane.status(), None);
            pane.screen.frame = Some(frame(80, 25));
            // The rest of that burst, Return and all, belongs to the lost line.
            pane.send(ClientPaneInputEvent::TextCommit("pwd\r".into()));
            assert!(!delivered(&queue));
            assert!(pane.holds_input());
            assert_eq!(
                pane.status(),
                Some(crate::i18n::fl!("core-terminals-input-held"))
            );
            // Ctrl-C abandons the line, and the command after it is the user's.
            pane.send(ctrl_c());
            assert!(delivered(&queue));
            assert!(!pane.holds_input());
            pane.send(ClientPaneInputEvent::TextCommit("pwd\r".into()));
            assert!(delivered(&queue));
            assert!(!pane.link.mailbox.stopped());
        });
    })
    .unwrap();
}

#[gpui::test]
fn a_lost_rex_key_cannot_be_followed_by_enter(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, _, cx| {
        let (pane, queue) = rex_pane(view, 1, cx);
        pane.update(cx, |pane, _| {
            pane.screen.frame = Some(frame(0, 0));
            let key = ClientPaneInputEvent::TextCommit("x".into());
            pane.send(key.clone());
            // The queue is full, so this key never reaches the shell.
            pane.send(key.clone());
            assert!(delivered(&queue));
            assert!(pane.holds_input());
            // The Return that would submit half a command stays here.
            pane.send(ClientPaneInputEvent::TextCommit("\r".into()));
            assert!(!delivered(&queue));
            // A lost key is no reason to drop the stream.
            assert!(!pane.link.mailbox.stopped());
            pane.send(ctrl_c());
            assert!(delivered(&queue));
            assert!(!pane.holds_input());
            pane.send(ClientPaneInputEvent::TextCommit("ls\r".into()));
            assert!(delivered(&queue));
        });
    })
    .unwrap();
}

#[gpui::test]
fn a_paste_before_the_first_frame_is_dropped_whole(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, _, cx| {
        let (pane, queue) = rex_pane(view, 4, cx);
        pane.update(cx, |pane, _| {
            pane.send(ClientPaneInputEvent::Paste("make test\r".into()));
            pane.screen.frame = Some(frame(80, 25));
            pane.send(ClientPaneInputEvent::Paste("rm -rf build\r".into()));
            assert!(!delivered(&queue));
            assert!(pane.holds_input());
            assert!(!pane.link.mailbox.stopped());
            pane.send(ctrl_c());
            assert!(delivered(&queue));
            // A paste typed after the abandoned line arrives in one piece.
            pane.send(ClientPaneInputEvent::Paste("make test\r".into()));
            assert!(delivered(&queue));
            assert!(!pane.holds_input());
        });
    })
    .unwrap();
}

#[gpui::test]
fn a_worker_failure_hides_the_frame_but_preserves_prior_paint(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, _, cx| {
        let (pane, _) = rex_pane(view, 4, cx);
        pane.update(cx, |pane, cx| {
            assert!(!pane.received_frame());
            pane.screen.frame = Some(frame(80, 25));
            assert!(pane.live_frame().is_some());
            pane.fail_for_test("disconnected", cx);
            assert!(pane.live_frame().is_none());
            assert!(pane.received_frame());
        });
    })
    .unwrap();
}

#[gpui::test]
fn typing_once_the_frame_arrives_reaches_the_shell(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, _, cx| {
        let (pane, queue) = rex_pane(view, 4, cx);
        pane.update(cx, |pane, _| {
            pane.screen.frame = Some(frame(80, 25));
            assert!(!pane.holds_input());
            assert_eq!(pane.status(), None);
            pane.send(ClientPaneInputEvent::TextCommit("ls\r".into()));
            assert!(delivered(&queue));
            // A pointer event types nothing, so it is never held back.
            pane.send(ClientPaneInputEvent::Mouse {
                kind: spaceport_backend::ClientMouseKind::ScrollUp,
                position: spaceport_backend::ClientMousePosition::Cell { column: 0, row: 0 },
                geometry: None,
                modifiers: 0,
                lines: 1,
            });
            assert!(delivered(&queue));
            assert!(!pane.holds_input());
        });
    })
    .unwrap();
}
