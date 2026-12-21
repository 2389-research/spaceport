//! Sidebar: the layout preset, the marks a selection and the device footer
//! draw, the spacing numbers that override the preset, and a colour per host.
//!
//! The page draws the preset, its own rows, and one row per spacing and host it
//! is handed. What a control asks for — a preference, a style change, a
//! spacing's number, a host's colour or the field that types one — it reports
//! through `on_report`; the window owns the config and its saves, the open
//! dropdown, the number and colour fields being typed into, the hosts it lists,
//! and the value each spacing field shows.

use crate::bounds::track_bounds;
use crate::look::SettingsLook;
use crate::ui::{
    self, Dropdown, DropdownReport, Editing, HostColorChange, Look, Number, NumberChange, Unit,
};
use gpui::{prelude::*, *};
use spaceport_i18n::message;
use spaceport_settings::catalog::{self, Entry};
use spaceport_settings::fields::{DropdownField, NumberField, Spacing};
use spaceport_settings::preferences::Preference;
use spaceport_settings::{
    AgentIdleIcon, AgentsPlacement, Ambient, AmbientColours, AmbientOrnaments, DeviceFooter,
    FontConfig, LayoutMode, QuietAfter, SelectMode,
};
use std::rc::Rc;

pub mod ambient;

/// The messages naming the page's sections.
const LAYOUT: &str = "settings-sidebar-section-layout";
const SPACING: &str = "settings-sidebar-section-spacing";
/// What the host colours say while there is no host to colour.
const HOSTS_EMPTY: &str = "settings-sidebar-hosts-empty";
/// The hint the first host without one of its own carries: what a colour tints.
const HOST_TINT: &str = "settings-sidebar-host-tint";
/// Each selection mark, with the message naming it.
const SELECTS: [(SelectMode, &str); 3] = [
    (SelectMode::Row, "settings-sidebar-select-row"),
    (SelectMode::Group, "settings-sidebar-select-group"),
    (SelectMode::GroupDim, "settings-sidebar-select-group-dim"),
];
/// Each way the device footer is drawn, with the message naming it.
const FOOTERS: [(DeviceFooter, &str); 3] = [
    (DeviceFooter::Always, "settings-sidebar-footer-always"),
    (DeviceFooter::Auto, "settings-sidebar-footer-auto"),
    (DeviceFooter::Never, "settings-sidebar-footer-never"),
];
/// Whose colours the ambient scene draws in, with the message naming each: the
/// theme's own pair first, as the default, then the study's own.
const COLOURS: [(AmbientColours, &str); 2] = [
    (
        AmbientColours::Theme,
        "settings-sidebar-ambient-colours-theme",
    ),
    (AmbientColours::Own, "settings-sidebar-ambient-colours-own"),
];
/// What the ambient scene draws around its figure, with the message naming it:
/// every part, as the default, then the figure alone.
const ORNAMENTS: [(AmbientOrnaments, &str); 2] = [
    (
        AmbientOrnaments::All,
        "settings-sidebar-ambient-ornaments-all",
    ),
    (
        AmbientOrnaments::None,
        "settings-sidebar-ambient-ornaments-none",
    ),
];
/// Where a device's agents are listed, with the message naming it.
const PLACEMENTS: [(AgentsPlacement, &str); 2] = [
    (AgentsPlacement::Panel, "settings-sidebar-placement-panel"),
    (AgentsPlacement::Nested, "settings-sidebar-placement-nested"),
];
/// How long an agent stays idle before it rests, with the message naming it.
const QUIET: [(QuietAfter, &str); 3] = [
    (QuietAfter::OneDay, "settings-sidebar-quiet-one-day"),
    (QuietAfter::TwoDays, "settings-sidebar-quiet-two-days"),
    (QuietAfter::OneWeek, "settings-sidebar-quiet-one-week"),
];

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[HOSTS_EMPTY, HOST_TINT, LAYOUT, SPACING];

/// What a control on the Sidebar page asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// The activity bar switch flipped to this.
    ActivityBar(bool),
    /// Whose colours the ambient scene draws in was switched to this.
    AmbientColours(AmbientColours),
    /// What the ambient scene draws around its figure was switched to this.
    AmbientOrnaments(AmbientOrnaments),
    /// The ambient picker's control was clicked: the window opens the gallery
    /// its seventy-seven styles are picked in.
    AmbientOpen,
    /// When the device footer is drawn.
    DeviceFooter(DeviceFooter),
    /// The dropdown the window has open asks for this.
    Dropdown(DropdownReport),
    /// A host's colour was set or cleared.
    HostColor(String, HostColorChange),
    /// A spacing number was dragged, stepped or committed to this value.
    Number(NumberField, NumberChange),
    /// Save a preference in Spaceport's own settings file.
    Preference(Preference),
    /// Drop the override of `spacing`, showing the preset's own number again.
    ResetSpacing(Spacing),
    /// What selecting a workspace marks was switched to this.
    Select(SelectMode),
    /// The show-agents switch flipped to this.
    ShowAgents(bool),
    /// The typed colour of `host` was clicked: the window opens its field there.
    TypeColor(String),
    /// The typed number of `field` was clicked at the value it shows.
    TypeNumber(NumberField, f32),
}

/// One host the page colours: its name, the colour it has, and the message
/// hinting at why it has none, which the window's own state words.
#[derive(Clone, Debug, PartialEq)]
pub struct Host {
    pub color: Option<u32>,
    pub hint: &'static str,
    pub label: String,
}

/// One spacing field as the page draws it: the number it shows, and whether
/// Spaceport's own file overrides the layout preset's value there, so its row
/// offers the glyph that drops the override.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpacingNumber {
    pub overridden: bool,
    pub value: f32,
}

/// The values one render of the Sidebar page draws.
#[derive(Clone, Copy)]
pub struct Values<'a> {
    /// Whether the activity bar leads the sidebar.
    pub activity_bar: bool,
    pub agent_idle_icon: AgentIdleIcon,
    /// Where a device's agents are listed.
    pub agents_placement: AgentsPlacement,
    /// The ambient scene drawn behind the sidebar rows.
    pub ambient: Ambient,
    /// Whose colours the ambient scene draws in.
    pub ambient_colours: AmbientColours,
    /// The studies listed in `ambient_colour_studies`, which always draw their
    /// own pair whatever `ambient_colours` says for the rest.
    pub ambient_colour_studies: &'a [Ambient],
    /// What the ambient scene draws around its figure.
    pub ambient_ornaments: AmbientOrnaments,
    /// Whether the gallery the ambient control opens is over the page.
    pub ambient_open: bool,
    /// When the device footer is drawn.
    pub device_footer: DeviceFooter,
    /// The hosts to colour, in the order the page lists them.
    pub hosts: &'a [Host],
    /// The layout preset in use.
    pub layout: LayoutMode,
    /// The dropdown the window has open, if one is.
    pub open: Option<&'a Dropdown>,
    /// How long an agent stays idle before it moves under Quiet.
    pub quiet_after: QuietAfter,
    /// Whether a control that commits a draft responds: the preset, the marks
    /// and the spacing numbers. The preferences the page saves respond
    /// whenever the window is open, since the window's save path decides.
    pub ready: bool,
    /// What selecting a workspace marks.
    pub select: SelectMode,
    pub show_agent_idle_age: bool,
    pub show_agents: bool,
    pub show_agents_header: bool,
    pub show_core_groups: bool,
    pub show_device_icons: bool,
    pub show_repository_icons: bool,
    pub show_search: bool,
    /// The number of each field, in [`Spacing::ALL`] order.
    pub spacing: [SpacingNumber; 4],
    /// The face a typed hex colour is drawn in.
    pub terminal: &'a FontConfig,
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The Sidebar page: the preset and its marks, the spacing numbers, then a row
/// per host to colour. `editing` is the window's field for the number it is
/// typed into, and `hex_input` its field for the colour it is typed into.
pub fn sidebar(
    look: SettingsLook<'_>,
    values: Values<'_>,
    editing: impl Fn(NumberField) -> Option<Editing>,
    hex_input: impl Fn(&str) -> Option<(AnyElement, bool)>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let drawn = Drawn {
        editing: &editing,
        hex_input: &hex_input,
        on_report: &on_report,
        look,
        values: &values,
    };
    drawn.rows()
}

/// One render of the page's values, with the look it draws in, the fields being typed into
/// and the report its controls answer through.
struct Drawn<'a> {
    editing: &'a dyn Fn(NumberField) -> Option<Editing>,
    hex_input: &'a dyn Fn(&str) -> Option<(AnyElement, bool)>,
    on_report: &'a Rc<OnReport>,
    look: SettingsLook<'a>,
    values: &'a Values<'a>,
}

impl<'a> Drawn<'a> {
    /// The page's sections: the layout and the marks the sidebar draws, the
    /// spacing numbers, then the hosts to colour.
    fn rows(&self) -> Div {
        div()
            .relative()
            .flex()
            .flex_col()
            .child(ui::section(self.look, &message(LAYOUT, &[]), None))
            .children(self.layout_rows())
            .child(ui::section(self.look, &message(SPACING, &[]), None))
            .children(self.spacing_rows())
            .child(self.host_heading())
            .children(self.host_rows())
    }

    /// The preset and the marks the sidebar draws for itself, then the agents'
    /// own rows and the ambient scene's, in the order the page lists them.
    fn layout_rows(&self) -> Vec<ui::Row<'a>> {
        let values = self.values;
        let mut rows = vec![
            self.dropdown_row(
                &catalog::SIDEBAR_LAYOUT,
                DropdownField::Layout,
                &LayoutMode::ALL,
                values.layout,
                LayoutMode::message,
            ),
            self.switch_row(
                &catalog::SIDEBAR_ACTIVITY_BAR,
                "sidebar-activity-bar-toggle",
                values.activity_bar,
                values.ready,
                Report::ActivityBar(!values.activity_bar),
            ),
            self.segmented_row(
                &catalog::SIDEBAR_SELECT,
                "sidebar-select-control",
                &choices(&SELECTS),
                values.select,
                values.ready,
                Report::Select,
            ),
            self.segmented_row(
                &catalog::SIDEBAR_DEVICE_FOOTER,
                "sidebar-device-footer-control",
                &choices(&FOOTERS),
                values.device_footer,
                values.ready,
                Report::DeviceFooter,
            ),
        ];
        rows.extend(self.agent_rows());
        rows.extend([
            self.preference_row(
                &catalog::SIDEBAR_SHOW_SEARCH,
                "sidebar-show-search-toggle",
                values.show_search,
                Preference::ShowSidebarSearch(!values.show_search),
            ),
            self.preference_row(
                &catalog::SIDEBAR_REPOSITORY_ICONS,
                "sidebar-repository-icons-toggle",
                values.show_repository_icons,
                Preference::ShowRepositoryIcons(!values.show_repository_icons),
            ),
            self.preference_row(
                &catalog::SIDEBAR_DEVICE_ICONS,
                "sidebar-device-icons-toggle",
                values.show_device_icons,
                Preference::ShowDeviceIcons(!values.show_device_icons),
            ),
            self.preference_row(
                &catalog::SIDEBAR_SHOW_CORE_GROUPS,
                "sidebar-show-core-groups-toggle",
                values.show_core_groups,
                Preference::ShowCoreGroups(!values.show_core_groups),
            ),
            self.ambient_row(&catalog::SIDEBAR_AMBIENT),
            self.segmented_row(
                &catalog::SIDEBAR_AMBIENT_COLOURS,
                "sidebar-ambient-colours-control",
                &choices(&COLOURS),
                values.ambient_colours,
                values.ready,
                Report::AmbientColours,
            ),
            self.segmented_row(
                &catalog::SIDEBAR_AMBIENT_ORNAMENTS,
                "sidebar-ambient-ornaments-control",
                &choices(&ORNAMENTS),
                values.ambient_ornaments,
                values.ready,
                Report::AmbientOrnaments,
            ),
        ]);
        rows
    }

    /// The agents' own rows: whether the sidebar lists them, where it lists
    /// them, how their idle time reads and what symbol marks it.
    fn agent_rows(&self) -> Vec<ui::Row<'a>> {
        let values = self.values;
        vec![
            self.switch_row(
                &catalog::SIDEBAR_SHOW_AGENTS,
                "sidebar-show-agents-toggle",
                values.show_agents,
                true,
                Report::ShowAgents(!values.show_agents),
            ),
            self.preference_row(
                &catalog::SIDEBAR_SHOW_AGENTS_HEADER,
                "sidebar-show-agents-header-toggle",
                values.show_agents_header,
                Preference::ShowAgentsHeader(!values.show_agents_header),
            ),
            self.segmented_row(
                &catalog::SIDEBAR_AGENTS_PLACEMENT,
                "sidebar-agents-placement-control",
                &choices(&PLACEMENTS),
                values.agents_placement,
                values.ready && values.show_agents,
                |placement| Report::Preference(Preference::AgentsPlacement(placement)),
            ),
            self.segmented_row(
                &catalog::SIDEBAR_QUIET_AFTER,
                "sidebar-quiet-after-control",
                &choices(&QUIET),
                values.quiet_after,
                values.ready,
                |after| Report::Preference(Preference::QuietAfter(after)),
            ),
            self.preference_row(
                &catalog::SIDEBAR_SHOW_AGENT_IDLE_AGE,
                "sidebar-show-agent-idle-age-toggle",
                values.show_agent_idle_age,
                Preference::ShowAgentIdleAge(!values.show_agent_idle_age),
            ),
            self.dropdown_row(
                &catalog::SIDEBAR_AGENT_IDLE_ICON,
                DropdownField::AgentIdleIcon,
                AgentIdleIcon::ALL,
                values.agent_idle_icon,
                AgentIdleIcon::message,
            ),
        ]
    }

    /// The ambient scene's row: the scene in force, over the control that opens
    /// the gallery, which lists all seventy-seven.
    fn ambient_row(&self, entry: &Entry) -> ui::Row<'a> {
        let on_report = self.on_report.clone();
        let colours = spaceport_settings::ambient_colours::colours_for(
            self.values.ambient_colours,
            self.values.ambient_colour_studies,
            self.values.ambient,
        );
        ui::row(self.look, entry).control(ambient::control(
            self.look,
            self.values.ambient,
            colours,
            self.values.ambient_ornaments,
            self.values.ready,
            self.values.ambient_open,
            move |window, cx| on_report(Report::AmbientOpen, window, cx),
        ))
    }

    /// The local choices in the same order `inputs::picked` reads them.
    fn dropdown_row<T: Copy + PartialEq>(
        &self,
        entry: &Entry,
        field: DropdownField,
        choices: &[T],
        current: T,
        name: fn(T) -> &'static str,
    ) -> ui::Row<'a> {
        let options: Vec<SharedString> = choices
            .iter()
            .map(|&choice| message(name(choice), &[]).into())
            .collect();
        let selected = choices
            .iter()
            .position(|&choice| choice == current)
            .unwrap_or(0);
        let label = options.get(selected).cloned().unwrap_or_default();
        let open = self.values.open.filter(|open| open.field == field);
        let (opener, picker, dismisser) = (
            self.on_report.clone(),
            self.on_report.clone(),
            self.on_report.clone(),
        );
        ui::row(self.look, entry)
            .tag(ui::Source::Spaceport)
            .control(ui::dropdown(
                self.look,
                field.selector(),
                label,
                false,
                self.values.ready,
                open,
                move |window, cx| {
                    let open = DropdownReport::Open(field, options.clone(), selected);
                    opener(Report::Dropdown(open), window, cx);
                },
                move |index, window, cx| {
                    picker(
                        Report::Dropdown(DropdownReport::Pick(field, index)),
                        window,
                        cx,
                    );
                },
                move |window, cx| dismisser(Report::Dropdown(DropdownReport::Dismiss), window, cx),
            ))
    }

    /// A catalogued row whose switch reports what flipping it asks for, while
    /// `enabled` says it responds.
    fn switch_row(
        &self,
        entry: &Entry,
        id: &'static str,
        checked: bool,
        enabled: bool,
        report: Report,
    ) -> ui::Row<'a> {
        let on_report = self.on_report.clone();
        ui::row(self.look, entry).switch(
            ui::toggle(&self.look, id, checked, enabled).when(enabled, |toggle| {
                toggle.on_click(move |_, window, cx| on_report(report.clone(), window, cx))
            }),
        )
    }

    /// A catalogued row whose switch saves `preference` in Spaceport's file.
    fn preference_row(
        &self,
        entry: &Entry,
        id: &'static str,
        checked: bool,
        preference: Preference,
    ) -> ui::Row<'a> {
        self.switch_row(entry, id, checked, true, Report::Preference(preference))
    }

    /// A catalogued row whose segmented control picks one of `options` and
    /// reports what that pick asks for.
    fn segmented_row<T: Copy + PartialEq + 'static>(
        &self,
        entry: &Entry,
        id: &'static str,
        options: &[(T, String)],
        selected: T,
        enabled: bool,
        report: impl Fn(T) -> Report + 'static,
    ) -> ui::Row<'a> {
        ui::row(self.look, entry).control(ui::segmented(
            self.look,
            id,
            options,
            Some(selected),
            enabled,
            pick(self.on_report, report),
        ))
    }

    /// One number field per spacing, in the order the page lists them.
    fn spacing_rows(&self) -> Vec<ui::Row<'a>> {
        Spacing::ALL
            .into_iter()
            .zip(self.values.spacing)
            .map(|(spacing, number)| self.spacing_row(spacing, number))
            .collect()
    }

    /// One spacing's row: its number, and the glyph that drops an override.
    fn spacing_row(&self, spacing: Spacing, number: SpacingNumber) -> ui::Row<'a> {
        let field = NumberField::Spacing(spacing);
        let change = {
            let on_report = self.on_report.clone();
            move |change: NumberChange, window: &mut Window, cx: &mut App| {
                on_report(Report::Number(field, change), window, cx);
            }
        };
        let edit = {
            let on_report = self.on_report.clone();
            let value = number.value;
            move |window: &mut Window, cx: &mut App| {
                on_report(Report::TypeNumber(field, value), window, cx);
            }
        };
        let spacing_number = ui::number(
            self.look,
            Number {
                id: field.selector(),
                value: number.value,
                range: field.range(),
                unit: Unit::Pixels,
                look: Look::Slider,
                enabled: self.values.ready,
            },
            (self.editing)(field),
            change,
            edit,
        );
        ui::row(self.look, spacing.entry())
            .control(spacing_number)
            .control(self.spacing_reset(spacing, number))
    }

    /// The reset glyph, shown only while an override is set; a fixed slot keeps
    /// the numbers aligned either way.
    fn spacing_reset(&self, spacing: Spacing, number: SpacingNumber) -> Div {
        let slot = div().w(px(16.)).flex_none();
        if !number.overridden {
            return slot;
        }
        let id = spacing.reset();
        let on_report = self.on_report.clone();
        let ready = self.values.ready;
        slot.child(
            div()
                .id(id)
                .debug_selector(move || id.into())
                .text_color(rgb(self.look.muted))
                .when(ready, |reset| {
                    reset.cursor_pointer().on_click(move |_, window, cx| {
                        on_report(Report::ResetSpacing(spacing), window, cx);
                    })
                })
                .child("\u{27f2}"),
        )
    }

    /// The heading the host rows hang under. A heading search opens, so it
    /// takes its entry's id and title rather than a row's.
    fn host_heading(&self) -> Div {
        let entry = &catalog::SIDEBAR_HOST_COLOURS;
        ui::section(self.look, &message(entry.title, &[]), None)
            .relative()
            .debug_selector(|| entry.id.into())
            // Search scrolls to the hosts by these bounds.
            .child(track_bounds(entry.id.into()))
    }

    /// A row per host, or what says how to get one.
    fn host_rows(&self) -> Vec<Div> {
        if self.values.hosts.is_empty() {
            return vec![
                div()
                    .debug_selector(|| "sidebar-host-colours-empty".into())
                    .py(px(6.))
                    .text_size(self.look.text(12.))
                    .text_color(rgb(self.look.muted))
                    .child(message(HOSTS_EMPTY, &[])),
            ];
        }
        let mut tinted = false;
        self.values
            .hosts
            .iter()
            .enumerate()
            .map(|(index, host)| self.host_row(index, host, &mut tinted))
            .collect()
    }

    /// One host's colour row. `tinted` says whether a row already carries the
    /// hint explaining what a colour does, so only the first host without a
    /// hint of its own does.
    fn host_row(&self, index: usize, host: &Host, tinted: &mut bool) -> Div {
        let hint = match host.hint {
            "" if !*tinted => {
                *tinted = true;
                HOST_TINT
            }
            hint => hint,
        };
        let hint: SharedString = match hint {
            "" => SharedString::default(),
            hint => message(hint, &[]).into(),
        };
        let change = {
            let on_report = self.on_report.clone();
            let host = host.label.clone();
            move |change: HostColorChange, window: &mut Window, cx: &mut App| {
                on_report(Report::HostColor(host.clone(), change), window, cx);
            }
        };
        let edit = {
            let on_report = self.on_report.clone();
            let host = host.label.clone();
            move |window: &mut Window, cx: &mut App| {
                on_report(Report::TypeColor(host.clone()), window, cx);
            }
        };
        ui::swatch_row(
            self.look,
            &host.label,
            index,
            host.color,
            self.values.terminal,
            hint,
            (self.hex_input)(&host.label),
            change,
            edit,
        )
    }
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

#[cfg(test)]
mod tests;
