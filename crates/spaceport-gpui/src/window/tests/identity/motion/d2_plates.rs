// ABOUTME: Pins which D2 treatment plates (16–25) spin, when and at what cadence in a real window: ID-05 and MT-02.
// ABOUTME: A GPUI test: the geometry and colours stay headless in identity/tests/.

use super::*;

/// An Interchange plate moves its marker along the route only while it is
/// expanded and has an accepted dye: its folded tab draws the sign alone at
/// rest, and a covered badge or a plate with no accepted slot asks for no
/// frames (ID-05, MT-02, PRD §46).
#[gpui::test]
fn an_interchange_plate_moves_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let interchange = Treatment::new(21).unwrap();
    let (view, cx) = window_with(140, 45, interchange, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            interchange,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Interchange plate with a dye moves its marker"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            interchange,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws the sign alone at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            interchange,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no route for a marker to travel"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            interchange,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the marker its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(399.));
    assert_eq!(plate.size.height, px(101.));
    assert!(cx.debug_bounds("identity-interchange").is_some());
    // Advancing the corner's clock never moves the words, the sign or the art
    // box: only the marker inside the canvas travels the route.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// A Broadside plate moves its separate white wedge only while expanded and
/// with art: its folded tab draws the fitted shards at rest, and a covered
/// badge or a plate with no accepted slot asks for no frames (ID-05, MT-02,
/// PRD §43).
#[gpui::test]
fn a_broadside_plate_moves_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let broadside = Treatment::new(18).unwrap();
    let (view, cx) = window_with(140, 45, broadside, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            broadside,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Broadside plate with shards moves its white wedge"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            broadside,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its fitted shards at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            broadside,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no wedge to move"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            broadside,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the wedge its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(390.));
    assert_eq!(plate.size.height, px(108.));
    assert!(cx.debug_bounds("identity-broadside").is_some());
    // Advancing the corner's clock never moves the words or the shards: only
    // the separate white wedge inside the canvas travels.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// Primary's little rule turns on the expanded plate while a working agent's
/// badge holds an accepted dye, and stands still on the folded tab, without a
/// dye, when covered, or when the plate may not animate (PRD §41: "Spin only
/// the little rule on the lower disc").
#[gpui::test]
fn a_primary_plate_spins_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let primary = Treatment::new(16).unwrap();
    let (view, cx) = window_with(141, 46, primary, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            primary,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Primary plate with a dye turns its rule"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            primary,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its study at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            primary,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no study to turn"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            primary,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the study its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(362.));
    assert_eq!(plate.size.height, px(104.));
    assert!(cx.debug_bounds("identity-primary").is_some());
    // Advancing the corner's clock never moves the words or the study: only
    // the little rule inside the canvas moves.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// A Confetti plate bounces its motif only while it is expanded and has a
/// motif: its folded tab draws the motif at rest on the same backing, and a
/// covered badge or a plate with no accepted slot asks for no frames (ID-05,
/// MT-02, PRD §44).
#[gpui::test]
fn a_confetti_plate_bounces_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let confetti = Treatment::new(19).unwrap();
    let (view, cx) = window_with(140, 45, confetti, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            confetti,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Confetti plate with a motif moves"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            confetti,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its motif at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            confetti,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted slot draws no motif to bounce"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            confetti,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the motif its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(366.));
    assert_eq!(plate.size.height, px(105.));
    assert!(cx.debug_bounds("identity-confetti").is_some());
    // Advancing the corner's clock never moves the words or the art box: only
    // the motif inside the canvas bounces.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// A Flyback plate sweeps its second hand only while it is expanded and has an
/// accepted dye: its folded tab drops the sweep hand, and a covered badge or a
/// plate with no dye asks for no frames (ID-05, MT-02, PRD §47).
#[gpui::test]
fn a_flyback_plate_sweeps_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let flyback = Treatment::new(22).unwrap();
    let (view, cx) = window_with(141, 46, flyback, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            flyback,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Flyback plate with a dye sweeps its hand"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            flyback,
            Density::Tab,
            true,
            false
        )),
        "the folded tab drops the sweep hand"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            flyback,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no chronograph to sweep"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            flyback,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the sweep hand its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(370.));
    assert_eq!(plate.size.height, px(116.));
    assert!(cx.debug_bounds("identity-flyback").is_some());
    // Advancing the corner's clock never moves the words or the watch: only the
    // sweep hand inside the canvas moves.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-flyback-rule").is_some());
}

/// Patchbay's lamp strip chases one lamp at a time on the expanded plate while
/// a working agent's badge holds an accepted dye, and stands still on the
/// folded tab, without a dye, when covered, or when the plate may not animate
/// (PRD §49: "Only the independent lamp strip chases").
#[gpui::test]
fn a_patchbay_plate_chases_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let patchbay = Treatment::new(24).unwrap();
    let (view, cx) = window_with(143, 48, patchbay, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            patchbay,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Patchbay plate with a dye chases its lamps"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            patchbay,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its runs at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            patchbay,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no patched lamps"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            patchbay,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the lamps their next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(382.));
    assert_eq!(plate.size.height, px(111.));
    assert!(cx.debug_bounds("identity-patchbay").is_some());
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

/// An Afterimage plate advances its checker field's phase only while it is
/// expanded and has an accepted dye: its folded tab draws the fixed phase-zero
/// checker, and a covered badge or a plate with no accepted slot asks for no
/// frames (ID-05, MT-02, PRD §45).
#[gpui::test]
fn an_afterimage_plate_scrolls_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let afterimage = Treatment::new(20).unwrap();
    let (view, cx) = window_with(140, 45, afterimage, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            afterimage,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Afterimage plate with a dye moves its checks"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            afterimage,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its checker at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            afterimage,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no checker field to move"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            afterimage,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the checker field its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(379.));
    assert_eq!(plate.size.height, px(108.));
    assert!(cx.debug_bounds("identity-afterimage").is_some());
    // Advancing the corner's clock never moves the words or the art box: only
    // the checks inside the canvas move behind the opaque nameplate.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
}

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
