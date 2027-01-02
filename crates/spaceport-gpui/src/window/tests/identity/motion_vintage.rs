// ABOUTME: Pins motion wiring for the vintage treatments (WindowShade 36, Network Neighbor 37, Workbench 38, Professional 41, Workplace 42, Photon 43, Inspector 44, Ready 46, Border Load 47, Green Desk 48, Filer 49, One Bit 50).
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

/// A Network Neighbor plate moves its data block and channel sweep only while
/// it is expanded and has an accepted dye: its folded tab draws its strip at
/// rest, and a covered badge or a plate with no dye asks for no frames (ID-05,
/// MT-02, D3.37).
#[gpui::test]
fn a_networkneighbor_plate_moves_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let networkneighbor = Treatment::new(37).unwrap();
    let (view, cx) = window_with(141, 46, networkneighbor, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            networkneighbor,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Network Neighbor plate with a dye moves its block and sweep"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            networkneighbor,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its strip at rest"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            networkneighbor,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no diagram to move"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            networkneighbor,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the block and sweep their next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(359.));
    assert_eq!(plate.size.height, px(108.));
    assert!(cx.debug_bounds("identity-networkneighbor").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, frame, title bar,
    // controls or icons: only the block and channel segments inside the canvas
    // move.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Workbench plate turns its eight-segment busy wheel only while it is
/// expanded and has an accepted dye: its folded tab draws its strip at rest
/// with no wheel, and a covered badge or a plate with no dye asks for no frames
/// (ID-05, MT-02, D3.38).
#[gpui::test]
fn a_workbench_plate_turns_its_wheel_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let workbench = Treatment::new(38).unwrap();
    let (view, cx) = window_with(141, 46, workbench, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            workbench,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Workbench plate with a dye turns its wheel"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            workbench,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its strip at rest with no wheel"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            workbench,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no drawer to wheel"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            workbench,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the wheel its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(378.));
    assert_eq!(plate.size.height, px(106.));
    assert!(cx.debug_bounds("identity-workbench").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, frame, gadgets,
    // scroller or object: only the eight-segment wheel inside the canvas turns.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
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

/// A Ready plate blinks its block cursor only while it is expanded and has an
/// accepted dye: its folded tab draws the strip and pet at rest with no
/// cursor, and a covered badge or a plate with no dye asks for no frames
/// (ID-05, MT-02, D5.46).
#[gpui::test]
fn a_ready_plate_blinks_only_expanded_with_art_under_a_working_agent(cx: &mut TestAppContext) {
    let ready = Treatment::new(46).unwrap();
    let (view, cx) = window_with(141, 46, ready, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            ready,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Ready plate with a dye blinks its cursor"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            ready,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its strip and pet at rest with no cursor"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            ready,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no screen to prompt on"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            ready,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the cursor its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(355.));
    assert_eq!(plate.size.height, px(110.));
    assert!(cx.debug_bounds("identity-ready").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    assert!(cx.debug_bounds("identity-ready-prompt").is_some());
    // Advancing the corner's clock never moves the words, surround, screen or
    // pet: only the 6 × 8-cell block cursor inside the canvas blinks.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    assert!(cx.debug_bounds("identity-ready-prompt").is_some());
}

/// A Border Load plate shifts its loading border only while it is expanded and
/// has an accepted dye: its folded tab draws the reversed pet, corner and
/// shared line at rest with no border, and a covered badge or a plate with no
/// dye asks for no frames (ID-05, MT-02, D5.47).
#[gpui::test]
fn a_borderload_plate_shifts_its_border_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let borderload = Treatment::new(47).unwrap();
    let (view, cx) = window_with(141, 46, borderload, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            borderload,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Border Load plate with a dye shifts its border"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            borderload,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its strip, pet and corner at rest with no border"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            borderload,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no border to shift"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            borderload,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the loading border its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(366.));
    assert_eq!(plate.size.height, px(104.));
    assert!(cx.debug_bounds("identity-borderload").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, paper, header,
    // rainbow corner or pet: only the loading border's scanlines inside the
    // canvas shift.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Green Desk plate steps its drive light only while it is expanded and has
/// an accepted dye: its folded tab draws the white strip, object box and
/// shared line at rest with no light, and a covered badge or a plate with no
/// dye asks for no frames (ID-05, MT-02, D5.48).
#[gpui::test]
fn a_greendesk_plate_steps_its_light_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let greendesk = Treatment::new(48).unwrap();
    let (view, cx) = window_with(141, 46, greendesk, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            greendesk,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Green Desk plate with a dye steps its drive light"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            greendesk,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its strip, object and gadget at rest with no light"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            greendesk,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no window to light"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            greendesk,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the drive light its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(361.));
    assert_eq!(plate.size.height, px(108.));
    assert!(cx.debug_bounds("identity-greendesk").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, window, hatch,
    // gadgets, track or object: only the 6 × 3 drive light inside the canvas
    // steps along the window's foot.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A Filer plate rides its scroll thumb only while it is expanded and has an
/// accepted dye: its folded tab draws the stone strip, object bevel and shared
/// line at rest with no thumb, and a covered badge or a plate with no dye asks
/// for no frames (ID-05, MT-02, D5.49).
#[gpui::test]
fn a_filer_plate_rides_its_thumb_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let filer = Treatment::new(49).unwrap();
    let (view, cx) = window_with(141, 46, filer, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            filer,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded Filer plate with a dye rides its thumb"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            filer,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its stone strip, object bevel and depth control at rest with no thumb"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            filer,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no directory to scroll"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            filer,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the scroll thumb its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(377.));
    assert_eq!(plate.size.height, px(103.));
    assert!(cx.debug_bounds("identity-filer").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, stone field, stipple,
    // bar, buttons, directory or object: only the 21 × 18 scroll thumb rides
    // its track.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}

/// A One Bit plate steps its watch hand only while it is expanded and has an
/// accepted dye: its folded tab draws the dotted strip, title well and shared
/// line at rest with no watch, and a covered badge or a plate with no dye asks
/// for no frames (ID-05, MT-02, D5.50).
#[gpui::test]
fn a_onebit_plate_steps_its_hand_only_expanded_with_art_under_a_working_agent(
    cx: &mut TestAppContext,
) {
    let onebit = Treatment::new(50).unwrap();
    let (view, cx) = window_with(141, 46, onebit, cx);
    assert!(
        view.read_with(cx, |view, _| view.identity_spinning(
            onebit,
            Density::Expanded,
            true,
            false
        )),
        "a working agent's expanded One Bit plate with a dye steps its watch hand"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            onebit,
            Density::Tab,
            true,
            false
        )),
        "the folded tab draws its dotted strip, title well and line at rest with no watch"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            onebit,
            Density::Expanded,
            false,
            false
        )),
        "a plate with no accepted dye draws no watch to step"
    );
    assert!(
        !view.read_with(cx, |view, _| view.identity_spinning(
            onebit,
            Density::Expanded,
            true,
            true
        )),
        "a covered badge asks for no frames"
    );
    assert!(
        view.read_with(cx, |view, _| view.identity_waiting()),
        "the corner owes the watch hand its next frame"
    );
    let plate = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(plate.size.width, px(327.));
    assert_eq!(plate.size.height, px(96.));
    assert!(cx.debug_bounds("identity-onebit").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    // Advancing the corner's clock never moves the words, plate, hatch, object,
    // arrows or dial: only the watch hand rotates inside the dial.
    advance(&view, std::time::Duration::from_secs(2), cx);
    let moved = cx
        .debug_bounds("identity-badge")
        .expect("the plate stays drawn");
    assert_eq!(moved, plate);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
}
