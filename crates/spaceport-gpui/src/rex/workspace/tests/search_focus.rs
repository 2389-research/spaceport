// ABOUTME: Keep a late New Workspace reply out of the sidebar's search field.
// ABOUTME: Open the new terminal only while the selection and keyboard stand still.
use super::*;
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use gpui::{Entity, px, size};

fn search_window(window: &mut Window, cx: &mut Context<SpaceportWindow>) -> SpaceportWindow {
    rex_device().register(cx);
    cx.set_global(RexDevices::default());
    fixture_window(window, cx)
}

/// Reserves a request the way the shortcut does, with the keyboard where it is.
fn request(cx: &mut gpui::VisualTestContext) -> Request {
    cx.update(|window, cx| {
        let focus = window.focused(cx);
        let Some(request) =
            Monitor::current_mut(cx).reserve_workspace(crate::rex::tests::surface(), focus)
        else {
            panic!("no request")
        };
        request
    })
}

/// The reply's own arrival, whether or not its terminal is listed yet.
fn finish(
    cx: &mut gpui::VisualTestContext,
    view: &Entity<SpaceportWindow>,
    request: &Request,
    result: &Result<Applied, Receipt>,
) -> bool {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.finish_rex_workspace(
                request.device.as_deref(),
                &request.ticket,
                &request.origin,
                result,
                false,
                window,
                cx,
            )
        })
    })
}

fn publish(cx: &mut gpui::VisualTestContext) {
    cx.update(|_, cx| Monitor::current_mut(cx).publish(workspace_sample()));
}

/// Puts the keyboard in the sidebar search and types, drawing the field so its
/// own key handling is live, as it is for a user who clicked it.
fn open_search(cx: &mut gpui::VisualTestContext, view: &Entity<SpaceportWindow>, text: &str) {
    cx.update(|window, cx| {
        let focus = view.read(cx).sidebar_search.focus(cx);
        window.focus(&focus, cx);
        full_draw(window, cx).clear(cx);
    });
    cx.simulate_input(text);
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

fn search_focus(cx: &mut gpui::VisualTestContext, view: &Entity<SpaceportWindow>) -> FocusHandle {
    view.read_with(cx, |view, cx| view.sidebar_search.focus(cx))
}

/// Types through both arrivals in sidebar search and keeps Enter there. The
/// receipt and the independent roster arrive in either order, `roster_first`
/// choosing which.
fn assert_search_kept(cx: &mut gpui::TestAppContext, roster_first: bool) {
    let (view, cx) = cx.add_window_view(search_window);
    cx.simulate_resize(size(px(800.), px(600.)));
    let request = request(cx);
    open_search(cx, &view, "orchard");
    assert!(cx.debug_bounds("sidebar-search-clear").is_some());
    if roster_first {
        publish(cx);
    }
    let result = Ok(Applied::Created(("t".into(), "d".into())));
    let first = finish(cx, &view, &request, &result);
    cx.simulate_input("s");
    if roster_first {
        assert!(first, "the listed terminal needed no wait");
    } else {
        // Nothing keeps polling for a keyboard the search field already took.
        assert!(first, "the receipt waited for a keyboard it had lost");
        publish(cx);
        assert!(
            finish(cx, &view, &request, &result),
            "the roster arrived late"
        );
    }
    let search = search_focus(cx, &view);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.update(|window, _| assert!(search.is_focused(window), "the reply took the keyboard"));
    assert!(
        cx.debug_bounds("sidebar-search-clear").is_some(),
        "the query survives the reply"
    );
    view.read_with(cx, |view, cx| {
        assert!(Monitor::current(cx).operation().ticket().is_none());
        assert!(view.rex_pane_key(cx).is_none(), "the reply opened a shell");
        assert!(view.pending_navigation.is_none());
    });
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.update(|window, _| assert!(search.is_focused(window), "enter left the field"));
    assert!(
        cx.debug_bounds("sidebar-search-clear").is_some(),
        "enter emptied the query"
    );
    view.read_with(cx, |view, cx| {
        assert!(view.rex_pane_key(cx).is_none(), "enter reached a shell");
        assert!(view.pending_navigation.is_none());
    });
}

#[gpui::test]
fn the_roster_that_arrives_before_its_receipt_leaves_the_search_alone(
    cx: &mut gpui::TestAppContext,
) {
    assert_search_kept(cx, true);
}

#[gpui::test]
fn the_receipt_that_arrives_before_its_roster_leaves_the_search_alone(
    cx: &mut gpui::TestAppContext,
) {
    assert_search_kept(cx, false);
}

#[gpui::test]
fn a_vanished_session_keeps_the_confirmed_workspace_in_the_list(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(search_window);
    cx.update(|_, cx| {
        let monitor = Monitor::current_mut(cx);
        monitor.publish(workspace_sample());
        assert!(monitor.select(&("s".into(), "a".into()), crate::rex::tests::surface()));
    });
    let request = request(cx);
    let mut after = workspace_sample();
    after.rows.retain(|row| row.key.0.as_ref() != "s");
    after.spaces.retain(|space| space.id.as_ref() != "s");
    cx.update(|_, cx| Monitor::current_mut(cx).publish(after));
    let result = Ok(Applied::Created(("t".into(), "d".into())));
    assert!(finish(cx, &view, &request, &result));
    view.read_with(cx, |view, cx| {
        assert!(Monitor::current(cx).operation().ticket().is_none());
        assert!(view.rex_space_id(cx).is_none(), "opened a shell instead");
        assert!(
            Monitor::current(cx)
                .observation
                .as_ref()
                .is_some_and(|o| o.spaces.iter().any(|space| space.id.as_ref() == "t")),
            "the confirmed workspace left the list"
        );
    });
}

/// Opens the new terminal once while nothing has moved, with the receipt and
/// the roster arriving in either order.
fn assert_opened_once(cx: &mut gpui::TestAppContext, roster_first: bool) {
    let (view, cx) = cx.add_window_view(search_window);
    let request = request(cx);
    if roster_first {
        publish(cx);
    }
    let result = Ok(Applied::Created(("t".into(), "d".into())));
    assert_eq!(finish(cx, &view, &request, &result), roster_first);
    if !roster_first {
        publish(cx);
        assert!(finish(cx, &view, &request, &result), "the roster arrived");
    }
    view.read_with(cx, |view, cx| {
        assert_eq!(view.rex_space_id(cx), Some("t"));
        assert!(Monitor::current(cx).operation().ticket().is_none());
    });
    // The request is spent: it opens nothing again, even after a move.
    let surface = view.read_with(cx, |view, _| view.window_id);
    cx.update(|_, cx| assert!(Monitor::current_mut(cx).select(&("s".into(), "a".into()), surface)));
    assert!(finish(cx, &view, &request, &result), "spent request");
    view.read_with(cx, |view, cx| assert_eq!(view.rex_space_id(cx), Some("s")));
}

#[gpui::test]
fn a_roster_that_arrives_before_its_receipt_opens_the_new_terminal_once(
    cx: &mut gpui::TestAppContext,
) {
    assert_opened_once(cx, true);
}

#[gpui::test]
fn a_receipt_that_arrives_before_its_roster_opens_the_new_terminal_once(
    cx: &mut gpui::TestAppContext,
) {
    assert_opened_once(cx, false);
}

#[gpui::test]
fn the_shortcut_never_moves_the_keyboard_out_of_search(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        crate::bind_keys(cx);
        search_window(window, cx)
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    open_search(cx, &view, "orchard");
    let search = search_focus(cx, &view);
    let shortcut = view.read_with(cx, |host, _| {
        host.keymap().primary(Command::Workspace).to_owned()
    });
    cx.simulate_keystrokes(&shortcut);
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.update(|window, _| assert!(search.is_focused(window)));
    assert!(cx.debug_bounds("sidebar-search-clear").is_some());
    view.read_with(cx, |view, cx| {
        let Some((flash, _)) = view.flash_shown() else {
            panic!("the shortcut never asked for a workspace")
        };
        assert_eq!(flash.text.as_ref(), fl!("sidebar-rex-workspace-reconnect"));
        assert!(Monitor::current(cx).operation().ticket().is_none());
        assert!(view.rex_pane_key(cx).is_none());
        assert!(view.menu.page.is_none());
    });
}
