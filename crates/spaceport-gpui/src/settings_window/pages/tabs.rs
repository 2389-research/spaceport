//! Tabs & panes: the page's rows are drawn by `spaceport-settings-window`;
//! this hands it the tab and pane values, each connected SSH host's own
//! pane-history state, and answers what its controls report.
// i18n: migrated
use super::{PageState, SettingsWindow, catalog};
use crate::{
    config::preferences::Preference, settings_window::remote_history::HostState as WindowHostState,
};
use gpui::{Context, Div};
use spaceport_settings_window::pages::tabs::{self, Host, HostState, Report, Values};

impl SettingsWindow {
    pub(in crate::settings_window) fn render_tabs(
        &self,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let shared = page.shared;
        let gate = page.shared_gate();
        let hosts: Vec<Host<'_>> = self
            .remote_history
            .hosts()
            .iter()
            .map(|host| Host {
                label: &host.label,
                state: match &host.state {
                    WindowHostState::Loading => HostState::Loading,
                    WindowHostState::Ready(history) => HostState::Ready {
                        enabled: history.enabled,
                    },
                    WindowHostState::Saving(history) => HostState::Saving {
                        enabled: history.enabled,
                    },
                    WindowHostState::Failed(error) => HostState::Failed(error),
                },
                target: &host.target,
            })
            .collect();
        let values = Values {
            agent_title: page.config.tab_labels.agent_title,
            confirm_close_pane: page.config.confirm_close_pane,
            confirm_close_tab: page.config.confirm_close_tab,
            core: page.available(catalog::TABS_HERDR_2.availability),
            focus_follows_mouse: page.config.focus_follows_mouse,
            gate: gate.as_deref(),
            herdr: tabs::Herdr {
                hide_single: shared.is_some_and(|shared| shared.hide_tab_bar_when_single_tab),
                pane_history: shared.is_some_and(|shared| shared.pane_history),
                position: shared.map(|shared| shared.tab_bar_position),
            },
            herdr_2_terminals: page.config.herdr_2_terminals,
            hosts: &hosts,
            layout: page.config.tab_layout,
            open: !self.persistence.quitting() && !self.persistence.closing(),
            ready: self.controls_shared_ready(),
        };
        let view = cx.entity().downgrade();
        tabs::tabs(page.theme, values, move |report, _, cx| {
            let _ = view.update(cx, |this, cx| this.answer_tabs(report, cx));
        })
    }

    /// Answers what one of the Tabs page's controls reported.
    fn answer_tabs(&mut self, report: Report, cx: &mut Context<Self>) {
        match report {
            Report::Host { enabled, target } => self.save_remote_history(&target, enabled, cx),
            Report::Layout(mode) => self.save_preference(Preference::TabLayout(mode), cx),
            Report::Preference(preference) => self.save_preference(preference, cx),
            Report::Shared(edit) => self.save_shared(edit, cx),
        }
    }
}
