// ABOUTME: Exercises terminal focus and resize updates against a bounded worker queue.
// ABOUTME: Checks that keyboard input remains a single attempt.
#![allow(clippy::unwrap_used)]
use super::{ClientPaneInputEvent, Command, CoreTerminalView, Link, TerminalId};
use gpui::{AppContext as _, Bounds, Point, TestAppContext, px, size};
use std::prelude::v1::test;

mod accessibility;

#[gpui::test]
fn a_full_worker_retries_focus_and_size_after_room_returns(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, window, cx| {
        let (link, queue) = Link::test_queue(1);
        let pane = cx.new(|cx| {
            CoreTerminalView::new(
                TerminalId::new("term").unwrap(),
                link,
                view.core_look(),
                view.painter.clone(),
                false,
                cx,
            )
        });
        pane.update(cx, |pane, _| {
            let key = ClientPaneInputEvent::TextCommit("a".into());
            pane.send(key.clone());
            pane.send(key.clone());
            let bounds = Bounds::new(Point::default(), size(px(400.), px(200.)));
            pane.fit(bounds);
            pane.report_focus(window);
            assert_eq!(pane.sent_size, None);
            assert_eq!(pane.sent_focus, None);
            assert_eq!(queue.try_recv().unwrap(), Command::Input(key));
            pane.fit(bounds);
            assert_eq!(
                queue.try_recv().unwrap(),
                Command::Resize(pane.sent_size.unwrap())
            );
            pane.report_focus(window);
            assert_eq!(queue.try_recv().unwrap(), Command::Focus(false));
            pane.fit(bounds);
            pane.report_focus(window);
            assert!(queue.try_recv().is_err());
        });
    })
    .unwrap();
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn lost_rex_input_cannot_be_followed_by_enter(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, _, cx| {
        let (link, queue) = Link::test_queue(1);
        let pane = cx.new(|cx| {
            CoreTerminalView::new(
                TerminalId::new("term").unwrap(),
                link,
                view.core_look(),
                view.painter.clone(),
                false,
                cx,
            )
        });
        pane.update(cx, |pane, _| {
            pane.wait_for_frame = true;
            pane.screen.frame = Some(std::sync::Arc::new(spaceport_backend::FrameData {
                width: 0,
                height: 0,
                cells: vec![],
                cursor: None,
                graphics: vec![],
                hyperlinks: vec![],
            }));
            let key = ClientPaneInputEvent::TextCommit("x".into());
            pane.send(key.clone());
            pane.send(key.clone());
            assert_eq!(queue.try_recv().unwrap(), Command::Input(key));
            pane.send(ClientPaneInputEvent::TextCommit("\r".into()));
            assert!(queue.try_recv().is_err());
            assert!(pane.link.mailbox.stopped());
        });
    })
    .unwrap();
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn shared_grid_fits_both_dimensions_without_magnifying() {
    use super::shared_scale;
    assert_eq!(shared_scale(400., 600., 800., 500.), 0.5);
    assert_eq!(shared_scale(800., 250., 800., 500.), 0.5);
    assert_eq!(shared_scale(900., 600., 800., 500.), 1.);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn shared_grid_places_the_ime_at_the_painted_cursor(cx: &mut TestAppContext) {
    use gpui::EntityInputHandler as _;
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, window, cx| {
        let (link, _queue) = Link::test_queue(4);
        let pane = cx.new(|cx| {
            CoreTerminalView::new(
                TerminalId::new("term").unwrap(),
                link,
                view.core_look(),
                view.painter.clone(),
                false,
                cx,
            )
        });
        pane.update(cx, |pane, cx| {
            pane.wait_for_frame = true;
            pane.shared_grid = Some((14., view.terminal_theme().clone()));
            pane.look.cell_width = 10.;
            pane.look.cell_height = 20.;
            let bounds = Bounds::new(Point::default(), size(px(400.), px(250.)));
            pane.fit(bounds);
            pane.screen.frame = Some(std::sync::Arc::new(spaceport_backend::FrameData {
                width: 80,
                height: 25,
                cells: vec![],
                graphics: vec![],
                hyperlinks: vec![],
                cursor: Some(spaceport_backend::CursorState {
                    x: 40,
                    y: 10,
                    visible: true,
                    shape: Default::default(),
                }),
            }));
            let cell = pane.bounds_for_range(0..0, bounds, window, cx).unwrap();
            assert_eq!(
                cell,
                Bounds::new(gpui::point(px(200.), px(100.)), size(px(5.), px(10.)))
            );
        });
    })
    .unwrap();
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn typing_before_attachment_never_submits_a_partial_command(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, _, cx| {
        let (link, queue) = Link::test_queue(4);
        let pane = cx.new(|cx| {
            CoreTerminalView::new(
                TerminalId::new("term").unwrap(),
                link,
                view.core_look(),
                view.painter.clone(),
                false,
                cx,
            )
        });
        pane.update(cx, |pane, _| {
            pane.wait_for_frame = true;
            pane.send(ClientPaneInputEvent::TextCommit("printf ".into()));
            pane.screen.frame = Some(std::sync::Arc::new(spaceport_backend::FrameData {
                width: 80,
                height: 25,
                cells: vec![],
                graphics: vec![],
                hyperlinks: vec![],
                cursor: None,
            }));
            pane.send(ClientPaneInputEvent::TextCommit("pwd\r".into()));
            assert!(queue.try_recv().is_err());
            assert!(pane.link.mailbox.stopped());
        });
    })
    .unwrap();
}
