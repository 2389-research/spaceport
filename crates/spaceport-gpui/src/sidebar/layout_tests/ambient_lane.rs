#![allow(clippy::expect_used)]
//! The locked ambient lane: the height its grip fixes at the panel's foot, the
//! sections that share what is left, and the stage the scene draws in there.
use super::*;
use crate::state::ConnectionStatus;
use gpui::{KeyDownEvent, KeyUpEvent, Modifiers, MouseButton};
use gpui::{TestAppContext, VisualTestContext};
use spaceport_settings::Ambient;
use spaceport_sidebar::ambient::{Fleet, study};
use std::sync::Arc;

/// A window drawing `ambient` with a long spaces list and many agents, and its
/// ambient lane at `lane`; `None` leaves the lane dynamic.
pub(super) fn lane_window(
    lane: Option<f32>,
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = ambient;
        view.sidebar_ambient_lane = lane;
        view.live.status = ConnectionStatus::Connected;
        let mut drawing = snapshot(24);
        let listed = drawing.agents.clone();
        drawing.agents = (0..24)
            .map(|index| {
                let mut agent = listed[index % listed.len()].clone();
                agent.pane_id = format!("p{index}");
                agent
            })
            .collect();
        view.live.snapshot = Some(Arc::new(drawing));
        view
    });
    (view, cx)
}

/// A window resized so the sidebar itself is 232 by 640, drawn until the lane
/// and the scene have measured their frame.
fn drawn_lane_window(
    lane: Option<f32>,
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = lane_window(lane, ambient, cx);
    cx.simulate_resize(size(px(800.), px(696.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, std::time::Duration::from_millis(20));
    (view, cx)
}

#[gpui::test]
fn a_locked_lane_holds_its_height_while_both_sections_scroll_and_the_scene_draws_in_it(
    cx: &mut TestAppContext,
) {
    let (view, cx) = drawn_lane_window(Some(160.), Ambient::Lock, cx);
    let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
    assert_eq!(sidebar.size.width, px(232.), "the sidebar at its own width");
    let lane = cx
        .debug_bounds("sidebar-ambient-lane")
        .expect("the lane is drawn");
    assert_eq!(
        lane.size.height,
        px(160.),
        "the lane takes the height it was given"
    );
    let footer = cx
        .debug_bounds("device-footer")
        .expect("the footer is drawn");
    assert_eq!(lane.bottom(), footer.top(), "the lane sits on the footer");
    let agents = cx
        .debug_bounds("agents-section")
        .expect("the agents section");
    assert_eq!(lane.top(), agents.bottom(), "the lane follows the agents");

    // Both lists scroll inside their share of what the lane leaves.
    for (index, selector) in [(0, "spaces-scroll"), (1, "agents-scroll")] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector} is drawn");
        let furthest = view.read_with(cx, |view, _| view.sidebar_scroll[index].max_offset().y);
        assert!(
            furthest > px(0.),
            "list {index} has more rows than its share"
        );
    }

    // The scene's stage is the lane, not the largest run the rows leave.
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the study draws");
    assert_eq!(gap.top(), lane.top(), "the stage begins at the lane's top");
    assert!(
        (gap.size.height - lane.size.height).abs() <= px(0.5),
        "the stage is the lane's height"
    );

    // Rows and the fleet change; the lane and its stage do not.
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            let mut changed = view.live.snapshot.as_deref().expect("a snapshot").clone();
            changed.agents.truncate(1);
            changed.workspaces.truncate(2);
            view.live.snapshot = Some(Arc::new(changed));
            cx.notify();
        });
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, std::time::Duration::from_millis(20));
    assert_eq!(cx.debug_bounds("sidebar-ambient-lane").unwrap(), lane);
    assert_eq!(cx.debug_bounds("sidebar-ambient-gap").unwrap(), gap);

    // A row scrolled out of view is clipped by its list, so it is not a band
    // and never reaches the lane.
    view.update(cx, |view, cx| {
        view.sidebar_scroll[0].set_offset(point(px(0.), px(-10_000.)));
        cx.notify();
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 1, std::time::Duration::from_millis(20));
    let occupied = cx
        .update(|_, cx| view.read(cx).ambient_occupancy.occupied())
        .expect("the layer measured the panel");
    let measured = occupied.lane.expect("the locked lane is measured");
    assert_eq!(measured.1 - measured.0, 160.);
    assert!(
        occupied
            .bands
            .iter()
            .all(|&(lo, hi)| hi <= measured.0 || lo >= measured.1),
        "a run reached the lane: {:?}",
        occupied.bands
    );
}

#[gpui::test]
fn the_grip_drags_the_lane_within_the_panel_and_a_double_click_unlocks_it(cx: &mut TestAppContext) {
    let (view, cx) = drawn_lane_window(Some(160.), Ambient::Lock, cx);
    // Short enough that the rows stop the lane before its cap does.
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
    let footer = cx
        .debug_bounds("device-footer")
        .expect("the footer is drawn");
    let panel = sidebar.size.height - footer.size.height;
    let config = view.read_with(cx, |view, _| view.config.clone());
    let look = crate::sidebar::layout::for_config(&config, 1.);
    let line = crate::sidebar::line_height(&config.sidebar);
    let heading = line + 2. * look.density.header_padding();
    let footer_line = line + 2. * look.density.footer_padding();
    let row = look.row_height(line);
    let ceiling = f32::from(panel) - 6. - 2. * heading - footer_line - 2. * row;
    assert!(ceiling < 400., "the rows bind before the cap: {ceiling}");

    // The upper end keeps each section its heading and one row.
    let grip = cx
        .debug_bounds("sidebar-ambient-lane-resize")
        .expect("the grip is drawn");
    cx.simulate_mouse_down(grip.center(), MouseButton::Left, Modifiers::default());
    let top = point(sidebar.left() + px(40.), sidebar.top());
    cx.simulate_mouse_move(top, MouseButton::Left, Modifiers::default());
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let lane = view.read_with(cx, |view, _| view.sidebar_ambient_lane.unwrap());
    assert!((lane - ceiling).abs() < 0.01, "{lane} vs {ceiling}");
    assert!(view.read_with(cx, |view, _| view.sidebar_ambient_lane_modified));
    let spaces = cx
        .debug_bounds("spaces-section")
        .expect("the spaces section");
    let agents = cx
        .debug_bounds("agents-section")
        .expect("the agents section");
    assert!(spaces.size.height >= px(heading + row));
    assert!(agents.size.height >= px(heading + row));
    cx.simulate_mouse_up(top, MouseButton::Left, Modifiers::default());

    // The lower end is the quiet room a study fades to its floor in.
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let grip = cx
        .debug_bounds("sidebar-ambient-lane-resize")
        .expect("the grip is drawn");
    cx.simulate_mouse_down(grip.center(), MouseButton::Left, Modifiers::default());
    let below = point(sidebar.left() + px(40.), sidebar.bottom());
    cx.simulate_mouse_move(below, MouseButton::Left, Modifiers::default());
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let lane = view.read_with(cx, |view, _| view.sidebar_ambient_lane.unwrap());
    assert!(
        (lane - spaceport_sidebar::ambient::stage::QUIET_ROOM).abs() < 0.01,
        "the lane bottoms out at the quiet room: {lane}"
    );
    cx.simulate_mouse_up(below, MouseButton::Left, Modifiers::default());

    // A double-click returns it to the dynamic gap.
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let position = cx
        .debug_bounds("sidebar-ambient-lane-resize")
        .expect("the grip is drawn")
        .center();
    cx.simulate_event(gpui::MouseDownEvent {
        position,
        button: MouseButton::Left,
        click_count: 2,
        ..Default::default()
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    view.read_with(cx, |view, _| {
        assert_eq!(view.sidebar_ambient_lane, None);
        assert!(view.sidebar_ambient_lane_modified);
    });
}

#[gpui::test]
fn keyboard_arrows_step_the_locked_lane(cx: &mut TestAppContext) {
    let (view, cx) = drawn_lane_window(Some(160.), Ambient::Lock, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.chrome_region = Some(crate::window::chrome_focus::Region::Sidebar);
            cx.notify();
        });
        full_draw(window, cx).clear(cx);
    });
    cx.update(|window, cx| {
        let grip = view.read(cx).ambient_lane_focus.clone();
        window.focus(&grip, cx);
    });
    let before = view.read_with(cx, |view, _| view.sidebar_ambient_lane.unwrap());
    let up = spaceport_keymap::parse_keystroke("up").expect("up");
    cx.simulate_event(KeyDownEvent {
        keystroke: up.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke: up });
    let raised = view.read_with(cx, |view, _| view.sidebar_ambient_lane.unwrap());
    assert!(raised > before, "{raised} did not rise above {before}");
    let down = spaceport_keymap::parse_keystroke("down").expect("down");
    cx.simulate_event(KeyDownEvent {
        keystroke: down.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke: down });
    let lowered = view.read_with(cx, |view, _| view.sidebar_ambient_lane.unwrap());
    assert!(lowered < raised, "{lowered} did not fall below {raised}");
}

#[gpui::test]
fn an_unlocked_lane_leaves_the_dynamic_gap_unchanged(cx: &mut TestAppContext) {
    let (panel, cx) = lane_window(None, Ambient::Lock, cx);
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, std::time::Duration::from_millis(20));
    let occupied = cx
        .update(|_, cx| panel.read(cx).ambient_occupancy.occupied())
        .expect("the layer measured the panel");
    assert_eq!(occupied.lane, None, "a dynamic lane claims no run");
    let drawn = study::frame(
        study::scene(Ambient::Lock).expect("the style draws a study"),
        occupied.width,
        occupied.height,
        0.,
        &occupied.bands,
        &Fleet::default(),
    );
    if drawn.draws.len() <= 1 {
        assert!(cx.debug_bounds("sidebar-ambient-gap").is_none());
        return;
    }
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the study draws");
    let sidebar = cx.debug_bounds("sidebar").expect("the sidebar is drawn");
    let clip = drawn.clip();
    assert!((f32::from(gap.top() - sidebar.top()) - clip.y).abs() < 0.01);
    assert!((f32::from(gap.size.height) - clip.h).abs() < 0.01);
}

#[gpui::test]
fn the_lane_grip_is_a_named_slider(cx: &mut TestAppContext) {
    let (_view, cx) = drawn_lane_window(Some(160.), Ambient::Lock, cx);
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility was activated");
    let tree: serde_json::Value = serde_json::from_str(&tree).expect("the tree is JSON");
    let nodes = tree["nodes"].as_object().expect("nodes");
    let sliders = nodes
        .values()
        .filter(|node| node["aria"]["role"] == "Slider")
        .collect::<Vec<_>>();
    assert_eq!(sliders.len(), 1, "the lane has one grip");
    assert_eq!(sliders[0]["aria"]["label"], "Ambient lane height");
}
