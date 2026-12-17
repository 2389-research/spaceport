//! Theme > Window and Terminal padding: what shows behind the main window,
//! and the space between each terminal and the edges of its tab group.
//!
//! The page places the backdrop between its two sections and draws it from the
//! values it is handed. Each padded side draws the value it shows and reports
//! its change and the edit that opens it; the window owns the preview, the
//! field being typed into and every save, the backdrop's included.

use crate::inputs::{NumberPreview, number_value};
use crate::look::SettingsLook;
use crate::pages::backdrop;
use crate::ui::{self, Editing, Look, Number, NumberChange, Unit};
use gpui::{prelude::*, *};
use spaceport_i18n::message;
use spaceport_settings::fields::{NumberField, padding_ids};
use spaceport_settings::{Axis, Padding, Side};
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

/// What a control on the Window page asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// The window's own backdrop reported this.
    Backdrop(backdrop::Report),
    /// A padded side's field was stepped or committed to this value.
    Change(NumberField, NumberChange),
    /// A padded side's field was clicked at the value it shows: the window
    /// opens its text field there.
    Edit(NumberField, f32),
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The values one render of the page draws, so a row needs one argument.
struct Drawn<'a> {
    look: SettingsLook<'a>,
    padding: Padding,
    preview: Option<NumberPreview>,
    editing: &'a dyn Fn(NumberField) -> Option<Editing>,
    on_report: &'a Rc<OnReport>,
}

/// The Window page: its two sections, the window's own backdrop between them,
/// and a number for each padded side.
pub fn window(
    look: SettingsLook<'_>,
    backdrop: backdrop::Values<'_>,
    padding: Padding,
    preview: Option<NumberPreview>,
    editing: impl Fn(NumberField) -> Option<Editing>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let drawn = Drawn {
        look,
        padding,
        preview,
        editing: &editing,
        on_report: &on_report,
    };
    div()
        .flex()
        .flex_col()
        .child(
            ui::section(
                look,
                &message(WINDOW_SECTION, &[]),
                Some(ui::Source::Spaceport),
            )
            .debug_selector(|| "settings-window-section".into()),
        )
        .child(backdrop::backdrop(
            look,
            backdrop,
            backdrop_report(&on_report),
        ))
        .child(
            ui::section(
                look,
                &message(PADDING_SECTION, &[]),
                Some(ui::Source::Spaceport),
            )
            .debug_selector(|| "settings-terminal-padding".into()),
        )
        .children(PADDING_SIDES.map(|(axis, side)| drawn.row(axis, side)))
}

/// The backdrop's reports, as the page's own.
fn backdrop_report(
    on_report: &Rc<OnReport>,
) -> impl Fn(backdrop::Report, &mut Window, &mut App) + 'static {
    let on_report = on_report.clone();
    move |report, window, cx| on_report(Report::Backdrop(report), window, cx)
}

impl<'a> Drawn<'a> {
    /// One padded side: its catalogued row and the number for that side.
    fn row(&self, axis: Axis, side: Side) -> ui::Row<'a> {
        let field = NumberField::TerminalPadding(axis, side);
        let (entry, _) = padding_ids(axis, side);
        let value = number_value(self.preview, field, self.padding.axis(axis).side(side));
        let changed = self.on_report.clone();
        let opened = self.on_report.clone();
        ui::row(self.look, entry).control(ui::number(
            self.look,
            Number {
                id: field.selector(),
                value,
                range: field.range(),
                unit: Unit::Pixels,
                look: Look::Slider,
                enabled: true,
            },
            (self.editing)(field),
            move |change, window, cx| changed(Report::Change(field, change), window, cx),
            move |window, cx| opened(Report::Edit(field, value), window, cx),
        ))
    }
}

#[cfg(test)]
mod tests;
