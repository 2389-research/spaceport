// ABOUTME: Pins the identity's wiring in a window: where the badge mounts, Zen, an inactive window.
// ABOUTME: A GPUI test: the ladder itself and its restore clock are pinned in identity/tests/fit.rs.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::controls::Command;
use crate::identity::display::Density;
use crate::sidebar::layout_tests::{fixture_window, full_draw, snapshot};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use spaceport_client::protocol::{
    ClientShellSnapshot, FrameData, PaneSurfaceFrame, PaneSurfacePane, SurfaceRect,
};
use spaceport_settings::Treatment;

/// A window whose identity is switched on, drawing one agent pane that fills a
/// `cols` × `rows` frame.
fn window(
    cols: u16,
    rows: u16,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    window_with(cols, rows, Treatment::CALLSIGN, cx)
}

/// The same window drawing the identity in `treatment`.
fn window_with(
    cols: u16,
    rows: u16,
    treatment: Treatment,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        let mut shown = snapshot(1);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        shown.focused_pane_id = Some("p0".into());
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(surface(&shown, cols, rows)));
        view.config.session_identity.enabled = true;
        view.config.session_identity.treatment = treatment;
        view.active = true;
        view
    });
    cx.simulate_resize(size(px(1_200.), px(720.)));
    draw(cx);
    (view, cx)
}

/// The frame one focused Herdr 1 agent pane fills.
fn surface(snapshot: &ClientShellSnapshot, cols: u16, rows: u16) -> PaneSurfaceFrame {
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
            pane_id: "p0".into(),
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
fn advance(view: &Entity<SpaceportWindow>, step: std::time::Duration, cx: &mut VisualTestContext) {
    let now = view.read_with(cx, |view, _| view.identity_now()) + step;
    cx.update(|_, cx| view.update(cx, |view, _| view.identity_advance_to(now)));
    draw(cx);
}

/// Replaces the frame the window shows, as a resize of the daemon's grid does.
fn reframe(view: &Entity<SpaceportWindow>, cols: u16, rows: u16, cx: &mut VisualTestContext) {
    view.update(cx, |view, _| {
        let shown = view.live.snapshot.clone().expect("a snapshot");
        view.live.surface = Some(Arc::new(surface(&shown, cols, rows)));
    });
    draw(cx);
}

/// The size of the window's cells box, as the canvas under it reports it.
fn cells(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> gpui::Bounds<gpui::Pixels> {
    view.read_with(cx, |view, _| view.bounds)
}

#[gpui::test]
fn the_badge_hangs_at_the_focused_panes_corner(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the badge is drawn over the focused pane");
    assert!(
        cx.debug_bounds("identity-full").is_some(),
        "a pane with this much room draws the expanded plate"
    );
    // The plate stands 12 px in from the pane's physical upper right, which is
    // the anchor LY-01 states, inside the cells box the window laid out.
    let corner = cells(&view, cx);
    let cell_width = view.read_with(cx, |view, _| view.cell_width);
    let pane_right = corner.origin.x + px(100. * cell_width);
    let expanded = Density::Expanded.metrics();
    assert_eq!(plate.right(), pane_right - px(12.));
    assert_eq!(plate.top(), corner.origin.y + px(12.));
    assert_eq!(plate.size.width, px(expanded.width));
    assert_eq!(plate.size.height, px(expanded.height));
    // The sign is drawn in its own mark box, wherever the badge hangs: a path
    // is painted in window coordinates (identity/tests/painting.rs pins the
    // arithmetic).
    let mark = cx.debug_bounds("identity-mark").expect("the mark");
    let sign = cx.debug_bounds("identity-sign").expect("the sign");
    assert_eq!(sign, mark);
    assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
}

/// A window configured to Waybill draws its ticket at the same anchor, inside
/// LY-01's 40% height and 12% area ceilings, and folds to the 20 px die cut.
#[gpui::test]
fn waybill_draws_its_ticket_at_the_anchor_and_its_twenty_px_tab_glyph(cx: &mut TestAppContext) {
    // 140 × 45 cells leaves the 376 × 103 ticket inside LY-01's ceilings: the
    // 103 px height needs 257.5 px of usable height, and the plate needs
    // 322,733 px² of usable area.
    let (view, cx) = window_with(140, 45, Treatment::new(2).unwrap(), cx);
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the Waybill ticket is drawn over the focused pane");
    assert!(
        cx.debug_bounds("identity-full").is_some(),
        "a pane with this much room draws the expanded ticket"
    );
    let corner = cells(&view, cx);
    let cell_width = view.read_with(cx, |view, _| view.cell_width);
    let pane_right = corner.origin.x + px(140. * cell_width);
    assert_eq!(
        plate.right(),
        pane_right - px(12.),
        "the anchor is unchanged"
    );
    assert_eq!(plate.top(), corner.origin.y + px(12.));
    assert_eq!(plate.size.width, px(376.));
    assert_eq!(plate.size.height, px(103.));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the punched symbol");
    assert_eq!(mark.size.width, px(22.));
    assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
    assert!(
        cx.debug_bounds("identity-sign").is_some(),
        "the die cut is drawn"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_some(),
        "the stub is drawn"
    );
    assert!(
        cx.debug_bounds("identity-barcode").is_some(),
        "the stub draws the barcode"
    );
    // Folding to the tab keeps the 2-D die cut at 20 px and drops the stub.
    reframe(&view, 30, 8, cx);
    advance(&view, crate::identity::handoff::FOLD, cx);
    assert!(
        cx.debug_bounds("identity-tab").is_some(),
        "the folded tab is drawn"
    );
    let tab_mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its die cut");
    assert_eq!(tab_mark.size.width, px(20.));
    assert_eq!(tab_mark.size.height, px(20.));
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "the folded tab drops the stub"
    );
}

/// A working agent's Orrery asks for the next frame on its own, at the cadence
/// MT-02's level allows: the mark interval while the load is light, the slow
/// one once the corner has shed to it (stretched through the motion clock), and
/// no frame once the level is frozen.
#[gpui::test]
fn the_orrery_satellites_frames_feed_the_governor_and_stop_when_frozen(cx: &mut TestAppContext) {
    use crate::identity::degrade::Level;
    use std::time::Duration;
    let (view, cx) = window_with(140, 45, Treatment::new(3).unwrap(), cx);
    let level = |view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| view.identity_level())
    };
    assert!(
        view.read_with(cx, |view, _| view.identity_animates()),
        "the fixture's working agent lets the satellite run"
    );
    // The window's own clock is moved well ahead of the wall clock first, so
    // the gaps below are the steps given here and never how long a slow test
    // run took between two draws.
    view.update(cx, |view, _| {
        let ahead = view.identity_now() + Duration::from_secs(3_600);
        view.identity_advance_to(ahead);
    });
    // A posed full level draws once with no frame before it to time, so the
    // start of the run does not depend on how slowly the first frame came.
    view.update(cx, |view, _| view.identity_pose_level(Level::Full));
    draw(cx);
    assert_eq!(level(&view, cx), Level::Full);
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the satellite its next frame"
    );
    // A spinning plate asks at PRD §21's linework cadence — one frame per
    // SPIN_FRAMES — never the mark's sixty a second.
    use crate::identity::degrade::SPIN_FRAMES;
    let asked = view.read_with(cx, |view, _| view.identity_asked());
    assert!(
        asked <= SPIN_FRAMES && SPIN_FRAMES - asked <= Duration::from_micros(1),
        "a working Orrery asks at the linework cadence: {asked:?}"
    );
    // Its frames are timed by what they cost beyond that wait: a frame that
    // took past each rung's budget sheds it one rung at a time, down to frozen.
    let mut rungs = vec![level(&view, cx)];
    for cost in [20_u64, 40, 100] {
        for _ in 0..12 {
            advance(&view, SPIN_FRAMES + Duration::from_millis(cost), cx);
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
        "the satellite's own frames shed in MT-02's order"
    );
    // Frozen, the plate keeps asking at the slow cadence so the governor can
    // see a load that has recovered: a light run of 30 frames reclaims the
    // rung and the satellite moves again at the reduced cadence.
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    draw(cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "a frozen plate still samples the load"
    );
    for _ in 0..30 {
        advance(&view, Duration::from_millis(50), cx);
    }
    assert_eq!(
        level(&view, cx),
        Level::SlowCadence,
        "the satellite's own frames reclaim the rung once the load is light"
    );
}

/// Orrery's dark sky in a window: the 381 × 118 plate stands at the same anchor
/// inside LY-01's ceilings, its orb box is the art's own disc, and folding keeps
/// the 28 px orb with no stub.
#[gpui::test]
fn orrery_draws_its_sky_at_the_anchor_and_its_twenty_eight_px_orb(cx: &mut TestAppContext) {
    let (view, cx) = window_with(140, 45, Treatment::new(3).unwrap(), cx);
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the Orrery sky is drawn over the focused pane");
    assert!(
        cx.debug_bounds("identity-full").is_some(),
        "a pane with this much room draws the expanded sky"
    );
    let corner = cells(&view, cx);
    let cell_width = view.read_with(cx, |view, _| view.cell_width);
    let pane_right = corner.origin.x + px(140. * cell_width);
    assert_eq!(
        plate.right(),
        pane_right - px(12.),
        "the anchor is unchanged"
    );
    assert_eq!(plate.top(), corner.origin.y + px(12.));
    assert_eq!(plate.size.width, px(381.));
    assert_eq!(plate.size.height, px(118.));
    // The orb box is the globe's own disc, at the cut the focused pane's dye
    // reads.
    let cut = view
        .read_with(cx, |view, _| {
            view.identity_preview()
                .and_then(|preview| preview.commit.art.inputs)
                .map_or(0, |inputs| inputs.cut)
        })
        .min(3);
    let orb = cx.debug_bounds("identity-mark").expect("the orb box");
    assert_eq!(
        orb.size.width,
        px(2. * crate::identity::orrery::RADII[usize::from(cut)])
    );
    assert!(orb.left() >= plate.left() && orb.right() <= plate.right());
    assert!(
        cx.debug_bounds("identity-orb").is_some(),
        "the globe is drawn"
    );
    assert!(
        cx.debug_bounds("identity-orrery").is_some(),
        "the star field is drawn"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Orrery draws no stub"
    );
    // Folding to the tab keeps the 28 px orb and the rings around it.
    reframe(&view, 30, 8, cx);
    advance(&view, crate::identity::handoff::FOLD, cx);
    assert!(
        cx.debug_bounds("identity-tab").is_some(),
        "the folded tab is drawn"
    );
    let tab_orb = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its orb");
    assert_eq!(tab_orb.size.width, px(28.));
    assert_eq!(tab_orb.size.height, px(28.));
    assert!(cx.debug_bounds("identity-orrery-rings").is_some());
    assert!(cx.debug_bounds("identity-stub").is_none());
    // The fold finished while the working agent's satellite was spinning. A
    // rename on the same density still snaps to the new words at once: the
    // finished handoff was put away, so it never turns into a travel.
    let (before, _) = view
        .read_with(cx, |view, _| view.identity_drawn_label())
        .expect("the folded tab names the session");
    let mut shown = view.read_with(cx, |view, _| {
        (*view.live.snapshot.clone().expect("a snapshot")).clone()
    });
    shown.agents[0].display_agent = Some("Nightlies".into());
    view.update(cx, |view, _| {
        view.live.snapshot = Some(Arc::new(shown.clone()));
        view.live.surface = Some(Arc::new(surface(&shown, 30, 8)));
    });
    draw(cx);
    let (after, _) = view
        .read_with(cx, |view, _| view.identity_drawn_label())
        .expect("the folded tab names the session");
    assert_ne!(after, before, "the renamed words are up on the frame");
    assert!(
        !view.read_with(cx, |view, _| view.identity_moving()),
        "a same-density change does not travel"
    );
}

/// Silk's frosted plate in a window: the 405 × 118 plate stands at the same
/// anchor inside LY-01's ceilings, its ribbon canvas is the plate inside the
/// border, and folding keeps the 22 px art box with no stub.
#[gpui::test]
fn silk_draws_its_ribbon_at_the_anchor_and_its_twenty_two_px_tab(cx: &mut TestAppContext) {
    let (view, cx) = window_with(140, 45, Treatment::new(5).unwrap(), cx);
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the Silk plate is drawn over the focused pane");
    assert!(
        cx.debug_bounds("identity-full").is_some(),
        "a pane with this much room draws the expanded plate"
    );
    let corner = cells(&view, cx);
    let cell_width = view.read_with(cx, |view, _| view.cell_width);
    let pane_right = corner.origin.x + px(140. * cell_width);
    assert_eq!(
        plate.right(),
        pane_right - px(12.),
        "the anchor is unchanged"
    );
    assert_eq!(plate.top(), corner.origin.y + px(12.));
    assert_eq!(plate.size.width, px(405.));
    assert_eq!(plate.size.height, px(118.));
    // The ribbon's canvas is the plate inside its 1 px border.
    let mark = cx.debug_bounds("identity-mark").expect("the ribbon box");
    assert_eq!(mark.size.width, px(403.));
    assert_eq!(mark.size.height, px(116.));
    assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
    assert!(
        cx.debug_bounds("identity-silk").is_some(),
        "the ribbon is drawn"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Silk draws no stub"
    );
    // Folding to the tab keeps the 22 px art box and its strokes.
    reframe(&view, 30, 8, cx);
    advance(&view, crate::identity::handoff::FOLD, cx);
    assert!(
        cx.debug_bounds("identity-tab").is_some(),
        "the folded tab is drawn"
    );
    let tab_art = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its art box");
    assert_eq!(tab_art.size.width, px(22.));
    assert_eq!(tab_art.size.height, px(22.));
    assert!(
        cx.debug_bounds("identity-silk").is_some(),
        "the folded tab draws its strokes"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

/// Only an Orrery or Silk plate with art to move spins: a covered badge, a
/// plate with no dyed slot and every other treatment ask for no frames of
/// their own (ID-05, MT-02, PRD §28, §30).
#[gpui::test]
fn a_silk_plate_spins_only_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let silk = Treatment::new(5).unwrap();
    let (view, cx) = window_with(140, 45, silk, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            silk,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's Silk plate with art spins"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            silk,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no ribbon to move"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            silk,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            Treatment::CALLSIGN,
            Density::Expanded,
            true,
            false
        )),
        "Callsign asks for no frames"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            Treatment::new(2).unwrap(),
            Density::Expanded,
            true,
            false
        )),
        "Waybill asks for no frames"
    );
    // The corner asks for the ribbon's next frame at the cadence MT-02 allows.
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the ribbon its next frame"
    );
}

/// Only an Orrery plate with art to move spins: a covered badge, a plate with
/// no dyed slot and every other treatment ask for no frames of their own
/// (ID-05, MT-02, PRD §28).
#[gpui::test]
fn an_orrery_spins_only_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let orrery = Treatment::new(3).unwrap();
    let (view, cx) = window_with(140, 45, orrery, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            orrery,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's Orrery plate with art spins"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            orrery,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no art to move"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            orrery,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            Treatment::CALLSIGN,
            Density::Expanded,
            true,
            false
        )),
        "Callsign and Waybill draw no moving art"
    );
}

/// A Sprite plate moves only while it is expanded and has a creature: its
/// folded tab draws no motion, and a covered badge or a plate with no accepted
/// slot asks for no frames (ID-05, MT-02, PRD §29).
#[gpui::test]
fn a_sprite_plate_spins_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let sprite = Treatment::new(4).unwrap();
    let (view, cx) = window_with(140, 45, sprite, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            sprite,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Sprite plate with a creature moves"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            sprite,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws no motion"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            sprite,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no creature to move"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            sprite,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the creature its next frame"
    );
}

/// A Waterfall plate sweeps its playhead only while it is expanded and has a
/// spectrum: its folded tab draws no motion, and a covered badge or a plate
/// with no accepted slot asks for no frames (ID-05, MT-02, PRD §35).
#[gpui::test]
fn a_waterfall_plate_spins_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let waterfall = Treatment::new(10).unwrap();
    let (view, cx) = window_with(140, 45, waterfall, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            waterfall,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Waterfall plate with a spectrum moves"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            waterfall,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws no playhead"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            waterfall,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no spectrum to sweep"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            waterfall,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the playhead its next frame"
    );
}

/// An Ex Libris plate holds its engraving still: a working agent, an idle one
/// and a covered badge all draw the same frame and ask for none of their own
/// (ID-05, MT-02, PRD §36).
#[gpui::test]
fn an_exlibris_plate_holds_its_engraving_still(cx: &mut TestAppContext) {
    let exlibris = Treatment::new(11).unwrap();
    let (view, cx) = window_with(140, 45, exlibris, cx);
    for density in [Density::Expanded, Density::Tab] {
        for art in [false, true] {
            for covered in [false, true] {
                assert!(
                    !view.read_with(cx, |view, _| view
                        .identity_spinning(exlibris, density, art, covered)),
                    "the engraving never moves: {density:?} art={art} covered={covered}"
                );
            }
        }
    }
    assert!(
        !view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the engraving no frame of its own"
    );
    // Advancing the corner's clock changes no drawn word or plate.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(344.));
    assert_eq!(plate.size.height, px(100.));
    assert!(cx.debug_bounds("identity-exlibris").is_some());
    assert!(!view.read_with(cx, |view, _| view.identity_waiting()));
}

/// A Gridline plate holds its livery still: a working agent, an idle one and a
/// covered badge all draw the same frame and ask for none of their own
/// (ID-05, MT-02, PRD §37).
#[gpui::test]
fn a_gridline_plate_holds_its_livery_still(cx: &mut TestAppContext) {
    let gridline = Treatment::new(12).unwrap();
    let (view, cx) = window_with(140, 45, gridline, cx);
    for density in [Density::Expanded, Density::Tab] {
        for art in [false, true] {
            for covered in [false, true] {
                assert!(
                    !view.read_with(cx, |view, _| view
                        .identity_spinning(gridline, density, art, covered)),
                    "the livery never moves: {density:?} art={art} covered={covered}"
                );
            }
        }
    }
    assert!(
        !view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the livery no frame of its own"
    );
    // Advancing the corner's clock changes no drawn word or plate.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(367.));
    assert_eq!(plate.size.height, px(92.));
    assert!(cx.debug_bounds("identity-gridline-plate").is_some());
    assert!(cx.debug_bounds("identity-gridline").is_some());
    assert!(!view.read_with(cx, |view, _| view.identity_waiting()));
}

/// A Truss plate breathes its pitch only while it is expanded and has an
/// assembly: its folded tab draws no moving stack, and a covered badge or a
/// plate with no accepted slot asks for no frames (ID-05, MT-02, PRD §38).
#[gpui::test]
fn a_truss_plate_breathes_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let truss = Treatment::new(13).unwrap();
    let (view, cx) = window_with(140, 45, truss, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            truss,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Truss plate with an assembly moves"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            truss,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws no moving stack"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            truss,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no assembly to breathe"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            truss,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the assembly its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(383.));
    assert_eq!(plate.size.height, px(116.));
    assert!(cx.debug_bounds("identity-truss").is_some());
    // Advancing the corner's clock never moves the words or the art box: only
    // the plates' pitch inside the canvas breathes.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// A Cassette plate turns its teeth only while it is expanded and has reels:
/// its folded tab draws one reel at rest, and a covered badge or a plate with
/// no accepted slot asks for no frames (ID-05, MT-02, PRD §40).
#[gpui::test]
fn a_cassette_plate_turns_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let cassette = Treatment::new(15).unwrap();
    let (view, cx) = window_with(140, 45, cassette, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            cassette,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Cassette plate with reels moves"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            cassette,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws one reel at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            cassette,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no reels to turn"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            cassette,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the reels their next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(386.));
    assert_eq!(plate.size.height, px(114.));
    assert!(cx.debug_bounds("identity-cassette").is_some());
    // Advancing the corner's clock never moves the words or the art box: only
    // the teeth inside the canvas turn.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// A Rose Window plate varies its companion facets' brightness only while it
/// is expanded and has a rosette: its folded tab draws no motion, and a covered
/// badge or a plate with no accepted slot asks for no frames (ID-05, MT-02,
/// PRD §39).
#[gpui::test]
fn a_rosewindow_plate_breathes_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let rosewindow = Treatment::new(14).unwrap();
    let (view, cx) = window_with(140, 45, rosewindow, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Rose Window plate with a rosette moves"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws no moving facets"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no rosette to breathe"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the facets their next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(370.));
    assert_eq!(plate.size.height, px(111.));
    assert!(cx.debug_bounds("identity-rosewindow").is_some());
    assert!(cx.debug_bounds("identity-rosewindow-tab").is_none());
    // Advancing the corner's clock never moves the words or the art box: only
    // the companion facets' brightness inside the canvas breathes.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

#[gpui::test]
fn the_switch_off_paints_nothing(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    assert!(cx.debug_bounds("identity-badge").is_some());
    view.update(cx, |view, _| view.config.session_identity.enabled = false);
    draw(cx);
    assert!(
        cx.debug_bounds("identity-badge").is_none(),
        "off paints no badge, no hit region and no art"
    );
}

#[gpui::test]
fn a_narrow_pane_folds_to_the_tab_and_keeps_it(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    assert!(cx.debug_bounds("identity-full").is_some());
    // A pane that no longer holds the plate folds to the tab, and the tab is
    // measured rather than assumed.
    reframe(&view, 30, 8, cx);
    // MT-01: the fold travels to the tab over its own 155 ms, so the shape the
    // frame draws is read once the travel is over.
    advance(&view, crate::identity::handoff::FOLD, cx);
    // The rung wrapper spans the cells box; the plate it holds is the tab.
    assert!(
        cx.debug_bounds("identity-tab").is_some(),
        "the folded tab is drawn"
    );
    let tab = cx
        .debug_bounds("identity-badge")
        .expect("the folded tab is drawn");
    assert!(cx.debug_bounds("identity-full").is_none());
    assert_eq!(tab.size.height, px(32.));
    assert!(tab.size.width >= px(112.) && tab.size.width <= px(240.));
    // With room again the corner waits out LY-02's restore window: this frame
    // is still the tab, and the corner asks for the frame that ends the wait.
    reframe(&view, 100, 30, cx);
    assert!(cx.debug_bounds("identity-tab").is_some());
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert!(asked > 0, "a pending restore asks for a frame");
}

#[gpui::test]
fn zen_hides_the_badge_without_changing_what_was_asked_for(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    let before = view.read_with(cx, |view, _| view.config.session_identity);
    assert!(cx.debug_bounds("identity-badge").is_some());
    // Zen takes the window's chrome, and the badge with it, without rewriting
    // the size or the preference that chose it.
    run(&view, Command::ToggleZenMode, cx);
    assert!(
        cx.debug_bounds("identity-badge").is_none(),
        "Zen hides the overlay"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.config.session_identity),
        before
    );
    run(&view, Command::ToggleZenMode, cx);
    assert!(
        cx.debug_bounds("identity-full").is_some(),
        "leaving Zen draws the size that fits again"
    );
}

#[gpui::test]
fn an_inactive_window_keeps_its_badge_static(cx: &mut TestAppContext) {
    let (view, cx) = window(100, 30, cx);
    reframe(&view, 30, 8, cx);
    assert!(cx.debug_bounds("identity-tab").is_some());
    // The reader is looking at another window: the corner keeps the tab it has,
    // and asks for no frame of its own to restore the plate.
    view.update(cx, |view, _| view.active = false);
    reframe(&view, 100, 30, cx);
    assert!(
        cx.debug_bounds("identity-tab").is_some(),
        "an inactive window keeps a static badge"
    );
    // Let the motion clock run well past LY-02's restore window: an inactive
    // window never restores, so the tab is what stays on screen.
    crate::sidebar::layout_tests::run_frames(cx, 12, std::time::Duration::from_millis(16));
    assert!(cx.debug_bounds("identity-tab").is_some());
    assert!(
        cx.debug_bounds("identity-full").is_none(),
        "an inactive window never restores the plate"
    );
}

#[gpui::test]
fn a_resize_storm_writes_no_preference(cx: &mut TestAppContext) {
    spaceport_client::isolate_config_home_for_tests();
    let dir = tempfile::tempdir().expect("a scratch directory");
    let path = dir.path().join("config.local.toml");
    let (view, cx) = window(100, 30, cx);
    view.update(cx, |view, _| view.preference_overrides = Some(path.clone()));
    let before = view.read_with(cx, |view, _| view.config.session_identity);
    for (cols, rows) in [(30, 8), (100, 30), (12, 4), (100, 30), (30, 8)] {
        reframe(&view, cols, rows, cx);
    }
    assert!(
        cx.debug_bounds("identity-badge").is_some(),
        "the storm ends with the overlay drawn"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.config.session_identity),
        before,
        "no rung change rewrites the preference it was read from"
    );
    assert!(
        !path.exists(),
        "a fold, a restore and a resize dispatch no save"
    );
}

/// LY-03 reserves the selected search hit where the corner would draw: the
/// hit's box runs its columns across in cell widths and then its row down in
/// cell heights. The two axes are not interchangeable — a hit in the pane's
/// top-right must land in the corner band, not on the transpose of itself.
#[test]
fn the_hit_box_runs_columns_across_and_the_row_down() {
    use crate::terminal::CellMetrics;
    use crate::terminal_painter::{Highlight, Tint};
    let metrics = CellMetrics::new(8., 16.);
    let hit = Highlight {
        row: 3,
        columns: 40..44,
        tint: Tint::CurrentMatch,
    };
    let box_of_hit = crate::window::identity::hit_box(&hit, metrics);
    assert_eq!(box_of_hit.left, 320.);
    assert_eq!(box_of_hit.top, 48.);
    assert_eq!(box_of_hit.width(), 32.);
    assert_eq!(box_of_hit.height(), 16.);
}
