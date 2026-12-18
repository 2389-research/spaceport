//! The optional ambient scene behind the sidebar rows: absent when off, drawn
//! across the whole panel when on, bright enough to read without covering the
//! rows, invisible to the screen reader and the pointer, and asking for frames
//! only while motion is allowed.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::SpaceportWindow;
use crate::sidebar::SidebarView;
use crate::sidebar::layout_tests::{fixture_window, full_draw, run_frames};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use spaceport_settings::{Ambient, Theme};
use spaceport_sidebar::ambient::{
    FAINT_CEILING, FLOOR, Ink, marks,
    study::{self, Scene, Study},
};
use spaceport_widgets::direction::Direction;
use std::time::Duration;

/// The three scenes the sidebar has always drawn, which fill the whole panel
/// with their own quads. The studies are laid out in the gap the rows leave
/// instead, and are checked as such below and in
/// `spaceport_sidebar::ambient::study`.
const SCENES: [Ambient; 3] = [Ambient::Starfield, Ambient::Warp, Ambient::Orbit];

/// The bands the panel is cut into to check a scene covers all of it.
const BANDS: usize = 8;
/// What `t` the scene is read at: the loop's start, its quarters, and a point
/// inside the shooting star's flight.
const INTO: [f32; 4] = [0., 3., 6., 9.];

/// A window whose sidebar draws `ambient`, resized to a comfortable panel.
fn window_with(
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SidebarView>, &mut VisualTestContext) {
    let (_, sidebar, cx) = window_and_sidebar(ambient, cx);
    (sidebar, cx)
}

/// The same window with what both of its views have drawn, for the frames a
/// test runs.
fn window_and_panel(
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (panel, _, cx) = window_and_sidebar(ambient, cx);
    (panel, cx)
}

/// The same window, with the panel that holds the sidebar so a test can read
/// what it measured.
fn window_and_sidebar(
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (
    Entity<SpaceportWindow>,
    Entity<SidebarView>,
    &mut VisualTestContext,
) {
    let (panel, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = ambient;
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    let sidebar = cx.update(|_, cx| panel.read(cx).sidebar_view.clone());
    (panel, sidebar, cx)
}

#[gpui::test]
fn the_scene_fills_the_panel_only_when_a_style_is_on(cx: &mut TestAppContext) {
    let rows_off = {
        let (_, cx) = window_with(Ambient::Off, cx);
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        assert!(
            cx.debug_bounds("sidebar-ambient").is_none(),
            "off draws no scene"
        );
        cx.debug_bounds("spaces-scroll")
    };
    assert!(rows_off.is_some(), "the fixture lists workspaces");
    for style in Ambient::ALL
        .iter()
        .copied()
        .filter(|style| *style != Ambient::Off)
    {
        let (_, cx) = window_with(style, cx);
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
        let scene = cx
            .debug_bounds("sidebar-ambient")
            .unwrap_or_else(|| panic!("{style:?} draws no scene"));
        assert_eq!(scene.top(), sidebar.top(), "{style:?}");
        assert_eq!(scene.size.height, sidebar.size.height, "{style:?}");
        assert!(
            scene.left() >= sidebar.left() && scene.right() <= sidebar.right(),
            "{style:?}: {scene:?} outside {sidebar:?}"
        );
        assert!(
            scene.size.width >= sidebar.size.width - px(1.),
            "{style:?}: {scene:?} narrower than the panel"
        );
        assert_eq!(
            cx.debug_bounds("spaces-scroll"),
            rows_off,
            "{style:?} moved the rows"
        );
    }
}

/// A scene buys a canvas a tick, not every row: its frames redraw the scene's
/// own view and leave the cached sidebar's render count where it was, which is
/// what keeps a large workspace list from being rebuilt sixty times a second.
#[gpui::test]
fn a_scene_frame_repaints_the_scene_and_not_the_sidebar_rows(cx: &mut TestAppContext) {
    for reduced in [false, true] {
        cx.update(|cx| cx.set_reduce_motion(reduced));
        for style in [Ambient::Off, Ambient::Warp] {
            let (panel, cx) = window_and_panel(style, cx);
            cx.update(|window, cx| full_draw(window, cx).clear(cx));
            let (rows, scene) = counts(&panel, cx);
            run_frames(cx, 4, Duration::from_millis(150));
            let (rows_after, scene_after) = counts(&panel, cx);
            assert_eq!(
                rows_after, rows,
                "{style:?} redrew the rows at reduced={reduced}: {rows} -> {rows_after}"
            );
            // Whatever else, a frame of the scene never becomes a frame of the
            // rows: the budget holds for as long as the loop runs.
            run_frames(cx, 3, Duration::from_millis(150));
            let (rows_later, scene_later) = counts(&panel, cx);
            assert_eq!(rows_later, rows, "{style:?} redrew the rows later on");
            if style != Ambient::Off && !reduced {
                assert!(
                    scene_after > scene,
                    "{style:?} did not repaint: {scene} -> {scene_after}"
                );
                assert!(
                    scene_later > scene_after,
                    "{style:?} stopped repainting: {scene_after} -> {scene_later}"
                );
            } else {
                // A still scene draws the frame the rows laid out, and no
                // other: it settles rather than holding the loop open.
                assert!(
                    scene_after <= scene + 1,
                    "{style:?} drew {scene} -> {scene_after} with nothing moving"
                );
                assert_eq!(
                    scene_later, scene_after,
                    "{style:?} kept drawing at reduced={reduced}"
                );
            }
        }
    }
}

/// The scene takes the frame the rows lay out. Rows that move without resizing
/// the panel — a collapsed list, a scrolled one — redraw neither of the two
/// cached views on their own, so the scene draws again only because the rows
/// told it to, which is what keeps a study in the gap the rows now leave.
#[gpui::test]
fn the_scene_draws_again_when_the_rows_move_without_motion(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (panel, cx) = window_and_panel(Ambient::Lock, cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    let (rows, scene) = counts(&panel, cx);
    // Nothing resizes the panel: only the rows the spaces section lists do.
    panel.update(cx, |panel, cx| {
        panel.sidebar_workspaces_expanded = false;
        cx.notify();
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    let (rows_after, scene_after) = counts(&panel, cx);
    assert!(rows_after > rows, "the rows did not lay out again");
    assert!(
        scene_after > scene,
        "the scene kept the gap the old rows left: {scene} -> {scene_after}"
    );
}

/// What the sidebar's view and the scene's view have drawn so far.
fn counts(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> (usize, usize) {
    panel.read_with(cx, |panel, cx| {
        (
            panel.sidebar_view.read(cx).renders,
            panel.ambient_view.read(cx).renders,
        )
    })
}

#[gpui::test]
fn the_scene_fills_the_panel_past_the_rows_and_reads_above_the_old_wash(cx: &mut TestAppContext) {
    let ink = Ink::of(&Theme::default());
    for style in SCENES {
        let (_, cx) = window_with(style, cx);
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
        let rows = cx
            .debug_bounds("spaces-scroll")
            .expect("the fixture lists workspaces");
        let (width, height) = (
            f32::from(sidebar.size.width),
            f32::from(sidebar.size.height),
        );
        let rows_foot = f32::from(rows.bottom() - sidebar.top());
        for into in INTO {
            let frame = marks(style, width, height, into, &ink);
            // The scene's own shapes, not just the glow under them, reach every
            // band of the panel.
            let shown = frame
                .iter()
                .filter(|mark| mark.alpha > FLOOR + 0.02)
                .collect::<Vec<_>>();
            let band = height / BANDS as f32;
            for index in 0..BANDS {
                let (top, foot) = (index as f32 * band, (index + 1) as f32 * band);
                assert!(
                    shown
                        .iter()
                        .any(|mark| mark.y < foot && mark.y + mark.h > top),
                    "{style:?} left {top}..{foot} of {height} bare at {into}"
                );
            }
            let foot = shown.iter().map(|mark| mark.y + mark.h).fold(0., f32::max);
            assert!(
                foot >= height - 2.,
                "{style:?} stopped at {foot} of {height}"
            );
            assert!(
                frame.iter().any(|mark| mark.y > rows_foot),
                "{style:?} left the space under the rows bare"
            );
            let brightest = frame.iter().map(|mark| mark.alpha).fold(0., f32::max);
            assert!(
                brightest > FAINT_CEILING + 0.14,
                "{style:?} reads no brighter than the old wash: {brightest}"
            );
        }
    }
}

/// The bar's icons and its Workspaces title are the column's own surface: the
/// scene lies behind the panel they leave, neither under them nor wider than
/// it.
#[gpui::test]
fn the_scene_lies_behind_the_panel_beside_the_activity_bar(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = Ambient::Warp;
        view.config.sidebar_style.activity_bar = true;
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let bar = cx.debug_bounds("activity-bar").expect("the bar leads");
    let title = cx
        .debug_bounds("activity-title")
        .expect("the panel is titled");
    let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
    let scene = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    assert_eq!(scene.left(), bar.right(), "the scene lies over the bar");
    assert_eq!(
        scene.top(),
        title.bottom(),
        "the scene lies under the title"
    );
    assert_eq!(
        scene.left(),
        sidebar.left(),
        "the scene starts at the panel"
    );
    assert_eq!(scene.size.width, sidebar.size.width);
    assert_eq!(scene.size.height, sidebar.size.height);
}

/// The bar leads from the panel's start, so a right-to-left layout keeps the
/// scene past it on the panel's other side rather than under it.
#[gpui::test]
fn the_scene_lies_beside_the_activity_bar_right_to_left(cx: &mut TestAppContext) {
    let previous = crate::direction::current();
    crate::direction::set(Direction::Rtl);
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = Ambient::Warp;
        view.config.sidebar_style.activity_bar = true;
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let bar = cx.debug_bounds("activity-bar").expect("the bar leads");
    let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
    let scene = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    crate::direction::set(previous);
    assert_eq!(
        scene.right(),
        bar.left(),
        "the scene ends where the bar starts"
    );
    assert_eq!(
        scene.right(),
        sidebar.right(),
        "the scene ends at the panel"
    );
    assert_eq!(scene.size.width, sidebar.size.width);
    assert_eq!(scene.size.height, sidebar.size.height);
}

#[gpui::test]
fn the_ambient_scene_adds_no_accessibility_nodes(cx: &mut TestAppContext) {
    let mut off = None;
    for style in Ambient::ALL.iter().copied() {
        let (_, cx) = window_with(style, cx);
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap_or_else(|| panic!("accessibility was not activated"));
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
        let nodes = tree["nodes"].as_object().expect("nodes").len();
        if style == Ambient::Off {
            off = Some(nodes);
        } else {
            assert_eq!(Some(nodes), off, "{style:?} added accessibility nodes");
        }
    }
}

/// A study draws in the gap the panel's own parts leave, and nowhere else: the
/// box the painter cuts it to is the engine's clip for the runs the sidebar
/// measured, so no shape of a study reaches a heading, a row or the footer.
#[gpui::test]
fn a_study_draws_only_in_the_gap_the_rows_leave(cx: &mut TestAppContext) {
    for style in [
        Ambient::Lock,
        Ambient::Xenotype,
        Ambient::Strata,
        Ambient::Wayfinder,
        Ambient::Cleavage,
    ] {
        let (panel, _, cx) = window_and_sidebar(style, cx);
        // The first frame has nothing measured yet and keeps the floor alone;
        // the next two lay the panel out against what it reported.
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        run_frames(cx, 2, Duration::from_millis(20));
        let study = study_of(style);
        let occupied = cx
            .update(|_, cx| panel.read(cx).ambient_occupancy.occupied())
            .unwrap_or_else(|| panic!("{style:?} measured no panel"));
        assert!(
            !occupied.bands.is_empty(),
            "{style:?} measured no part of the panel"
        );
        let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
        let drawn = study::frame(study, occupied.width, occupied.height, 0., &occupied.bands);
        // `layer` boxes only a frame that draws something above its floor, so a
        // floor-only frame keeps an empty canvas and no gap to check.
        if drawn.draws.len() <= 1 {
            assert!(
                cx.debug_bounds("sidebar-ambient-gap").is_none(),
                "{style:?} drew a gap with no figure to cut"
            );
            continue;
        }
        let gap = cx
            .debug_bounds("sidebar-ambient-gap")
            .unwrap_or_else(|| panic!("{style:?} draws no gap"));
        let clip = drawn.clip();
        let (top, height) = (
            f32::from(gap.top() - sidebar.top()),
            f32::from(gap.size.height),
        );
        assert!((top - clip.y).abs() < 0.01, "{style:?}: {top} vs {clip:?}");
        assert!(
            (height - clip.h).abs() < 0.01,
            "{style:?}: {height} vs {clip:?}"
        );
        // The panel the layer paints into, inside the sidebar's own edge.
        let layer = cx
            .debug_bounds("sidebar-ambient")
            .expect("the scene is drawn");
        assert_eq!(gap.left(), layer.left(), "{style:?}");
        assert_eq!(gap.size.width, layer.size.width, "{style:?}");
        assert!(
            (f32::from(layer.size.width) - clip.w).abs() < 0.01,
            "{style:?}"
        );
        for (lo, hi) in &occupied.bands {
            assert!(
                top + height <= *lo || top >= *hi,
                "{style:?} draws over {lo}..{hi}: {top}..{}",
                top + height
            );
        }
    }
}

/// Both lists report the rows they paint, not just the headings and footers
/// around them: the gap a study is cut to therefore leaves every workspace and
/// agent row clear. GPUI 0.3.0 hands a tracked-scroll list's prepaint listener
/// an empty slice, so the rows are read from the list's own layout here.
#[gpui::test]
fn the_lists_report_the_rows_they_paint(cx: &mut TestAppContext) {
    let (panel, _, cx) = window_and_sidebar(Ambient::Lock, cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
    let occupied = cx
        .update(|_, cx| panel.read(cx).ambient_occupancy.occupied())
        .expect("the layer measured the panel");
    let drawn = study::frame(
        study_of(Ambient::Lock),
        occupied.width,
        occupied.height,
        0.,
        &occupied.bands,
    );
    let clip = drawn.clip();
    for list in 0..2 {
        let (rows, within) = cx.update(|_, cx| {
            let scroll = &panel.read(cx).sidebar_scroll[list];
            let offset = scroll.offset();
            let mut rows = Vec::new();
            let mut index = 0;
            while let Some(row) = scroll.bounds_for_item(index) {
                rows.push(row + offset);
                index += 1;
            }
            (rows, scroll.bounds())
        });
        assert!(!rows.is_empty(), "list {list} listed no rows");
        for row in rows {
            // The list clips a row that scrolls past its edge, so only the part
            // still in the viewport is painted, as `see_within` reports it.
            let (top, bottom) = (
                f32::from(row.top().max(within.top()) - sidebar.top()),
                f32::from(row.bottom().min(within.bottom()) - sidebar.top()),
            );
            if bottom <= top {
                continue;
            }
            assert!(
                occupied
                    .bands
                    .iter()
                    .any(|&(lo, hi)| lo <= top + 0.5 && hi >= bottom - 0.5),
                "list {list} left {top}..{bottom} of the panel unoccupied: {:?}",
                occupied.bands
            );
            assert!(
                clip.y + clip.h <= top || clip.y >= bottom,
                "a study is cut over list {list}'s {top}..{bottom}: {clip:?}"
            );
        }
    }
}

/// The study `style` selects.
fn study_of(style: Ambient) -> Study {
    match study::scene(style) {
        Some(Scene::Study(study)) => study,
        other => panic!("{style:?} draws {other:?}"),
    }
}

/// A gap the layer chose while the rows were longer is not kept once they
/// shrink: the study fills the roomiest run the rows now leave, so collapsing a
/// list hands it the panel instead of leaving the figure small and low in a gap
/// only the longer rows ever needed.
#[gpui::test]
fn a_study_moves_to_the_roomiest_gap_a_collapsed_list_leaves(cx: &mut TestAppContext) {
    let (panel, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.layout.mode = crate::config::LayoutMode::try_from("compact-rounded").unwrap();
        view.config.sidebar_style.ambient = Ambient::Lock;
        view
    });
    cx.simulate_resize(size(px(1000.), px(1400.)));
    // The workspaces list draws at its full length for a few frames, which is
    // where the layer takes the gap it fills, and then collapses out from under
    // it: the panel below the heading is free, and the study belongs there.
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    panel.update(cx, |panel, cx| {
        panel.sidebar_workspaces_expanded = false;
        cx.notify();
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    let occupied = cx
        .update(|_, cx| panel.read(cx).ambient_occupancy.occupied())
        .expect("the layer measured the panel");
    let free = study::frame(
        study_of(Ambient::Lock),
        occupied.width,
        occupied.height,
        0.,
        &occupied.bands,
    )
    .clip();
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the study draws in the collapsed panel");
    let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
    let (top, height) = (
        f32::from(gap.top() - sidebar.top()),
        f32::from(gap.size.height),
    );
    assert!(
        (top - free.y).abs() < 0.01 && (height - free.h).abs() < 0.01,
        "the study kept {top}..{} over the bands {:?}; the roomiest run is {}..{}",
        top + height,
        occupied.bands,
        free.y,
        free.y + free.h,
    );
    // The collapsed panel leaves one free run, between the heading above and
    // the footer below, each held the 12 pixels a study keeps clear: the run
    // reaches from the heading's foot to the footer's head, and the study fills
    // it.
    let heading = occupied.bands.first().copied().expect("a heading");
    let footer = occupied.bands.last().copied().expect("a footer");
    assert!(
        (top - (heading.1 + 12.)).abs() < 0.01 && (top + height - (footer.0 - 12.)).abs() < 0.01,
        "the study kept {top}..{} under {heading:?} and over {footer:?}",
        top + height,
    );
}
