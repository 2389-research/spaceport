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
