// ABOUTME: Keep one device's Rex surface in the one window that draws it.
// ABOUTME: Move that window, and give the device back when its window closes.
use super::*;
use crate::rex::tests::spaces::{rex_device, workspace_sample};
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use crate::window::SpaceportWindow;
use gpui::{Context, Entity, TestAppContext};

/// A window on a live Rex device with two workspaces, drawn by whichever
/// window claims it first.
fn rex_window(window: &mut gpui::Window, cx: &mut Context<SpaceportWindow>) -> SpaceportWindow {
    let mut monitor = rex_device();
    monitor.publish(workspace_sample());
    cx.set_global(monitor);
    cx.set_global(crate::menu::devices::RexDevices::default());
    fixture_window(window, cx)
}

fn shows_rex(view: &Entity<SpaceportWindow>, cx: &mut gpui::VisualTestContext) -> bool {
    view.read_with(cx, |view, cx| view.rex_visible(cx))
}

fn resize(cx: &mut gpui::VisualTestContext) {
    cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
}

#[gpui::test]
fn a_second_window_draws_no_part_of_the_surface_the_first_one_holds(cx: &mut TestAppContext) {
    let (owner, cx) = cx.add_window_view(rex_window);
    resize(cx);
    assert!(shows_rex(&owner, cx));
    // The second window lists the same device and its workspaces, and draws
    // none of them: the surface, its panes and its keys stay in the first.
    let (other, cx) = cx.add_window_view(fixture_window);
    resize(cx);
    assert!(!shows_rex(&other, cx));
    other.read_with(cx, |view, cx| {
        assert_eq!(view.rex_space_id(cx), None);
        assert_eq!(view.rex_pane_key(cx), None);
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("-fixture"));
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("rex-pane-0").is_none());
    assert!(cx.debug_bounds("rex-row-0").is_some());
}

#[gpui::test]
fn picking_the_device_in_another_window_moves_the_surface_to_it(cx: &mut TestAppContext) {
    let (owner, cx) = cx.add_window_view(rex_window);
    let (other, cx) = cx.add_window_view(fixture_window);
    resize(cx);
    assert!(shows_rex(&owner, cx) && !shows_rex(&other, cx));
    let moved = other.update_in(cx, |view, window, cx| {
        view.select_rex_device_space(Some("-fixture"), "s", window, cx)
    });
    assert!(moved, "the second window could not open the device");
    assert!(!shows_rex(&owner, cx), "the first window kept the surface");
    assert!(shows_rex(&other, cx));
    other.read_with(cx, |view, cx| assert_eq!(view.rex_space_id(cx), Some("s")));
    owner.read_with(cx, |view, cx| {
        assert_eq!(view.rex_space_id(cx), None);
        assert_eq!(view.rex_pane_key(cx), None);
    });
}

#[gpui::test]
fn a_closed_window_gives_the_device_back_and_keeps_its_sessions(cx: &mut TestAppContext) {
    let (owner, cx) = cx.add_window_view(rex_window);
    // A second window keeps the app alive while this one closes.
    let (other, cx) = cx.add_window_view(fixture_window);
    resize(cx);
    assert!(shows_rex(&owner, cx) && !shows_rex(&other, cx));
    owner.update_in(cx, |_, window, _| window.remove_window());
    cx.run_until_parked();
    assert!(!shows_rex(&other, cx));
    cx.update(|_, cx| {
        let monitor = cx.global::<Monitor>();
        assert!(
            monitor.surface.is_none(),
            "the closed window still holds the surface"
        );
        assert!(monitor.observation.is_some(), "the roster went with it");
        assert_eq!(monitor.health, Health::Live);
        assert!(
            Monitor::find(Some("-fixture"), cx).is_some(),
            "the device left with the window"
        );
    });
    // The window that opens with nobody holding the device draws it again.
    let (reopened, cx) = cx.add_window_view(fixture_window);
    assert!(shows_rex(&reopened, cx));
}

/// A device no window draws types nothing and samples nothing for it, and a
/// window taking it back asks for both again.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn a_device_no_window_draws_types_and_samples_nothing(cx: &mut TestAppContext) {
    let (owner, cx) = cx.add_window_view(rex_window);
    let (other, cx) = cx.add_window_view(fixture_window);
    resize(cx);
    let key: Key = ("s".into(), "a".into());
    assert!(
        owner.update_in(cx, |view, window, cx| view.select_rex_device_pane(
            Some("-fixture"),
            &key,
            window,
            cx
        ))
    );
    cx.update(|_, cx| assert!(cx.global::<Monitor>().screen_target().is_some()));
    owner.update_in(cx, |_, window, _| window.remove_window());
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert!(cx.global::<Monitor>().screen_target().is_none());
        assert!(cx.global::<Monitor>().input_view().is_none());
        assert!(cx.global::<Monitor>().parked.is_empty());
    });
    assert!(!shows_rex(&other, cx));
    assert!(
        other.update_in(cx, |view, window, cx| view.select_rex_device_pane(
            Some("-fixture"),
            &key,
            window,
            cx
        )),
        "the device did not come back to a window that picked it up"
    );
    cx.update(|_, cx| assert!(cx.global::<Monitor>().screen_target().is_some()));
}
