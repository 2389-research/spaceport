// ABOUTME: Hands the Sidebar page its values and answers what it reports.
// ABOUTME: Keeps the sidebar draft, the spacing numbers and the host colours.
//! Sidebar: the page's rows are drawn by `spaceport-settings-window`; this
//! hands it the preset, the marks, the spacing numbers and the hosts to colour,
//! and answers what its controls report with the draft and the saves it owns.
// i18n: migrated
use super::{PageState, SettingsWindow, Spacing, ui};
use crate::{
    config::{Config, LayoutMode},
    settings_window::sidebar::SidebarIntent,
    sidebar::SidebarMetrics,
};
#[cfg(all(feature = "integration-test", target_os = "macos"))]
use gpui::ParentElement;
use gpui::{Context, Div, IntoElement, Window};
use spaceport_settings::{Ambient, AmbientColours, SidebarStyle};
use spaceport_settings_window::pages::sidebar::{self, Host, Report, SpacingNumber, Values};
use spaceport_settings_window::ui::HostColorChange;

/// The configured override, or none when the preset applies.
fn overridden(spacing: Spacing, config: &Config) -> Option<f32> {
    let mut overrides = config.sidebar_style.overrides;
    *spacing.slot(&mut overrides)
}

/// What the sidebar uses now: the override, else the preset's value.
fn spacing_value(spacing: Spacing, config: &Config) -> f32 {
    let preset = SidebarMetrics::for_mode(config.layout.mode);
    overridden(spacing, config).unwrap_or(match spacing {
        // The card layouts step worktrees by their own padding.
        Spacing::Indent
            if matches!(config.layout.mode, LayoutMode::Superset | LayoutMode::Orca) =>
        {
            preset.card_indent
        }
        Spacing::Indent => preset.child_indent,
        Spacing::RowPadding => preset.row_padding,
        Spacing::RowGap => preset.gap,
        Spacing::HostGap => preset.host_gap,
    })
}

impl SettingsWindow {
    /// Previews or commits one spacing number; `None` removes an override.
    pub(in crate::settings_window) fn set_spacing(
        &mut self,
        spacing: Spacing,
        value: Option<f32>,
        commit: bool,
        cx: &mut Context<Self>,
    ) {
        let mut intent = SidebarIntent::of(&self.config);
        *spacing.slot(&mut intent.style.overrides) = value;
        if commit {
            self.commit_sidebar(intent, cx);
        } else {
            self.preview_sidebar(intent, cx);
        }
    }

    pub(in crate::settings_window) fn render_sidebar(
        &self,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let ready = !self.persistence.quitting() && !self.persistence.closing();
        let hosts: Vec<Host> = self
            .host_rows()
            .into_iter()
            .map(|(label, color, hint)| Host { color, hint, label })
            .collect();
        let values = Values {
            activity_bar: page.config.sidebar_style.activity_bar,
            agent_idle_icon: page.config.agent_idle_icon,
            agents_placement: page.config.agents_placement,
            ambient: page.config.sidebar_style.ambient,
            ambient_colours: page.config.sidebar_style.ambient_colours,
            ambient_colour_studies: &page.config.sidebar_style.ambient_colour_studies,
            ambient_ornaments: page.config.sidebar_style.ambient_ornaments,
            ambient_open: self.controls.ambient.is_open(),
            device_footer: page.config.sidebar_style.device_footer,
            hosts: &hosts,
            layout: page.config.layout.mode,
            open: self.dropdown.as_ref(),
            quiet_after: page.config.quiet_after,
            ready,
            select: page.config.sidebar_style.select,
            show_agent_idle_age: page.config.show_agent_idle_age,
            show_agents: page.config.show_agents,
            show_agents_header: page.config.show_agents_header,
            show_core_groups: page.config.show_core_groups,
            show_device_icons: page.config.show_device_icons,
            show_repository_icons: page.config.show_repository_icons,
            show_search: page.config.show_sidebar_search,
            spacing: Spacing::ALL.map(|spacing| SpacingNumber {
                overridden: overridden(spacing, page.config).is_some(),
                value: spacing_value(spacing, page.config),
            }),
            terminal: &page.config.terminal,
        };
        let view = cx.entity().downgrade();
        let rows = sidebar::sidebar(
            page.look,
            values,
            |field| ui::editing(self.number_edit_for(field)),
            |host| {
                self.hex_edit
                    .as_ref()
                    .filter(|edit| edit.host == host)
                    .map(|edit| (edit.input.clone().into_any_element(), edit.invalid))
            },
            move |report, window, cx| {
                let _ = view.update(cx, |this, cx| this.answer_sidebar(report, window, cx));
            },
        );
        #[cfg(all(feature = "integration-test", target_os = "macos"))]
        let rows = rows.child(super::super::native::probe(
            super::super::native::SIDEBAR_PAGE,
        ));
        rows
    }

    /// Answers what one of the Sidebar page's controls reported.
    fn answer_sidebar(&mut self, report: Report, window: &mut Window, cx: &mut Context<Self>) {
        match report {
            Report::ActivityBar(on) => self.commit_style(cx, |style| style.activity_bar = on),
            Report::AmbientColours(colours) => {
                self.commit_style(cx, |style| style.ambient_colours = colours)
            }
            Report::AmbientOrnaments(ornaments) => {
                self.commit_style(cx, |style| style.ambient_ornaments = ornaments)
            }
            Report::AmbientOpen => self.open_ambient_picker(window, cx),
            Report::DeviceFooter(footer) => {
                self.commit_style(cx, |style| style.device_footer = footer)
            }
            Report::Dropdown(open) => self.answer_dropdown(open, window, cx),
            Report::HostColor(host, change) => {
                let color = match change {
                    HostColorChange::Set(color) => Some(color),
                    HostColorChange::Clear => None,
                };
                self.set_host_color(&host, color, cx);
            }
            Report::Number(field, change) => self.commit_number(field, change, cx),
            Report::Preference(preference) => self.save_preference(preference, cx),
            Report::ResetSpacing(spacing) => self.set_spacing(spacing, None, true, cx),
            Report::Select(select) => self.commit_style(cx, |style| style.select = select),
            Report::ShowAgents(show) => self.save_native(
                move || Config::save_show_agents(show).map_err(crate::Error::from),
                cx,
            ),
            Report::TypeColor(host) => self.begin_hex_edit(&host, window, cx),
            Report::TypeNumber(field, value) => self.begin_number_edit(field, value, window, cx),
        }
    }

    /// Sets the ambient scene behind the sidebar rows and commits the draft.
    pub(in crate::settings_window) fn set_ambient(
        &mut self,
        ambient: Ambient,
        cx: &mut Context<Self>,
    ) {
        self.commit_style(cx, |style| style.ambient = ambient);
    }

    /// Lists or unlists a study in `ambient_colour_studies` and commits the
    /// draft, so a gallery disc writes only that key.
    pub(in crate::settings_window) fn toggle_ambient_colour(
        &mut self,
        style: Ambient,
        cx: &mut Context<Self>,
    ) {
        // While the global setting owns the answer, the disc is drawn
        // disabled: a key on its tile does not override it either.
        if self.config.sidebar_style.ambient_colours == AmbientColours::Own {
            return;
        }
        self.commit_style(cx, |sidebar| {
            spaceport_settings::ambient_colours::toggle(&mut sidebar.ambient_colour_studies, style);
        });
    }

    /// Applies one change to the sidebar's style and commits the draft.
    fn commit_style(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut SidebarStyle)) {
        let mut intent = SidebarIntent::of(&self.config);
        edit(&mut intent.style);
        self.commit_sidebar(intent, cx);
    }
}
