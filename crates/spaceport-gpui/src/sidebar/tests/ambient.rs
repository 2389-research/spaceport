//! The optional ambient scene behind the sidebar rows: absent when off, drawn
//! across the whole panel when on, invisible to the screen reader and the
//! pointer, and asking for frames only while motion is allowed.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::sidebar::SidebarView;
use crate::sidebar::layout_tests::{fixture_window, full_draw, run_frames};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use spaceport_settings::Ambient;
use std::time::Duration;

/// A window whose sidebar draws `ambient`, resized to a comfortable panel.
fn window_with(
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SidebarView>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = ambient;
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    let sidebar = cx.update(|_, cx| view.read(cx).sidebar_view.clone());
    (sidebar, cx)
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

#[gpui::test]
fn the_scene_re_renders_the_sidebar_as_the_clock_runs_unless_motion_is_reduced(
    cx: &mut TestAppContext,
) {
    for reduced in [false, true] {
        cx.update(|cx| cx.set_reduce_motion(reduced));
        for style in [Ambient::Off, Ambient::Warp] {
            let (sidebar, cx) = window_with(style, cx);
            cx.update(|window, cx| full_draw(window, cx).clear(cx));
            let before = sidebar.read_with(cx, |sidebar, _| sidebar.renders);
            run_frames(cx, 4, Duration::from_millis(150));
            let after = sidebar.read_with(cx, |sidebar, _| sidebar.renders);
            let moving = style != Ambient::Off && !reduced;
            if moving {
                assert!(
                    after > before,
                    "{style:?} did not move: {before} -> {after}"
                );
            } else {
                assert_eq!(after, before, "{style:?} reduced={reduced}");
            }
        }
    }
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
