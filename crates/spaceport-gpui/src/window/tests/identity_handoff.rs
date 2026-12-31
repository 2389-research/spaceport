// ABOUTME: Pins MT-01 and MT-02 in a window: the fold's clock, reversal, an owner change, load.
// ABOUTME: The travel itself is pinned in identity/tests/handoff.rs; here it is the frame.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::controls::Command;
use crate::identity::degrade::Level;
use crate::identity::handoff::FOLD;
use crate::sidebar::layout_tests::{fixture_window, full_draw, snapshot};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, px, size};
use spaceport_client::protocol::{
    ClientShellSnapshot, FrameData, PaneSurfaceFrame, PaneSurfacePane, SurfaceRect,
};
use std::sync::Arc;
use std::time::Duration;

/// A window drawing one focused agent pane filling a `cols` × `rows` frame.
fn window(
    cols: u16,
    rows: u16,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        let mut shown = snapshot(1);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        shown.focused_pane_id = Some("p0".into());
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(surface(&shown, "p0", cols, rows)));
        view.config.session_identity.enabled = true;
        view.live.supports_copy_search = true;
        view.active = true;
        view
    });
    cx.update(|window, cx| {
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    cx.simulate_resize(size(px(1_200.), px(720.)));
    // The window's own clock is moved well ahead of the wall clock first, so
    // the gaps the frames below time are the steps given here and never how
    // long a slow run took between two draws: a loaded runner's real gaps
    // would otherwise shed MT-02's rungs to Frozen and snap a travel the test
    // watches move.
    view.update(cx, |view, _| {
        let ahead = view.identity_now() + Duration::from_secs(3_600);
        view.identity_advance_to(ahead);
    });
    draw(cx);
    (view, cx)
}

/// The frame one focused Herdr 1 agent pane fills.
fn surface(snapshot: &ClientShellSnapshot, pane: &str, cols: u16, rows: u16) -> PaneSurfaceFrame {
    let rect = SurfaceRect {
        x: 0,
        y: 0,
        width: cols,
        height: rows,
    };
    PaneSurfaceFrame {
        boot_id: snapshot.boot_id.clone(),
        projection_revision: snapshot.revision,
        surface_revision: 1,
        frame: FrameData {
            width: cols,
            height: rows,
            cells: Vec::new(),
            cursor: None,
            hyperlinks: Vec::new(),
            graphics: Vec::new(),
        },
        panes: vec![PaneSurfacePane {
            pane_id: pane.into(),
            content_revision: 1,
            rect,
            inner_rect: rect,
            scrollbar_rect: None,
            scroll: None,
            focused: true,
            mouse_reporting: false,
            sgr_pixel_mouse: false,
            alternate_screen_active: false,
            pixel_width: 0,
            pixel_height: 0,
        }],
        splits: Vec::new(),
        popup: None,
        graphics: Default::default(),
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

/// Runs one command and draws what it changed.
fn run(view: &Entity<SpaceportWindow>, command: Command, cx: &mut VisualTestContext) {
    cx.update(|window, cx| view.update(cx, |view, cx| view.command(command, window, cx)));
    draw(cx);
}

/// The motion clock moved on by `step`, as a later frame of the window reads it.
fn advance(view: &Entity<SpaceportWindow>, step: Duration, cx: &mut VisualTestContext) {
    let now = view.read_with(cx, |view, _| view.identity_now()) + step;
    cx.update(|_, cx| view.update(cx, |view, _| view.identity_advance_to(now)));
    draw(cx);
}

/// The plate's box on screen this frame.
fn plate(cx: &mut VisualTestContext) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds("identity-badge")
        .expect("the badge is drawn")
}

/// A click on the badge's plate, in whatever shape it is drawn.
fn click_badge(cx: &mut VisualTestContext) {
    let at = plate(cx).center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    draw(cx);
}

/// Whether the expanded plate's project line is on screen.
fn project_drawn(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("identity-project").is_some()
}

/// Whether the folded tab's initials are on screen.
fn initials_drawn(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("identity-initials").is_some()
}

/// The reader picks the pane `pane`: the window's frame on it, as selecting the
/// other session in the sidebar does.
fn focus(view: &Entity<SpaceportWindow>, pane: &str, cx: &mut VisualTestContext) {
    view.update(cx, |view, _| {
        let mut shown = (*view.live.snapshot.clone().expect("a snapshot")).clone();
        shown.focused_pane_id = Some(pane.into());
        shown.focused_workspace_id = Some(if pane == "p0" { "w0" } else { "w1" }.into());
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(surface(&shown, pane, 100, 30)));
    });
    draw(cx);
}

#[gpui::test]
fn a_click_folds_the_plate_over_the_folds_own_155ms(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    assert!(project_drawn(cx), "the expanded plate is up at rest");
    let full = plate(cx);
    click_badge(cx);
    // The frame the click lands on holds one identity, never two and never
    // none, and the shape it is cut to is the plate's own or inside it: the
    // fold starts where the corner was.
    assert_ne!(
        project_drawn(cx),
        initials_drawn(cx),
        "two identities, or none, on one plate"
    );
    let started = plate(cx);
    assert!(started.size.width <= full.size.width && started.size.height <= full.size.height);
    assert_eq!(started.right(), full.right(), "the anchor moved");
    assert_eq!(started.top(), full.top(), "the anchor moved");
    // Past the swap the tab's initials are up, in a shape the fold is cutting.
    advance(&view, Duration::from_millis(60), cx);
    assert!(initials_drawn(cx), "the tab's words arrive at 48 ms");
    assert!(!project_drawn(cx), "the plate's words are gone");
    let midway = plate(cx);
    assert!(midway.size.width < full.size.width, "the shape is folding");
    assert_eq!(
        midway.right(),
        full.right(),
        "the anchor's right edge moved"
    );
    assert_eq!(midway.top(), full.top(), "the anchor's top edge moved");
    // The fold is over at 155 ms, and what is left is the measured tab.
    advance(&view, FOLD, cx);
    let tab = plate(cx);
    assert_eq!(tab.size.height, px(32.));
    assert!(tab.size.width >= px(112.) && tab.size.width <= px(240.));
    assert_eq!(tab.right(), full.right());
    assert_eq!(tab.top(), full.top());
    assert!(!view.read_with(cx, |view, _| view.identity_moving()));
}

#[gpui::test]
fn a_repeated_toggle_turns_the_plate_round_from_where_it_is(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    let full = plate(cx).size.width;
    click_badge(cx);
    advance(&view, Duration::from_millis(70), cx);
    let before = plate(cx);
    assert!(before.size.width < full);
    // The second click asks for the plate again while the fold is still
    // running: the shape picks up where it is, with no jump back to an end.
    click_badge(cx);
    let after = plate(cx);
    let moved = (after.size.width - before.size.width).as_f32().abs();
    assert!(moved < 3., "the reversal jumped {moved} px");
    assert_eq!(after.right(), before.right());
    assert_eq!(after.top(), before.top());
    // And it takes the reveal's own 195 ms to reach the plate.
    advance(&view, Duration::from_millis(195), cx);
    assert_eq!(plate(cx).size.width, full);
    assert!(project_drawn(cx));
}

#[gpui::test]
fn a_session_switch_ends_the_travel_and_binds_at_once(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    let (first_label, first) = view
        .read_with(cx, |view, _| view.identity_drawn_label())
        .expect("the badge names a session");
    click_badge(cx);
    advance(&view, Duration::from_millis(70), cx);
    // The reader picks the other session: the corner binds to it on the frame
    // the switch lands on, with no travel carrying the old words across.
    focus(&view, "p1", cx);
    let (label, drawn) = view
        .read_with(cx, |view, _| view.identity_drawn_label())
        .expect("the badge names a session");
    assert_ne!(drawn, first, "the old session's words were still up");
    assert_ne!(label, first_label);
    let bound = plate(cx);
    // Nothing is travelling: the next frame draws the same plate, and a frame
    // long after the longest reveal draws it too.
    advance(&view, Duration::from_millis(300), cx);
    assert_eq!(plate(cx), bound, "a session switch never waits");
    assert!(!view.read_with(cx, |view, _| view.identity_moving()));
}

#[gpui::test]
fn still_motion_never_travels(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    view.update(cx, |view, _| {
        view.config.session_identity.motion = spaceport_settings::Motion::Still;
    });
    draw(cx);
    click_badge(cx);
    // The tab is drawn on the frame the click lands on.
    assert_eq!(plate(cx).size.height, px(32.));
    assert!(initials_drawn(cx));
    assert!(!project_drawn(cx));
}

#[gpui::test]
fn a_forced_heavy_load_sheds_the_decoration_and_keeps_the_words_and_the_click(
    cx: &mut TestAppContext,
) {
    let (view, cx) = window(100, 30, cx);
    let level = |view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| view.identity_level())
    };
    let mut rungs = vec![level(&view, cx)];
    // Frames this far apart are the forced heavy load: a travel timed by them
    // cannot hold the rate it asks for, so it sheds a rung at a time (MT-02).
    for gap in [40_u64, 60, 120] {
        for _ in 0..6 {
            run(&view, Command::ToggleSessionIdentitySize, cx);
            for _ in 0..4 {
                advance(&view, Duration::from_millis(gap), cx);
            }
            let now = level(&view, cx);
            if rungs.last() != Some(&now) {
                rungs.push(now);
            }
            if now == Level::Frozen {
                break;
            }
        }
        if level(&view, cx) == Level::Frozen {
            break;
        }
    }
    assert_eq!(
        rungs,
        vec![
            Level::Full,
            Level::NoTrail,
            Level::SlowCadence,
            Level::Frozen
        ],
        "the corner sheds in MT-02's order, one rung at a time"
    );
    // Frozen: a density change snaps, and the plate is the one the ladder
    // measured on the frame it changed.
    run(&view, Command::ToggleSessionIdentitySize, cx);
    assert!(!view.read_with(cx, |view, _| view.identity_moving()));
    // Through all of it the plate kept its words, and the pointer still folds
    // it: nothing shed was the identity itself.
    assert!(
        cx.debug_bounds("identity-host").is_some(),
        "the host is still on the plate"
    );
    let before = view.read_with(cx, |view, _| view.identity_size());
    click_badge(cx);
    assert_ne!(
        view.read_with(cx, |view, _| view.identity_size()),
        before,
        "the click still folds the plate"
    );
}

#[gpui::test]
fn the_opaque_material_keeps_the_text_and_the_press(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    let plate_before = plate(cx);
    let code = cx.debug_bounds("identity-code").is_some();
    view.update(cx, |view, _| view.identity_pose_level(Level::Opaque));
    draw(cx);
    // MT-02's last step changes one thing: the material. The plate, the words
    // and the press are where they were.
    assert_eq!(plate(cx), plate_before);
    assert_eq!(cx.debug_bounds("identity-code").is_some(), code);
    assert!(cx.debug_bounds("identity-host").is_some());
    let before = view.read_with(cx, |view, _| view.identity_size());
    click_badge(cx);
    assert_ne!(view.read_with(cx, |view, _| view.identity_size()), before);
}

#[gpui::test]
fn the_governor_records_the_rungs_a_forced_heavy_run_sheds(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    // A window records nothing unless it was asked to, and a test asks the way
    // a native trace does (issue #1850).
    assert!(!view.read_with(cx, |view, _| view.identity_recording()));
    view.update(cx, |view, _| view.identity_record_transitions());
    assert!(view.read_with(cx, |view, _| view.identity_recording()));
    for gap in [40_u64, 60, 120] {
        for _ in 0..6 {
            run(&view, Command::ToggleSessionIdentitySize, cx);
            for _ in 0..4 {
                advance(&view, Duration::from_millis(gap), cx);
            }
            if view.read_with(cx, |view, _| view.identity_level()) == Level::Frozen {
                break;
            }
        }
        if view.read_with(cx, |view, _| view.identity_level()) == Level::Frozen {
            break;
        }
    }
    let recorded = view.read_with(cx, |view, _| view.identity_transitions());
    let rungs: Vec<Level> = recorded.iter().map(|change| change.level).collect();
    assert_eq!(
        rungs,
        vec![Level::NoTrail, Level::SlowCadence, Level::Frozen],
        "the record names each rung the run shed, in order"
    );
    // Each change carries the frame that made it and the frames before it: a
    // rung is shed on a cost, never on a level nobody timed.
    assert!(
        recorded
            .iter()
            .all(|change| change.cost >= crate::identity::degrade::budget(change.level)),
        "every recorded change was made by a frame heavy for its new rung: {recorded:?}"
    );
    assert!(
        recorded
            .iter()
            .all(|change| change.worst >= change.cost || change.frames == 0),
        "the rung's heaviest frame is its own or heavier: {recorded:?}"
    );
    assert!(
        recorded.windows(2).all(|pair| pair[1].at > pair[0].at),
        "the record is in the order the frames were drawn: {recorded:?}"
    );
}
