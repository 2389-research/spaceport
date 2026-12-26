// ABOUTME: Shares row and control builders across the Settings pages.
// ABOUTME: Keeps segmented choices within the width available to each row.
//! Shared row and control builders for the Settings pages. Pure rendering:
//! they take the look the window draws in and return elements; state and saves
//! stay on the view.
//!
//! The row's layout is its own module: one path for a title, its description
//! or disabled reason and the controls beside or below it, which a
//! catalogued row and one built from data both take. The entry lookup, the
//! source tag and the selectors are separate from it, and none of them writes:
//! a control reports what it was asked for, and the window that owns the
//! preference saves it.
//!
//! The words are this crate's: it names its own messages and reads them in the
//! language the window shows. The one word it does not name is a catalogued
//! row's title or description, which arrives as an id and is read through
//! `message`.
use crate::look::SettingsLook;
use gpui::*;
use spaceport_widgets::choices;

mod entry;
mod layout;
mod source;

pub mod number;
pub mod popover;
pub mod swatches;

pub use entry::row;
pub use layout::{Row, data_row, note, section};
pub use number::{
    Editing, Look, Number, NumberChange, NumberFinish, Unit, finish_typed, number, parse_number,
    seed_text,
};
pub use popover::{Dropdown, DropdownReport, Override, VALUE_MARK, dropdown, override_dropdown};
pub use source::Source;
pub use spaceport_settings::fields::Steps;
pub use swatches::{HostColorChange, parse_hex_input, swatch_row};

/// The height a settings row keeps, so rows with and without a control line up.
pub use spaceport_widgets::controls::ROW_HEIGHT;
/// The kit's bordered button; the page adds `.on_click` when it is enabled.
pub use spaceport_widgets::controls::button;
/// The kit's switch track; the row carries the label.
pub use spaceport_widgets::controls::switch_track as toggle;

pub fn segmented<T: Copy + PartialEq + 'static>(
    look: SettingsLook<'_>,
    id: &'static str,
    options: &[(T, impl Clone + Into<SharedString>)],
    selected: Option<T>,
    enabled: bool,
    on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let items = options
        .iter()
        .map(|(_, label)| choices::Choice {
            label: label.clone().into(),
            enabled,
        })
        .collect::<Vec<_>>();
    let values = options.iter().map(|(value, _)| *value).collect::<Vec<_>>();
    let selected_index =
        selected.and_then(|selected| values.iter().position(|value| *value == selected));
    choices::strip(
        &look,
        id,
        None,
        choices::StripLook::Framed,
        enabled,
        &items,
        selected_index,
        move |index, window, cx| on_pick(values[index], window, cx),
    )
    .max_w_full()
    .flex_wrap()
}

#[cfg(test)]
mod tests;
