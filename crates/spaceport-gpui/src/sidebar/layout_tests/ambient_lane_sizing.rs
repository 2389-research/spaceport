#![allow(clippy::expect_used)]
//! What the locked ambient lane may take from the sections above it: nothing
//! while no scene draws, no more than its cap, and never the divider's aim.
use super::ambient_lane::lane_window;
use super::*;
use gpui::{MouseButton, VisualTestContext};
use spaceport_settings::Ambient;

/// A lane and split one window was left with: most of its sidebar locked away.
const STORED_LANE: f32 = 799.;
const STORED_SPLIT: f32 = 0.529_552_3;

/// A lane window as tall as the one the stored sizes came from.
fn tall_window(
    lane: Option<f32>,
    ambient: Ambient,
    cx: &mut gpui::TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = lane_window(lane, ambient, cx);
    view.update(cx, |view, _| view.sidebar_split = Some(STORED_SPLIT));
    cx.simulate_resize(size(px(1000.), px(1198.)));
    settle(cx);
    (view, cx)
}

/// Draws until the panel's height, read back a frame later, has settled.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, cx| {
            window.refresh();
            full_draw(window, cx).clear(cx);
        });
    }
}

fn height(selector: &'static str, cx: &mut VisualTestContext) -> f32 {
    cx.debug_bounds(selector)
        .map_or(0., |bounds| f32::from(bounds.size.height))
}

/// What the two sections, the divider and the lane share.
fn body(cx: &mut VisualTestContext) -> f32 {
    height("sidebar", cx) - height("device-footer", cx)
}

#[gpui::test]
fn a_locked_lane_takes_no_height_while_no_scene_draws(cx: &mut gpui::TestAppContext) {
    let (view, cx) = tall_window(Some(STORED_LANE), Ambient::Off, cx);
    let shared = body(cx) - height("sidebar-split-resize", cx);
    let spaces = height("spaces-section", cx);
    let agents = height("agents-section", cx);
    assert!(
        (spaces + agents - shared).abs() <= 1.,
        "the sections fill {} of {shared}",
        spaces + agents
    );
    assert!((spaces - shared * STORED_SPLIT).abs() <= 1.);
    assert!(
        cx.debug_bounds("sidebar-ambient-lane-resize").is_none(),
        "no grip offers to size a scene that is off"
    );

    // The height is kept for the next scene, held to the cap.
    view.update(cx, |view, cx| {
        assert_eq!(view.sidebar_ambient_lane, Some(STORED_LANE));
        view.config.sidebar_style.ambient = Ambient::Lock;
        cx.notify();
    });
    settle(cx);
    assert_eq!(height("sidebar-ambient-lane", cx), 400.);
}

#[gpui::test]
fn a_stored_lane_past_the_cap_steps_from_the_cap(cx: &mut gpui::TestAppContext) {
    let (view, cx) = tall_window(Some(STORED_LANE), Ambient::Lock, cx);
    // A step up shows nothing new, so it does not forget the taller height.
    view.update(cx, |view, _| view.adjust_ambient_lane(16., false));
    let kept = view.read_with(cx, |view, _| view.sidebar_ambient_lane);
    assert_eq!(kept, Some(STORED_LANE));
    view.update(cx, |view, _| view.adjust_ambient_lane(-16., false));
    let stepped = view.read_with(cx, |view, _| view.sidebar_ambient_lane);
    assert_eq!(stepped, Some(384.));
}

#[gpui::test]
fn the_divider_follows_the_pointer_over_a_locked_lane(cx: &mut gpui::TestAppContext) {
    for (lane, ambient) in [
        (Some(160.), Ambient::Lock),
        (Some(STORED_LANE), Ambient::Lock),
        (Some(STORED_LANE), Ambient::Off),
        (None, Ambient::Lock),
    ] {
        let (_, cx) = tall_window(lane, ambient, cx);
        for step in [-60., 90.] {
            let from = cx
                .debug_bounds("sidebar-split-resize")
                .expect("the divider is drawn")
                .center();
            let to = from + point(px(0.), px(step));
            cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
            settle(cx);
            let landed = cx
                .debug_bounds("sidebar-split-resize")
                .expect("the divider is drawn")
                .center();
            assert!(
                (landed.y - to.y).abs() <= px(1.),
                "lane {lane:?}: dropped at {:?}, landed at {:?}",
                to.y,
                landed.y
            );
        }
    }
}

#[gpui::test]
fn a_click_on_the_grip_locks_nothing_and_a_drag_does(cx: &mut gpui::TestAppContext) {
    let (view, cx) = tall_window(None, Ambient::Lock, cx);
    let grip = cx
        .debug_bounds("sidebar-ambient-lane-resize")
        .expect("the grip is drawn")
        .center();
    let spaces = height("spaces-section", cx);

    // A hand that shakes a little is still a click.
    let shaken = grip + point(px(1.), px(-2.));
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(shaken, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(shaken, MouseButton::Left, Modifiers::default());
    settle(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.sidebar_ambient_lane, None);
        assert!(view.sidebar_drag.is_none());
    });
    assert_eq!(height("spaces-section", cx), spaces);

    // Once a drag is under way it may come back to where it began.
    let up = grip + point(px(0.), px(-200.));
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(up, MouseButton::Left, Modifiers::default());
    settle(cx);
    let locked = height("sidebar-ambient-lane", cx);
    assert!(
        (locked - 200.).abs() < 0.5,
        "the edge moved {locked} for a 200 px drag"
    );
    cx.simulate_mouse_move(grip, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(grip, MouseButton::Left, Modifiers::default());
    let lowest = view.read_with(cx, |view, _| view.sidebar_ambient_lane);
    assert_eq!(lowest, Some(spaceport_sidebar::ambient::stage::QUIET_ROOM));
}
