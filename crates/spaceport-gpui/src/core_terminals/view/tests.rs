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
                Bounds::new(gpui::point(px(390.), px(200.)), size(px(10.), px(20.)))
            );
            let (hit, position) = pane.hit(cell.origin).unwrap();
            assert_eq!((hit.column, hit.row), (40, 10));
            assert!(matches!(
                position,
                spaceport_backend::ClientMousePosition::Cell {
                    column: 40,
                    row: 10
                }
            ));
            assert!(queue.try_recv().is_err());
            pane.fit(bounds);
            pane.fit(bounds);
            assert!(
                matches!(queue.try_recv(), Ok(Command::Resize(s)) if (s.cols(),s.rows())==(40,12))
            );
            assert!(queue.try_recv().is_err());
            // Half scale, with two remote pixels per point and a nonzero cell fraction.
            pane.screen
                .apply(spaceport_backend::SurfaceUpdate::Graphics {
                    width: 800,
                    height: 500,
                    rgba: vec![255; 800 * 500 * 4],
                });
            pane.screen.mouse_reporting = true;
            pane.bounds = Some(Bounds::new(Point::default(), size(px(500.), px(250.))));
            let press = |position| gpui::MouseDownEvent {
                position,
                button: gpui::MouseButton::Left,
                ..Default::default()
            };
            pane.mouse_down(&press(gpui::point(px(451.), px(120.))), window, cx);
            assert!(pane.press.is_none() && queue.try_recv().is_err());
            pane.mouse_down(&press(gpui::point(px(90.), px(80.))), window, cx);
            assert!(pane.press.is_some());

            for (x, y, column, row, remote_x, remote_y) in
                [(95.5, 129.5, 19, 12, 191, 259), (-5., 300., 0, 24, 0, 499)]
            {
                let (_, position) = pane.hit(gpui::point(px(x), px(y))).unwrap();
                assert_eq!(
                    position,
                    spaceport_backend::ClientMousePosition::Pixels {
                        x: remote_x,
                        y: remote_y,
                        column,
                        row,
                    }
                );
            }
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

#[gpui::test]
fn history_track_drags_locally_even_when_the_program_reads_mouse(cx: &mut TestAppContext) {
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    root.update(cx, |view, window, cx| {
        let (link, queue) = Link::test_queue(5);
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
            pane.look.cell_width = 10.;
            pane.look.cell_height = 20.;
            pane.screen.mouse_reporting = true;
            pane.screen.scroll = Some(spaceport_backend::PaneSurfaceScrollMetrics {
                offset_from_bottom: 0,
                max_offset_from_bottom: 30,
                viewport_rows: 10,
            });
            pane.fit(Bounds::new(
                gpui::point(px(100.), px(50.)),
                size(px(400.), px(200.)),
            ));
            assert!(matches!(queue.try_recv(), Ok(Command::Resize(s)) if s.cols()==39));
            pane.mouse_down(
                &gpui::MouseDownEvent {
                    button: gpui::MouseButton::Left,
                    position: gpui::point(px(495.), px(51.)),
                    ..Default::default()
                },
                window,
                cx,
            );
            pane.mouse_up(
                &gpui::MouseUpEvent {
                    button: gpui::MouseButton::Left,
                    position: gpui::point(px(495.), px(249.)),
                    ..Default::default()
                },
                window,
                cx,
            );
            assert_eq!(queue.try_recv(), Ok(Command::ScrollTo(30)));
            assert_eq!(queue.try_recv(), Ok(Command::ScrollTo(0)));
            pane.screen.frame = Some(std::sync::Arc::new(spaceport_backend::FrameData {
                width: 39,
                height: 10,
                cells: vec![],
                graphics: vec![],
                hyperlinks: vec![],
                cursor: None,
            }));
            let right = |x| gpui::MouseDownEvent {
                position: gpui::point(px(x), px(125.)),
                button: gpui::MouseButton::Right,
                ..Default::default()
            };
            pane.mouse_down(&right(495.), window, cx);
            assert!(
                queue.try_recv().is_err(),
                "the track sent a click to the last cell"
            );
            pane.screen.scroll.as_mut().unwrap().offset_from_bottom = 10;
            pane.mouse_down(&right(210.), window, cx);
            assert!(
                queue.try_recv().is_err(),
                "history sent a click to the live application"
            );
            pane.screen.scroll.as_mut().unwrap().offset_from_bottom = 0;
            pane.mouse_down(&right(210.), window, cx);
            assert!(matches!(
                queue.try_recv(),
                Ok(Command::Input(ClientPaneInputEvent::Mouse { .. }))
            ));
            pane.mouse_up(
                &gpui::MouseUpEvent {
                    position: right(495.).position,
                    button: gpui::MouseButton::Right,
                    ..Default::default()
                },
                window,
                cx,
            );
            assert!(matches!(
                queue.try_recv(),
                Ok(Command::Input(ClientPaneInputEvent::Mouse {
                    kind: spaceport_backend::ClientMouseKind::Up(_),
                    ..
                }))
            ));
            assert!(queue.try_recv().is_err());
        });
    })
    .unwrap();
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod shared;

/// A cursor that asked to blink keeps asking for frames on its own clock,
/// whether or not the worker sent one, and only when its half turns. This is
/// what Rex panes rely on while they are idle: their poll is gated on the
/// worker having something, so the view is asked for its blink separately.
#[gpui::test]
fn an_idle_blinking_cursor_asks_for_a_frame_once_per_turn(cx: &mut TestAppContext) {
    use crate::terminal_painter::BlinkAsked;
    use std::{cell::Cell, rc::Rc};
    let root = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let cursor = spaceport_backend::CursorState {
        x: 1,
        y: 1,
        visible: true,
        shape: 3,
    };
    let mut built = None;
    let _ = root.update(cx, |view, _, cx| {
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
        pane.update(cx, |pane, _| {
            pane.screen.frame = Some(std::sync::Arc::new(spaceport_backend::FrameData {
                width: 4,
                height: 4,
                cells: Vec::new(),
                graphics: Vec::new(),
                hyperlinks: Vec::new(),
                cursor: Some(cursor.clone()),
            }));
        });
        built = Some((pane, view.painter.clone()));
    });
    let Some((pane, painter)) = built else {
        panic!("the fixture window is missing");
    };
    let frames = Rc::new(Cell::new(0));
    let counted = frames.clone();
    cx.update(|cx| cx.observe(&pane, move |_, _| counted.set(counted.get() + 1)))
        .detach();
    // The worker has nothing, so only the blink can ask.
    assert!(!pane.update(cx, |pane, cx| pane.poll(cx)));
    let reduced = cx.read(|cx| cx.reduce_motion());
    let shown = painter
        .borrow()
        .cursor_shown(&cursor, crate::motion::now(), reduced);
    // The half this view asked for last is the other one.
    pane.update(cx, |pane, _| {
        let mut asked = BlinkAsked::default();
        asked.turn(!shown);
        pane.blink_asked = asked;
    });
    assert!(!pane.update(cx, |pane, cx| pane.poll(cx)));
    assert_eq!(frames.get(), 1, "the turn did not ask for a frame");
    assert!(!pane.update(cx, |pane, cx| pane.poll(cx)));
    assert_eq!(frames.get(), 1, "a half asked twice");
}
