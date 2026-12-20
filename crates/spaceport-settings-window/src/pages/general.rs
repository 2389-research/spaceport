// ABOUTME: Draws the General settings and reports edits to the owning window.
// ABOUTME: Shows pending restart notes independently for Herdr 2 and Rex.
//! General: the interface toggles (Core's among them), the app icon picker,
//! the optional `[features]` flags, clipboard feedback, the browser skill, and
//! the rows the window draws itself.
//!
//! The page draws the values it is handed and reports what a control asks for
//! through `on_report`; only the window that owns the settings saves it. Three
//! rows are the window's and arrive as elements: General > Language, which the
//! language page draws, the `[chat.env]` field, which the window keeps and the
//! page draws its card around, and launch at login, which is platform code.
//! The icon picker's keyboard is the window's too, and arrives as the focus it
//! takes and the handler that answers it.

use crate::forms;
use crate::inputs::{NumberPreview, number_value};
use crate::look::SettingsLook;
use crate::ui::{
    self, Dropdown, DropdownReport, Editing, Look, Number, NumberChange, Override, Unit,
};
use gpui::{prelude::*, *};
use spaceport_i18n::message;
use spaceport_settings::catalog::{self, Availability, Entry};
use spaceport_settings::fields::{CLIPBOARD_POSITIONS, DropdownField, NumberField};
use spaceport_settings::herdr_settings::Edit as SharedEdit;
use spaceport_settings::notifications::{ClipboardToast, ClipboardToastSettings};
use spaceport_settings::preferences::Preference;
use spaceport_settings::{AppIcon, ChatLauncher, ChatLayoutMode, Feature, Features, chat};
use std::rc::Rc;

pub mod app_icon;

/// The `[chat.env]` card: its heading, the note under the field, the note a
/// refused text shows, and the button that applies it.
const CHAT_ENV: &str = "settings-integrations-chat-env";
const CHAT_ENV_APPLY: &str = "settings-integrations-chat-env-apply";
const CHAT_ENV_INVALID: &str = "settings-integrations-chat-env-invalid";
const CHAT_ENV_NOTE: &str = "settings-integrations-chat-env-note";
/// The messages naming the page's sections.
const CLIPBOARD: &str = "settings-general-section-clipboard";
const FEATURES: &str = "settings-general-section-features";
const INTERFACE: &str = "settings-general-section-interface";
const SKILL: &str = "settings-general-section-browser-skill";
/// The notes under switches whose saved values differ from this session.
const RESTART: &str = "settings-general-herdr-core-restart";
const REX_RESTART: &str = "settings-general-rex-restart";
/// The skill row's description until the skill is installed.
const SKILL_MISSING: &str = "settings-general-browser-skill-missing";
/// The browser-skill button, by the state it offers: the control it is clicked
/// by and the message naming what it does.
const SKILL_INSTALL: (&str, &str) = (
    "general-browser-skill-install",
    "settings-general-browser-skill-install",
);
const SKILL_REMOVE: (&str, &str) = (
    "general-browser-skill-remove",
    "settings-general-browser-skill-remove",
);

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[
    CHAT_ENV,
    CHAT_ENV_APPLY,
    CHAT_ENV_INVALID,
    CHAT_ENV_NOTE,
    CLIPBOARD,
    FEATURES,
    INTERFACE,
    RESTART,
    REX_RESTART,
    SKILL,
    SKILL_INSTALL.1,
    SKILL_MISSING,
    SKILL_REMOVE.1,
];

/// What a control on the General page asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// The app icon picker chose this artwork.
    AppIcon(AppIcon),
    /// Apply the `[chat.env]` field's text: parse it and save it.
    ChatEnv,
    /// The dropdown the window has open asks for this.
    Dropdown(DropdownReport),
    /// Save a preference in Spaceport's own settings file.
    Preference(Preference),
    /// Save a setting in Herdr's shared file.
    Shared(SharedEdit),
    /// Install the browser skill (`true`) or remove it.
    Skill(bool),
    /// Open the chat width's typed field at the value it shows.
    TypeWidth(f32),
    /// The chat width was stepped or committed to this value.
    Width(NumberChange),
}

/// The values one render of the General page draws.
#[derive(Clone, Copy)]
pub struct Values<'a> {
    /// The artwork the Dock shows, and the card the picker rings.
    pub app_icon: AppIcon,
    /// How chats draw, and where a tab strip offers them.
    pub chat: Chat,
    /// Herdr's clipboard settings, Spaceport's overrides and whether they can
    /// be written.
    pub clipboard: Clipboard<'a>,
    /// Whether the controls that save anything respond: the window is not
    /// quitting and the page is not closing.
    pub enabled: bool,
    /// The `[features]` table the feature rows read.
    pub features: Features,
    /// Whether the next app session runs Herdr Core.
    pub herdr_core_enabled: bool,
    /// The dropdown the window has open, if one is.
    pub open: Option<&'a Dropdown>,
    /// Whether the Core gate frozen for this session differs from the saved one.
    pub restart_required: bool,
    /// Whether the next app session uses Rex.
    pub rex_enabled: bool,
    /// Whether the saved Rex preference differs from this session.
    pub rex_restart_required: bool,
    pub show_host_load: bool,
    pub show_listening_ports: bool,
    pub show_window_controls: bool,
    pub skill_installed: bool,
    pub smooth_scroll: bool,
}

/// The chat rows' values.
#[derive(Clone, Copy)]
pub struct Chat {
    pub glide: bool,
    pub launcher: ChatLauncher,
    pub layout: ChatLayoutMode,
    /// The reading column in logical pixels, or zero for full width.
    pub max_width: u16,
    /// The width a drag shows in place of `max_width` until the save lands.
    pub preview: Option<NumberPreview>,
}

/// Herdr's clipboard settings, and Spaceport's overrides of them.
#[derive(Clone, Copy)]
pub struct Clipboard<'a> {
    /// Whether releasing a selection copies it: Herdr's `copy_on_select`.
    pub copy_on_select: bool,
    /// Whether the copy-on-select switch responds: Herdr's file was read and
    /// this build can write it. A save that failed, or a full save queue,
    /// clears it without changing the file's own state.
    pub editable: bool,
    /// Why the copy-on-select row is disabled, if it is: this build cannot
    /// write Herdr's file, or it has not been read. The window words it, so
    /// only that window's rule shows a reason; a failed save dims the switch
    /// and leaves the row without one.
    pub gate: Option<&'a str>,
    /// Herdr's clipboard toast, or the shipped default while its file has not
    /// been read.
    pub herdr: ClipboardToast,
    /// Spaceport's own overrides of Herdr's settings.
    pub overrides: ClipboardToastSettings,
}

/// The `[chat.env]` card's field, which the window keeps and focuses; the
/// page draws the card around it.
pub struct ChatEnv {
    /// Whether the Apply button responds: the window is not saving.
    pub enabled: bool,
    /// The text field, while the window has one open.
    pub field: Option<AnyElement>,
    /// Whether the last Apply was refused, so the card says what it wants.
    pub invalid: bool,
}

/// The rows the window draws itself, which the page places among its own.
pub struct Supplied {
    /// The focus and key handler of the app icon picker, which the page draws
    /// and the window answers.
    pub app_icon_keys: app_icon::Keys,
    /// The `[chat.env]` card's field and the state around it.
    pub chat_env: ChatEnv,
    /// General > Language, which the language page draws.
    pub language: AnyElement,
    /// Launch at login, on the platforms that have it.
    pub startup: Vec<AnyElement>,
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The General page: its four sections and the rows the window hands in among
/// them. `editing` is the window's text field for the chat width, while it is
/// typed into.
pub fn general(
    look: SettingsLook<'_>,
    values: Values<'_>,
    editing: Option<Editing>,
    supplied: Supplied,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let Supplied {
        app_icon_keys,
        chat_env,
        language,
        startup,
    } = supplied;
    let drawn = Drawn {
        look,
        values: &values,
        on_report: &on_report,
    };
    div()
        .flex()
        .flex_col()
        .child(interface_section(look, language, app_icon_keys, &drawn))
        .child(features_section(look, &drawn))
        .children(
            drawn
                .available(Availability::AcpChats)
                .then(|| chat_section(look, editing, &drawn)),
        )
        .children(
            drawn
                .available(Availability::AcpChats)
                .then(|| chat_env_card(look, chat_env, &drawn)),
        )
        .child(clipboard_section(look, &drawn))
        .child(skill_section(look, &drawn))
        .children(startup)
}

/// One render of the page's values, with the look it draws in and the report they answer
/// through, so a section builder needs one argument.
struct Drawn<'a> {
    look: SettingsLook<'a>,
    values: &'a Values<'a>,
    on_report: &'a Rc<OnReport>,
}

impl<'a> Drawn<'a> {
    /// Whether the page draws the row needing `availability` right now.
    fn available(&self, availability: Availability) -> bool {
        let values = self.values;
        match availability {
            Availability::Always => true,
            Availability::AcpChats => values.features.acp_chats,
            Availability::LimitedChatWidth => {
                values.features.acp_chats && values.chat.max_width != 0
            }
            Availability::Linux => cfg!(target_os = "linux"),
            Availability::LoginItem => cfg!(any(windows, target_os = "macos")),
            Availability::Rex => catalog::REX_SUPPORTED,
            // No row the page draws asks about the running app's Core gate
            // or the drafted theme: those rows are the window's own.
            Availability::Core | Availability::FollowingSystemTheme => false,
        }
    }

    /// A catalogued row whose switch saves the preference it flips.
    fn preference(
        &self,
        entry: &Entry,
        id: &'static str,
        checked: bool,
        edit: Preference,
    ) -> ui::Row<'a> {
        switch_row(
            self.look,
            entry,
            id,
            checked,
            self.values.enabled,
            Report::Preference(edit),
            self.on_report,
        )
    }
}

/// The Interface section: the Language row the window hands in, the app icon
/// picker, the toggles that change what the window shows, and the switches
/// that wait for restart.
fn interface_section(
    look: SettingsLook<'_>,
    language: AnyElement,
    app_icon_keys: app_icon::Keys,
    drawn: &Drawn<'_>,
) -> Div {
    let values = drawn.values;
    let on_report = drawn.on_report.clone();
    div()
        .child(ui::section(look, &message(INTERFACE, &[]), None))
        .child(language)
        .child(ui::row(look, &catalog::GENERAL_APP_ICON))
        .child(app_icon::picker(
            look,
            values.app_icon,
            values.enabled,
            app_icon_keys,
            move |icon, window, cx| on_report(Report::AppIcon(icon), window, cx),
        ))
        .child(drawn.preference(
            &catalog::GENERAL_PORTS,
            "general-ports-toggle",
            values.show_listening_ports,
            Preference::ShowListeningPorts(!values.show_listening_ports),
        ))
        .child(drawn.preference(
            &catalog::GENERAL_HOST_LOAD,
            "general-host-load-toggle",
            values.show_host_load,
            Preference::ShowHostLoad(!values.show_host_load),
        ))
        .child(drawn.preference(
            &catalog::GENERAL_SMOOTH_SCROLL,
            "general-smooth-scroll-toggle",
            values.smooth_scroll,
            Preference::SmoothScroll(!values.smooth_scroll),
        ))
        .when(drawn.available(Availability::Linux), |section| {
            section.child(drawn.preference(
                &catalog::GENERAL_WINDOW_CONTROLS,
                "general-window-controls-toggle",
                values.show_window_controls,
                Preference::ShowWindowControls(!values.show_window_controls),
            ))
        })
        .child(drawn.preference(
            &catalog::GENERAL_HERDR_CORE,
            "general-herdr-core-toggle",
            values.herdr_core_enabled,
            Preference::HerdrCoreEnabled(!values.herdr_core_enabled),
        ))
        .children(
            values
                .restart_required
                .then(|| restart_note(look, "general-herdr-core-restart", RESTART)),
        )
        .when(
            drawn.available(catalog::GENERAL_REX.availability),
            |section| {
                section
                    .child(drawn.preference(
                        &catalog::GENERAL_REX,
                        "general-rex-toggle",
                        values.rex_enabled,
                        Preference::RexEnabled(!values.rex_enabled),
                    ))
                    .children(
                        values
                            .rex_restart_required
                            .then(|| restart_note(look, "general-rex-restart", REX_RESTART)),
                    )
            },
        )
}

fn restart_note(look: SettingsLook<'_>, selector: &'static str, key: &'static str) -> Div {
    div()
        .debug_selector(move || selector.into())
        .text_size(look.text(11.))
        .text_color(rgb(look.subtext()))
        .child(message(key, &[]))
}

/// The Features section: one row per `[features]` flag, generated from
/// [`Feature::ALL`] so a flag added to the table gets its row on its own.
fn features_section(look: SettingsLook<'_>, drawn: &Drawn<'_>) -> Div {
    let flags = drawn.values.features;
    div()
        .child(ui::section(look, &message(FEATURES, &[]), None))
        .children(Feature::ALL.iter().map(|&feature| {
            let on = flags.enabled(feature);
            let entry = catalog::feature(feature);
            switch_row(
                look,
                &entry,
                format!("{}-toggle", feature.setting_id()),
                on,
                drawn.values.enabled,
                Report::Preference(Preference::Feature(feature, !on)),
                drawn.on_report,
            )
        }))
}

/// The chat rows: how chats draw, how wide their reading column is, where a
/// tab strip offers them, and whether they glide.
fn chat_section(look: SettingsLook<'_>, editing: Option<Editing>, drawn: &Drawn<'_>) -> Div {
    let values = drawn.values;
    let chat = &values.chat;
    let enabled = values.enabled;
    let width = NumberField::ChatMaxWidth;
    let drawn_width = number_value(chat.preview, width, f32::from(chat.max_width));
    let full = chat.max_width == 0;
    div()
        .child(
            ui::row(look, &catalog::GENERAL_CHAT_LAYOUT).control(ui::segmented(
                look,
                "general-chat-layout-control",
                &choices(ChatLayoutMode::ALL, ChatLayoutMode::message),
                Some(chat.layout),
                enabled,
                pick(drawn.on_report, |layout| {
                    Report::Preference(Preference::ChatLayout(layout))
                }),
            )),
        )
        .child(switch_row(
            look,
            &catalog::GENERAL_CHAT_FULL_WIDTH,
            "general-chat-full-width-toggle",
            full,
            enabled,
            Report::Preference(Preference::ChatMaxWidth(if full {
                chat::DEFAULT_MAX_WIDTH
            } else {
                0
            })),
            drawn.on_report,
        ))
        .when(values.features.acp_chats && !full, |rows| {
            rows.child(
                ui::row(look, &catalog::GENERAL_CHAT_WIDTH).control(ui::number(
                    look,
                    Number {
                        id: width.selector(),
                        value: drawn_width,
                        range: width.range(),
                        unit: Unit::Pixels,
                        look: Look::Slider,
                        enabled,
                    },
                    editing,
                    number_change(drawn.on_report),
                    number_edit(drawn.on_report, drawn_width),
                )),
            )
        })
        .child(
            ui::row(look, &catalog::GENERAL_CHAT_LAUNCHER).control(ui::segmented(
                look,
                "general-chat-launcher-control",
                &choices(ChatLauncher::ALL, ChatLauncher::message),
                Some(chat.launcher),
                enabled,
                pick(drawn.on_report, |launcher| {
                    Report::Preference(Preference::ChatLauncher(launcher))
                }),
            )),
        )
        .child(drawn.preference(
            &catalog::GENERAL_CHAT_GLIDE,
            "general-chat-glide-toggle",
            chat.glide,
            Preference::ChatGlide(!chat.glide),
        ))
}

/// The `[chat.env]` card drawn around the field the window hands in: the note
/// explaining it, why a refused text was refused, and the button that asks the
/// window to apply the field's text.
fn chat_env_card(look: SettingsLook<'_>, chat_env: ChatEnv, drawn: &Drawn<'_>) -> Div {
    let on_report = drawn.on_report.clone();
    forms::control_card(look, &message(CHAT_ENV, &[]))
        .child(ui::note(look, message(CHAT_ENV_NOTE, &[])))
        .children(chat_env.field.map(|field| {
            div()
                .debug_selector(|| "settings-chat-env".into())
                .child(field)
        }))
        .when(chat_env.invalid, |card| {
            card.child(
                ui::note(look, message(CHAT_ENV_INVALID, &[]))
                    .debug_selector(|| "settings-chat-env-invalid".into()),
            )
        })
        .child(
            // The page names its own controls `general-*`; two exceptions keep
            // the window's established selectors: the field keeps
            // `settings-chat-env`, and the refused note keeps
            // `settings-chat-env-invalid` beside it.
            ui::button(
                &look,
                "general-chat-env-apply",
                message(CHAT_ENV_APPLY, &[]),
                chat_env.enabled,
            )
            .when(chat_env.enabled, |button| {
                button.on_click(move |_, window, cx| on_report(Report::ChatEnv, window, cx))
            }),
        )
}

/// The Clipboard section: Herdr's copy-on-select, then Spaceport's overrides
/// of its toast.
fn clipboard_section(look: SettingsLook<'_>, drawn: &Drawn<'_>) -> Div {
    let clipboard = &drawn.values.clipboard;
    let base = clipboard.herdr;
    div()
        .child(ui::section(look, &message(CLIPBOARD, &[]), None))
        .child(copy_on_select(look, clipboard, drawn.on_report))
        .child(
            ui::row(look, &catalog::GENERAL_COPIED_TOAST)
                .tag(ui::Source::Spaceport)
                .control(ui::override_dropdown(
                    look,
                    &Override::on_off(
                        DropdownField::ClipboardEnabled,
                        base.enabled,
                        clipboard.overrides.enabled(),
                    ),
                    drawn.values.open,
                    dropdown_report(drawn.on_report),
                )),
        )
        .child(
            ui::row(look, &catalog::GENERAL_CLIPBOARD_POSITION)
                .tag(ui::Source::Spaceport)
                .control(ui::override_dropdown(
                    look,
                    &Override::position(
                        DropdownField::ClipboardPosition,
                        &CLIPBOARD_POSITIONS,
                        base.position,
                        clipboard.overrides.position(),
                    ),
                    drawn.values.open,
                    dropdown_report(drawn.on_report),
                )),
        )
}

/// The Browser skill section: one button that installs the managed skill or
/// removes it.
fn skill_section(look: SettingsLook<'_>, drawn: &Drawn<'_>) -> Div {
    let installed = drawn.values.skill_installed;
    let (control, id) = if installed {
        SKILL_REMOVE
    } else {
        SKILL_INSTALL
    };
    let on_report = drawn.on_report.clone();
    div()
        .child(ui::section(look, &message(SKILL, &[]), None))
        .child(
            ui::row(look, &catalog::GENERAL_BROWSER_SKILL)
                // Until it is installed the row reports that instead.
                .when(!installed, |row| {
                    row.description(message(SKILL_MISSING, &[]))
                })
                .control(ui::button(&look, control, message(id, &[]), true).on_click(
                    move |_, window, cx| on_report(Report::Skill(!installed), window, cx),
                )),
        )
}

/// Herdr's copy-on-select row, disabled with the reason the window gives
/// while it cannot save Herdr's file.
fn copy_on_select<'a>(
    look: SettingsLook<'a>,
    clipboard: &Clipboard<'_>,
    on_report: &Rc<OnReport>,
) -> ui::Row<'a> {
    let ready = clipboard.editable;
    let copy = clipboard.copy_on_select;
    let on_report = on_report.clone();
    let row = ui::row(look, &catalog::GENERAL_COPY_ON_SELECT).tag(ui::Source::Herdr);
    let row = match clipboard.gate {
        Some(reason) => row.disabled(reason),
        None => row,
    };
    row.switch(
        ui::toggle(&look, "general-copy-on-select-toggle", copy, ready).when(ready, |toggle| {
            toggle.on_click(move |_, window, cx| {
                on_report(Report::Shared(SharedEdit::CopyOnSelect(!copy)), window, cx)
            })
        }),
    )
}

/// A catalogued row with one switch that reports what flipping it asks for.
fn switch_row<'a>(
    look: SettingsLook<'a>,
    entry: &Entry,
    id: impl Into<SharedString>,
    checked: bool,
    enabled: bool,
    report: Report,
    on_report: &Rc<OnReport>,
) -> ui::Row<'a> {
    let on_report = on_report.clone();
    ui::row(look, entry).switch(
        ui::toggle(&look, id, checked, enabled).when(enabled, |toggle| {
            toggle.on_click(move |_, window, cx| on_report(report.clone(), window, cx))
        }),
    )
}

/// The choices of a segmented control, each named by its message id.
fn choices<T: Copy>(options: &[T], id: impl Fn(T) -> &'static str) -> Vec<(T, String)> {
    options
        .iter()
        .map(|&value| (value, message(id(value), &[])))
        .collect()
}

/// A segmented control's pick, turned into the report that pick stands for.
fn pick<T: 'static>(
    on_report: &Rc<OnReport>,
    report: impl Fn(T) -> Report + 'static,
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    let on_report = on_report.clone();
    move |value, window, cx| on_report(report(value), window, cx)
}

/// The chat width's steps and commits.
fn number_change(
    on_report: &Rc<OnReport>,
) -> impl Fn(NumberChange, &mut Window, &mut App) + 'static {
    let on_report = on_report.clone();
    move |change, window, cx| on_report(Report::Width(change), window, cx)
}

/// The chat width's typed field, opened at the value it shows.
fn number_edit(on_report: &Rc<OnReport>, value: f32) -> impl Fn(&mut Window, &mut App) + 'static {
    let on_report = on_report.clone();
    move |window, cx| on_report(Report::TypeWidth(value), window, cx)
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
