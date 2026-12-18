//! `cycle_ambient_style` steps `[sidebar] ambient`, so it has nothing to do
//! with the daemon and no default shortcut of its own: the palette lists it
//! beside the `ambient_style` picker it saves past, and a key of its own would
//! take one from the terminal. The fixture pins the three unbound rows; this
//! names why, and pins the placement the fixture cannot show.
#![allow(clippy::expect_used)]

use super::*;

#[test]
fn cycle_ambient_style_sits_beside_the_picker_and_ships_unbound() {
    let picker = COMMANDS
        .iter()
        .position(|info| info.command == Command::AmbientStyle)
        .expect("the catalog lists the gallery command");
    let cycle = COMMANDS
        .iter()
        .position(|info| info.command == Command::CycleAmbientStyle)
        .expect("the catalog lists the cycle command");
    assert_eq!(
        cycle,
        picker + 1,
        "the palette lists the cycle next to the gallery"
    );
    let info = &COMMANDS[cycle];
    assert_eq!(info.name, "cycle_ambient_style");
    assert_eq!(info.message, "commands-cycle-ambient-style");
    for (platform, profile) in [
        ("macos", macos::defaults as Profile),
        ("linux", linux::defaults),
        ("windows", windows::defaults),
    ] {
        assert!(
            profile(Command::CycleAmbientStyle).is_empty(),
            "{platform} binds cycle_ambient_style"
        );
    }
}
