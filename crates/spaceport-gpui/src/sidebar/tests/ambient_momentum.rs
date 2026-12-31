//! Throwing an ambient scene with the pointer: a drag on the gap moves the scene
//! and opens nothing, a plain click still opens the gallery, and rows, menus and
//! reduced motion keep what they had.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::SpaceportWindow;
use crate::menu::Page;
use crate::sidebar::layout_tests::{fixture_window, full_draw, run_frames, snapshot};
use crate::state::ConnectionStatus;
use gpui::{
    Bounds, CursorStyle, Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext,
    VisualTestContext, point, px, size,
};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::Ambient;
use spaceport_sidebar::ambient::{Momentum, momentum::Whirl};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

/// The styles a hand can throw.
const THROWN: [Ambient; 3] = [Ambient::Flashover, Ambient::Xenotype, Ambient::Garden];

/// A window drawing `ambient` over two agents, with its gap laid out.
fn window_with(
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (panel, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = ambient;
        let mut listing = snapshot(2);
        for agent in &mut listing.agents {
            agent.agent_status = AgentStatus::Idle;
        }
        view.live.snapshot = Some(Arc::new(listing));
        view.live.status = ConnectionStatus::Connected;
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    drawn(cx);
    (panel, cx)
}

fn drawn(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

fn momentum(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<Momentum> {
    panel.read_with(cx, |panel, cx| panel.ambient_view.read(cx).thrown())
}

fn page(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<Page> {
    panel.read_with(cx, |panel, _| panel.menu.page)
}

/// How the gap box goes away on the frame that boxes no gap.
#[derive(Clone, Copy, Debug)]
enum Layer {
    /// The ambient layer still paints, but the rows fill the panel so it boxes
    /// no gap.
    BoxingNoGap,
    /// The ambient scene is off, so no frame draws the layer at all.
    Unmounted,
}

/// The cursor the gap offered the window on the last painted frame.
fn gap_cursor(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<CursorStyle> {
    panel.read_with(cx, |panel, cx| panel.ambient_view.read(cx).gap_cursor())
}

/// The gap's top left corner, which no garden creature stands in.
fn corner(cx: &mut VisualTestContext) -> Point<Pixels> {
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the scene draws in the gap");
    gap.origin + point(px(2.), px(2.))
}

fn down(at: Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
}

fn drag(at: Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::default());
}

fn up(at: Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
}

#[gpui::test]
fn a_drag_moves_the_scene_and_opens_nothing_even_when_it_comes_back(cx: &mut TestAppContext) {
    for style in THROWN {
        let (panel, cx) = window_with(style, cx);
        let at = corner(cx);
        let hand = momentum(&panel, cx).expect("the style can be thrown");
        assert!(hand.at_rest());
        down(at, cx);
        drag(at + point(px(90.), px(0.)), cx);
        // The clock the scene runs on, sampled at three frames from one start,
        // so a slow loop chases the same frames rather than more of them.
        let start = Instant::now();
        for frame in 1..=3 {
            hand.advance(start + Duration::from_millis(40 * frame));
        }
        assert!(!hand.at_rest(), "{style:?} did not move");
        if style != Ambient::Garden {
            assert!(hand.whirl().spin > 0., "{style:?} turns with the hand");
        }
        drawn(cx);
        assert_eq!(hand.cursor(), Some(CursorStyle::ClosedHand), "{style:?}");
        drag(at, cx);
        up(at, cx);
        drawn(cx);
        assert_eq!(
            page(&panel, cx),
            None,
            "{style:?}: a drag opened the gallery"
        );
        assert_eq!(hand.cursor(), None, "{style:?}");
    }
}

/// A press that has not played offers no closed hand: the rule needs the press
/// and something it did. The air on the garden is still at a press, so the
/// pointing hand stays until the drag has gone past the slop.
#[gpui::test]
fn a_press_that_has_not_played_offers_no_closed_hand(cx: &mut TestAppContext) {
    let (panel, cx) = window_with(Ambient::Garden, cx);
    let at = corner(cx);
    let hand = momentum(&panel, cx).expect("the style can be thrown");
    // The pointer comes onto the gap first, as it would in a window.
    cx.simulate_mouse_move(at, None, Modifiers::default());
    drawn(cx);
    assert_eq!(
        gap_cursor(&panel, cx),
        Some(CursorStyle::PointingHand),
        "the hovering gap offered no pointing hand"
    );
    down(at, cx);
    drawn(cx);
    assert_eq!(
        hand.cursor(),
        None,
        "a press that played nothing showed a closed hand"
    );
    assert_eq!(
        gap_cursor(&panel, cx),
        Some(CursorStyle::PointingHand),
        "the gap stopped offering the pointing hand on a press"
    );
    drag(at + point(px(30.), px(0.)), cx);
    drawn(cx);
    assert_eq!(
        hand.cursor(),
        Some(CursorStyle::ClosedHand),
        "a drag past the slop still offered no closed hand"
    );
    up(at + point(px(30.), px(0.)), cx);
}

/// The closed hand belongs to the press that played, not to where the pointer
/// is: a drag that leaves the gap box still offers it, and a frame that boxes
/// no gap — rows filling the panel, or the scene unmounted — lets the press go
/// and clears it.
#[gpui::test]
fn a_drag_that_leaves_the_gap_keeps_the_closed_hand_until_no_gap_draws(cx: &mut TestAppContext) {
    let window = Bounds::new(point(px(0.), px(0.)), size(px(1000.), px(800.)));
    for layer in [Layer::BoxingNoGap, Layer::Unmounted] {
        let (panel, cx) = window_with(Ambient::Xenotype, cx);
        let gap = cx
            .debug_bounds("sidebar-ambient-gap")
            .expect("the scene draws in the gap");
        let at = gap.origin + point(px(2.), px(2.));
        let hand = momentum(&panel, cx).expect("the style can be thrown");
        down(at, cx);
        // Past the gap's right edge, still inside the window.
        let outside = gap.origin + point(gap.size.width + px(60.), px(4.));
        assert!(
            window.contains(&outside),
            "{layer:?}: the drag left the window"
        );
        drag(outside, cx);
        drawn(cx);
        assert_eq!(
            hand.cursor(),
            Some(CursorStyle::ClosedHand),
            "{layer:?}: a drag out of the gap dropped the closed hand"
        );
        assert_eq!(
            gap_cursor(&panel, cx),
            Some(CursorStyle::ClosedHand),
            "{layer:?}: the gap did not offer the closed hand outside it"
        );
        match layer {
            // The rows grow and the panel shrinks until they fill it: the layer
            // still paints, but it boxes no gap.
            Layer::BoxingNoGap => {
                panel.update(cx, |panel, cx| {
                    panel.live.snapshot = Some(Arc::new(snapshot(40)));
                    cx.notify();
                });
                cx.simulate_resize(size(px(1000.), px(320.)));
            }
            // The scene off unmounts the layer: no frame draws it at all.
            Layer::Unmounted => panel.update(cx, |panel, cx| {
                panel.config.sidebar_style.ambient = Ambient::Off;
                cx.notify();
            }),
        }
        drawn(cx);
        assert!(
            cx.debug_bounds("sidebar-ambient-gap").is_none(),
            "{layer:?}: the gap box stayed drawn"
        );
        assert_eq!(
            hand.cursor(),
            None,
            "{layer:?}: the press outlived the frame that boxed no gap"
        );
        assert_eq!(
            gap_cursor(&panel, cx),
            None,
            "{layer:?}: the gap still offered a cursor with no box"
        );
        up(outside, cx);
    }
}

#[gpui::test]
fn a_plain_click_still_opens_the_gallery(cx: &mut TestAppContext) {
    for style in THROWN {
        let (panel, cx) = window_with(style, cx);
        let at = corner(cx);
        cx.simulate_click(at, Modifiers::default());
        drawn(cx);
        assert_eq!(page(&panel, cx), Some(Page::AmbientStyle), "{style:?}");
    }
}

#[gpui::test]
fn a_press_that_catches_a_turning_scene_opens_nothing(cx: &mut TestAppContext) {
    let (panel, cx) = window_with(Ambient::Xenotype, cx);
    let at = corner(cx);
    let hand = momentum(&panel, cx).expect("the style can be thrown");
    let start = Instant::now();
    down(at, cx);
    for step in 1..=6_u16 {
        drag(at + point(px(20. * f32::from(step)), px(0.)), cx);
        hand.advance(start + Duration::from_secs(1) + Duration::from_millis(16) * step.into());
    }
    up(at + point(px(120.), px(0.)), cx);
    hand.advance(start + Duration::from_millis(1120));
    assert!(hand.whirl().speed > 1., "{}", hand.whirl().speed);
    cx.simulate_click(at, Modifiers::default());
    drawn(cx);
    assert_eq!(page(&panel, cx), None, "a catch opened the gallery");
}

#[gpui::test]
fn a_drag_that_comes_back_to_its_creature_opens_no_row(cx: &mut TestAppContext) {
    let (panel, cx) = window_with(Ambient::Garden, cx);
    let glyphs = panel.read_with(cx, |panel, cx| panel.ambient_view.read(cx).garden_glyphs());
    let layer = cx.debug_bounds("sidebar-ambient").expect("a scene");
    let place = glyphs.first().expect("a creature").at;
    let at = layer.origin + point(px(place.0), px(place.1));
    down(at, cx);
    drag(at + point(px(60.), px(0.)), cx);
    drag(at, cx);
    up(at, cx);
    panel.read_with(cx, |panel, _| {
        assert_eq!(panel.pending_navigation, None, "the wind opened a row");
        assert_eq!(panel.menu.page, None);
    });
    cx.simulate_click(at, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert!(panel.pending_navigation.is_some(), "a click still does");
    });
}

#[gpui::test]
fn a_press_on_a_row_or_under_the_gallery_is_not_the_scene_s(cx: &mut TestAppContext) {
    let (panel, cx) = window_with(Ambient::Xenotype, cx);
    let at = corner(cx);
    let hand = momentum(&panel, cx).expect("the style can be thrown");
    let row = cx.debug_bounds("row-herdr").expect("a row").center();
    down(row, cx);
    drag(at, cx);
    assert!(hand.at_rest(), "a drag from a row took hold");
    up(at, cx);
    panel.update_in(cx, |panel, window, cx| {
        panel.command(crate::controls::Command::AmbientStyle, window, cx)
    });
    drawn(cx);
    down(at, cx);
    assert!(hand.at_rest(), "a press the gallery owns took hold");
    up(at, cx);
}

/// A button let go outside the window reports no release here: the next move
/// without it is what ends the drag.
#[gpui::test]
fn a_release_the_window_never_saw_ends_the_drag(cx: &mut TestAppContext) {
    let (panel, cx) = window_with(Ambient::Flashover, cx);
    let at = corner(cx);
    let hand = momentum(&panel, cx).expect("the style can be thrown");
    down(at, cx);
    drag(at + point(px(30.), px(0.)), cx);
    assert!(hand.cursor().is_some());
    cx.simulate_mouse_move(at, None, Modifiers::default());
    assert_eq!(hand.cursor(), None, "the hand never let go");
}

#[gpui::test]
fn reduced_motion_redraws_for_the_hand_and_puts_the_scene_back(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (panel, cx) = window_with(Ambient::Flashover, cx);
    let at = corner(cx);
    let hand = momentum(&panel, cx).expect("the style can be thrown");
    let renders = |cx: &mut VisualTestContext| {
        panel.read_with(cx, |panel, cx| {
            let rows = panel.sidebar_view.read(cx).renders;
            (rows, panel.ambient_view.read(cx).renders)
        })
    };
    // The press itself draws the window once, whatever the style. The drag is what
    // must leave the rows alone.
    down(at, cx);
    run_frames(cx, 1, Duration::from_millis(16));
    let (rows, scene) = renders(cx);
    for step in 1..=5_u16 {
        drag(at + point(px(15. * f32::from(step)), px(0.)), cx);
        run_frames(cx, 1, Duration::from_millis(16));
    }
    assert!(hand.whirl().spin > 0.5, "it follows the hand");
    let (rows_after, scene_after) = renders(cx);
    assert!(
        scene_after >= scene + 5,
        "a held scene never showed the turn"
    );
    assert_eq!(rows_after, rows, "the rows drew again for it");
    up(at + point(px(75.), px(0.)), cx);
    run_frames(cx, 1, Duration::from_millis(16));
    assert_eq!(hand.whirl(), Whirl::default());
    assert!(renders(cx).1 > scene_after, "the scene was left turned");
}

#[gpui::test]
fn a_change_of_style_or_motion_leaves_the_last_throw_behind(cx: &mut TestAppContext) {
    let (panel, cx) = window_with(Ambient::Flashover, cx);
    let at = corner(cx);
    down(at, cx);
    let hand = momentum(&panel, cx).expect("the style can be thrown");
    assert!(!hand.at_rest());
    let restyle = |style: Ambient, cx: &mut VisualTestContext| {
        panel.update(cx, |panel, cx| {
            panel.config.sidebar_style.ambient = style;
            cx.notify();
        });
        drawn(cx);
        momentum(&panel, cx)
    };
    let next = restyle(Ambient::Xenotype, cx).expect("so can the next");
    assert!(next.at_rest(), "the next style inherited the hand");
    assert!(
        restyle(Ambient::Lock, cx).is_none(),
        "Lock cannot be thrown"
    );
}
