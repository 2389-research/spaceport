//! General > Startup offers **Launch at login** on macOS too, where the app's
//! login item lives in System Settings > General > Login Items.

use super::*;

#[gpui::test]
fn the_general_page_draws_launch_at_login(cx: &mut TestAppContext) {
    let main = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let weak = cx.update(|cx| main.update(cx, |_, _, cx| cx.weak_entity()).unwrap());
    let (_view, cx) = cx.add_window_view(|_, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.section = Section::General;
        view
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(
        cx.debug_bounds("general-launch-at-login-toggle").is_some(),
        "the launch at login switch is missing from General"
    );
}
