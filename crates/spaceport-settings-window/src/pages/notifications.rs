//! Notifications: Herdr's delivery, this app's toasts, and the sound.
//!
//! The page draws Herdr's delivery, toast and sound values, Spaceport's own
//! overrides of the toast, and the delay and volume fields it is handed. What a
//! control asks for — a delivery, a preference, a shared edit, an override
//! dropdown's list, or a number field's change or typed text — it reports
//! through `on_report`; the window owns every save, the fields being typed into,
//! and the sound it previews.

use crate::look::SettingsLook;
use crate::ui::{
    self, Dropdown, DropdownReport, Editing, Look, Number, NumberChange, Override, Unit,
};
use gpui::{prelude::*, *};
use spaceport_i18n::message;
use spaceport_settings::catalog::{self, Entry};
use spaceport_settings::fields::{DropdownField, NumberField, TOAST_POSITIONS};
use spaceport_settings::herdr_settings::{Edit as SharedEdit, ToastDelivery, ToastPosition};
use spaceport_settings::notifications::NotificationSettings;
use spaceport_settings::preferences::Preference;
use std::rc::Rc;

/// The messages naming the page's sections.
const DELIVERY: &str = "settings-notifications-section-delivery";
const TOASTS: &str = "settings-notifications-section-toasts";
const SOUND: &str = "settings-notifications-section-sound";
/// The button that drops this app's own toast delay.
const DELAY_RESET: &str = "settings-notifications-delay-reset";
/// The button that plays a notification sound.
const SOUND_TEST: &str = "settings-notifications-sound-test";
/// The sound row's description while there is no window to play in.
const NO_WINDOW: &str = "settings-notifications-sound-description-no-window";
/// Each way a notification is delivered, with the message naming it.
const DELIVERIES: &[(ToastDelivery, &str)] = &[
    (ToastDelivery::Off, "settings-notifications-delivery-off"),
    (
        ToastDelivery::Herdr,
        "settings-notifications-delivery-herdr",
    ),
    (
        ToastDelivery::Terminal,
        "settings-notifications-delivery-terminal",
    ),
    (
        ToastDelivery::System,
        "settings-notifications-delivery-system",
    ),
];

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] =
    &[DELAY_RESET, DELIVERY, NO_WINDOW, SOUND, SOUND_TEST, TOASTS];

/// What a control on the Notifications page asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// Herdr's toast delivery was picked.
    Delivery(ToastDelivery),
    /// The dropdown the window has open asks for this.
    Dropdown(DropdownReport),
    /// A number field was stepped or committed to this value.
    Number(NumberField, NumberChange),
    /// Save a preference in Spaceport's own settings file.
    Preference(Preference),
    /// Play the notification sound the sound row's switch follows.
    PreviewSound,
    /// Save a setting in Herdr's shared file.
    Shared(SharedEdit),
    /// The typed field of `field` was clicked at the value it shows: the window
    /// opens its text field there.
    TypeNumber(NumberField, f32),
}

/// Herdr's toast and sound settings, as the page's rows show them.
#[derive(Clone, Copy)]
pub struct Herdr {
    /// The toast delivery Herdr was configured with, or none while its file has
    /// not been read.
    pub delivery: Option<ToastDelivery>,
    /// Where Herdr's toasts sit, or the shipped default while its file has not
    /// been read.
    pub position: ToastPosition,
    /// Whether Herdr plays its notification sound.
    pub sound: bool,
}

/// The values one render of the Notifications page draws.
#[derive(Clone, Copy)]
pub struct Values<'a> {
    /// The toast delay in seconds the field shows.
    pub delay: f32,
    /// Whether Spaceport's own file overrides Herdr's delay, so the row offers
    /// a reset.
    pub delay_overridden: bool,
    /// Whether the finished-notice switch is on.
    pub finished: bool,
    /// Why the rows that write Herdr's file are disabled, if they are.
    pub gate: Option<&'a str>,
    /// Herdr's settings, or the shipped defaults while its file has not been
    /// read.
    pub herdr: Herdr,
    /// The dropdown the window has open, if one is.
    pub open: Option<&'a Dropdown>,
    /// Spaceport's own overrides of Herdr's toast settings.
    pub overrides: NotificationSettings,
    /// Whether the controls that write Herdr's file respond.
    pub ready: bool,
    /// Whether a main window is open, so a sound can be previewed.
    pub source_alive: bool,
    /// The volume in percent the field shows: a queued or saving edit wins over
    /// the file's.
    pub volume: f32,
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The Notifications page: Herdr's delivery, then this app's toasts and its
/// sound. `editing` is the window's text field for the number it is typed into.
pub fn notifications(
    look: SettingsLook<'_>,
    values: Values<'_>,
    editing: impl Fn(NumberField) -> Option<Editing>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let drawn = Drawn {
        look,
        values: &values,
        editing: &editing,
        on_report: &on_report,
    };
    div()
        .flex()
        .flex_col()
        .child(delivery_section(&drawn))
        .child(toasts_section(&drawn))
        .child(sound_section(&drawn))
}

/// One render of the page's values, with the look it draws in, the fields being typed into
/// and the report its controls answer through.
struct Drawn<'a> {
    look: SettingsLook<'a>,
    values: &'a Values<'a>,
    editing: &'a dyn Fn(NumberField) -> Option<Editing>,
    on_report: &'a Rc<OnReport>,
}

impl<'a> Drawn<'a> {
    /// The row, disabled with the reason the window gives while this build
    /// cannot write Herdr's file.
    fn gated(&self, row: ui::Row<'a>) -> ui::Row<'a> {
        match self.values.gate {
            Some(reason) => row.disabled(reason),
            None => row,
        }
    }
}

/// Herdr's delivery of a notification, and whether a finished notice is shown.
fn delivery_section(drawn: &Drawn<'_>) -> Div {
    let look = drawn.look;
    let values = drawn.values;
    let finished = values.finished;
    div()
        .child(ui::section(
            look,
            &message(DELIVERY, &[]),
            Some(ui::Source::Herdr),
        ))
        .child(
            drawn
                .gated(ui::row(look, &catalog::NOTIF_DELIVERY))
                .control(ui::segmented(
                    look,
                    "notif-delivery-control",
                    &choices(DELIVERIES),
                    values.herdr.delivery,
                    values.ready,
                    pick(drawn.on_report, Report::Delivery),
                )),
        )
        .child(
            ui::row(look, &catalog::NOTIF_FINISHED)
                .tag(ui::Source::Spaceport)
                .switch(switch(
                    look,
                    "notif-finished-toggle",
                    finished,
                    true,
                    Report::Preference(Preference::NotificationFinished(!finished)),
                    drawn.on_report,
                )),
        )
}

/// This app's toast: whether it shows, how long it waits, and where it sits.
fn toasts_section(drawn: &Drawn<'_>) -> Div {
    let look = drawn.look;
    let values = drawn.values;
    let overrides = values.overrides;
    let delivered = values.herdr.delivery == Some(ToastDelivery::Herdr);
    div()
        .child(ui::section(
            look,
            &message(TOASTS, &[]),
            Some(ui::Source::Spaceport),
        ))
        .child(
            ui::row(look, &catalog::NOTIF_SHOW).control(ui::override_dropdown(
                look,
                &Override::on_off(DropdownField::ToastEnabled, delivered, overrides.enabled()),
                values.open,
                dropdown_report(drawn.on_report),
            )),
        )
        .child(delay_row(drawn))
        .child(
            ui::row(look, &catalog::NOTIF_POSITION).control(ui::override_dropdown(
                look,
                &Override::position(
                    DropdownField::ToastPosition,
                    &TOAST_POSITIONS,
                    values.herdr.position,
                    overrides.position(),
                ),
                values.open,
                dropdown_report(drawn.on_report),
            )),
        )
}

/// The delay in seconds, with a reset while this app's file overrides Herdr's.
fn delay_row<'a>(drawn: &Drawn<'a>) -> ui::Row<'a> {
    let row = number_row(
        drawn,
        &catalog::NOTIF_DELAY,
        NumberField::ToastDelay,
        Unit::Seconds,
        Look::Steppers,
        drawn.values.delay,
    );
    if !drawn.values.delay_overridden {
        return row;
    }
    let on_report = drawn.on_report.clone();
    row.control(
        ui::button(
            &drawn.look,
            "notif-delay-reset",
            message(DELAY_RESET, &[]),
            true,
        )
        .on_click(move |_, window, cx| {
            on_report(
                Report::Preference(Preference::NotificationDelay(None)),
                window,
                cx,
            )
        }),
    )
}

/// Herdr's sound, with the window's preview of it, and this app's volume.
fn sound_section(drawn: &Drawn<'_>) -> Div {
    let look = drawn.look;
    let values = drawn.values;
    let alive = values.source_alive;
    let sound = values.herdr.sound;
    let on_report = drawn.on_report.clone();
    // Without a main window the row adds how to preview.
    let row = ui::row(look, &catalog::NOTIF_SOUND).tag(ui::Source::Herdr);
    let row = drawn.gated(row);
    let row = if alive {
        row
    } else {
        row.description(message(NO_WINDOW, &[]))
    };
    div()
        .child(ui::section(look, &message(SOUND, &[]), None))
        .child(
            row.control(
                ui::button(&look, "notif-sound-test", message(SOUND_TEST, &[]), alive).when(
                    alive,
                    |button| {
                        button.on_click(move |_, window, cx| {
                            on_report(Report::PreviewSound, window, cx)
                        })
                    },
                ),
            )
            .switch(switch(
                look,
                "notif-sound-toggle",
                sound,
                values.ready,
                Report::Shared(SharedEdit::Sound(!sound)),
                drawn.on_report,
            )),
        )
        .child(
            number_row(
                drawn,
                &catalog::NOTIF_VOLUME,
                NumberField::SoundVolume,
                Unit::Percent,
                Look::Slider,
                values.volume,
            )
            .tag(ui::Source::Spaceport),
        )
}

/// A catalogued row with one number field, which reports its steps, its commits
/// and the click that opens it.
fn number_row<'a>(
    drawn: &Drawn<'a>,
    entry: &Entry,
    field: NumberField,
    unit: Unit,
    shape: Look,
    value: f32,
) -> ui::Row<'a> {
    let look = drawn.look;
    let on_report = drawn.on_report.clone();
    let change = {
        let on_report = drawn.on_report.clone();
        move |change: NumberChange, window: &mut Window, cx: &mut App| {
            on_report(Report::Number(field, change), window, cx)
        }
    };
    let edit = move |window: &mut Window, cx: &mut App| {
        on_report(Report::TypeNumber(field, value), window, cx)
    };
    ui::row(look, entry).control(ui::number(
        look,
        Number {
            id: field.selector(),
            value,
            range: field.range(),
            unit,
            look: shape,
            enabled: true,
        },
        (drawn.editing)(field),
        change,
        edit,
    ))
}

/// A switch that reports what flipping it asks for, while it responds.
fn switch(
    look: SettingsLook<'_>,
    id: &'static str,
    checked: bool,
    enabled: bool,
    report: Report,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let on_report = on_report.clone();
    ui::toggle(&look, id, checked, enabled).when(enabled, |toggle| {
        toggle.on_click(move |_, window, cx| on_report(report.clone(), window, cx))
    })
}

/// The choices of a segmented control, each named by its message id.
fn choices<T: Copy>(options: &[(T, &str)]) -> Vec<(T, String)> {
    options
        .iter()
        .map(|&(value, id)| (value, message(id, &[])))
        .collect()
}

/// A segmented control's pick, reported as the page's own.
fn pick<T: 'static>(
    on_report: &Rc<OnReport>,
    report: impl Fn(T) -> Report + 'static,
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    let on_report = on_report.clone();
    move |value, window, cx| on_report(report(value), window, cx)
}

/// An override dropdown's entries, reported as the page's own.
fn dropdown_report(
    on_report: &Rc<OnReport>,
) -> impl Fn(DropdownReport, &mut Window, &mut App) + 'static {
    let on_report = on_report.clone();
    move |report, window, cx| on_report(Report::Dropdown(report), window, cx)
}

#[cfg(test)]
mod tests;
