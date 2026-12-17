//! Theme: appearance mode, the library to browse, the card grid whose hover
//! previews the theme in the real Herdr windows, then the window backdrop and
//! terminal padding.
//!
//! The page draws the mode strip, the side of a pair that follows the system,
//! the follow and contrast switches and the library strip, and places the rows
//! the window draws itself: the search field it owns, the scrolled grid it
//! fills, and the Window page's backdrop and padding. What a control asks for
//! the page reports through `on_report`; the window owns the theme it drafts,
//! the preview it shows in its other windows, and every save.

use crate::look::SettingsLook;
use crate::themes::Sources;
use crate::ui;
use gpui::{prelude::*, *};
use spaceport_i18n::{FluentValue, message};
use spaceport_settings::catalog;
use spaceport_settings::contrast::Contrast;
use spaceport_settings::theme::{FOLLOW_HERDR, ThemeName};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// The messages naming the page's two sections.
const MODE: &str = "settings-theme-section-mode";
const THEMES: &str = "settings-theme-section-themes";
/// The message naming the theme value that uses Herdr's own theme.
const FOLLOW_HERDR_NAME: &str = "settings-theme-follow-herdr";
/// The pair's description, which names the theme each side holds.
const SIDE_HINT: &str = "settings-theme-side-hint";
/// The two brightnesses a single theme is picked by, and the pair the theme
/// follows the system with.
const LIGHT: &str = "settings-theme-light";
const DARK: &str = "settings-theme-dark";
const SYSTEM: &str = "settings-theme-system";
/// The libraries the strip lists, in the order it lists them.
const LIBRARY_ALL: &str = "settings-theme-library-all";
const LIBRARY_GHOSTTY: &str = "settings-theme-library-ghostty";
const LIBRARY_HERDR: &str = "settings-theme-library-herdr";
/// The button that opens the saved theme when it is a file.
#[cfg(any(target_os = "macos", target_os = "linux"))]
const OPEN_FILE: &str = "settings-theme-open-file";
/// What the contrast row says while the system's own contrast theme decides
/// the level.
const CONTRAST_FROM_SYSTEM: &str = "settings-theme-contrast-from-system";

/// Every id this module names without arguments, so a test can check each is a
/// message. The open-file button's is named only where that button is drawn;
/// the pair's description names its own arguments, checked with them.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[
    CONTRAST_FROM_SYSTEM,
    DARK,
    FOLLOW_HERDR_NAME,
    LIBRARY_ALL,
    LIBRARY_GHOSTTY,
    LIBRARY_HERDR,
    LIGHT,
    MODE,
    SYSTEM,
    THEMES,
];

/// How the page shows the theme value being drafted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Dark,
    Light,
    System,
}

/// Which libraries the strip lists, as its three segments.
#[derive(Clone, Copy, PartialEq)]
enum Library {
    All,
    Ghostty,
    Herdr,
}

impl Library {
    /// The segment the listed libraries mark as chosen: both, or whichever of
    /// the two is on, since neither is never listed.
    const fn of(sources: Sources) -> Self {
        match (sources.ghostty, sources.herdr) {
            (true, true) => Self::All,
            (true, false) => Self::Ghostty,
            (false, _) => Self::Herdr,
        }
    }

    /// The libraries picking this segment lists.
    const fn sources(self) -> Sources {
        match self {
            Self::All => Sources::ALL,
            Self::Ghostty => Sources {
                ghostty: true,
                herdr: false,
            },
            Self::Herdr => Sources {
                ghostty: false,
                herdr: true,
            },
        }
    }
}

/// What a control on the Theme page asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// The contrast in effect was switched to this.
    Contrast(Contrast),
    /// The follow-Herdr switch now shows this: `true` uses Herdr's own theme.
    Follow(bool),
    /// A mode was picked: one brightness, or the system appearance.
    Mode(Mode),
    /// Open the file the saved theme is.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    OpenFile(PathBuf),
    /// This side of the pair is the one the grid below edits.
    Side(bool),
    /// The libraries the grid lists were switched to these.
    Sources(Sources),
}

/// The values one render of the Theme page draws.
#[derive(Clone)]
pub struct Values<'a> {
    /// Whether the system's own contrast theme forces the high level, so the
    /// switch shows it and cannot change it.
    pub contrast_from_system: bool,
    /// The theme value the next choice builds on: an unsaved draft, else the
    /// saved one.
    pub drafted_theme: &'a str,
    /// Which side of a theme that follows the system the grid edits.
    pub editing_light: bool,
    /// Whether Herdr names the theme in both appearances, so the switch speaks
    /// for the whole setting.
    pub follows_herdr: bool,
    /// Whether the contrast in effect is the high one, the system's included.
    pub high_contrast: bool,
    /// Whether the theme in effect is light, so the strip marks Light.
    pub is_light: bool,
    /// The saved theme as a file on disk, when it is one.
    pub open_file: Option<PathBuf>,
    /// The libraries the grid lists.
    pub sources: Sources,
}

/// The rows the window draws itself, which the page places among its own.
pub struct Supplied {
    /// The scrolled grid of cards, which the window fills as it scrolls.
    pub results: AnyElement,
    /// The search field above the grid, which keeps the text and caret.
    pub search: AnyElement,
    /// Theme > Window and Terminal padding, which the window page draws.
    pub window: AnyElement,
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The saved theme as a file on disk, when it is one.
pub fn theme_file(name: &str) -> Option<PathBuf> {
    if let Some(relative) = name.strip_prefix("~/") {
        return Some(PathBuf::from(std::env::var_os("HOME")?).join(relative));
    }
    Path::new(name).is_absolute().then(|| PathBuf::from(name))
}

/// How the page shows a theme value: [`FOLLOW_HERDR`] is a config value, shown
/// as a message; every other name is data.
fn display_name(name: &str) -> String {
    if name == FOLLOW_HERDR {
        message(FOLLOW_HERDR_NAME, &[])
    } else {
        name.to_owned()
    }
}

/// The Theme page: its two sections, the pair's side between the mode and the
/// follow switch, and the rows the window hands in above and below the grid.
pub fn theme(
    look: SettingsLook<'_>,
    values: Values<'_>,
    supplied: Supplied,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let drawn = Drawn {
        look,
        values: &values,
        on_report: &on_report,
    };
    div()
        .debug_selector(|| "settings-appearance".into())
        .w_full()
        .flex()
        .flex_col()
        .min_w_0()
        .child(ui::section(look, &message(MODE, &[]), None))
        .child(mode_row(&drawn))
        .children(drawn.following_system().then(|| side_row(&drawn)))
        .child(follow_row(&drawn))
        .child(contrast_row(&drawn))
        .child(ui::section(look, &message(THEMES, &[]), None))
        .child(source_row(&drawn))
        .child(div().mt(px(8.)).child(supplied.search))
        .children(open_file(&drawn))
        .child(
            div()
                .debug_selector(|| "settings-theme-grid".into())
                .mt(px(8.))
                .flex()
                .flex_col()
                .flex_1()
                .child(supplied.results),
        )
        .child(supplied.window)
}

/// One render of the page's values, with the look it draws in and the report its controls
/// answer through.
struct Drawn<'a> {
    look: SettingsLook<'a>,
    values: &'a Values<'a>,
    on_report: &'a Rc<OnReport>,
}

impl Drawn<'_> {
    /// Whether the drafted theme follows the system appearance, so the pair's
    /// side row is drawn. Mirrors `Availability::FollowingSystemTheme`, which
    /// the window's search reads through `PageState::available`; the two must
    /// stay equal or search offers a row the page does not draw.
    fn following_system(&self) -> bool {
        ThemeName::follows_system(self.values.drafted_theme)
    }

    /// The mode the strip marks as chosen.
    fn mode(&self) -> Mode {
        let values = self.values;
        if self.following_system() {
            Mode::System
        } else if values.is_light {
            Mode::Light
        } else {
            Mode::Dark
        }
    }
}

/// Light, dark or the system appearance: which brightness the theme is.
fn mode_row<'a>(drawn: &Drawn<'a>) -> ui::Row<'a> {
    let look = drawn.look;
    let on_report = drawn.on_report.clone();
    ui::row(look, &catalog::THEME_MODE).control(ui::segmented(
        look,
        "theme-mode-control",
        &[
            (Mode::Light, message(LIGHT, &[])),
            (Mode::Dark, message(DARK, &[])),
            (Mode::System, message(SYSTEM, &[])),
        ],
        Some(drawn.mode()),
        true,
        move |mode, window, cx| on_report(Report::Mode(mode), window, cx),
    ))
}

/// Shown while following: which side of the pair the grid below changes.
fn side_row<'a>(drawn: &Drawn<'a>) -> ui::Row<'a> {
    let look = drawn.look;
    let values = drawn.values;
    let on_report = drawn.on_report.clone();
    ui::row(look, &catalog::THEME_SIDE)
        // The page also names the pair's two themes.
        .description(message(
            SIDE_HINT,
            &[
                (
                    "light",
                    FluentValue::from(display_name(ThemeName::side(values.drafted_theme, true))),
                ),
                (
                    "dark",
                    FluentValue::from(display_name(ThemeName::side(values.drafted_theme, false))),
                ),
            ],
        ))
        .control(ui::segmented(
            look,
            "theme-side-control",
            &[(true, message(LIGHT, &[])), (false, message(DARK, &[]))],
            Some(values.editing_light),
            true,
            move |light, window, cx| on_report(Report::Side(light), window, cx),
        ))
}

/// Whether Herdr's own theme is the one in effect.
fn follow_row<'a>(drawn: &Drawn<'a>) -> ui::Row<'a> {
    let look = drawn.look;
    let following = drawn.values.follows_herdr;
    let on_report = drawn.on_report.clone();
    ui::row(look, &catalog::THEME_FOLLOW)
        .tag(ui::Source::Herdr)
        .switch(
            ui::toggle(&look, "theme-follow-toggle", following, true)
                .on_click(move |_, window, cx| on_report(Report::Follow(!following), window, cx)),
        )
}

/// The contrast the app's own colors are drawn with.
fn contrast_row<'a>(drawn: &Drawn<'a>) -> ui::Row<'a> {
    let look = drawn.look;
    let high = drawn.values.high_contrast;
    let on_report = drawn.on_report.clone();
    let row = ui::row(look, &catalog::THEME_CONTRAST);
    // The system's contrast theme wins over the saved setting: the switch
    // shows the level it gives and has no click to turn it off.
    if drawn.values.contrast_from_system {
        return row
            .disabled(message(CONTRAST_FROM_SYSTEM, &[]))
            .switch(ui::toggle(&look, "theme-contrast-toggle", high, false));
    }
    row.switch(
        ui::toggle(&look, "theme-contrast-toggle", high, true).on_click(move |_, window, cx| {
            let contrast = if high {
                Contrast::Standard
            } else {
                Contrast::High
            };
            on_report(Report::Contrast(contrast), window, cx)
        }),
    )
}

/// The libraries the grid below lists.
fn source_row<'a>(drawn: &Drawn<'a>) -> ui::Row<'a> {
    let look = drawn.look;
    let on_report = drawn.on_report.clone();
    ui::row(look, &catalog::THEME_SOURCE).control(ui::segmented(
        look,
        "theme-source-control",
        &[
            (Library::All, message(LIBRARY_ALL, &[])),
            (Library::Ghostty, message(LIBRARY_GHOSTTY, &[])),
            (Library::Herdr, message(LIBRARY_HERDR, &[])),
        ],
        Some(Library::of(drawn.values.sources)),
        true,
        move |library, window, cx| on_report(Report::Sources(library.sources()), window, cx),
    ))
}

/// A button that opens the saved theme when it is a file.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn open_file(drawn: &Drawn<'_>) -> Option<Div> {
    let path = drawn.values.open_file.clone()?;
    let on_report = drawn.on_report.clone();
    Some(
        div().mt(px(8.)).flex().child(
            ui::button(
                &drawn.look,
                "theme-open-file",
                message(OPEN_FILE, &[]),
                true,
            )
            .on_click(move |_, window, cx| on_report(Report::OpenFile(path.clone()), window, cx)),
        ),
    )
}

/// Only the platforms with a program to open a file with can show it.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn open_file(_: &Drawn<'_>) -> Option<Div> {
    None
}

#[cfg(test)]
mod tests;
