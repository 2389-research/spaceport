//! The Settings text follows the UI size its config sets: the pages hand the
//! kit the window's size, and a row drawn from it grows with that size.
use super::*;

#[gpui::test]
fn the_settings_text_follows_the_ui_size(cx: &mut TestAppContext) {
    let main = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let weak = cx.update(|cx| main.update(cx, |_, _, cx| cx.weak_entity()).unwrap());
    let (view, cx) = cx.add_window_view(|_, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.section = Section::General;
        view
    });
    let title = |cx: &mut VisualTestContext| {
        cx.debug_bounds("general-app-icon-title")
            .map_or(0., |bounds| f32::from(bounds.size.height))
    };
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let default = title(cx);
    assert!(default > 0., "the App Icon row draws its title");

    view.update(cx, |view, cx| {
        // The config a window set to a 20 px UI font loads.
        view.config.ui.size = 20.;
        cx.notify();
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let larger = title(cx);
    assert!(
        larger > default * 1.5,
        "the row title draws at {larger} px, from {default} px"
    );
}
