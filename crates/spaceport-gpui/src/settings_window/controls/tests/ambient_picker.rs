//! The ambient picker over the Sidebar page: the row's control opens it, the
//! field filters the gallery it draws, and Escape closes it leaving the scene
//! as it was.
use super::*;
use gpui::{Modifiers, MouseButton, point, px, size};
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
    let row = spaceport_settings_window::pages::sidebar::ambient::columns(
        960.,
        crate::panel_resize::SETTINGS_NAVIGATION.width(960.),
    );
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

/// The bounds of `style`'s tile, found by the selector the gallery names it.
fn tile_bounds(cx: &mut VisualTestContext, style: Ambient) -> Bounds<Pixels> {
    cx.debug_bounds(Box::leak(
        format!("settings-ambient-tile-{}", style.as_str()).into_boxed_str(),
    ))
    .unwrap()
}

/// How many tiles the gallery drew on its longest row, which the arrow keys
/// step a row at a time.
fn drawn_row(cx: &mut VisualTestContext) -> usize {
    let mut rows: Vec<(Pixels, usize)> = Vec::new();
    for style in Ambient::ALL {
        let top = tile_bounds(cx, *style).top();
        match rows
            .iter_mut()
            .find(|(drawn, _)| (*drawn - top).abs() <= px(1.))
        {
            Some((_, count)) => *count += 1,
            None => rows.push((top, 1)),
        }
    }
    rows.into_iter().map(|(_, count)| count).max().unwrap_or(0)
}

/// A nav rail dragged wider leaves the grid fewer tiles on a row, and the keys
/// step the row the grid drew rather than the one it drew before the drag.
#[gpui::test]
fn a_dragged_rail_steps_the_row_the_grid_drew(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(2200.)));
    cx.update(|window, _| window.activate_window());
    view.update(cx, |view, cx| {
        view.section = Section::Sidebar;
        cx.notify();
    });
    draw(cx);
    let edge = cx
        .debug_bounds("settings-navigation-resize")
        .unwrap()
        .center();
    cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(
        point(edge.x + px(40.), edge.y),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_move(
        point(px(300.), edge.y),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        point(px(300.), edge.y),
        MouseButton::Left,
        Modifiers::default(),
    );
    draw(cx);
    let width = view.read_with(cx, |view, _| view.navigation_width.width(0.));
    assert!((width - 300.).abs() <= 1., "{width}");
    let control = cx.debug_bounds("sidebar-ambient-control").unwrap().center();
    cx.simulate_click(control, Default::default());
    cx.run_until_parked();
    draw(cx);
    let panel = cx.debug_bounds("settings-ambient-picker").unwrap();
    assert!(
        panel.left() >= px(300.),
        "{panel:?} starts beside the dragged rail"
    );
    let step = drawn_row(cx);
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    draw(cx);
    let selected = view.read_with(cx, |view, _| {
        view.controls
            .ambient
            .picker
            .as_ref()
            .map(|picker| picker.selected())
    });
    assert_eq!(
        selected,
        Some(step),
        "the keys step the {step} tiles the grid drew on a row"
    );
}
