// ABOUTME: Pins motion wiring for the later treatments (Contact Sheet 23, Phase Portrait 25, International 17, Herbarium 26, Breakwater 27, Bower 28, Gold Seam 29, Fair Isle 30, Float 31, Cut & Paste 32, Palace 33, Two Pass 34, Raster Rush 35, WindowShade 36, Workplace 42, Photon 43, Inspector 44).
// ABOUTME: A GPUI test: geometry and colours stay headless in identity/tests/.

use super::*;

/// Contact Sheet's glint sweeps the expanded plate while a working agent's
/// badge holds an accepted dye, and stands still on the folded tab, without a
/// dye, when covered, or when the plate may not animate (PRD §48: "Sweep a
/// 26-unit glint across the aperture only").
#[gpui::test]
fn a_contactsheet_plate_sweeps_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let contactsheet = Treatment::new(23).unwrap();
    let (view, cx) = window_with(141, 46, contactsheet, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            contactsheet,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Contact Sheet plate with a dye sweeps its glint"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            contactsheet,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its mini landscape at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            contactsheet,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no film to sweep"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            contactsheet,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the glint its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(387.));
    assert_eq!(plate.size.height, px(109.));
    assert!(cx.debug_bounds("identity-contactsheet").is_some());
    // Advancing the corner's clock never moves the words or the film plate:
    // only the glint inside the aperture moves.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// A Phase Portrait plate moves its bright point only while it is expanded and
/// has an accepted dye: its folded tab drops the moving point, and a covered
/// badge or a plate with no dye asks for no frames (ID-05, MT-02, PRD §50).
#[gpui::test]
fn a_phaseportrait_plate_traces_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let portrait = Treatment::new(25).unwrap();
    let (view, cx) = window_with(141, 46, portrait, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            portrait,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Phase Portrait plate with a dye moves its point"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            portrait,
            Density::Tab,
            true,
            false
        )),
        "the folded tab drops the moving point"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            portrait,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no scope to trace"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            portrait,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the moving point its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(386.));
    assert_eq!(plate.size.height, px(108.));
    assert!(cx.debug_bounds("identity-phaseportrait").is_some());
    // Advancing the corner's clock never moves the words or the scope: only
    // the bright point inside the canvas moves.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// An International plate passes its knockout through the registration bar
/// only while it is expanded and has art: its folded tab draws the matrix at
/// rest, and a covered badge or a plate with no accepted slot asks for no
/// frames (ID-05, MT-02, PRD §42).
#[gpui::test]
fn an_international_plate_moves_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let international = Treatment::new(17).unwrap();
    let (view, cx) = window_with(140, 45, international, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            international,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded International plate with art moves"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            international,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws the matrix at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            international,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no knockout"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            international,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the knockout its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(336.));
    assert_eq!(plate.size.height, px(96.));
    assert!(cx.debug_bounds("identity-international").is_some());
    // Advancing the corner's clock never moves the words, the block or the
    // identification rules: only the knockout inside the registration bar
    // moves.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Herbarium plate sways its foreground sprig only while it is expanded and
/// has an accepted dye: its folded tab drops the sprig, and a covered badge or
/// a plate with no dye asks for no frames (ID-05, MT-02, PRD §51).
#[gpui::test]
fn a_herbarium_plate_sways_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let herbarium = Treatment::new(26).unwrap();
    let (view, cx) = window_with(141, 46, herbarium, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            herbarium,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Herbarium plate with a dye sways its sprig"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            herbarium,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its converged stems at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            herbarium,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no fronds to sway"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            herbarium,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the sprig its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(374.));
    assert_eq!(plate.size.height, px(114.));
    assert!(cx.debug_bounds("identity-herbarium").is_some());
    // Advancing the corner's clock never moves the words, the speckles or the
    // fronds: only the foreground sprig inside the canvas turns.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Breakwater plate slides its lower foreground sea only while it is
/// expanded and has an accepted dye: its folded tab draws its sun and sine
/// lines at rest, and a covered badge or a plate with no dye asks for no frames
/// (ID-05, MT-02, PRD §52).
#[gpui::test]
fn a_breakwater_plate_slides_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let breakwater = Treatment::new(27).unwrap();
    let (view, cx) = window_with(141, 46, breakwater, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            breakwater,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Breakwater plate with a dye slides its sea"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            breakwater,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its sun and sine lines at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            breakwater,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no foreground sea to slide"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            breakwater,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the sea its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(392.));
    assert_eq!(plate.size.height, px(116.));
    assert!(cx.debug_bounds("identity-breakwater").is_some());
    // Advancing the corner's clock never moves the words, the sun or the six
    // crests: only the foreground sea inside the canvas slides.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Bower plate swings its two medallions only while it is expanded and has an
/// accepted dye: its folded tab draws the mini flower at rest, and a covered
/// badge or a plate with no accepted slot asks for no frames (ID-05, MT-02,
/// PRD §53).
#[gpui::test]
fn a_bower_plate_swings_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let bower = Treatment::new(28).unwrap();
    let (view, cx) = window_with(141, 46, bower, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            bower,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Bower plate with art swings its medallions"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            bower,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its mini flower at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            bower,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no tile to swing over"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            bower,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the medallions their next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(393.));
    assert_eq!(plate.size.height, px(116.));
    assert!(cx.debug_bounds("identity-bower").is_some());
    // Advancing the corner's clock never moves the words, the tile or the
    // label: only the two medallions' blossoms swing.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Gold Seam plate moves its clipped glint along the long diagonal only while
/// it is expanded and has an accepted dye: its folded tab draws its cracks at
/// rest, and a covered badge or a plate with no dye asks for no frames (ID-05,
/// MT-02, PRD §54).
#[gpui::test]
fn a_gold_seam_plate_moves_its_glint_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let goldseam = Treatment::new(29).unwrap();
    let (view, cx) = window_with(141, 46, goldseam, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            goldseam,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Gold Seam plate with a dye moves its glint"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            goldseam,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its cracks at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            goldseam,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no glint"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            goldseam,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the glint its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(368.));
    assert_eq!(plate.size.height, px(104.));
    assert!(cx.debug_bounds("identity-goldseam").is_some());
    // Advancing the corner's clock never moves the words, the speckles or the
    // repairs: only the glint inside the canvas moves.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Fair Isle plate walks its bright stitch along the top band only while it
/// is expanded and has an accepted dye: its folded tab draws its star at rest,
/// and a covered badge or a plate with no dye asks for no frames (ID-05, MT-02,
/// D3.30).
#[gpui::test]
fn a_fairisle_plate_moves_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let fairisle = Treatment::new(30).unwrap();
    let (view, cx) = window_with(141, 46, fairisle, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            fairisle,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Fair Isle plate with a dye walks its bright stitch"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            fairisle,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its star at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            fairisle,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no stitch field to walk"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            fairisle,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the bright stitch its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(374.));
    assert_eq!(plate.size.height, px(108.));
    assert!(cx.debug_bounds("identity-fairisle").is_some());
    // Advancing the corner's clock never moves the words or the stitch field:
    // only the bright stitch inside the canvas walks.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Palace plate chases its bulbs along both rows only while it is expanded
/// and has an accepted dye: its folded tab draws its mini fan at rest, and a
/// covered badge or a plate with no dye asks for no frames (ID-05, MT-02,
/// D3.33).
#[gpui::test]
fn a_palace_plate_moves_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let palace = Treatment::new(33).unwrap();
    let (view, cx) = window_with(141, 46, palace, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            palace,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Palace plate with a dye runs its chase"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            palace,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its mini fan at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            palace,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no bulbs to chase"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            palace,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the chase its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(390.));
    assert_eq!(plate.size.height, px(117.));
    assert!(cx.debug_bounds("identity-palace").is_some());
    // Advancing the corner's clock never moves the words or the marquee: only
    // the bulbs inside the canvas chase.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Cut & Paste plate flexes its separate underline only while it is expanded
/// and has an accepted dye: its folded tab draws the turned square and reversed
/// burst at rest, and a covered badge or a plate with no accepted slot asks for
/// no frames (ID-05, MT-02, PRD §57).
#[gpui::test]
fn a_cutpaste_plate_flexes_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let cutpaste = Treatment::new(32).unwrap();
    let (view, cx) = window_with(141, 46, cutpaste, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            cutpaste,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Cut & Paste plate with a dye flexes its underline"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            cutpaste,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its turned square and burst at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            cutpaste,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no underline"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            cutpaste,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the underline its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(390.));
    assert_eq!(plate.size.height, px(108.));
    assert!(cx.debug_bounds("identity-cutpaste").is_some());
    // Advancing the corner's clock never moves the words, the grain, the slips,
    // the strip or the burst: only the underline inside the canvas flexes.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Raster Rush plate scrolls its horizontal grid lines and glints its
/// lettering only while it is expanded and has an accepted dye: its folded tab
/// draws its striped sun at rest, and a covered badge or a plate with no dye
/// asks for no frames (ID-05, MT-02, D3.35).
#[gpui::test]
fn a_rasterrush_plate_moves_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let rasterrush = Treatment::new(35).unwrap();
    let (view, cx) = window_with(141, 46, rasterrush, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            rasterrush,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Raster Rush plate with a dye scrolls its grid"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rasterrush,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its striped sun at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rasterrush,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no grid to scroll"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rasterrush,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the grid its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(404.));
    assert_eq!(plate.size.height, px(117.));
    assert!(cx.debug_bounds("identity-rasterrush").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-rasterrush-front").is_some());
    // Advancing the corner's clock never moves the words, sunset, sun, stars,
    // ridge or static grid: only the scrolling lines and glint inside the
    // canvases move.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Float plate raises its five bubbles only while it is expanded and has an
/// accepted dye: its folded tab draws the mini lens at rest, and a covered
/// badge or a plate with no accepted slot asks for no frames (ID-05, MT-02,
/// PRD §56).
#[gpui::test]
fn a_float_plate_bubbles_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let float = Treatment::new(31).unwrap();
    let (view, cx) = window_with(141, 46, float, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            float,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Float plate with a dye raises its bubbles"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            float,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its mini lens at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            float,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no glass to bubble through"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            float,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the bubbles their next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(346.));
    assert_eq!(plate.size.height, px(92.));
    assert!(cx.debug_bounds("identity-float").is_some());
    // Advancing the corner's clock never moves the words, the lens or the
    // dimples: only the five bubbles inside the canvas rise.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// A Two Pass plate swings its knockout stripes only while it is expanded and
/// has an accepted dye: its folded tab draws its offset discs at rest, and a
/// covered badge or a plate with no dye asks for no frames (ID-05, MT-02,
/// PRD §59).
#[gpui::test]
fn a_twopass_plate_moves_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let twopass = Treatment::new(34).unwrap();
    let (view, cx) = window_with(141, 46, twopass, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            twopass,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Two Pass plate with a dye swings its stripes"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            twopass,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its offset discs at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            twopass,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no ink fields to knock out"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            twopass,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the stripes their next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(375.));
    assert_eq!(plate.size.height, px(106.));
    assert!(cx.debug_bounds("identity-twopass").is_some());
    // Advancing the corner's clock never moves the words or the ink fields:
    // only the knockout stripes inside the canvas swing.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A WindowShade plate blinks its activity light only while it is expanded and
/// has an accepted dye: its folded tab draws its rolled-up strip at rest with
/// no light, and a covered badge or a plate with no dye asks for no frames
/// (ID-05, MT-02, D3.36).
#[gpui::test]
fn a_windowshade_plate_blinks_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let windowshade = Treatment::new(36).unwrap();
    let (view, cx) = window_with(141, 46, windowshade, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            windowshade,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded WindowShade plate with a dye blinks its light"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            windowshade,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its strip at rest with no light"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            windowshade,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no window to light"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            windowshade,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the light its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(342.));
    assert_eq!(plate.size.height, px(102.));
    assert!(cx.debug_bounds("identity-windowshade").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, window, controls,
    // icon or folder: only the 5 × 5 light inside the canvas blinks.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Photon plate moves its eight activity bars only while it is expanded and
/// has an accepted dye: its folded tab draws the grid and control at rest with
/// no meter, and a covered badge or a plate with no dye asks for no frames
/// (ID-05, MT-02, D4.43).
#[gpui::test]
fn a_photon_plate_meters_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let photon = Treatment::new(43).unwrap();
    let (view, cx) = window_with(141, 46, photon, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            photon,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Photon plate with a dye moves its bars"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            photon,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its wired grid at rest with no meter"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            photon,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no meter to move"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            photon,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the bars their next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(374.));
    assert_eq!(plate.size.height, px(106.));
    assert!(cx.debug_bounds("identity-photon").is_some());
    assert!(cx.debug_bounds("identity-photon-plate").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    assert!(cx.debug_bounds("identity-photon-heading").is_some());
    // Advancing the corner's clock never moves the plate, host field, map or
    // words: only the eight bars inside the art canvas move.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}
