//! The ambient picker over the Sidebar page: the row's control opens it, the
//! field filters the gallery it draws, and Escape closes it leaving the scene
//! as it was.
use super::*;
use spaceport_settings::Ambient;

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

#[gpui::test]
fn the_ambient_control_opens_the_gallery_which_filters_and_closes(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(2200.)));
    cx.update(|window, _| window.activate_window());
    view.update(cx, |view, cx| {
        view.section = Section::Sidebar;
        cx.notify();
    });
    draw(cx);
    assert!(
        cx.debug_bounds("settings-ambient-picker").is_none(),
        "the gallery opens closed"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.config.sidebar_style.ambient),
        Ambient::Off
    );
    let control = cx.debug_bounds("sidebar-ambient-control").unwrap().center();
    cx.simulate_click(control, Default::default());
    cx.run_until_parked();
    draw(cx);
    assert!(cx.debug_bounds("settings-ambient-picker").is_some());
    assert!(
        cx.debug_bounds("settings-ambient-tile-vigil").is_some(),
        "every style is a tile"
    );
    view.read_with(cx, |view, _| assert!(view.controls.ambient.open()));
    cx.update(|window, cx| {
        assert!(
            view.read(cx)
                .controls
                .ambient
                .search
                .read(cx)
                .focus
                .is_focused(window),
            "the gallery's field holds the keyboard"
        );
    });
    // The field narrows the gallery to the styles its query matches.
    view.update(cx, |view, cx| {
        view.controls
            .ambient
            .search
            .update(cx, |input, cx| input.set_text_at("vigil", 5, cx));
    });
    draw(cx);
    assert!(cx.debug_bounds("settings-ambient-tile-vigil").is_some());
    assert!(cx.debug_bounds("settings-ambient-tile-strata").is_none());
    // A tile sets the scene it names and closes the gallery.
    let tile = cx
        .debug_bounds("settings-ambient-tile-vigil")
        .unwrap()
        .center();
    cx.simulate_click(tile, Default::default());
    cx.run_until_parked();
    draw(cx);
    assert!(cx.debug_bounds("settings-ambient-picker").is_none());
    assert_eq!(
        view.read_with(cx, |view, _| view.config.sidebar_style.ambient),
        Ambient::Vigil
    );
    // Escape closes it, and the scene is the one it was.
    let control = cx.debug_bounds("sidebar-ambient-control").unwrap().center();
    cx.simulate_click(control, Default::default());
    cx.run_until_parked();
    draw(cx);
    assert!(cx.debug_bounds("settings-ambient-picker").is_some());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    draw(cx);
    assert!(cx.debug_bounds("settings-ambient-picker").is_none());
    assert_eq!(
        view.read_with(cx, |view, _| view.config.sidebar_style.ambient),
        Ambient::Vigil
    );
    // A row of keys steps the gallery, and Enter picks the tile it lands on.
    let control = cx.debug_bounds("sidebar-ambient-control").unwrap().center();
    cx.simulate_click(control, Default::default());
    cx.run_until_parked();
    draw(cx);
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    draw(cx);
    let row = spaceport_settings_window::pages::sidebar::ambient::columns(960.);
    let place = Ambient::ALL
        .iter()
        .position(|style| *style == Ambient::Vigil)
        .unwrap();
    assert!(cx.debug_bounds("settings-ambient-picker").is_none());
    assert_eq!(
        view.read_with(cx, |view, _| view.config.sidebar_style.ambient),
        Ambient::ALL[(place + row) % Ambient::ALL.len()],
        "the keys step the columns the gallery drew"
    );
}
