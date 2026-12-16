//! Region cycling reaches the sidebar whether it is expanded or collapsed to
//! the compact rail.
use crate::{
    SpaceportWindow,
    sidebar::{
        SidebarMode,
        layout_tests::{fixture_window, full_draw, run_frames},
    },
    window::chrome_focus::Region,
};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};

fn collapsed_rail(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(700.)));
    cx.update(|window, _| window.activate_window());
    view.update(cx, |view, _| view.sidebar_visible = false);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    (view, cx)
}

#[gpui::test]
fn the_collapsed_rail_is_a_region_between_the_title_bar_and_the_terminal(cx: &mut TestAppContext) {
    let (view, cx) = collapsed_rail(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.regions(),
            [Region::TitleBar, Region::Sidebar, Region::StatusBar]
        );
        assert_eq!(view.sidebar_mode(), SidebarMode::Rail);
    });
}

#[gpui::test]
fn cycling_into_the_rail_focuses_a_control_of_it(cx: &mut TestAppContext) {
    let (view, cx) = collapsed_rail(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.chrome_region = None;
            view.cycle_region(true, window, cx);
            assert_eq!(view.chrome_region, Some(Region::TitleBar));
            view.cycle_region(true, window, cx);
            assert_eq!(view.chrome_region, Some(Region::Sidebar));
        });
    });
    // Entering a region focuses its first control two frames later.
    run_frames(cx, 4, std::time::Duration::from_millis(16));
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_some(),
        "nothing in the rail took focus"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.chrome_region, Some(Region::Sidebar))
    });
}
