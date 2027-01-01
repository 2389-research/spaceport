// ABOUTME: Pins which D4 treatment plates (26–45) spin, when and at what cadence in a real window: ID-05 and MT-02.
// ABOUTME: A GPUI test: the geometry and colours stay headless in identity/tests/.

use super::*;

/// A Pinstripe plate scrolls its barber pole only while it is expanded and has
/// an accepted dye: its folded tab draws its silent strip with no pole, and a
/// covered badge or a plate with no dye asks for no frames (ID-05, MT-02,
/// D3.40).
#[gpui::test]
fn a_pinstripe_plate_scrolls_its_pole_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let pinstripe = Treatment::new(40).unwrap();
    let (view, cx) = window_with(141, 46, pinstripe, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            pinstripe,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Pinstripe plate with a dye scrolls its pole"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            pinstripe,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its strip at rest with no pole"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            pinstripe,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no sheet to scroll"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            pinstripe,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the pole its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(370.));
    assert_eq!(plate.size.height, px(113.));
    assert!(cx.debug_bounds("identity-pinstripe").is_some());
    assert!(cx.debug_bounds("identity-pinstripe-pole").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, the sheet, the lamps
    // or the beads: only the bars inside the pole's clipped layer scroll.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Tracker plate steps its three-bar activity meter only while it is
/// expanded and has an accepted dye: its folded tab draws its dyed strip at
/// rest with no bars, and a covered badge or a plate with no dye asks for no
/// frames (ID-05, MT-02, D4.39).
#[gpui::test]
fn a_tracker_plate_steps_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let tracker = Treatment::new(39).unwrap();
    let (view, cx) = window_with(141, 46, tracker, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            tracker,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Tracker plate with a dye steps its bars"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            tracker,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its strip at rest with no bars"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            tracker,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no document to meter"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            tracker,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the meter its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(326.));
    assert_eq!(plate.size.height, px(100.));
    assert!(cx.debug_bounds("identity-tracker").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, tab, document,
    // depth squares or icon: only the three activity bars inside the canvas
    // step.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}
