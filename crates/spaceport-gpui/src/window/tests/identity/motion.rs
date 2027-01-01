// ABOUTME: Pins which treatments spin, when and at what cadence in a real window: ID-05 and MT-02 per plate.
// ABOUTME: A GPUI test: the geometry and colours stay headless in identity/tests/.

use super::*;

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

/// A Rose Window plate fades its facets only while it is expanded and has an
/// accepted dye: its folded tab draws the rosette at rest, and a covered badge
/// or a plate with no dye asks for no frames (ID-05, MT-02, PRD §39).
#[gpui::test]
fn a_rosewindow_plate_fades_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let rosewindow = Treatment::new(14).unwrap();
    let (view, cx) = window_with(140, 45, rosewindow, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Rose Window plate with a dye fades its facets"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its rosette at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            rosewindow,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no facets to fade"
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
    // Advancing the corner's clock never moves the words or the leadwork: only
    // the facet brightness inside the canvas moves.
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
