//! Configuration: the files behind these settings, and the button that reads
//! them again.
//!
//! The page draws the paths it is handed and reports what a button asks for;
//! only the window that owns the files hands one to the platform or reads them
//! again, and only that window knows why one of them cannot be edited.

use crate::look::SettingsLook;
use crate::ui;
use gpui::{prelude::*, *};
use spaceport_i18n::message;
use spaceport_settings::catalog::{self, Entry};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// The message naming the page's section.
const FILES: &str = "settings-configuration-section-files";
/// The message naming the button that opens a file in the default editor.
const OPEN: &str = "settings-configuration-open";
/// The message naming the button that reads the files again.
const RELOAD: &str = "settings-reload";
/// The message naming the button that reveals a file in the file manager.
const REVEAL: &str = "settings-configuration-reveal";
/// The message a file's row shows while this build cannot name the file.
const UNAVAILABLE: &str = "settings-configuration-unavailable";

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[FILES, OPEN, RELOAD, REVEAL, UNAVAILABLE];

/// Whether this build has a program to hand a file's path to: the file manager
/// it reveals the file in, or the editor it opens it with.
const OPENS_FILES: bool = cfg!(any(target_os = "macos", target_os = "linux"));

/// What a file row's button does with the file it is drawn for.
#[derive(Clone, Copy)]
enum Tool {
    /// Open the file in the default editor.
    Open,
    /// Show the file in the file manager.
    Reveal,
}

impl Tool {
    /// The buttons a file's row draws, in the order it draws them.
    const ALL: [Self; 2] = [Self::Reveal, Self::Open];

    /// The suffix the button's id ends with, after its row's id.
    fn suffix(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Reveal => "reveal",
        }
    }

    /// The message naming the button.
    fn message(self) -> &'static str {
        match self {
            Self::Open => OPEN,
            Self::Reveal => REVEAL,
        }
    }

    /// What a click on the button asks the window for.
    fn report(self, file: PathBuf) -> Report {
        match self {
            Self::Open => Report::Open(file),
            Self::Reveal => Report::Reveal(file),
        }
    }
}

/// What a button on the Configuration page asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// Open `file` in the default editor.
    Open(PathBuf),
    /// Read the settings files again.
    Reload,
    /// Show `file` in the file manager.
    Reveal(PathBuf),
}

/// The values one render of the page draws.
#[derive(Clone, Copy)]
pub struct Values<'a> {
    /// Why the shared file's row cannot be edited, if it cannot: this build
    /// cannot write Herdr's file, or it has not been read. The window words it,
    /// so only that window's rule shows a reason.
    pub gate: Option<&'a str>,
    /// The local file the Reveal and Open buttons hand the platform, when the
    /// window has one.
    pub local_file: Option<&'a Path>,
    /// The local settings file as its row shows it: the path, or the words the
    /// window gives when it cannot name one.
    pub local_path: &'a str,
    /// Herdr's shared file, when this build read it.
    pub shared: Option<&'a Path>,
}

/// What a control reports, as the page's buttons share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The Configuration page: the file Spaceport saves to, the file Herdr's own
/// settings live in, and the button that reads both again.
pub fn configuration(
    look: SettingsLook<'_>,
    values: Values<'_>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let shared = file_row(
        look,
        &catalog::CONFIG_SHARED,
        ui::Source::Herdr,
        values.shared.map_or_else(
            || message(UNAVAILABLE, &[]),
            |path| path.display().to_string(),
        ),
        values.shared,
        &on_report,
    );
    let shared = match values.gate {
        Some(reason) => shared.disabled(reason),
        None => shared,
    };
    let on_reload = on_report.clone();
    div()
        .flex()
        .flex_col()
        .child(ui::section(look, &message(FILES, &[]), None))
        .child(file_row(
            look,
            &catalog::CONFIG_LOCAL,
            ui::Source::Spaceport,
            values.local_path.to_owned(),
            values.local_file,
            &on_report,
        ))
        .child(shared)
        .child(
            ui::row(look, &catalog::CONFIG_RELOAD).control(
                ui::button(&look, "config-reload-button", message(RELOAD, &[]), true)
                    .on_click(move |_, window, cx| on_reload(Report::Reload, window, cx)),
            ),
        )
}

/// A file's row: its catalogued title, the app that writes the file, the path
/// search matches in place of the entry's description, and the buttons that
/// hand the path to the platform.
fn file_row<'a>(
    look: SettingsLook<'a>,
    entry: &'static Entry,
    source: ui::Source,
    text: String,
    file: Option<&Path>,
    on_report: &Rc<OnReport>,
) -> ui::Row<'a> {
    let mut row = ui::row(look, entry).tag(source).description(text);
    if !OPENS_FILES {
        return row;
    }
    for tool in Tool::ALL {
        // A file the window has no path for leaves its buttons dimmed.
        let enabled = file.is_some();
        let report = file.map(|file| tool.report(file.to_path_buf()));
        let on_report = on_report.clone();
        row = row.control(
            ui::button(
                &look,
                format!("{}-{}", entry.id, tool.suffix()),
                message(tool.message(), &[]),
                enabled,
            )
            .when(enabled, |button| {
                button.on_click(move |_, window, cx| {
                    if let Some(report) = report.clone() {
                        on_report(report, window, cx);
                    }
                })
            }),
        );
    }
    row
}

#[cfg(test)]
mod tests;
