//! The sidebar's free region as the ambient gallery's click target: a click on
//! the gap opens the gallery, a row keeps its own click, and a panel with no
//! gap box — the scene off, the column collapsed, or the rows filling the
//! panel — offers no target and no pointer affordance.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::SpaceportWindow;
use crate::menu::Page;
use crate::sidebar::layout_tests::{fixture_window, full_draw, snapshot};
use crate::state::ConnectionStatus;
use gpui::{CursorStyle, Entity, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use spaceport_settings::Ambient;
use std::sync::Arc;

/// A window drawing `ambient` over `workspaces` workspaces, at `viewport`,
/// with its first drawn frames laid out.
fn window_with(
    ambient: Ambient,
    workspaces: usize,
    viewport: (f32, f32),
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (panel, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = ambient;
        view.live.snapshot = Some(Arc::new(snapshot(workspaces)));
        view.live.status = ConnectionStatus::Connected;
        view
    });
    cx.simulate_resize(size(px(viewport.0), px(viewport.1)));
    let (panel, cx) = (panel, cx);
    drawn(cx);
    (panel, cx)
}

/// A window with two rows, so the panel leaves a tall gap under them.
fn gap_window(
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    window_with(ambient, 2, (1000., 800.), cx)
}

/// Two full frames: the ambient layer draws against what the frame before
/// reported, so the first frame measures and the second boxes the gap.
fn drawn(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

/// The menu page the window has open, if any.
fn menu_page(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<Page> {
    panel.read_with(cx, |panel, _| panel.menu.page)
}

/// The cursor the gap offered the window on the last painted frame.
fn gap_cursor(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<CursorStyle> {
    panel.read_with(cx, |panel, cx| panel.ambient_view.read(cx).gap_cursor())
}

/// A click on the empty gap opens the ambient gallery beside the sidebar.
#[gpui::test]
fn a_click_on_the_gap_opens_the_ambient_gallery(cx: &mut TestAppContext) {
    let (panel, cx) = gap_window(Ambient::Lock, cx);
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the study draws in the gap");
    cx.simulate_click(gap.center(), Modifiers::default());
    drawn(cx);
    assert_eq!(menu_page(&panel, cx), Some(Page::AmbientStyle));
    panel.read_with(cx, |panel, _| {
        assert_eq!(panel.pending_navigation, None, "the gap opened a row");
    });
    assert!(
        cx.debug_bounds("sidebar-ambient-popover").is_some(),
        "the gallery opens beside the sidebar"
    );
}

/// A workspace row still selects itself on its own click and opens nothing.
#[gpui::test]
fn a_click_on_a_row_selects_it_and_opens_nothing(cx: &mut TestAppContext) {
    let (panel, cx) = gap_window(Ambient::Lock, cx);
    let row = cx
        .debug_bounds("row-herdr")
        .expect("the fixture's first workspace row is drawn")
        .center();
    cx.simulate_click(row, Modifiers::default());
    drawn(cx);
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Workspace("w0".into())),
            "the row took the click the gap could have taken"
        );
    });
    assert_eq!(menu_page(&panel, cx), None, "a row opened the gallery");
}

/// A drag from the gap is not a click on it: the press wandered and opens
/// nothing.
#[gpui::test]
fn a_drag_from_the_gap_opens_nothing(cx: &mut TestAppContext) {
    let (panel, cx) = gap_window(Ambient::Lock, cx);
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the study draws in the gap");
    let at = gap.center();
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(
        at + point(px(40.), px(40.)),
        gpui::MouseButton::Left,
        Modifiers::default(),
    );
    drawn(cx);
    assert_eq!(menu_page(&panel, cx), None, "a drag opened the gallery");
}

/// With the scene off nothing owns the gap, and a click where the gap would
/// have been opens nothing.
#[gpui::test]
fn a_gap_click_is_inert_with_the_scene_off(cx: &mut TestAppContext) {
    let (_, cx) = gap_window(Ambient::Lock, cx);
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the study draws in the gap");
    let (panel, cx) = gap_window(Ambient::Off, cx);
    assert!(
        cx.debug_bounds("sidebar-ambient-view").is_none(),
        "off mounts no scene"
    );
    assert!(
        cx.debug_bounds("sidebar-ambient-gap").is_none(),
        "off boxes no gap"
    );
    cx.simulate_click(gap.center(), Modifiers::default());
    drawn(cx);
    assert_eq!(menu_page(&panel, cx), None, "off opened the gallery");
}

/// Rows that fill the panel leave no gap box, so there is nothing to click:
/// the gap offers no pointer and a click opens nothing.
#[gpui::test]
fn a_gap_click_is_inert_when_the_rows_fill_the_panel(cx: &mut TestAppContext) {
    let (panel, cx) = window_with(Ambient::Lock, 40, (1000., 320.), cx);
    assert!(
        cx.debug_bounds("sidebar-ambient-gap").is_none(),
        "the rows left a gap to click"
    );
    let row = cx
        .debug_bounds("sidebar")
        .expect("the sidebar is drawn")
        .center();
    cx.simulate_mouse_move(row, None, Modifiers::default());
    drawn(cx);
    assert_eq!(
        gap_cursor(&panel, cx),
        None,
        "a full panel offered the gap's pointer"
    );
    cx.simulate_click(row, Modifiers::default());
    drawn(cx);
    assert_eq!(
        menu_page(&panel, cx),
        None,
        "a full panel's click opened the gallery"
    );
}

/// A collapsed column draws a rail, not the rows panel, so no scene or gap is
/// mounted and a click opens nothing.
#[gpui::test]
fn a_gap_click_is_inert_when_the_sidebar_is_a_rail(cx: &mut TestAppContext) {
    let (_, cx) = gap_window(Ambient::Lock, cx);
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the study draws in the gap");
    let (panel, cx) = gap_window(Ambient::Lock, cx);
    panel.update(cx, |panel, cx| {
        panel.sidebar_visible = false;
        cx.notify();
    });
    drawn(cx);
    assert!(cx.debug_bounds("rail-spaces").is_some(), "the rail draws");
    assert!(
        cx.debug_bounds("sidebar-ambient-view").is_none(),
        "the rail mounts no scene"
    );
    cx.simulate_click(gap.center(), Modifiers::default());
    drawn(cx);
    assert_eq!(
        menu_page(&panel, cx),
        None,
        "the rail's click opened the gallery"
    );
}

/// A hidden sidebar has no column either, so the gap click opens nothing.
#[gpui::test]
fn a_gap_click_is_inert_when_the_sidebar_is_hidden(cx: &mut TestAppContext) {
    let (_, cx) = gap_window(Ambient::Lock, cx);
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the study draws in the gap");
    let (panel, cx) = gap_window(Ambient::Lock, cx);
    panel.update(cx, |panel, cx| {
        panel.settings.shared = Some(
            crate::herdr_settings::Settings::parse_text(
                "[ui]\nsidebar_collapsed_mode = 'hidden'\n",
            )
            .expect("the shared settings"),
        );
        panel.sidebar_visible = false;
        cx.notify();
    });
    drawn(cx);
    assert!(
        cx.debug_bounds("sidebar").is_none(),
        "the hidden column is gone"
    );
    assert!(
        cx.debug_bounds("sidebar-ambient-view").is_none(),
        "a hidden column mounts no scene"
    );
    cx.simulate_click(gap.center(), Modifiers::default());
    drawn(cx);
    assert_eq!(
        menu_page(&panel, cx),
        None,
        "a hidden sidebar's click opened the gallery"
    );
}

/// The pointer affordance is the pointing hand over the clickable gap and
/// nowhere else: a row keeps the arrow, the scene off offers none, and a
/// panel with no gap box offers none.
#[gpui::test]
fn the_pointer_affordance_shows_only_over_the_clickable_gap(cx: &mut TestAppContext) {
    let (panel, cx) = gap_window(Ambient::Lock, cx);
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the study draws in the gap");
    let row = cx
        .debug_bounds("row-herdr")
        .expect("the fixture's first workspace row is drawn")
        .center();
    assert_eq!(
        gap_cursor(&panel, cx),
        None,
        "the gap offered a pointer with no pointer on it"
    );
    cx.simulate_mouse_move(gap.center(), None, Modifiers::default());
    drawn(cx);
    assert_eq!(
        gap_cursor(&panel, cx),
        Some(CursorStyle::PointingHand),
        "the clickable gap offers the pointing hand"
    );
    cx.simulate_mouse_move(row, None, Modifiers::default());
    drawn(cx);
    assert_eq!(
        gap_cursor(&panel, cx),
        None,
        "a row offered the gap's pointing hand"
    );

    let (off, cx) = gap_window(Ambient::Off, cx);
    cx.simulate_mouse_move(gap.center(), None, Modifiers::default());
    drawn(cx);
    assert_eq!(
        gap_cursor(&off, cx),
        None,
        "the scene off offered a pointer"
    );
}

/// The gap target adds no accessibility node for any style, with the pointer
/// resting on the gap it watches.
#[gpui::test]
fn the_gap_target_adds_no_accessibility_nodes(cx: &mut TestAppContext) {
    let mut off = None;
    for style in Ambient::ALL.iter().copied() {
        let (_, cx) = window_with(style, 2, (1000., 800.), cx);
        if let Some(gap) = cx.debug_bounds("sidebar-ambient-gap") {
            cx.simulate_mouse_move(gap.center(), None, Modifiers::default());
        }
        cx.simulate_accessibility_activation();
        drawn(cx);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap_or_else(|| panic!("accessibility was not activated"));
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
        let nodes = tree["nodes"].as_object().expect("nodes").len();
        if style == Ambient::Off {
            off = Some(nodes);
        } else {
            assert_eq!(
                Some(nodes),
                off,
                "{style:?} added accessibility nodes through the gap target"
            );
        }
    }
}
