//! The optional ambient scene behind the sidebar rows: absent when off, drawn
//! across the whole panel when on, bright enough to read without covering the
//! rows, invisible to the screen reader and the pointer, and asking for frames
//! only while motion is allowed.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::SpaceportWindow;
use crate::endpoint::{Endpoint, LOCAL};
use crate::sidebar::SidebarView;
use crate::sidebar::layout_tests::{fixture_window, full_draw, run_frames, snapshot};
use crate::state::{ConnectionStatus, LiveState};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use spaceport_client::{ConnectTarget, protocol::AgentStatus};
use spaceport_settings::{Ambient, AmbientColours};
use spaceport_sidebar::ambient::{
    Creature, Fleet,
    study::{self, Scene},
};
use spaceport_sidebar::device_scope::DeviceScope;
use spaceport_widgets::direction::Direction;
use std::{sync::Arc, time::Duration};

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
        for style in [Ambient::Off, Ambient::Lock, Ambient::Weather] {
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

/// The bar's icons and its Workspaces title are the column's own surface: the
/// scene lies behind the panel they leave, neither under them nor wider than
/// it.
#[gpui::test]
fn the_scene_lies_behind_the_panel_beside_the_activity_bar(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = Ambient::Lock;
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
        view.config.sidebar_style.ambient = Ambient::Lock;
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
        let nodes = tree["nodes"].as_object().expect("nodes");
        // The lane's grip is the one control that comes with a scene.
        let grips = nodes
            .values()
            .filter(|node| node["aria"]["label"] == "Ambient lane height")
            .count();
        assert_eq!(grips, usize::from(style != Ambient::Off), "{style:?}");
        let nodes = nodes.len() - grips;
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
        let shown = scene_of(style);
        let occupied = cx
            .update(|_, cx| panel.read(cx).ambient_occupancy.occupied())
            .unwrap_or_else(|| panic!("{style:?} measured no panel"));
        assert!(
            !occupied.bands.is_empty(),
            "{style:?} measured no part of the panel"
        );
        let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
        let drawn = study::frame(
            shown,
            occupied.width,
            occupied.height,
            0.,
            &occupied.bands,
            &Fleet::default(),
        );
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
        scene_of(Ambient::Lock),
        occupied.width,
        occupied.height,
        0.,
        &occupied.bands,
        &Fleet::default(),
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

/// A fleet with one blocked agent: what lights the beacon's one mark, and what
/// the garden draws a single raised paw for.
fn blocked() -> Fleet {
    Fleet::new(vec![Creature {
        endpoint: LOCAL.into(),
        pane: "p0".into(),
        status: AgentStatus::Blocked,
    }])
}

/// The scene `style` draws.
fn scene_of(style: Ambient) -> Scene {
    study::scene(style).unwrap_or_else(|| panic!("{style:?} draws no scene"))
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
        scene_of(Ambient::Lock),
        occupied.width,
        occupied.height,
        0.,
        &occupied.bands,
        &Fleet::default(),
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

/// The blocked beacon is drawn from the count of blocked agents the rows' own
/// snapshot gives, and from nothing else: a clear fleet paints nothing at all,
/// and one blocked agent lights the mark in the gap the rows leave.
#[gpui::test]
fn the_blocked_beacon_lights_only_while_an_agent_is_blocked(cx: &mut TestAppContext) {
    let (panel, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = Ambient::Beacon;
        view.live.snapshot = Some(Arc::new(snapshot(1)));
        view.live.status = ConnectionStatus::Connected;
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    assert_eq!(
        cx.update(|_, cx| panel.read(cx).ambient_fleet().blocked()),
        0,
        "the fixture's agents are all working"
    );
    assert!(
        cx.debug_bounds("sidebar-ambient").is_some(),
        "the style is on and keeps its own animation"
    );
    assert!(
        cx.debug_bounds("sidebar-ambient-gap").is_none(),
        "a clear fleet draws no mark at all"
    );

    // One agent blocks in the snapshot the rows read: the mark lights.
    let occupied = cx
        .update(|_, cx| panel.read(cx).ambient_occupancy.occupied())
        .expect("the layer measured the panel");
    let drawn = study::frame(
        Scene::Beacon,
        occupied.width,
        occupied.height,
        0.,
        &occupied.bands,
        &blocked(),
    );
    assert!(
        drawn.draws.len() > 1,
        "the fixture leaves no room for a mark: {occupied:?}"
    );
    cx.update(|_, cx| {
        panel.update(cx, |panel, cx| {
            let mut blocked = panel.live.snapshot.as_deref().expect("a snapshot").clone();
            blocked.agents[0].agent_status = AgentStatus::Blocked;
            panel.live.snapshot = Some(Arc::new(blocked));
            cx.notify();
        });
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 3, Duration::from_millis(20));
    assert_eq!(
        cx.update(|_, cx| panel.read(cx).ambient_fleet().blocked()),
        1
    );
    assert!(
        cx.debug_bounds("sidebar-ambient-gap").is_some(),
        "a blocked agent lights the mark"
    );
}

/// A second host whose socket is gone, keeping the snapshot it last reported:
/// the beacon's count is the fleet's, so this host's agents ask nothing of it.
const DISCONNECTED: &str = "ssh:homelab";

/// The beacon's count is the fleet's and not the list's. The sidebar's own
/// filters hide rows without hiding the state behind them, so a search that
/// hides the blocked agent's host cannot darken the beacon; and a host whose
/// socket is gone has a stale snapshot, so its agents cannot keep it lit.
#[gpui::test]
fn the_blocked_count_ignores_the_sidebar_filters_and_a_dead_socket(cx: &mut TestAppContext) {
    let (panel, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = Ambient::Beacon;
        // The selected host answers, with two agents blocked.
        let mut local = snapshot(2);
        for agent in &mut local.agents {
            agent.agent_status = AgentStatus::Blocked;
        }
        view.live = LiveState {
            snapshot: Some(Arc::new(local)),
            status: ConnectionStatus::Connected,
            ..LiveState::default()
        };
        // The second host answered once and then lost its socket.
        let mut remote = Endpoint::new(
            DISCONNECTED.into(),
            "Homelab".into(),
            ConnectTarget::Ssh {
                target: "me@homelab".into(),
                session: "default".into(),
            },
            true,
        );
        remote.never_connect();
        let mut stale = snapshot(1);
        stale.agents[0].agent_status = AgentStatus::Blocked;
        *remote.live_mut() = LiveState {
            snapshot: Some(Arc::new(stale)),
            status: ConnectionStatus::Disconnected,
            ..LiveState::default()
        };
        view.endpoints.push(remote);
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    assert_eq!(
        cx.update(|_, cx| panel.read(cx).ambient_fleet().blocked()),
        2,
        "a disconnected host's stale snapshot counts nothing"
    );
    // The filter leaves only the dead host, hiding the one that answers.
    panel.update(cx, |view, cx| {
        view.device_filter = DeviceScope::only(DISCONNECTED);
        cx.notify();
    });
    cx.update(|_, cx| {
        let view = panel.read(cx);
        assert!(
            !view.device_visible(LOCAL),
            "the filter hid the answering host"
        );
        assert!(view.device_visible(DISCONNECTED), "the dead host is listed");
        assert_eq!(
            view.ambient_fleet().blocked(),
            2,
            "hiding the host an agent blocks on cannot darken the beacon"
        );
    });
}

/// `[sidebar] ambient_colours` and `ambient_colour_studies` reach the inks the
/// layer is painted in: the study's own two hues, in the variant for the
/// theme's own panel, once the global setting asks for them or the study's
/// spelling is listed, and the theme's two inks while neither does.
#[gpui::test]
fn a_scene_draws_the_inks_the_setting_asks_for(cx: &mut TestAppContext) {
    let ink_with = |ambient: Ambient,
                    colours: AmbientColours,
                    studies: Vec<Ambient>,
                    cx: &mut TestAppContext| {
        let (panel, cx) = cx.add_window_view(move |window, cx| {
            let mut view = fixture_window(window, cx);
            view.config.sidebar_style.ambient = ambient;
            view.config.sidebar_style.ambient_colours = colours;
            view.config.sidebar_style.ambient_colour_studies = studies;
            view
        });
        cx.simulate_resize(size(px(1000.), px(800.)));
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        panel.read_with(cx, |panel, _| (panel.ambient_ink(), panel.theme.clone()))
    };

    // Strata's authored duotone: coral over cream on the handoff's dark panel,
    // which the fixture's default theme is.
    let (own, theme) = ink_with(Ambient::Strata, AmbientColours::Own, Vec::new(), cx);
    assert_eq!(own.accent, 0xff795c, "Strata's own primary ink");
    assert_eq!(own.star, 0xffde8d, "Strata's own muted ink");
    assert_eq!(
        own,
        spaceport_sidebar::ambient::Ink::for_scene(
            &theme,
            study::scene(Ambient::Strata),
            AmbientColours::Own,
        )
    );

    // The default, and the style the file had before the key existed: the
    // theme's own two inks, whatever the study.
    let (themed, theme) = ink_with(Ambient::Strata, AmbientColours::Theme, Vec::new(), cx);
    assert_eq!(
        themed,
        spaceport_sidebar::ambient::Ink::of(&theme),
        "the theme's inks are the default"
    );
    assert_ne!(themed, own, "the two settings draw differently");

    // A listed study draws its own pair while the global setting is the
    // theme's, and an unlisted one keeps the theme's inks.
    let (listed, _) = ink_with(
        Ambient::Strata,
        AmbientColours::Theme,
        vec![Ambient::Strata],
        cx,
    );
    assert_eq!(listed, own, "a listed study draws its own pair");
    let (unlisted, theme) = ink_with(
        Ambient::Strata,
        AmbientColours::Theme,
        vec![Ambient::Ward],
        cx,
    );
    assert_eq!(
        unlisted,
        spaceport_sidebar::ambient::Ink::of(&theme),
        "an unlisted study draws the theme's inks"
    );

    // `own` gives every study its own pair, whatever the list holds.
    let (global_own, theme) = ink_with(
        Ambient::Fold,
        AmbientColours::Own,
        vec![Ambient::Strata],
        cx,
    );
    assert_eq!(
        global_own,
        spaceport_sidebar::ambient::Ink::for_scene(
            &theme,
            study::scene(Ambient::Fold),
            AmbientColours::Own,
        ),
        "the global setting bows every study to its own pair"
    );
    assert_ne!(global_own, spaceport_sidebar::ambient::Ink::of(&theme));

    // A scene with no study keeps the theme's inks even with its own colours
    // asked for: the beacon's red is the fleet's, not an instrument's. Listing
    // a non-study style is accepted and still draws the theme's inks.
    let (beacon, theme) = ink_with(
        Ambient::Beacon,
        AmbientColours::Own,
        vec![Ambient::Beacon],
        cx,
    );
    assert_eq!(beacon, spaceport_sidebar::ambient::Ink::of(&theme));
}

/// A window whose sidebar draws the fleet weather over two agents, one
/// working and one idle, with the live snapshot the weather reads.
fn weather_window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (panel, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = Ambient::Weather;
        let mut listing = snapshot(2);
        if let Some(agent) = listing.agents.first_mut() {
            agent.agent_status = AgentStatus::Working;
        }
        view.live.snapshot = Some(Arc::new(listing));
        view.live.status = ConnectionStatus::Connected;
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    (panel, cx)
}

/// The press the fleet weather's field is still settling, as it keeps it.
fn weather_ripple(
    panel: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
) -> Option<spaceport_sidebar::ambient::fleet::Ripple> {
    panel.read_with(cx, |panel, cx| panel.ambient_view.read(cx).weather_ripple())
}

/// A press inside the sidebar panel starts one ripple through the fleet
/// weather, where the pointer landed; a press outside the panel is the
/// window's and leaves the field alone. The ripple paints only: it adds no
/// accessibility node (the scene's own check covers every style, this one
/// included) and claims no hitbox.
#[gpui::test]
fn a_press_in_the_panel_ripples_the_weather_and_one_outside_does_not(cx: &mut TestAppContext) {
    let (panel, cx) = weather_window(cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the weather is drawn");
    // The terminal side of the window is outside the panel's own box: a press
    // there is not the field's.
    let outside = point(layer.right() + px(120.), layer.center().y);
    cx.simulate_mouse_down(outside, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(outside, gpui::MouseButton::Left, Modifiers::default());
    assert_eq!(
        weather_ripple(&panel, cx),
        None,
        "a press outside the panel rippled the field"
    );

    // A press inside the panel records one ripple at the place it landed, in
    // the panel's own pixels.
    let inside = layer.center();
    cx.simulate_mouse_down(inside, gpui::MouseButton::Left, Modifiers::default());
    let ripple = weather_ripple(&panel, cx).expect("a press inside the panel left no ripple");
    let wanted = (
        f32::from(inside.x - layer.left()),
        f32::from(inside.y - layer.top()),
    );
    assert!(
        (ripple.place.0 - wanted.0).abs() < 1. && (ripple.place.1 - wanted.1).abs() < 1.,
        "the ripple landed at {:?}, not {wanted:?}",
        ripple.place
    );
    cx.simulate_mouse_up(inside, gpui::MouseButton::Left, Modifiers::default());
}

/// The weather's press listener takes no hitbox of its own: a click on a
/// workspace row still selects that workspace, exactly as it does with the
/// style off, and nothing of the scene takes the row's own click.
#[gpui::test]
fn a_click_on_a_row_is_still_the_row_s_own_with_the_weather_on(cx: &mut TestAppContext) {
    let (panel, cx) = weather_window(cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    let row = cx
        .debug_bounds("row-herdr")
        .expect("the fixture's first workspace row is drawn")
        .center();
    cx.simulate_click(row, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Workspace("w0".into())),
            "the row took the click the weather could have taken"
        );
    });
}

/// Under Reduce Motion the weather's loop is held at its first second, so a
/// press keeps no ripple: one kept would sit at full strength on every later
/// re-render instead of settling, as it does when the loop runs.
#[gpui::test]
fn a_press_under_reduce_motion_leaves_no_ripple_behind(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (panel, cx) = weather_window(cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the weather is drawn");
    let inside = layer.center();
    cx.simulate_mouse_down(inside, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(inside, gpui::MouseButton::Left, Modifiers::default());
    // A fleet change draws this view again; the press must leave nothing then.
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.run_until_parked();
    assert_eq!(
        weather_ripple(&panel, cx),
        None,
        "a press under Reduce Motion kept a ripple"
    );
}

/// The weather takes the left button only: a right press is the window's and
/// leaves no ripple behind it.
#[gpui::test]
fn a_right_press_leaves_no_ripple(cx: &mut TestAppContext) {
    let (panel, cx) = weather_window(cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the weather is drawn");
    let inside = layer.center();
    cx.simulate_mouse_down(inside, gpui::MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(inside, gpui::MouseButton::Right, Modifiers::default());
    assert_eq!(
        weather_ripple(&panel, cx),
        None,
        "a right press rippled the field"
    );
}

/// A press a surface over the panel owns — the ambient gallery opened beside
/// it — is the surface's, the same rule the gap's own click check reads, and
/// leaves no ripple behind it.
#[gpui::test]
fn a_press_while_the_gallery_is_open_leaves_no_ripple(cx: &mut TestAppContext) {
    let (panel, cx) = weather_window(cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    panel.update_in(cx, |panel, window, cx| {
        panel.command(crate::controls::Command::AmbientStyle, window, cx)
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.run_until_parked();
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.menu.page,
            Some(crate::menu::Page::AmbientStyle),
            "the gallery did not open"
        );
    });
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the weather is drawn");
    let inside = layer.center();
    cx.simulate_mouse_down(inside, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(inside, gpui::MouseButton::Left, Modifiers::default());
    assert_eq!(
        weather_ripple(&panel, cx),
        None,
        "a press the open gallery owns rippled the field"
    );
}
