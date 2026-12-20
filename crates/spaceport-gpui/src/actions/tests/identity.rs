// ABOUTME: Pins IN-01 against the shipped keymap: no Peek chord, no bare printable key anywhere.
// ABOUTME: Reads the catalog and the keymap table itself, never a count of bindings.
use super::*;

use gpui::Keystroke;

/// The five actions the badge answers, as the catalog names them.
const BADGE: [Command; 5] = [
    Command::ToggleSessionIdentitySize,
    Command::HideSessionIdentity,
    Command::ShowSessionIdentity,
    Command::RevealCoveredText,
    Command::PeekSessionIdentity,
];

/// Whether `keystroke` is one a terminal would receive as text or as its own
/// key: a single character no modifier qualifies.
fn bare(keystroke: &Keystroke) -> bool {
    keystroke.modifiers == Modifiers::default() && keystroke.key.chars().count() == 1
}

#[::std::prelude::v1::test]
fn every_badge_action_is_a_catalog_command_and_ships_unbound() {
    let keymap = Keymap::default();
    for command in BADGE {
        let info = crate::controls::COMMANDS
            .iter()
            .find(|info| info.command == command)
            .unwrap_or_else(|| panic!("{command:?} has no catalog row"));
        // A row names itself in the config file and in the palette.
        assert!(!info.name.is_empty(), "{command:?} has no keybinding name");
        assert!(
            !crate::i18n::command(info).is_empty(),
            "{command:?} has no name to show"
        );
        // Peek's hold and the palette's four actions are reached without a
        // remap: the palette lists them, and no chord is shipped for any.
        assert_eq!(
            keymap.shortcuts(command).count(),
            0,
            "{command:?} ships unbound"
        );
    }
}

#[::std::prelude::v1::test]
fn the_shipped_keymap_binds_no_bare_printable_key_and_no_peek_chord() {
    let keymap = Keymap::default();
    assert_eq!(
        keymap.shortcuts(Command::PeekSessionIdentity).count(),
        0,
        "Peek ships unbound until a conflict-free chord is verified (IN-01)"
    );
    // H, M, the arrows and the digits stay with the terminal: no shipped
    // binding is a printable key on its own. Read from the table itself, so a
    // command added later is checked without touching this test.
    for (command, keystroke) in keymap.bindings() {
        let parsed = spaceport_keymap::parse_keystroke(keystroke)
            .unwrap_or_else(|error| panic!("{command:?} binds an unparsable {keystroke}: {error}"));
        assert!(
            !bare(&parsed),
            "{command:?} is bound to the bare key {keystroke}, which belongs to the terminal"
        );
    }
}
