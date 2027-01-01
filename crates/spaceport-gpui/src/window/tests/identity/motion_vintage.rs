// ABOUTME: Pins motion wiring for the vintage treatments (WindowShade 36, Professional 41, Workplace 42, Inspector 44).
// ABOUTME: A GPUI test: geometry and colours stay headless in identity/tests/.

use super::*;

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

/// A Workplace plate bobs its pointer only while it is expanded and has an
/// accepted dye: its folded tab draws its strip at rest with no pointer, and a
/// covered badge or a plate with no dye asks for no frames (ID-05, MT-02,
/// D4.42).
#[gpui::test]
fn a_workplace_plate_steps_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let workplace = Treatment::new(42).unwrap();
    let (view, cx) = window_with(141, 46, workplace, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            workplace,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Workplace plate with a dye bobs its pointer"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            workplace,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its strip at rest with no pointer"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            workplace,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no notebook to point from"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            workplace,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the pointer its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(370.));
    assert_eq!(plate.size.height, px(118.));
    assert!(cx.debug_bounds("identity-workplace").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    assert!(cx.debug_bounds("identity-index-label").is_some());
    // Advancing the corner's clock never moves the words, title bar, controls,
    // index tabs, binding or icon: only the pointer inside the canvas bobs.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    assert!(cx.debug_bounds("identity-index-label").is_some());
}

/// An Inspector plate steps its status light only while it is expanded and has
/// an accepted dye: its folded tab draws its tile strip at rest with no light,
/// and a covered badge or a plate with no dye asks for no frames (ID-05, MT-02,
/// Atlas `vintageArt` `i = 8`).
#[gpui::test]
fn an_inspector_plate_steps_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let inspector = Treatment::new(44).unwrap();
    let (view, cx) = window_with(141, 46, inspector, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            inspector,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Inspector plate with a dye steps its light"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            inspector,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its tile strip at rest with no light"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            inspector,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no panel to light"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            inspector,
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
    assert_eq!(plate.size.width, px(345.));
    assert_eq!(plate.size.height, px(98.));
    assert!(cx.debug_bounds("identity-inspector").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, panel, tile, icon or
    // recess: only the 6 × 3 light inside the canvas steps along the tile base.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Professional plate varies its signal bars only while it is expanded and
/// has an accepted dye: its folded tab draws its rolled-up strip at rest with
/// no bars, and a covered badge or a plate with no dye asks for no frames
/// (ID-05, MT-02, D4.41).
#[gpui::test]
fn a_professional_plate_lights_its_bars_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let professional = Treatment::new(41).unwrap();
    let (view, cx) = window_with(141, 46, professional, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            professional,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Professional plate with a dye varies its bars"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            professional,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its strip at rest with no bars"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            professional,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no document to meter"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            professional,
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
    assert_eq!(plate.size.width, px(373.));
    assert_eq!(plate.size.height, px(111.));
    assert!(cx.debug_bounds("identity-professional").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, chassis, title rail,
    // machines or status rail: only the eight bars inside the canvas vary.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}
