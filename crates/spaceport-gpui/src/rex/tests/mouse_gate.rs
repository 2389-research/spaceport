// ABOUTME: Keep the Herdr terminal's pointer box out of a frame a Rex surface fills.
// ABOUTME: Check a click over the Rex surface retargets no Herdr group or pane.
use super::*;
use crate::SpaceportWindow;
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use gpui::Modifiers;

#[gpui::test]
fn rex_surface_leaves_no_herdr_terminal_under_the_pointer(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor::default();
        monitor.publish(sample());
        cx.set_global(monitor);
        fixture_window(window, cx)
    });
    cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let pane = cx
        .debug_bounds("rex-pane-0")
        .unwrap_or_else(|| panic!("the Rex surface drew no pane"));
    // The terminal box with its hit tests, wheel and context menu is not part
    // of the frame the Rex surface fills, so none of them can take a press.
    assert!(
        cx.debug_bounds("terminal").is_none(),
        "the Herdr terminal is drawn under the Rex surface"
    );
    let group = view.read_with(cx, |view, _| view.active_group());
    cx.simulate_click(pane.center(), Modifiers::default());
    view.read_with(cx, |view, cx| {
        assert!(SpaceportWindow::rex_visible(cx));
        assert_eq!(view.active_group(), group, "the click retargeted a group");
        assert!(view.terminal_mouse.is_none(), "the press took a pane");
        assert!(view.selection.is_none(), "the press chose covered cells");
        assert!(view.control_hosts(cx).iter().all(|host| !host.selected));
    });
    // Herdr is the window's surface again, and its terminal box is back with
    // the pointer work it carries.
    cx.update(|window, cx| {
        cx.set_global(Monitor::alongside_herdr());
        view.update(cx, |_, cx| cx.notify());
        full_draw(window, cx).clear(cx);
    });
    assert!(!cx.update(|_, cx| SpaceportWindow::rex_visible(cx)));
    assert!(cx.debug_bounds("terminal").is_some());
}
