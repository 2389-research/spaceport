//! The locked ambient lane: a draggable height at the panel's foot that holds
//! the scene's room while the two sections scroll inside their share.
use super::*;
use crate::sidebar::{AMBIENT_LANE_MIN, AMBIENT_LANE_PAGE, AMBIENT_LANE_STEP};
use gpui::{MouseButton, MouseDownEvent, ScrollDelta, ScrollEvent, VisualTestContext};
use spaceport_settings::Ambient;

/// A window whose sidebar draws `ambient` with `lane` locked, at the panel the
/// issue names: 232 pixels wide and 640 tall.
fn open(
    ambient: Ambient,
    lane: Option<f32>,
    agents: usize,
    cx: &mut gpui::TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = ambient;
        view.sidebar_ambient_lane = lane;
        // `agents` is how many the fleet lists: enough of them leave the
        // section scrolling inside whatever share the lane gives it.
        let mut snapshot = view.live.snapshot.as_deref().unwrap().clone();
        snapshot.agents = (0..agents)
            .map(|index| {
                let mut agent = snapshot.agents[0].clone();
                agent.pane_id = format!("p{index}");
                agent
            })
            .collect();
        view.live.snapshot = Some(Arc::new(snapshot));
        view
    });
    // The window's own chrome takes 56 pixels above the panel.
    cx.simulate_resize(size(px(1000.), px(696.)));
    cx.run_until_parked();
    // The scene draws against what the frame before it measured, so a settled
    // frame is a couple of draws and the frames between them.
    for _ in 0..2 {
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        run_frames(cx, 2, std::time::Duration::from_millis(20));
    }
    let panel = cx.debug_bounds("sidebar").unwrap();
    assert_eq!(panel.size.width, px(232.), "the fixture's own width");
    assert_eq!(panel.size.height, px(640.), "the issue's own height");
    (view, cx)
}

/// The lane's band, its grip, and the two sections either side of them, as the
/// last frame laid them out.
#[derive(Debug, PartialEq)]
struct Lane {
    grip: Bounds<Pixels>,
    lane: Bounds<Pixels>,
    agents: Bounds<Pixels>,
    footer: Bounds<Pixels>,
}

fn lane_of(cx: &mut VisualTestContext) -> Lane {
    Lane {
        grip: cx.debug_bounds("sidebar-ambient-lane-resize").unwrap(),
        lane: cx.debug_bounds("sidebar-ambient-lane").unwrap(),
        agents: cx.debug_bounds("agents-section").unwrap(),
        footer: cx.debug_bounds("device-footer").unwrap(),
    }
}

#[gpui::test]
fn a_locked_lane_sits_between_the_agents_section_and_the_footer(cx: &mut gpui::TestAppContext) {
    let (view, cx) = open(Ambient::Lock, Some(160.), 40, cx);
    let lane = lane_of(cx);
    assert_eq!(lane.grip.size.height, px(6.), "the grip's own band");
    assert_eq!(
        lane.agents.bottom(),
        lane.grip.top(),
        "the grip is the lane's upper edge"
    );
    assert_eq!(lane.grip.bottom(), lane.lane.top());
    assert_eq!(lane.lane.bottom(), lane.footer.top(), "the lane's foot");
    assert_eq!(lane.lane.size.height, px(160.));
    // Both lists scroll inside the share the lane leaves them, and the footer
    // stays at the panel's foot.
    let panel = cx.debug_bounds("sidebar").unwrap();
    assert_eq!(lane.footer.bottom(), panel.bottom());
    let spaces = cx.debug_bounds("spaces-section").unwrap();
    assert!(
        (spaces.size.height + lane.agents.size.height
            - (panel.size.height
                - px(6.)
                - px(6.)
                - lane.lane.size.height
                - lane.footer.size.height))
            .abs()
            <= px(1.),
        "the sections share what the lane and the two grips leave: {spaces:?} {lane:?}",
    );
    // The scene takes the lane's own rect, not a run between the rows.
    let gap = cx.debug_bounds("sidebar-ambient-gap").unwrap();
    assert_eq!(gap.top(), lane.lane.top());
    assert_eq!(gap.bottom(), lane.lane.bottom());

    // A wheel over either list moves it, and neither the lane nor the scene's
    // room moves with it.
    for (index, selector) in [(0, "spaces-scroll"), (1, "agents-scroll")] {
        let before = view.read_with(cx, |view, _| view.sidebar_scroll[index].offset());
        let position = cx.debug_bounds(selector).unwrap().center();
        cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
            ..Default::default()
        });
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        run_frames(cx, 2, std::time::Duration::from_millis(20));
        view.read_with(cx, |view, _| {
            assert!(
                view.sidebar_scroll[index].offset().y < before.y,
                "list {index} did not scroll"
            );
            assert_eq!(view.sidebar_ambient_lane, Some(160.));
        });
        let scrolled = lane_of(cx);
        assert_eq!(scrolled.lane, lane.lane, "the lane moved with list {index}");
        // The rows the scroll pushed past either list's edge are clipped, so
        // they are not bands, and none of them reaches into the lane.
        let occupied = view
            .read_with(cx, |view, _| view.ambient_occupancy.occupied())
            .unwrap();
        let (top, bottom) = (
            f32::from(scrolled.lane.top() - panel.top()),
            f32::from(scrolled.lane.bottom() - panel.top()),
        );
        assert!(
            occupied
                .bands
                .iter()
                .all(|&(lo, hi)| hi <= top || lo >= bottom),
            "a row is drawn in the lane: {occupied:?}"
        );
        assert_eq!(
            cx.debug_bounds("sidebar-ambient-gap").unwrap(),
            gap,
            "the scene's room moved with list {index}"
        );
    }
}

#[gpui::test]
fn a_dynamic_lane_leaves_the_rows_and_the_scene_as_they_were(cx: &mut gpui::TestAppContext) {
    // With no lane locked, the grip only floats over the panel's foot: nothing
    // of the layout moves, so a window drawing a scene lays its rows where one
    // with the style off does, and the grip is the only addition.
    let without = {
        let (_, cx) = open(Ambient::Off, None, 0, cx);
        assert!(
            cx.debug_bounds("sidebar-ambient-lane-resize").is_none(),
            "no scene draws, so there is no lane to set"
        );
        (
            cx.debug_bounds("spaces-section").unwrap(),
            cx.debug_bounds("agents-section").unwrap(),
            cx.debug_bounds("device-footer").unwrap(),
        )
    };

    let (view, cx) = open(Ambient::Lock, None, 0, cx);
    let with = (
        cx.debug_bounds("spaces-section").unwrap(),
        cx.debug_bounds("agents-section").unwrap(),
        cx.debug_bounds("device-footer").unwrap(),
    );
    assert_eq!(with, without, "a dynamic lane moved the rows");
    assert!(cx.debug_bounds("sidebar-ambient-lane").is_none());
    let grip = cx.debug_bounds("sidebar-ambient-lane-resize").unwrap();
    assert_eq!(
        grip.bottom(),
        with.2.top(),
        "the grip floats over the panel's foot"
    );
    let footer = with.2;
    // The scene keeps the dynamic rule: the roomiest run the rows leave, which
    // for a full agents list is the empty foot above the grip.
    let occupied = cx
        .update(|_, cx| view.read(cx).ambient_occupancy.occupied())
        .unwrap();
    let gap = cx.debug_bounds("sidebar-ambient-gap").unwrap();
    let panel = cx.debug_bounds("sidebar").unwrap();
    let (top, height) = (
        f32::from(gap.top() - panel.top()),
        f32::from(gap.size.height),
    );
    let (heading, bands_footer) = (
        occupied.bands.first().copied().unwrap(),
        occupied.bands.last().copied().unwrap(),
    );
    assert!(
        (f32::from(footer.top() - panel.top()) - bands_footer.0).abs() < 0.5,
        "the footer is the panel's last band"
    );
    // The roomiest run between the heading above and the footer below, each
    // side held the 12 pixels a study keeps clear.
    assert!(
        (top - (heading.1 + 12.)).abs() < 0.5
            && (top + height - (bands_footer.0 - 12.)).abs() < 0.5,
        "the dynamic gap {top}..{} is not the run the rows leave over {occupied:?}",
        top + height
    );
}

#[gpui::test]
fn the_lane_grip_drags_a_locked_lane_and_clamps_at_both_ends(cx: &mut gpui::TestAppContext) {
    let (view, cx) = open(Ambient::Lock, None, 0, cx);
    let panel = cx.debug_bounds("sidebar").unwrap();
    let footer = cx.debug_bounds("device-footer").unwrap();
    let foot = f32::from(panel.size.height - footer.size.height);
    // A drag holds the edge under the pointer: the lane runs from the grip's
    // lower edge down to the footer, so a lift of `lift` from wherever the grip
    // was grows the lane by that much, and the ends hold.
    for (lift, expected) in [(160., 160.), (1000., 400.), (-1000., 56.)] {
        let start = cx
            .debug_bounds("sidebar-ambient-lane-resize")
            .unwrap()
            .center();
        cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(
            start + point(px(0.), px(-lift)),
            MouseButton::Left,
            Default::default(),
        );
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        run_frames(cx, 2, std::time::Duration::from_millis(20));
        view.read_with(cx, |view, _| {
            assert!(view.sidebar_drag.is_some(), "the drag did not start");
            assert!(view.sidebar_ambient_lane_modified);
            let lane = view.sidebar_ambient_lane.unwrap();
            assert!(
                (lane - expected).abs() < 0.01,
                "a {lift} pixel drag gave {lane}, not {expected}"
            );
        });
        let drawn = lane_of(cx);
        assert!(
            (f32::from(drawn.lane.size.height) - expected.min(foot - 56.)).abs() < 0.01,
            "the lane is drawn {} tall, not the height it is locked at",
            f32::from(drawn.lane.size.height)
        );
        let end = start + point(px(0.), px(-lift));
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
        view.read_with(cx, |view, _| assert!(view.sidebar_drag.is_none()));
    }

    // A double-click returns it to the dynamic lane, where the grip floats
    // over the foot again.
    let grip = cx.debug_bounds("sidebar-ambient-lane-resize").unwrap();
    cx.simulate_event(MouseDownEvent {
        position: grip.center(),
        button: MouseButton::Left,
        click_count: 2,
        ..Default::default()
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, std::time::Duration::from_millis(20));
    view.read_with(cx, |view, _| {
        assert_eq!(view.sidebar_ambient_lane, None);
        assert!(view.sidebar_drag.is_none());
    });
    assert!(cx.debug_bounds("sidebar-ambient-lane").is_none());
    assert_eq!(
        cx.debug_bounds("sidebar-ambient-lane-resize")
            .unwrap()
            .bottom(),
        footer.top()
    );
}

#[gpui::test]
fn the_lane_grip_locks_and_steps_the_height_from_the_keyboard(cx: &mut gpui::TestAppContext) {
    let (view, cx) = open(Ambient::Lock, None, 0, cx);
    // A press on the grip takes the keyboard, so the arrows reach it.
    let grip = cx.debug_bounds("sidebar-ambient-lane-resize").unwrap();
    cx.simulate_mouse_down(grip.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(grip.center(), MouseButton::Left, Modifiers::default());
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    view.read_with(cx, |view, _| assert_eq!(view.sidebar_ambient_lane, None));

    for (key, expected) in [
        ("up", AMBIENT_LANE_MIN),
        ("up", AMBIENT_LANE_MIN + AMBIENT_LANE_STEP),
        (
            "pageup",
            AMBIENT_LANE_MIN + AMBIENT_LANE_STEP + AMBIENT_LANE_PAGE,
        ),
        ("pagedown", AMBIENT_LANE_MIN + AMBIENT_LANE_STEP),
        ("down", AMBIENT_LANE_MIN),
        ("down", AMBIENT_LANE_MIN),
    ] {
        cx.simulate_keystrokes(key);
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        run_frames(cx, 2, std::time::Duration::from_millis(20));
        view.read_with(cx, |view, _| {
            assert_eq!(view.sidebar_ambient_lane, Some(expected), "{key}");
        });
    }
    // The lane is drawn at the height the keys left it.
    assert_eq!(lane_of(cx).lane.size.height, px(AMBIENT_LANE_MIN));
}

#[gpui::test]
fn a_locked_lane_keeps_its_stage_while_the_fleet_changes(cx: &mut gpui::TestAppContext) {
    let (view, cx) = open(Ambient::Lock, Some(160.), 40, cx);
    let before = cx.debug_bounds("sidebar-ambient-gap").unwrap();
    // The rows change under the lane: the fleet shrinks to twelve idle agents
    // and the workspace list collapses, which moves the run the dynamic rule
    // would take. The lane's room is not that rule's, so it holds.
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            let mut snapshot = view.live.snapshot.as_deref().unwrap().clone();
            snapshot.agents = (0..12)
                .map(|index| {
                    let mut agent = snapshot.agents[0].clone();
                    agent.pane_id = format!("p{index}");
                    agent.agent_status = AgentStatus::Idle;
                    agent
                })
                .collect();
            view.live.snapshot = Some(Arc::new(snapshot));
            view.sidebar_workspaces_expanded = false;
            cx.notify();
        });
    });
    for _ in 0..2 {
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        run_frames(cx, 2, std::time::Duration::from_millis(20));
    }
    let panel = cx.debug_bounds("sidebar").unwrap();
    let after = cx.debug_bounds("sidebar-ambient-gap").unwrap();
    assert_eq!(
        (after.top() - panel.top(), after.size.height),
        (before.top() - panel.top(), before.size.height),
        "the stage moved as the fleet and rows changed"
    );
    assert_eq!(lane_of(cx).lane.size.height, px(160.));
}

#[gpui::test]
fn a_lane_taller_than_the_panel_gives_way_to_the_footer(cx: &mut gpui::TestAppContext) {
    // A height locked on a tall window and opened on a short one: the lane
    // gives way rather than pushing the device footer off the panel.
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = Ambient::Lock;
        view.sidebar_ambient_lane = Some(crate::sidebar::AMBIENT_LANE_MAX);
        view
    });
    cx.simulate_resize(size(px(1000.), px(300.)));
    cx.run_until_parked();
    for _ in 0..2 {
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        run_frames(cx, 2, std::time::Duration::from_millis(20));
    }
    let panel = cx.debug_bounds("sidebar").unwrap();
    let lane = lane_of(cx);
    assert_eq!(
        lane.footer.bottom(),
        panel.bottom(),
        "the footer was pushed off"
    );
    assert!(
        lane.lane.size.height <= panel.size.height - lane.footer.size.height,
        "the lane is taller than the panel it is drawn in"
    );
    assert_eq!(
        lane.lane.bottom(),
        lane.footer.top(),
        "the lane's foot is the footer's head"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.sidebar_ambient_lane,
            Some(crate::sidebar::AMBIENT_LANE_MAX)
        )
    });
}
