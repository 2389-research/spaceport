//! Theme > Window and Terminal padding: what shows behind the main window,
//! and the space between each terminal and the edges of its tab group.
//!
//! The backdrop tiles own a file chooser and the app's native saves, so the
//! window paints them and hands them to the page that places them between its
//! two sections. Each padded side draws the value it shows and reports its
//! change and the edit that opens it; the window owns the preview, the field
//! being typed into and the save.

use crate::inputs::{NumberPreview, number_value};
use crate::ui::{self, Editing, Look, Number, NumberChange, Unit};
use gpui::{prelude::*, *};
use spaceport_i18n::message;
use spaceport_settings::fields::{NumberField, padding_ids};
use spaceport_settings::{Axis, Padding, Side, Theme};
use std::rc::Rc;

/// The message naming the section of what shows behind the window.
const WINDOW_SECTION: &str = "settings-theme-section-window";
/// The message naming the section of the terminal's padding.
const PADDING_SECTION: &str = "settings-theme-section-padding";

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[PADDING_SECTION, WINDOW_SECTION];

/// The four padded sides, in the order the page lists them.
pub const PADDING_SIDES: [(Axis, Side); 4] = [
    (Axis::X, Side::Start),
    (Axis::X, Side::End),
    (Axis::Y, Side::Start),
    (Axis::Y, Side::End),
];

/// What a field's change asks the window to do.
type OnChange = Rc<dyn Fn(NumberField, NumberChange, &mut Window, &mut App)>;
/// What opening a field's value asks the window to do.
type OnEdit = Rc<dyn Fn(NumberField, f32, &mut Window, &mut App)>;

/// The values one render of the page draws, so a row needs one argument.
struct Drawn<'a> {
    theme: &'a Theme,
    padding: Padding,
    preview: Option<NumberPreview>,
    editing: &'a dyn Fn(NumberField) -> Option<Editing>,
    on_change: &'a OnChange,
    on_edit: &'a OnEdit,
}

/// The Window page: its two sections, the window's own backdrop controls
/// between them, and a number for each padded side.
pub fn window(
    theme: &Theme,
    backdrop: AnyElement,
    padding: Padding,
    preview: Option<NumberPreview>,
    editing: impl Fn(NumberField) -> Option<Editing>,
    on_change: impl Fn(NumberField, NumberChange, &mut Window, &mut App) + 'static,
    on_edit: impl Fn(NumberField, f32, &mut Window, &mut App) + 'static,
) -> Div {
    let on_change: OnChange = Rc::new(on_change);
    let on_edit: OnEdit = Rc::new(on_edit);
    let drawn = Drawn {
        theme,
        padding,
        preview,
        editing: &editing,
        on_change: &on_change,
        on_edit: &on_edit,
    };
    div()
        .flex()
        .flex_col()
        .child(
            ui::section(
                theme,
                &message(WINDOW_SECTION, &[]),
                Some(ui::Source::Spaceport),
            )
            .debug_selector(|| "settings-window-section".into()),
        )
        .child(backdrop)
        .child(
            ui::section(
                theme,
                &message(PADDING_SECTION, &[]),
                Some(ui::Source::Spaceport),
            )
            .debug_selector(|| "settings-terminal-padding".into()),
        )
        .children(PADDING_SIDES.map(|(axis, side)| drawn.row(axis, side)))
}

impl Drawn<'_> {
    /// One padded side: its catalogued row and the number for that side.
    fn row(&self, axis: Axis, side: Side) -> ui::Row {
        let field = NumberField::TerminalPadding(axis, side);
        let (entry, _) = padding_ids(axis, side);
        let value = number_value(self.preview, field, self.padding.axis(axis).side(side));
        let on_change = self.on_change.clone();
        let on_edit = self.on_edit.clone();
        ui::row(self.theme, entry).control(ui::number(
            self.theme,
            Number {
                id: field.selector(),
                value,
                range: field.range(),
                unit: Unit::Pixels,
                look: Look::Slider,
                enabled: true,
            },
            (self.editing)(field),
            move |change, window, cx| on_change(field, change, window, cx),
            move |window, cx| on_edit(field, value, window, cx),
        ))
    }
}

#[cfg(test)]
mod tests;
