//! Shared row and control builders for the Settings pages, at the paths the
//! pages already use: `spaceport-settings-window`'s kit, which words what it
//! draws. Pure rendering: they take the theme and return elements; state and
//! saves stay on the view.
// i18n: migrated
#[cfg(any(windows, target_os = "macos"))]
use super::catalog::Entry;
use super::inputs::NumberEdit;
use gpui::{prelude::*, *};
use spaceport_settings_window::look::SettingsLook;
#[cfg(any(windows, target_os = "macos"))]
use spaceport_settings_window::ui::row as kit_row;
use spaceport_settings_window::ui::{Editing, data_row as kit_data_row};
// The launch-at-login row draws its own section heading and switch; no other
// page does.
#[cfg(any(windows, target_os = "macos"))]
use spaceport_settings_window::ui::section as kit_section;
#[cfg(any(windows, target_os = "macos"))]
pub(in crate::settings_window) use spaceport_settings_window::ui::toggle;

/// The row height only the native check and the font tests name. The
/// native module is macOS-gated, so this re-export follows it; the font
/// test reads the crate path directly.
#[cfg(all(feature = "integration-test", target_os = "macos"))]
pub(in crate::settings_window) use spaceport_settings_window::ui::ROW_HEIGHT;
pub(in crate::settings_window) use spaceport_settings_window::ui::{
    Dropdown, NumberChange, NumberFinish, Row, finish_typed, parse_hex_input, seed_text,
};

/// A section heading, tagged with the app that holds its settings. Only the
/// launch-at-login row opens one; the crate pages word their own.
#[cfg(any(windows, target_os = "macos"))]
pub(in crate::settings_window) fn section(
    look: SettingsLook<'_>,
    title: &str,
    tag_source: Option<spaceport_settings_window::ui::Source>,
) -> Div {
    kit_section(look, title, tag_source)
}

/// A catalogued row, its title and description read from the catalog.
#[cfg(any(windows, target_os = "macos"))]
pub(in crate::settings_window) fn row<'a>(look: SettingsLook<'a>, entry: &Entry) -> Row<'a> {
    kit_row(look, entry)
}

/// A row the catalog does not list because it is built from data.
pub(in crate::settings_window) fn data_row<'a>(
    look: SettingsLook<'a>,
    id: impl Into<SharedString>,
    title: impl Into<SharedString>,
) -> Row<'a> {
    kit_data_row(look, id, title)
}

/// What a number field shows in its value's place while it is typed into: the
/// window's own text field, which the kit draws in the frame it keeps.
pub(in crate::settings_window) fn editing(edit: Option<&NumberEdit>) -> Option<Editing> {
    edit.map(|edit| Editing {
        input: edit.input.clone().into_any_element(),
        invalid: edit.invalid,
    })
}
