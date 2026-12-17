//! Tabs & panes: the tab layout and bar, closing confirmations, pane focus and
//! session restore.
//!
//! The page draws the values it is handed and reports what a control asks for
//! through `on_report`; only the window that owns the settings saves them. Each
//! connected SSH host with a session gets a row of its own for Herdr's
//! pane-history switch, because every host's daemon reads its own file: the
//! window keeps those reads and writes, and hands each host's state here as
//! data.

use crate::look::SettingsLook;
use crate::ui;
use gpui::{prelude::*, *};
use spaceport_i18n::{FluentValue, message};
use spaceport_settings::TabLayoutMode;
use spaceport_settings::catalog;
use spaceport_settings::herdr_settings::{Edit as SharedEdit, TabBarPosition};
use spaceport_settings::preferences::Preference;
use std::rc::Rc;

/// The messages naming the page's sections.
const CLOSING: &str = "settings-tabs-section-closing";
const LAYOUT: &str = "settings-tabs-section-layout";
const PANES: &str = "settings-tabs-section-panes";
const SESSION_RESTORE: &str = "settings-tabs-section-session-restore";
const TAB_BAR: &str = "settings-tabs-section-tab-bar";
/// Each place Herdr's tab bar can sit, with the message naming it.
const POSITIONS: &[(TabBarPosition, &str)] = &[
    (TabBarPosition::Top, "settings-tabs-position-top"),
    (TabBarPosition::Bottom, "settings-tabs-position-bottom"),
];
/// What a host's row says about that host's own file.
const HOST_FAILED: &str = "settings-tabs-host-failed";
const HOST_LOADING: &str = "settings-tabs-host-loading";
const HOST_READY: &str = "settings-tabs-host-ready";
const HOST_SAVING: &str = "settings-tabs-host-saving";

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[
    CLOSING,
    HOST_FAILED,
    HOST_LOADING,
    HOST_READY,
    HOST_SAVING,
    LAYOUT,
    PANES,
    SESSION_RESTORE,
    TAB_BAR,
];

/// What a control on the Tabs page asks the window to do.
#[derive(Clone, Debug)]
pub enum Report {
    /// A host's pane-history switch was flipped: every session on `target`
    /// reads that host's file.
    Host { enabled: bool, target: String },
    /// The tab layout was picked.
    Layout(TabLayoutMode),
    /// Save a preference in Spaceport's own settings file.
    Preference(Preference),
    /// Save a setting in Herdr's shared file.
    Shared(SharedEdit),
}

/// Herdr's own tab settings, as the page's rows show them.
#[derive(Clone, Copy)]
pub struct Herdr {
    /// Whether the tab bar hides while its group holds one tab.
    pub hide_single: bool,
    /// Whether Herdr restores pane scrollback after it restarts.
    pub pane_history: bool,
    /// Where the tab bar sits, or none while Herdr's file has not been read.
    pub position: Option<TabBarPosition>,
}

/// One connected SSH host, as its pane-history row shows it.
pub struct Host<'a> {
    /// The host's label, as the window words it.
    pub label: &'a str,
    /// What that host's own file says, or why there is nothing to show yet.
    pub state: HostState<'a>,
    /// The target the window saves the switch against.
    pub target: &'a str,
}

/// What a host's row shows beside its switch.
#[derive(Clone, Copy)]
pub enum HostState<'a> {
    /// The read has not come back yet, so the switch waits unchecked.
    Loading,
    /// The host's file said this: flipping the switch writes it.
    Ready { enabled: bool },
    /// A write is under way: the switch holds the value the host last read.
    Saving { enabled: bool },
    /// The read or write failed, in the words the window prepared.
    Failed(&'a str),
}

impl HostState<'_> {
    /// The switch's value, and whether the host's file settles it.
    fn switch(self) -> (bool, bool) {
        match self {
            Self::Ready { enabled } => (enabled, true),
            Self::Saving { enabled } => (enabled, false),
            Self::Loading | Self::Failed(_) => (false, false),
        }
    }

    /// What the row says in place of the host's description.
    fn note(&self) -> String {
        match self {
            Self::Loading => message(HOST_LOADING, &[]),
            Self::Saving { .. } => message(HOST_SAVING, &[]),
            Self::Failed(error) => message(HOST_FAILED, &[("error", FluentValue::from(*error))]),
            Self::Ready { .. } => message(HOST_READY, &[]),
        }
    }
}

/// The values one render of the Tabs page draws.
#[derive(Clone, Copy)]
pub struct Values<'a> {
    /// Whether a tab without a name of its own shows its agent's title.
    pub agent_title: bool,
    /// Whether closing a pane asks first.
    pub confirm_close_pane: bool,
    /// Whether closing a tab asks first.
    pub confirm_close_tab: bool,
    /// Whether this build shows herdr-core features, so the Core opt-in row is
    /// drawn.
    pub core: bool,
    /// Whether the pointer picks the active pane within a split tab.
    pub focus_follows_mouse: bool,
    /// Why the rows that write Herdr's file are disabled, if they are.
    pub gate: Option<&'a str>,
    /// Herdr's own tab settings.
    pub herdr: Herdr,
    /// Whether new terminals start in herdr-core.
    pub herdr_2_terminals: bool,
    /// The connected SSH hosts, each with its own pane-history switch.
    pub hosts: &'a [Host<'a>],
    /// The layout tab strips draw their tabs with.
    pub layout: TabLayoutMode,
    /// Whether the page may still save: a quit or a close is not under way.
    pub open: bool,
    /// Whether the controls that write Herdr's file respond.
    pub ready: bool,
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The Tabs page: the layout, Herdr's tab bar, closing, panes, and session
/// restore with one row per host that has a session.
pub fn tabs(
    look: SettingsLook<'_>,
    values: Values<'_>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let drawn = Drawn {
        look,
        values: &values,
        on_report: &on_report,
    };
    div()
        .flex()
        .flex_col()
        .child(drawn.layout_section())
        .child(drawn.tab_bar_section())
        .child(drawn.closing_section())
        .child(drawn.panes_section())
        .child(drawn.session_restore_section())
        .children(drawn.host_rows())
}

/// One render of the page's values, with the look it draws in and the report its controls
/// answer through.
struct Drawn<'a> {
    look: SettingsLook<'a>,
    values: &'a Values<'a>,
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

    /// How tab strips draw their tabs, and the Core opt-in where this build
    /// shows it.
    fn layout_section(&self) -> Div {
        let look = self.look;
        let values = self.values;
        let layouts: Vec<_> = TabLayoutMode::ALL
            .iter()
            .map(|&mode| (mode, message(mode.message(), &[])))
            .collect();
        div()
            .child(ui::section(look, &message(LAYOUT, &[]), None))
            .child(ui::row(look, &catalog::TABS_LAYOUT).control(ui::segmented(
                look,
                "tabs-layout-control",
                &layouts,
                Some(values.layout),
                values.open,
                pick(self.on_report, Report::Layout),
            )))
            .child(
                ui::row(look, &catalog::TABS_AGENT_TITLE).switch(preference_switch(
                    look,
                    "tabs-agent-title-toggle",
                    values.agent_title,
                    Preference::TabAgentTitle(!values.agent_title),
                    self.on_report,
                )),
            )
            .children(values.core.then(|| {
                ui::row(look, &catalog::TABS_HERDR_2).switch(preference_switch(
                    look,
                    "tabs-herdr-2-toggle",
                    values.herdr_2_terminals,
                    Preference::Herdr2Terminals(!values.herdr_2_terminals),
                    self.on_report,
                ))
            }))
    }

    /// Herdr's tab bar: where it sits, and whether one tab hides it.
    fn tab_bar_section(&self) -> Div {
        let look = self.look;
        let values = self.values;
        let hide = values.herdr.hide_single;
        let hide_report = self.on_report.clone();
        let ready = values.ready;
        div()
            .child(ui::section(
                look,
                &message(TAB_BAR, &[]),
                Some(ui::Source::Herdr),
            ))
            .child(
                self.gated(ui::row(look, &catalog::TABS_POSITION))
                    .control(ui::segmented(
                        look,
                        "tabs-position-control",
                        &choices(POSITIONS),
                        values.herdr.position,
                        ready,
                        pick(self.on_report, |position| {
                            Report::Shared(SharedEdit::TabBarPosition(position))
                        }),
                    )),
            )
            .child(
                self.gated(ui::row(look, &catalog::TABS_HIDE_SINGLE))
                    .switch(
                        ui::toggle(&look, "tabs-hide-single-toggle", hide, ready).when(
                            ready,
                            |toggle| {
                                toggle.on_click(move |_, window, cx| {
                                    hide_report(
                                        Report::Shared(SharedEdit::HideSingleTabBar(!hide)),
                                        window,
                                        cx,
                                    )
                                })
                            },
                        ),
                    ),
            )
    }

    /// What asks before a tab or a pane closes.
    fn closing_section(&self) -> Div {
        let look = self.look;
        let values = self.values;
        div()
            .child(ui::section(look, &message(CLOSING, &[]), None))
            .child(
                ui::row(look, &catalog::TABS_CONFIRM_TAB).switch(preference_switch(
                    look,
                    "tabs-confirm-tab-toggle",
                    values.confirm_close_tab,
                    Preference::ConfirmCloseTab(!values.confirm_close_tab),
                    self.on_report,
                )),
            )
            .child(
                ui::row(look, &catalog::TABS_CONFIRM_PANE).switch(preference_switch(
                    look,
                    "tabs-confirm-pane-toggle",
                    values.confirm_close_pane,
                    Preference::ConfirmClosePane(!values.confirm_close_pane),
                    self.on_report,
                )),
            )
    }

    /// Whether the pointer picks a pane within a split tab.
    fn panes_section(&self) -> Div {
        let look = self.look;
        let follows = self.values.focus_follows_mouse;
        div()
            .child(ui::section(look, &message(PANES, &[]), None))
            .child(
                ui::row(look, &catalog::TABS_FOCUS_FOLLOWS_MOUSE).switch(preference_switch(
                    look,
                    "tabs-focus-follows-mouse-toggle",
                    follows,
                    Preference::FocusFollowsMouse(!follows),
                    self.on_report,
                )),
            )
    }

    /// Whether Herdr restores pane scrollback, and one row per host for its own
    /// file.
    fn session_restore_section(&self) -> Div {
        let look = self.look;
        let values = self.values;
        let history = values.herdr.pane_history;
        let ready = values.ready;
        let report = self.on_report.clone();
        div()
            .child(ui::section(look, &message(SESSION_RESTORE, &[]), None))
            .child(
                self.gated(ui::row(look, &catalog::TABS_PANE_HISTORY).tag(ui::Source::Herdr))
                    .switch(
                        ui::toggle(&look, "tabs-pane-history-toggle", history, ready).when(
                            ready,
                            |toggle| {
                                toggle.on_click(move |_, window, cx| {
                                    report(
                                        Report::Shared(SharedEdit::PaneHistory(!history)),
                                        window,
                                        cx,
                                    )
                                })
                            },
                        ),
                    ),
            )
    }

    /// A row per connected SSH host, since each host's daemon reads its own
    /// config file.
    fn host_rows(&self) -> Vec<Stateful<Div>> {
        self.values
            .hosts
            .iter()
            .enumerate()
            .map(|(index, host)| self.host_row(index, host))
            .collect()
    }

    /// One host: its label, what its file says, and its pane-history switch.
    fn host_row(&self, index: usize, host: &Host<'_>) -> Stateful<Div> {
        let look = self.look;
        let (checked, settled) = host.state.switch();
        let enabled = self.values.open && settled;
        let target = host.target.to_owned();
        let report = self.on_report.clone();
        let id = format!("tabs-pane-history-host-{index}");
        ui::data_row(look, id.clone(), host.label)
            .description(host.state.note())
            .switch(
                ui::toggle(&look, format!("{id}-toggle"), checked, enabled).when(
                    enabled,
                    |toggle| {
                        toggle.on_click(move |_, window, cx| {
                            report(
                                Report::Host {
                                    enabled: !checked,
                                    target: target.clone(),
                                },
                                window,
                                cx,
                            )
                        })
                    },
                ),
            )
            .into_element()
    }
}

/// A switch that reports the preference flipping it saves.
fn preference_switch(
    look: SettingsLook<'_>,
    id: &'static str,
    checked: bool,
    edit: Preference,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let on_report = on_report.clone();
    ui::toggle(&look, id, checked, true)
        .on_click(move |_, window, cx| on_report(Report::Preference(edit.clone()), window, cx))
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
