// ABOUTME: Proves against a real peer that a tab's card asks the server for nothing.
// ABOUTME: Only choosing a row sends a request, and it names that row's pane.
use super::*;
use crate::window::tab_card::CardTab;
use gpui::Modifiers;

/// The pointer rests on a tab, then crosses the other pane on its way into
/// the card. Even with focus following the mouse, that moves no focus.
#[gpui::test]
fn a_tabs_card_sends_nothing_until_a_row_is_chosen(cx: &mut gpui::TestAppContext) {
    let (fixture, cx) = cx.add_window_view(|window, cx| {
        Fixture(cx.new(|cx| crate::sidebar::layout_tests::fixture_window(window, cx)))
    });
    let view = fixture.update(cx, |fixture, _| fixture.0.clone());
    let (endpoint, mut server) = connected_endpoint("ssh:tab-card");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    let tab = cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            prepare_mouse(view, endpoint, cx);
            window.focus(&view.focus, cx);
            view.active = true;
            view.config.focus_follows_mouse = true;
            let snapshot = view.live.snapshot.as_ref().unwrap();
            let tab = CardTab::Herdr(snapshot.focused_tab_id.clone().unwrap());
            view.place_tab_for_test(tab.clone());
            tab
        })
    });
    for (x, later) in [(500., 0), (10., 0), (10., 5)] {
        cx.simulate_mouse_move(point(px(x), px(10.)), None, Modifiers::default());
        cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.poll_tab_card(Instant::now() + Duration::from_secs(later), window, cx);
            });
        });
    }
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(view.tab_card_shows(&tab));
            let over_the_other_pane = MouseMoveEvent {
                position: mouse_position(view, 43.5, 4.5),
                ..Default::default()
            };
            view.focus_hovered_pane(&over_the_other_pane, window, cx);
            assert!(
                view.input_ready(),
                "a card open over a pane moved its focus"
            );
            view.send(ClientPaneInputEvent::TextCommit("still here".into()), cx);
        });
    });
    // The first thing the peer hears is what was typed after the card opened.
    assert!(matches!(
        server.receive(),
        ClientMessage::ClientShellPaneInput { .. }
    ));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_card_pane_for_test("w1:p2", window, cx);
        });
    });
    let ClientMessage::ClientShellEndpointRequest { request, .. } = server.receive() else {
        panic!("missing the chosen pane's request");
    };
    let request: serde_json::Value = serde_json::from_str(&request).unwrap();
    assert_eq!(request["method"], "pane.focus");
    assert_eq!(request["params"], serde_json::json!({"pane_id": "w1:p2"}));
}

/// Selecting text up into the strip and pausing there is not a rest.
#[gpui::test]
fn a_press_that_began_in_the_terminal_opens_no_card(cx: &mut gpui::TestAppContext) {
    let (fixture, cx) = cx.add_window_view(|window, cx| {
        Fixture(cx.new(|cx| crate::sidebar::layout_tests::fixture_window(window, cx)))
    });
    let view = fixture.update(cx, |fixture, _| fixture.0.clone());
    let (endpoint, _server) = connected_endpoint("ssh:tab-card-drag");
    let tab = cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            prepare_mouse(view, endpoint, cx);
            view.active = true;
            let snapshot = view.live.snapshot.as_ref().unwrap();
            let tab = CardTab::Herdr(snapshot.focused_tab_id.clone().unwrap());
            view.place_tab_for_test(tab.clone());
            let press = MouseDownEvent {
                position: mouse_position(view, 3.5, 4.5),
                button: MouseButton::Left,
                ..Default::default()
            };
            assert!(view.terminal_mouse_down(&press, window, cx));
            assert!(view.terminal_mouse.is_some());
            tab
        })
    });
    for (x, later) in [(500., 0), (10., 0), (10., 5)] {
        cx.simulate_mouse_move(point(px(x), px(10.)), None, Modifiers::default());
        cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.poll_tab_card(Instant::now() + Duration::from_secs(later), window, cx);
            });
        });
    }
    assert!(!view.read_with(cx, |view, _| view.tab_card_shows(&tab)));
}
