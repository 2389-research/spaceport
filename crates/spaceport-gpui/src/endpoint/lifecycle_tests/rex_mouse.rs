// ABOUTME: Keep the pointer off the Herdr pane a Rex surface covers.
// ABOUTME: Prove a wheel, a hover, a press and a pane menu queue nothing for it.
use super::*;
use crate::rex::Monitor;
use gpui::{ScrollDelta, ScrollEvent, TouchPhase};

fn press(position: gpui::Point<gpui::Pixels>) -> MouseDownEvent {
    MouseDownEvent {
        position,
        button: MouseButton::Left,
        ..Default::default()
    }
}

/// The pointer over a Rex surface belongs to the Rex view: a wheel, a hover,
/// a press and the covered pane's context menu reach neither that pane nor
/// its endpoint, and the pane takes the same gesture again once the user
/// chooses Herdr.
#[gpui::test]
fn rex_surface_keeps_the_pointer_off_the_pane_it_covers(cx: &mut gpui::TestAppContext) {
    let (fixture, cx) = cx.add_window_view(|window, cx| {
        cx.set_global(Monitor::default());
        Fixture(cx.new(|cx| crate::sidebar::layout_tests::fixture_window(window, cx)))
    });
    let view = fixture.update(cx, |fixture, _| fixture.0.clone());
    let (endpoint, mut server) = connected_endpoint("ssh:rex-pointer");
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            prepare_mouse(view, endpoint, cx);
            assert!(SpaceportWindow::rex_visible(cx), "the window shows Rex");
            let position = mouse_position(view, 3.5, 4.5);
            view.scroll_wheel(
                &ScrollEvent {
                    position,
                    delta: ScrollDelta::Lines(point(0., 1.)),
                    touch_phase: TouchPhase::Moved,
                    ..Default::default()
                },
                window,
                cx,
            );
            view.terminal_mouse_hover(
                &MouseMoveEvent {
                    position,
                    ..Default::default()
                },
                cx,
            );
            assert!(!view.terminal_mouse_down(&press(position), window, cx));
            view.begin_selection(position, 1, cx);
            view.open_pane_menu_at(position, window, cx);
            assert!(view.terminal_mouse.is_none(), "the press took the pane");
            assert!(view.selection.is_none(), "the drag chose covered cells");
            assert!(view.menu.page.is_none(), "the covered pane's menu opened");
            // Herdr is the window's surface again, as choosing it there makes
            // it, and the sentinel is then the first thing the pane hears: no
            // gesture over the Rex surface was queued behind it.
            cx.set_global(Monitor::alongside_herdr());
            assert!(!SpaceportWindow::rex_visible(cx));
            view.send(ClientPaneInputEvent::TextCommit("sentinel".into()), cx);
        });
    });
    let ClientMessage::ClientShellPaneInput { events, .. } = server.receive() else {
        panic!("missing input");
    };
    assert_eq!(
        events,
        [ClientPaneInputEvent::TextCommit("sentinel".into())],
        "a gesture over the Rex surface reached the pane it covers"
    );
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            // The pane beneath keeps the gesture once Herdr is chosen.
            let position = mouse_position(view, 3.5, 4.5);
            assert!(view.terminal_mouse_down(&press(position), window, cx));
            view.cancel_terminal_mouse(cx);
        });
    });
    let ClientMessage::ClientShellPaneInput { events, .. } = server.receive() else {
        panic!("missing input");
    };
    assert_eq!(
        events.first(),
        Some(&mouse_event(
            ClientMouseKind::Down(ClientMouseButton::Left),
            2,
            3
        )),
        "Herdr's own surface stopped taking the pointer"
    );
}
