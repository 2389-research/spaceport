//! General: interface toggles, the optional `[features]` flags, clipboard
//! feedback, the browser skill, and the rows the window draws itself.
//!
//! The page draws the values it is handed and reports what a control asks for
//! through `on_report`; only the window that owns the settings saves it. Three
//! rows are the window's and arrive as elements: General > Language, which the
//! language page draws, the `[chat.env]` field with its text field entity, and
//! launch at login, which is platform code.

use crate::inputs::{NumberPreview, number_value};
use crate::ui::{self, Dropdown, Editing, Look, Number, NumberChange, Unit};
use gpui::{prelude::*, *};
use spaceport_i18n::{fl, message};
use spaceport_settings::catalog::{self, Availability, Entry};
use spaceport_settings::fields::{
    CLIPBOARD_POSITIONS, DropdownField, NumberField, on_off_message, on_off_messages,
    position_message,
};
use spaceport_settings::herdr_settings::Edit as SharedEdit;
use spaceport_settings::notifications::{ClipboardToast, ClipboardToastSettings};
use spaceport_settings::preferences::Preference;
use spaceport_settings::{ChatLauncher, ChatLayoutMode, Feature, Features, Theme, chat};
use std::rc::Rc;

/// The messages naming the page's sections.
const CLIPBOARD: &str = "settings-general-section-clipboard";
const EXPERIMENTAL: &str = "settings-general-section-experimental";
const FEATURES: &str = "settings-general-section-features";
const INTERFACE: &str = "settings-general-section-interface";
const SKILL: &str = "settings-general-section-browser-skill";
/// The note under the Core opt-in, while this session's opt-in differs from
/// the saved one.
const RESTART: &str = "settings-general-herdr-core-restart";
/// The skill row's description until the skill is installed.
const SKILL_MISSING: &str = "settings-general-browser-skill-missing";
/// Why the rows that save Herdr's shared file cannot be used.
const SHARED_READ_ONLY: &str = "settings-shared-read-only";
const SHARED_UNAVAILABLE: &str = "settings-shared-unavailable";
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
    CLIPBOARD,
    EXPERIMENTAL,
    FEATURES,
    INTERFACE,
    RESTART,
    SHARED_READ_ONLY,
    SHARED_UNAVAILABLE,
    SKILL,
    SKILL_INSTALL.1,
    SKILL_MISSING,
    SKILL_REMOVE.1,
];

/// What a control on the General page asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// Close the dropdown the window has open.
    Dismiss,
    /// Open `field`'s list at `selected`, showing `options`.
    Open(DropdownField, Vec<SharedString>, usize),
    /// Entry `index` of `field`'s list was picked: 0 follows Herdr.
    Pick(DropdownField, usize),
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
    /// How chats draw, and where a tab strip offers them.
    pub chat: Chat,
    /// Herdr's clipboard settings, Spaceport's overrides and whether they can
    /// be written.
    pub clipboard: Clipboard,
    /// Whether the controls that save anything respond: the window is not
    /// quitting and the page is not closing.
    pub enabled: bool,
    /// The `[features]` table the feature rows read.
    pub features: Features,
    /// Whether the app opted into Herdr Core for this session.
    pub herdr_core_enabled: bool,
    /// The dropdown the window has open, if one is.
    pub open: Option<&'a Dropdown>,
    /// Whether the Core opt-in this session froze differs from the saved one.
    pub restart_required: bool,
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
pub struct Clipboard {
    /// Whether releasing a selection copies it: Herdr's `copy_on_select`.
    pub copy_on_select: bool,
    /// Whether Herdr's file was read and can be written here; until it can,
    /// the rows that save it say why they are disabled.
    pub editable: bool,
    /// Herdr's clipboard toast, or the shipped default while its file has not
    /// been read.
    pub herdr: ClipboardToast,
    /// Spaceport's own overrides of Herdr's settings.
    pub overrides: ClipboardToastSettings,
}

/// The rows the window draws itself, which the page places among its own.
pub struct Supplied {
    /// The `[chat.env]` controls, with the text field they hold open.
    pub chat_env: Option<AnyElement>,
    /// General > Language, which the language page draws.
    pub language: AnyElement,
    /// Launch at login, on the platforms that have it.
    pub startup: Vec<AnyElement>,
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The General page: its five sections and the rows the window hands in among
/// them. `editing` is the window's text field for the chat width, while it is
/// typed into.
pub fn general(
    theme: &Theme,
    values: Values<'_>,
    editing: Option<Editing>,
    supplied: Supplied,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let drawn = Drawn {
        theme,
        values: &values,
        on_report: &on_report,
    };
    div()
        .flex()
        .flex_col()
        .child(interface_section(theme, supplied.language, &drawn))
        .child(experimental_section(theme, &drawn))
        .child(features_section(theme, &drawn))
        .children(
            drawn
                .available(Availability::AcpChats)
                .then(|| chat_section(theme, editing, &drawn)),
        )
        .children(supplied.chat_env)
        .child(clipboard_section(theme, &drawn))
        .child(skill_section(theme, &drawn))
        .children(supplied.startup)
}

/// One render of the page's values, with the theme and the report they answer
/// through, so a section builder needs one argument.
struct Drawn<'a> {
    theme: &'a Theme,
    values: &'a Values<'a>,
    on_report: &'a Rc<OnReport>,
}

impl Drawn<'_> {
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
            // No row the page draws asks about the running app's Core opt-in,
            // the drafted theme or Windows: launch at login, the one Windows
            // row, is the window's own.
            Availability::Core | Availability::FollowingSystemTheme | Availability::Windows => {
                false
            }
        }
    }

    /// A catalogued row whose switch saves the preference it flips.
    fn preference(
        &self,
        entry: &Entry,
        id: &'static str,
        checked: bool,
        edit: Preference,
    ) -> ui::Row {
        switch_row(
            self.theme,
            entry,
            id,
            checked,
            self.values.enabled,
            Report::Preference(edit),
            self.on_report,
        )
    }
}

/// The Interface section: the Language row the window hands in, and the
/// toggles that change what the window shows.
fn interface_section(theme: &Theme, language: AnyElement, drawn: &Drawn<'_>) -> Div {
    let values = drawn.values;
    div()
        .child(ui::section(theme, &message(INTERFACE, &[]), None))
        .child(language)
        .child(drawn.preference(
            &catalog::GENERAL_PORTS,
            "general-ports-toggle",
            values.show_listening_ports,
            Preference::ShowListeningPorts(!values.show_listening_ports),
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
}

/// The Experimental section: the Core opt-in, and the restart it waits for.
fn experimental_section(theme: &Theme, drawn: &Drawn<'_>) -> Div {
    let values = drawn.values;
    div()
        .child(ui::section(theme, &message(EXPERIMENTAL, &[]), None))
        .child(drawn.preference(
            &catalog::GENERAL_HERDR_CORE,
            "general-herdr-core-toggle",
            values.herdr_core_enabled,
            Preference::HerdrCoreEnabled(!values.herdr_core_enabled),
        ))
        .children(values.restart_required.then(|| {
            div()
                .debug_selector(|| "general-herdr-core-restart".into())
                .text_size(px(11.))
                .text_color(rgb(theme.subtext()))
                .child(message(RESTART, &[]))
        }))
}

/// The Features section: one row per `[features]` flag, generated from
/// [`Feature::ALL`] so a flag added to the table gets its row on its own.
fn features_section(theme: &Theme, drawn: &Drawn<'_>) -> Div {
    let flags = drawn.values.features;
    div()
        .child(ui::section(theme, &message(FEATURES, &[]), None))
        .children(Feature::ALL.iter().map(|&feature| {
            let on = flags.enabled(feature);
            let entry = catalog::feature(feature);
            switch_row(
                theme,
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
fn chat_section(theme: &Theme, editing: Option<Editing>, drawn: &Drawn<'_>) -> Div {
    let values = drawn.values;
    let chat = &values.chat;
    let enabled = values.enabled;
    let width = NumberField::ChatMaxWidth;
    let drawn_width = number_value(chat.preview, width, f32::from(chat.max_width));
    let full = chat.max_width == 0;
    div()
        .child(
            ui::row(theme, &catalog::GENERAL_CHAT_LAYOUT).control(ui::segmented(
                theme,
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
            theme,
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
                ui::row(theme, &catalog::GENERAL_CHAT_WIDTH).control(ui::number(
                    theme,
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
            ui::row(theme, &catalog::GENERAL_CHAT_LAUNCHER).control(ui::segmented(
                theme,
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

/// The Clipboard section: Herdr's copy-on-select, then Spaceport's overrides
/// of its toast.
fn clipboard_section(theme: &Theme, drawn: &Drawn<'_>) -> Div {
    let clipboard = &drawn.values.clipboard;
    let base = clipboard.herdr;
    div()
        .child(ui::section(theme, &message(CLIPBOARD, &[]), None))
        .child(copy_on_select(theme, clipboard, drawn.on_report))
        .child(
            ui::row(theme, &catalog::GENERAL_COPIED_TOAST)
                .tag(ui::Source::Spaceport)
                .control(override_dropdown(
                    theme,
                    &Override {
                        field: DropdownField::ClipboardEnabled,
                        shared: message(on_off_message(base.enabled), &[]),
                        choices: on_off_messages().map(|id| message(id, &[])).to_vec(),
                        local: clipboard.overrides.enabled().map(|on| usize::from(!on)),
                    },
                    drawn.values.open,
                    drawn.on_report,
                )),
        )
        .child(
            ui::row(theme, &catalog::GENERAL_CLIPBOARD_POSITION)
                .tag(ui::Source::Spaceport)
                .control(override_dropdown(
                    theme,
                    &Override {
                        field: DropdownField::ClipboardPosition,
                        shared: position_name(&CLIPBOARD_POSITIONS, &base.position),
                        choices: position_names(&CLIPBOARD_POSITIONS),
                        local: clipboard
                            .overrides
                            .position()
                            .and_then(|position| position_index(&CLIPBOARD_POSITIONS, position)),
                    },
                    drawn.values.open,
                    drawn.on_report,
                )),
        )
}

/// The Browser skill section: one button that installs the managed skill or
/// removes it.
fn skill_section(theme: &Theme, drawn: &Drawn<'_>) -> Div {
    let installed = drawn.values.skill_installed;
    let (control, id) = if installed {
        SKILL_REMOVE
    } else {
        SKILL_INSTALL
    };
    let on_report = drawn.on_report.clone();
    div()
        .child(ui::section(theme, &message(SKILL, &[]), None))
        .child(
            ui::row(theme, &catalog::GENERAL_BROWSER_SKILL)
                // Until it is installed the row reports that instead.
                .when(!installed, |row| {
                    row.description(message(SKILL_MISSING, &[]))
                })
                .control(ui::button(theme, control, message(id, &[]), true).on_click(
                    move |_, window, cx| on_report(Report::Skill(!installed), window, cx),
                )),
        )
}

/// Why the rows that save Herdr's shared file cannot be used, if they cannot.
fn gate(clipboard: &Clipboard) -> Option<String> {
    if !cfg!(unix) {
        Some(message(SHARED_READ_ONLY, &[]))
    } else if !clipboard.editable {
        Some(message(SHARED_UNAVAILABLE, &[]))
    } else {
        None
    }
}

/// Herdr's copy-on-select row, disabled with its reason while the window
/// cannot save Herdr's file.
fn copy_on_select(theme: &Theme, clipboard: &Clipboard, on_report: &Rc<OnReport>) -> ui::Row {
    let gate = gate(clipboard);
    let ready = gate.is_none();
    let copy = clipboard.copy_on_select;
    let on_report = on_report.clone();
    let row = ui::row(theme, &catalog::GENERAL_COPY_ON_SELECT).tag(ui::Source::Herdr);
    let row = match gate {
        Some(reason) => row.disabled(reason),
        None => row,
    };
    row.switch(
        ui::toggle(theme, "general-copy-on-select-toggle", copy, ready).when(ready, |toggle| {
            toggle.on_click(move |_, window, cx| {
                on_report(Report::Shared(SharedEdit::CopyOnSelect(!copy)), window, cx)
            })
        }),
    )
}

/// A catalogued row with one switch that reports what flipping it asks for.
fn switch_row(
    theme: &Theme,
    entry: &Entry,
    id: impl Into<SharedString>,
    checked: bool,
    enabled: bool,
    report: Report,
    on_report: &Rc<OnReport>,
) -> ui::Row {
    let on_report = on_report.clone();
    ui::row(theme, entry).switch(
        ui::toggle(theme, id, checked, enabled).when(enabled, |toggle| {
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

/// An override dropdown: the value Herdr has first, then Spaceport's own
/// choices, with the one in force selected. Only the window can write the file
/// the first entry follows, so the page reports the entry it picks.
struct Override {
    field: DropdownField,
    /// Herdr's own value, as the first entry shows it.
    shared: String,
    /// Spaceport's choices, after Herdr's value.
    choices: Vec<String>,
    /// The index into `choices` of the one in force, if one is.
    local: Option<usize>,
}

impl Override {
    /// The label the button shows: the local choice, or what Herdr has.
    fn label(&self) -> String {
        match self.local.and_then(|index| self.choices.get(index)) {
            Some(choice) => choice.clone(),
            None => fl!("settings-use-herdr", value = self.shared.as_str()),
        }
    }

    /// The entries the list shows, Herdr's value first.
    fn options(&self) -> Vec<SharedString> {
        std::iter::once(fl!("settings-use-herdr", value = self.shared.as_str()))
            .chain(self.choices.iter().cloned())
            .map(SharedString::from)
            .collect()
    }

    /// The entry in force: Herdr's value, or the local choice after it.
    fn selected(&self) -> usize {
        self.local.map_or(0, |index| index + 1)
    }
}

/// The dropdown that opens `over`'s list. Spaceport's own overrides stay
/// editable whenever the window is open; the save path is what refuses while
/// the window is quitting or closing.
fn override_dropdown(
    theme: &Theme,
    over: &Override,
    open: Option<&Dropdown>,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let field = over.field;
    let options = over.options();
    let selected = over.selected();
    let closed = open.filter(|open| open.field == field);
    let (opener, picker, dismisser) = (on_report.clone(), on_report.clone(), on_report.clone());
    ui::dropdown(
        theme,
        field.selector(),
        over.label(),
        true,
        true,
        closed,
        move |window, cx| opener(Report::Open(field, options.clone(), selected), window, cx),
        move |index, window, cx| picker(Report::Pick(field, index), window, cx),
        move |window, cx| dismisser(Report::Dismiss, window, cx),
    )
}

/// The names of `positions`, in order, for an override dropdown.
fn position_names<T>(positions: &[(T, &'static str)]) -> Vec<String> {
    positions.iter().map(|(_, id)| message(id, &[])).collect()
}

/// The name of `position` among `positions`, or nothing when it is missing.
fn position_name<T: PartialEq>(positions: &[(T, &'static str)], position: &T) -> String {
    position_message(positions, position).map_or_else(String::new, |id| message(id, &[]))
}

/// Where `position` sits among `positions`.
fn position_index<T: PartialEq>(positions: &[(T, &'static str)], position: T) -> Option<usize> {
    positions.iter().position(|(choice, _)| *choice == position)
}

#[cfg(test)]
mod tests;
