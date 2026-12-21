// ABOUTME: Names the Briefing surface's own keys, shared by its rows and body.
// ABOUTME: Opens the chosen row's existing terminal from a row or the detail.
//! The Briefing surface holds the keyboard while it covers the terminal, so the
//! keys it answers are its own and are named here once for the rows that draw
//! them and the body that reads them.
//!
//! [`OPEN_TERMINAL`] is the one chord that opens a row's existing terminal from
//! a roster row or from the detail: the platform's primary modifier (Command on
//! macOS, Control elsewhere) and Enter, spelled the way the keymap and the menu
//! bar spell a shortcut. It opens no preview, summary or second connection; the
//! window resolves the row's verified pane and navigates to it as the Terminal
//! control does.

use crate::controls::CTRL_SHORTCUTS;
use gpui::{Keystroke, Modifiers};

/// The chord that opens the chosen row's existing terminal, in keymap spelling.
pub(super) const OPEN_TERMINAL: &str = if CTRL_SHORTCUTS {
    "ctrl-enter"
} else {
    "cmd-enter"
};

/// Whether `keystroke` is [`OPEN_TERMINAL`]: Enter with no modifier but the
/// platform's primary one.
pub(super) fn opens_terminal(keystroke: &Keystroke) -> bool {
    let primary = if CTRL_SHORTCUTS {
        Modifiers::control()
    } else {
        Modifiers::command()
    };
    keystroke.key == "enter" && keystroke.modifiers == primary
}
