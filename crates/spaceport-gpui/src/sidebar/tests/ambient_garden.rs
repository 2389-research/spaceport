//! The fleet garden's pointer, and the two rules that keep it a decoration: it
//! is only reached inside the gap the rows leave, so a click on a row is the
//! row's own, and the only thing it may read about an agent is the state the
//! rows already announce.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::SpaceportWindow;
use crate::menu::Page;
use crate::sidebar::layout_tests::{fixture_window, full_draw, run_frames, snapshot};
use crate::state::ConnectionStatus;
use gpui::{
    Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, point, px,
    size,
};
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};
use spaceport_settings::Ambient;
use spaceport_sidebar::ambient::garden;
use std::sync::Arc;
use std::time::Duration;

/// A window whose sidebar draws the fleet garden over `agents`, each status
/// applied to the pane at its index: `p0`, `p1`, and so on.
fn window_with<'a>(
    agents: &[AgentStatus],
    cx: &'a mut TestAppContext,
) -> (Entity<SpaceportWindow>, &'a mut VisualTestContext) {
    let statuses = agents.to_vec();
    let (panel, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = Ambient::Garden;
        let mut listing = snapshot(2);
        for (index, status) in statuses.iter().enumerate() {
            if let Some(agent) = listing.agents.get_mut(index) {
                agent.agent_status = *status;
            }
        }
        view.live.snapshot = Some(Arc::new(listing));
        view.live.status = ConnectionStatus::Connected;
        view
    });
    cx.simulate_resize(size(px(1000.), px(800.)));
    (panel, cx)
}

/// The window laid out, with the garden's creatures drawn, so the pointer has
/// somewhere to land.
fn drawn<'a>(
    agents: &[AgentStatus],
    cx: &'a mut TestAppContext,
) -> (Entity<SpaceportWindow>, &'a mut VisualTestContext) {
    let (panel, cx) = window_with(agents, cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    (panel, cx)
}

/// The creatures the garden's last frame drew, as the playfield keeps them.
fn creatures(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Vec<garden::Glyph> {
    panel.read_with(cx, |panel, cx| panel.ambient_view.read(cx).garden_glyphs())
}

/// Where the garden put `pane`, in window pixels.
fn creature_at(
    panel: &Entity<SpaceportWindow>,
    pane: &str,
    cx: &mut VisualTestContext,
) -> Point<Pixels> {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the garden draws its creatures");
    // The gap's own top in the frame's pixels, which is where its box begins.
    let clip = f32::from(gap.top() - layer.top());
    let glyph = creatures(panel, cx)
        .into_iter()
        .find(|glyph| glyph.pane == pane)
        .unwrap_or_else(|| panic!("the garden drew no creature for {pane}"));
    point(
        layer.left() + px(glyph.at.0),
        gap.top() + px(glyph.at.1 - clip),
    )
}

/// What the window's two views have drawn so far.
fn counts(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> (usize, usize) {
    panel.read_with(cx, |panel, cx| {
        (
            panel.sidebar_view.read(cx).renders,
            panel.ambient_view.read(cx).renders,
        )
    })
}

/// The click the garden's playfield is still settling, as it keeps it.
fn touch(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<garden::Touch> {
    panel.read_with(cx, |panel, cx| panel.ambient_view.read(cx).garden_touch())
}

/// Where the playfield's press landed, in the frame's own pixels.
fn press(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<(f32, f32)> {
    panel.read_with(cx, |panel, cx| panel.ambient_view.read(cx).garden_press())
}

/// Where the playfield's last release landed, in the frame's own pixels.
fn release(panel: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<(f32, f32)> {
    panel.read_with(cx, |panel, cx| panel.ambient_view.read(cx).garden_release())
}

/// Where `at`, in window pixels, is in the frame's own pixels: what the
/// playfield reports for a press or a release there.
fn panel_point(at: Point<Pixels>, cx: &mut VisualTestContext) -> (f32, f32) {
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the garden draws its creatures");
    // The gap's own top in the frame's pixels, which is where its box begins.
    let clip = f32::from(gap.top() - layer.top());
    (
        f32::from(at.x - layer.left()),
        f32::from(at.y - gap.top()) + clip,
    )
}

/// Every edge the playfield reports lands where the pointer did, within a
/// pixel: the frame's own pixels are the panel's, offset by the gap's top.
fn assert_edge(edge: Option<(f32, f32)>, at: Point<Pixels>, cx: &mut VisualTestContext) {
    let wanted = panel_point(at, cx);
    let edge = edge.expect("the pointer reached the playfield");
    assert!(
        (edge.0 - wanted.0).abs() < 1. && (edge.1 - wanted.1).abs() < 1.,
        "the edge landed at {edge:?} rather than {wanted:?}"
    );
}

/// A click on a creature opens the row that creature stands for, and nothing
/// else: the garden's one action is the row's own visit, reached by pointer.
#[gpui::test]
fn a_click_on_a_creature_opens_its_row(cx: &mut TestAppContext) {
    // Idle creatures hold their spot, so the pointer lands on the one the frame
    // pins rather than on a scurry.
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    let at = creature_at(&panel, "p0", cx);
    cx.simulate_click(at, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Pane("p0".into())),
            "the creature's row is the agent's own visit"
        );
        assert_eq!(panel.selected_endpoint, 0);
        assert_eq!(
            panel.menu.page, None,
            "a click on a creature opened the gallery"
        );
    });

    // The other creature is another agent's row.
    let at = creature_at(&panel, "p1", cx);
    cx.simulate_click(at, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Pane("p1".into()))
        );
    });
}

/// A held garden still takes the pointer: under reduced motion the scene asks for
/// no frames at all, so its listeners are the ones its last paint left, and a
/// click still reaches the creature it lands on.
#[gpui::test]
fn a_click_lands_on_a_garden_that_is_not_drawing(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Blocked], cx);
    let (rows, scene) = counts(&panel, cx);
    // Frames pass with nothing to animate, so the scene's own view draws no
    // frame of its own.
    run_frames(cx, 3, Duration::from_millis(150));
    let (rows_held, scene_held) = counts(&panel, cx);
    assert_eq!(
        (rows_held, scene_held),
        (rows, scene),
        "the held garden drew"
    );
    let at = creature_at(&panel, "p1", cx);
    run_frames(cx, 2, Duration::from_millis(150));
    cx.simulate_click(at, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Pane("p1".into())),
            "a held garden took no pointer"
        );
    });
}

/// A click in the playfield that holds no creature ripples where it landed and
/// opens the ambient gallery: the row is untouched, and the click is both the
/// garden's ripple and the gallery's opening.
#[gpui::test]
fn a_click_on_empty_playfield_ripples_and_opens_the_gallery(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the garden draws its creatures");
    // A corner of the gap: every creature is held `EDGE` pixels clear of the
    // gap's own edges, which is further than the reach the playfield tests a
    // creature with, so this point belongs to no creature.
    let corner = point(layer.left() + px(2.), gap.top() + px(2.));
    cx.simulate_click(corner, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(panel.pending_navigation, None, "the gap opened a row");
        assert_eq!(
            panel.menu.page,
            Some(Page::AmbientStyle),
            "the empty playfield opened no gallery"
        );
    });
    match touch(&panel, cx) {
        Some(garden::Touch::Ripple { .. }) => {}
        other => panic!("the click in the gap left no ripple: {other:?}"),
    }
}

/// Rows win their own clicks with the garden on: a click on a workspace row
/// selects that workspace, exactly as it does with the style off, and the
/// garden never reports the agent a creature would have opened.
#[gpui::test]
fn a_click_on_a_row_is_still_the_row_s_own(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let row = cx
        .debug_bounds("row-herdr")
        .expect("the fixture's first workspace row is drawn")
        .center();
    cx.simulate_click(row, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Workspace("w0".into())),
            "the row took the click the garden could have taken"
        );
    });
}

/// Hover draws the scene's own view and never the rows: with the loop held, a
/// pointer over a creature redraws the garden once, moving about inside the same
/// creature's spot has nothing new to show, and leaving is worth a frame again
/// so the highlight can go. The rows' own view is never drawn for any of it.
#[gpui::test]
fn a_hover_redraws_the_garden_and_not_the_rows(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Blocked], cx);
    assert!(
        cx.debug_bounds("sidebar-ambient-gap").is_some(),
        "a held garden still reads"
    );
    // Well clear of the creature, so the pointer arrives from off it.
    let away = creature_at(&panel, "p1", cx) + point(px(60.), px(60.));
    cx.simulate_mouse_move(away, None, Modifiers::default());
    let at = creature_at(&panel, "p0", cx);
    let (rows, scene) = counts(&panel, cx);

    cx.simulate_mouse_move(at, None, Modifiers::default());
    let (rows_after, scene_after) = counts(&panel, cx);
    assert_eq!(rows_after, rows, "a hover redrew the sidebar's rows");
    assert!(
        scene_after > scene,
        "the garden did not draw the creature the pointer is on: {scene} -> {scene_after}"
    );

    // A nudge inside the same creature's reach changes nothing the frame draws.
    cx.simulate_mouse_move(at + point(px(1.), px(1.)), None, Modifiers::default());
    let (rows_later, scene_later) = counts(&panel, cx);
    assert_eq!(rows_later, rows, "a hover redrew the sidebar's rows");
    assert_eq!(
        scene_later, scene_after,
        "the garden drew again inside one creature"
    );

    // Leaving the creature is worth a frame again, so the highlight can go.
    cx.simulate_mouse_move(away, None, Modifiers::default());
    let (rows_left, scene_left) = counts(&panel, cx);
    assert_eq!(rows_left, rows, "a hover redrew the sidebar's rows");
    assert!(
        scene_left > scene_after,
        "the garden kept the highlight after the pointer left"
    );
}

/// Sixty ticks of the game leave the sidebar's own view where it was: the
/// garden's loop draws in the scene's view alone, so however much the creatures
/// scurry and raise a paw, the cached rows of a workspace list are not rebuilt
/// sixty times a second.
#[gpui::test]
fn sixty_ticks_of_the_garden_leave_the_rows_where_they_were(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Working, AgentStatus::Blocked], cx);
    let (rows, scene) = counts(&panel, cx);
    // One second of the ambient loop, a frame every sixtieth of a second.
    run_frames(cx, 60, Duration::from_millis(16));
    let (rows_after, scene_after) = counts(&panel, cx);
    assert_eq!(
        rows_after, rows,
        "sixty ticks redrew the sidebar's rows: {rows} -> {rows_after}"
    );
    assert!(
        scene_after > scene,
        "the garden drew no tick of its own: {scene} -> {scene_after}"
    );
}

/// What a scene may read about an agent is its state and its row: two snapshots
/// that differ only in the words a person reads — a name, a title, a workspace
/// label — are one fleet and one frame.
#[gpui::test]
fn two_snapshots_differing_only_in_their_words_draw_one_frame(cx: &mut TestAppContext) {
    let (panel, cx) = window_with(&[AgentStatus::Working, AgentStatus::Idle], cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    let (fleet, occupied) = cx.update(|_, cx| {
        let panel = panel.read(cx);
        (
            panel.ambient_fleet(),
            panel
                .ambient_occupancy
                .occupied()
                .expect("a measured panel"),
        )
    });

    // The same snapshot with every name, title and command renamed.
    let renamed = cx.update(|_, cx| {
        let listing = panel.read(cx).live.snapshot.clone().expect("a snapshot");
        let mut renamed: ClientShellSnapshot = (*listing).clone();
        for (index, agent) in renamed.agents.iter_mut().enumerate() {
            agent.name = Some(format!("renamed {index}"));
            agent.display_agent = Some(format!("another agent {index}"));
            agent.title = Some(format!("a title {index}"));
            agent.terminal_title = Some(format!("$ a command {index}"));
        }
        panel.update(cx, |panel, cx| {
            panel.live.snapshot = Some(Arc::new(renamed));
            cx.notify();
        });
        panel.read(cx).ambient_fleet()
    });
    assert_eq!(renamed, fleet, "the fleet took a word from the snapshot");
    assert_eq!(
        garden::frame(
            &renamed,
            occupied.width,
            occupied.height,
            3.,
            &occupied.bands,
            None
        ),
        garden::frame(
            &fleet,
            occupied.width,
            occupied.height,
            3.,
            &occupied.bands,
            None
        ),
        "the garden drew the words"
    );
}

/// A click is a press and a release on the same creature: a press in the gap
/// that happens to let go over a creature is not a click on it, so a drag never
/// navigates and never moves the focus a deliberate row click would.
#[gpui::test]
fn a_press_in_the_gap_and_a_release_on_a_creature_open_nothing(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the garden draws its creatures");
    let corner = point(layer.left() + px(2.), gap.top() + px(2.));
    let at = creature_at(&panel, "p0", cx);
    cx.simulate_mouse_down(corner, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation, None,
            "a drag from the gap opened a row"
        );
        assert_eq!(
            panel.menu.page, None,
            "a drag from the gap opened the gallery"
        );
    });
}

/// A press and a release on the same creature is the click it looks like, so
/// requiring both has not taken the garden's one action away.
#[gpui::test]
fn a_press_and_a_release_on_one_creature_open_its_row(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    let at = creature_at(&panel, "p1", cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Pane("p1".into()))
        );
        assert_eq!(
            panel.menu.page, None,
            "a click on a creature opened the gallery"
        );
    });
}

/// A tall window over a blocked creature, `p0`, and the top of the head it shows
/// well out of its spot, in window pixels.
fn head_out_of_its_spot(
    cx: &mut TestAppContext,
) -> (
    Entity<SpaceportWindow>,
    Point<Pixels>,
    &mut VisualTestContext,
) {
    let (panel, cx) = drawn(&[AgentStatus::Blocked, AgentStatus::Idle], cx);
    // A tall gap is a deep one, whose near creatures are drawn large. The rows
    // take a frame to report the room they leave, so measure once that settles.
    cx.simulate_resize(size(px(1000.), px(1_400.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    run_frames(cx, 2, Duration::from_millis(20));
    let spot = creature_at(&panel, "p0", cx);
    let place = panel_point(spot, cx);
    let playfield = garden::Playfield::default();
    playfield.note(creatures(&panel, cx).into());
    // The highest point over its spot that is still the creature.
    let up = (0..40)
        .rev()
        .map(|up| up as f32)
        .find(|up| {
            let under = playfield.under((place.0, place.1 - up));
            under.is_some_and(|glyph| glyph.pane == "p0")
        })
        .unwrap();
    assert!(up > 13., "its head reaches only {up} pixels up");
    let head = point(spot.x, spot.y - px(up - 1.));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert_eq!(creature_at(&panel, "p0", cx), spot, "the garden moved");
    (panel, head, cx)
}

/// A blocked creature stands up well out of its spot, and a click on the head it
/// shows there opens its row.
#[gpui::test]
fn a_click_on_a_head_out_of_its_spot_opens_its_row(cx: &mut TestAppContext) {
    let (panel, head, cx) = head_out_of_its_spot(cx);
    cx.simulate_click(head, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Pane("p0".into()))
        );
        assert_eq!(panel.menu.page, None, "the click missed the creature");
    });
}

/// A press on that head opens the row even when the creature has sat down again
/// by the time the button comes up.
#[gpui::test]
fn a_creature_that_sits_down_under_the_button_opens_its_row(cx: &mut TestAppContext) {
    let (panel, head, cx) = head_out_of_its_spot(cx);
    cx.simulate_mouse_down(head, MouseButton::Left, Modifiers::default());
    panel.update(cx, |panel, cx| {
        let mut listing = snapshot(2);
        listing.agents[0].agent_status = AgentStatus::Idle;
        panel.live.snapshot = Some(Arc::new(listing));
        cx.notify();
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let place = panel_point(head, cx);
    let playfield = garden::Playfield::default();
    playfield.note(creatures(&panel, cx).into());
    assert_eq!(playfield.under(place), None, "it still stands there");
    cx.simulate_mouse_up(head, MouseButton::Left, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Pane("p0".into()))
        );
    });
}

/// A press inside the gap reaches the cartridge with its own place, and the
/// release that ends it is the playfield's other edge: a press and a release
/// there and back is a ripple where it landed and opens the gallery, and the
/// press is spent by the release that pairs with it.
#[gpui::test]
fn a_press_and_release_in_the_gap_reach_the_cartridge(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the garden draws its creatures");
    let corner = point(layer.left() + px(2.), gap.top() + px(2.));
    cx.simulate_mouse_down(corner, MouseButton::Left, Modifiers::default());
    assert_edge(press(&panel, cx), corner, cx);
    assert_eq!(
        release(&panel, cx),
        None,
        "the release edge moved before the release"
    );
    assert_eq!(touch(&panel, cx), None, "a press alone left a click");

    cx.simulate_mouse_up(corner, MouseButton::Left, Modifiers::default());
    assert_eq!(press(&panel, cx), None, "the press outlived its release");
    assert_edge(release(&panel, cx), corner, cx);
    panel.read_with(cx, |panel, _| {
        assert_eq!(panel.pending_navigation, None, "the gap opened a row");
        assert_eq!(
            panel.menu.page,
            Some(Page::AmbientStyle),
            "the same click opened the gallery"
        );
    });
    match touch(&panel, cx) {
        Some(garden::Touch::Ripple { place, .. }) => assert_edge(Some(place), corner, cx),
        other => panic!("the click in the gap left {other:?}"),
    }
}

/// A click under reduced motion leaves no touch: the held frame's clock stays
/// at zero, so a nudge or a ripple stamped on it would never age and the held
/// frame would show it forever. A click on an empty spot of the gap opens no
/// row and settles nothing, and opens the gallery as any other click there
/// does; a later redraw of the held frame keeps that true.
#[gpui::test]
fn a_click_in_the_held_garden_leaves_no_touch(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the garden draws its creatures");
    let corner = point(layer.left() + px(2.), gap.top() + px(2.));
    cx.simulate_click(corner, Modifiers::default());
    assert_eq!(
        touch(&panel, cx),
        None,
        "a click in the held garden left a touch that can never settle"
    );
    panel.read_with(cx, |panel, _| {
        assert_eq!(panel.pending_navigation, None, "the gap opened a row");
        assert_eq!(
            panel.menu.page,
            Some(Page::AmbientStyle),
            "the held garden's gap click opened no gallery"
        );
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert_eq!(
        touch(&panel, cx),
        None,
        "the held frame kept the click across a redraw"
    );
}

/// A click on a creature is still the row's own visit and is the garden's too:
/// it opens that agent's row exactly as it always has, and nudges the creature
/// it landed on.
#[gpui::test]
fn a_click_on_a_creature_opens_its_row_and_nudges_it(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    let at = creature_at(&panel, "p1", cx);
    cx.simulate_click(at, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Pane("p1".into())),
            "the creature's click stopped opening its row"
        );
        assert_eq!(
            panel.menu.page, None,
            "a click on a creature opened the gallery"
        );
    });
    match touch(&panel, cx) {
        Some(garden::Touch::Nudge { pane, .. }) => assert_eq!(pane, "p1"),
        other => panic!("the click on a creature left {other:?}"),
    }
}

/// A row keeps every click outside the gap: the workspace row selects as it
/// always has, and the playfield saw nothing of it — not even a press, because
/// both edges landed outside the gap.
#[gpui::test]
fn a_click_on_a_row_leaves_the_playfield_nothing(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let row = cx
        .debug_bounds("row-herdr")
        .expect("the fixture's first workspace row is drawn")
        .center();
    cx.simulate_click(row, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation,
            Some(crate::NavigationTarget::Workspace("w0".into())),
            "the row did not take its own click"
        );
        assert_eq!(panel.menu.page, None, "a row's click opened the gallery");
    });
    assert_eq!(
        (press(&panel, cx), release(&panel, cx)),
        (None, None),
        "a row's click reached the playfield"
    );
    assert_eq!(
        touch(&panel, cx),
        None,
        "a row's click left a click in the gap"
    );
}

/// A press that wanders is a drag, not a click: it leaves the garden as it was,
/// however the release happened to land.
#[gpui::test]
fn a_drag_from_the_gap_leaves_no_click(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the garden draws its creatures");
    let corner = point(layer.left() + px(2.), gap.top() + px(2.));
    cx.simulate_mouse_down(corner, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(
        corner + point(px(40.), px(40.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    assert_eq!(touch(&panel, cx), None, "a drag left a click in the gap");
    panel.read_with(cx, |panel, _| {
        assert_eq!(panel.pending_navigation, None, "a drag opened a row");
        assert_eq!(panel.menu.page, None, "a drag opened the gallery");
    });
}

/// A fleet change reaches a garden that is not drawing: under reduced motion
/// the scene holds its first frame, so without the fleet's own notify it kept a
/// creature whose row had gone, and a click on it opened a pane that was gone
/// with the row.
#[gpui::test]
fn a_held_garden_drops_a_creature_whose_row_went_away(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    let dead = creature_at(&panel, "p1", cx);
    // The held frame settles, so no frame of the animation is left to draw and
    // only the fleet's own notify can reach the garden.
    run_frames(cx, 3, Duration::from_millis(150));
    let (rows, scene) = counts(&panel, cx);
    assert!(
        creatures(&panel, cx).iter().any(|glyph| glyph.pane == "p1"),
        "the garden drew no creature for p1"
    );

    cx.update(|_, cx| {
        let listing = panel.read(cx).live.snapshot.clone().expect("a snapshot");
        let mut pruned: ClientShellSnapshot = (*listing).clone();
        pruned.agents.retain(|agent| agent.pane_id != "p1");
        panel.update(cx, |panel, cx| {
            panel.live.snapshot = Some(Arc::new(pruned));
            panel.see_ambient_fleet(cx);
        });
    });
    run_frames(cx, 2, Duration::from_millis(150));
    let (rows_after, scene_after) = counts(&panel, cx);
    assert!(
        scene_after > scene,
        "the fleet change drew no frame: {scene} -> {scene_after}"
    );
    assert_eq!(rows_after, rows, "the fleet change redrew the rows");
    panel.read_with(cx, |panel, cx| {
        assert!(
            !panel
                .ambient_view
                .read(cx)
                .garden_glyphs()
                .iter()
                .any(|glyph| glyph.pane == "p1"),
            "the held garden kept a creature whose row had gone"
        );
    });

    cx.simulate_click(dead, Modifiers::default());
    panel.read_with(cx, |panel, _| {
        assert_eq!(
            panel.pending_navigation, None,
            "a click opened a pane that was gone"
        );
        assert_eq!(
            panel.menu.page,
            Some(Page::AmbientStyle),
            "the spot the creature left is empty gap, which opens the gallery"
        );
    });
}

/// A style that leaves the garden drops the playfield with it, so the scene
/// that replaces it holds no creature and nothing of the pointer or of a click.
#[gpui::test]
fn leaving_the_garden_drops_its_playfield(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    assert!(
        !creatures(&panel, cx).is_empty(),
        "the garden drew no creature"
    );
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the garden draws its creatures");
    cx.simulate_click(
        point(layer.left() + px(2.), gap.top() + px(2.)),
        Modifiers::default(),
    );
    // The gap click opens the gallery; dismiss it so the style change below is
    // the only thing the frame answers to.
    panel.update_in(cx, |panel, window, cx| panel.dismiss_menu(window, cx));
    assert!(
        touch(&panel, cx).is_some(),
        "the click never reached the garden"
    );
    panel.update(cx, |panel, cx| {
        panel.config.sidebar_style.ambient = Ambient::Beacon;
        cx.notify();
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(
        creatures(&panel, cx).is_empty(),
        "the playfield outlived the garden"
    );
    assert_eq!(touch(&panel, cx), None, "a click outlived the garden");
}

/// A click is spent once it has settled: it is drawn by the frames after it and
/// dropped by the frame past its second, so the loop's own repeat twelve seconds
/// later cannot draw it a second time.
#[gpui::test]
fn a_click_is_spent_once_it_has_settled(cx: &mut TestAppContext) {
    let (panel, cx) = drawn(&[AgentStatus::Idle, AgentStatus::Idle], cx);
    let layer = cx
        .debug_bounds("sidebar-ambient")
        .expect("the scene is drawn");
    let gap = cx
        .debug_bounds("sidebar-ambient-gap")
        .expect("the garden draws its creatures");
    cx.simulate_click(
        point(layer.left() + px(2.), gap.top() + px(2.)),
        Modifiers::default(),
    );
    // The gap click opens the gallery; dismiss it so the frames below draw the
    // garden alone.
    panel.update_in(cx, |panel, window, cx| panel.dismiss_menu(window, cx));
    assert!(
        touch(&panel, cx).is_some(),
        "the click never reached the garden"
    );
    // A second and a half of the loop, in frames the animation still draws.
    run_frames(cx, 5, Duration::from_millis(300));
    assert_eq!(touch(&panel, cx), None, "the click outlived its second");
    // The loop repeats every twelve seconds, and a click kept past its own
    // second would be drawn again there.
    run_frames(cx, 25, Duration::from_millis(500));
    assert_eq!(
        touch(&panel, cx),
        None,
        "the loop drew a spent click a second time"
    );
}
