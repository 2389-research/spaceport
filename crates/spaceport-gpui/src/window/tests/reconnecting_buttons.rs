// ABOUTME: Checks the outage card's buttons after taking the kit's button.
// ABOUTME: One press redials once, a removing card carries none, and the card sets their height.
use super::*;
use gpui::{Modifiers, px};

#[gpui::test]
fn one_press_on_reconnect_now_redials_the_endpoint_once(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, cx| {
        view.endpoints[0].never_connect();
        view.endpoints[0].lose_connection_for_test("connection lost");
        cx.notify();
    });
    cx.run_until_parked();

    let before = view.read_with(cx, |view, _| view.endpoints[0].generation);
    let now = cx.debug_bounds("reconnect-now").unwrap();
    cx.simulate_mouse_move(now.center(), None, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("reconnect-now"), Some(now));
    assert_eq!(view.read_with(cx, |v, _| v.endpoints[0].generation), before);
    cx.simulate_click(now.center(), Modifiers::default());
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.endpoints[0].generation,
            before + 1,
            "one press is one redial"
        );
    });
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.endpoints[0].generation,
            before + 1,
            "and nothing redials behind the press"
        );
    });
}

/// A card that only reports the device leaving offers nothing to press, so the
/// retry policy keeps its own gate and the button has no handler to reach.
#[gpui::test]
fn a_removing_card_carries_no_button(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, cx| {
        view.endpoints[0].never_connect();
        view.endpoints[0].lose_connection_for_test("connection lost");
        let id = view.endpoints[0].id.clone();
        view.menu.removing_devices.insert(id);
        cx.notify();
    });
    cx.run_until_parked();

    assert!(cx.debug_bounds("reconnecting").is_some());
    assert!(cx.debug_bounds("reconnecting-reason").is_some());
    for selector in [
        "herdr-try-again",
        "install-herdr",
        "reconnect-now",
        "start-herdr",
    ] {
        assert!(
            cx.debug_bounds(selector).is_none(),
            "{selector} on a card with nothing to retry"
        );
    }
}

#[gpui::test]
fn the_card_buttons_keep_the_card_height_and_stay_inside_it(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, cx| {
        view.endpoints[0].never_connect();
        view.endpoints[0].lose_herdr_for_test("Herdr is not installed");
        cx.notify();
    });
    cx.run_until_parked();

    let card = cx.debug_bounds("herdr-missing").unwrap();
    let install = cx.debug_bounds("install-herdr").unwrap();
    let again = cx.debug_bounds("herdr-try-again").unwrap();
    assert!(install.size.height > px(0.), "{install:?}");
    assert_eq!(
        install.size.height, again.size.height,
        "one card sets one height for both"
    );
    for button in [install, again] {
        assert!(
            button.left() >= card.left() && button.right() <= card.right(),
            "{button:?} in {card:?}"
        );
    }
}
