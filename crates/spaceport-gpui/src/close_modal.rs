// i18n: migrated
use crate::i18n::fl;
use crate::{
    Error, Result, SpaceportWindow,
    browser::{Pick, Store, TabId},
    config::{Config, preferences::Preference},
    controls::{self, Command},
    core_terminals::{self, panes::PaneOwner},
    menu::Page,
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use spaceport_backend::TerminalId;
use spaceport_client::{
    Method,
    protocol::{AgentStatus, ClientShellPane, ClientShellSnapshot, ClientShellTab},
};
use spaceport_sidebar::agents::PANE_CAPTION_LIMIT;
use spaceport_widgets::controls::checkbox_row;

mod sequence;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CloseConfirmation {
    /// What confirming closes.
    target: CloseTarget,
    label: String,
    /// The agents closing it would interrupt, as the dialog names them.
    interrupts: Option<String>,
    /// How many panes a herdr-core tab's close ends, which its note states;
    /// none for a target that closes one pane or a Herdr tab.
    ends_panes: Option<usize>,
    confirm_selected: bool,
    /// Set once the user confirms. Dismissing then hands the keys to the pane
    /// the close removes, which passes them to what the removal leaves;
    /// cancelling hands them back to whatever held them, a chat included.
    confirming: bool,
    /// Pane closes only: confirming also saves `confirm_close_pane = false`.
    do_not_ask_again: bool,
    error: Option<String>,
}

/// What a close confirmation closes: a Herdr tab or pane by the ids its
/// daemon knows, a herdr-core pane or tab this window lays out itself, or a
/// Rex workspace this app asks Rex to end.
#[derive(Clone, Debug, PartialEq, Eq)]
enum CloseTarget {
    Herdr(HerdrClose),
    Core {
        // Different Cores can use the same terminal address in a legacy tab.
        owner: Option<String>,
        tab: TabId,
        terminal: TerminalId,
    },
    /// A whole herdr-core tab, closed at once: its store ends the terminal of
    /// every pane it drives.
    CoreTab {
        tab: TabId,
    },
    /// A Rex workspace, ended on its device only after this confirmation.
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-21: the Rex end action exists only where Rex connects"
        )
    )]
    RexSession {
        /// The device that owns the workspace, as the roster names it.
        target: Option<String>,
        session_id: String,
    },
}

/// A Herdr tab, or one of its panes, as the daemon's snapshot names it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct HerdrClose {
    boot: String,
    /// The pane, or none for the whole tab.
    pane: Option<String>,
    tab: String,
    workspace: String,
}

/// Text a daemon or a terminal reported, as the dialog may print it: bounded,
/// trimmed, and gone when nothing readable is left.
fn caption(text: Option<&str>) -> Option<String> {
    text.map(|text| spaceport_client::text::safe_text(text, PANE_CAPTION_LIMIT))
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

/// What the dialog calls the pane: the label Rename set, else the title its
/// program reported, else the program itself, else "Untitled pane". A pane ID
/// names nothing to the user, so it is never shown. All of it is daemon and
/// terminal text, so it is bounded and stripped of controls.
fn pane_name(snapshot: &ClientShellSnapshot, pane: &ClientShellPane) -> String {
    let agent = snapshot
        .agents
        .iter()
        .find(|agent| agent.pane_id == pane.pane_id);
    caption(pane.label.as_deref())
        .or_else(|| agent.and_then(|agent| caption(agent.title.as_deref())))
        .or_else(|| agent.and_then(|agent| caption(agent.terminal_title_stripped.as_deref())))
        .or_else(|| {
            agent.and_then(|agent| {
                caption(agent.display_agent.as_deref()).or_else(|| caption(agent.agent.as_deref()))
            })
        })
        .unwrap_or_else(|| fl!("close-modal-untitled-pane"))
}

impl CloseConfirmation {
    pub(super) fn capture_pane(snapshot: &ClientShellSnapshot, id: &str) -> Option<Self> {
        let pane = snapshot.panes.iter().find(|pane| pane.pane_id == id)?;
        let (_, herdr) = HerdrClose::of_tab(snapshot, &pane.tab_id)?;
        if herdr.workspace != pane.workspace_id {
            return None;
        }
        let herdr = HerdrClose {
            pane: Some(pane.pane_id.clone()),
            ..herdr
        };
        let label = pane_name(snapshot, pane);
        let close = Self::of_herdr(snapshot, herdr, label);
        close.request(snapshot).ok()?;
        Some(close)
    }

    pub(super) fn capture_tab(snapshot: &ClientShellSnapshot, id: &str) -> Option<Self> {
        let (tab, herdr) = HerdrClose::of_tab(snapshot, id)?;
        Some(Self::of_herdr(snapshot, herdr, tab.label.clone()))
    }

    fn capture(command: Command, snapshot: &ClientShellSnapshot) -> Option<Self> {
        if !matches!(command, Command::ClosePane | Command::CloseTab) {
            return None;
        }
        controls::request(command, snapshot)?;
        let tab = snapshot
            .tabs
            .iter()
            .find(|tab| Some(&tab.tab_id) == snapshot.focused_tab_id.as_ref())?;
        let pane = if command == Command::ClosePane {
            Some(
                snapshot
                    .panes
                    .iter()
                    .find(|pane| Some(&pane.pane_id) == snapshot.focused_pane_id.as_ref())?,
            )
        } else {
            None
        };
        let herdr = HerdrClose {
            boot: snapshot.boot_id.clone(),
            pane: pane.map(|pane| pane.pane_id.clone()),
            tab: tab.tab_id.clone(),
            workspace: tab.workspace_id.clone(),
        };
        let label = pane
            .map(|pane| pane_name(snapshot, pane))
            .unwrap_or_else(|| tab.label.clone());
        Some(Self::of_herdr(snapshot, herdr, label))
    }

    /// The herdr-core pane `terminal` of `tab`, or none when that tab no
    /// longer holds it. A pane whose program works or waits on the user names
    /// it, as a Herdr pane's dialog does.
    fn capture_core(
        window: &SpaceportWindow,
        tab: TabId,
        terminal: &TerminalId,
        cx: &App,
    ) -> Option<Self> {
        let (panes, _) = core_terminals::layout(tab, cx)?;
        if !panes.contains(terminal) {
            return None;
        }
        let (label, status) = window.core_pane_label(PaneOwner::Tab(tab), terminal, cx);
        // The pane's name is herdr-core and terminal text, as a Herdr pane's
        // label is, so it takes the same bound.
        let label = caption(Some(&label)).unwrap_or_else(|| terminal.to_string());
        let interrupts = match status {
            AgentStatus::Working => Some(fl!("close-modal-agent-working", agent = label.clone())),
            AgentStatus::Blocked => Some(fl!("close-modal-agent-waiting", agent = label.clone())),
            _ => None,
        };
        Some(Self {
            interrupts,
            label,
            target: CloseTarget::Core {
                owner: cx
                    .global::<Store>()
                    .terminal_core(tab, terminal)
                    .map(str::to_owned),
                tab,
                terminal: terminal.clone(),
            },
            ends_panes: None,
            confirm_selected: false,
            confirming: false,
            do_not_ask_again: false,
            error: None,
        })
    }

    /// The herdr-core tab `tab`, or none when it drives no terminal: a mirror
    /// only watches, so closing it ends nothing to ask about. Its name is the
    /// one its strip draws, and the panes it ends are named as a pane's dialog
    /// names the one it closes.
    fn capture_core_tab(window: &SpaceportWindow, tab: TabId, cx: &App) -> Option<Self> {
        let (panes, observe) = core_terminals::layout(tab, cx)?;
        if observe {
            return None;
        }
        let held = cx.try_global::<Store>()?.get(tab)?;
        let label = caption(Some(&crate::browser::drawn_label(held)))
            .unwrap_or_else(|| fl!("close-modal-untitled-pane"));
        let busy: Vec<(String, AgentStatus)> = panes
            .terminals()
            .into_iter()
            .map(|terminal| window.core_pane_label(PaneOwner::Tab(tab), terminal, cx))
            .filter(|(_, status)| matches!(status, AgentStatus::Working | AgentStatus::Blocked))
            .collect();
        let interrupts = match busy.as_slice() {
            [] => None,
            [(name, status)] => Some(match status {
                AgentStatus::Blocked => fl!("close-modal-agent-waiting", agent = name.clone()),
                _ => fl!("close-modal-agent-working", agent = name.clone()),
            }),
            names => Some(fl!("close-modal-agents-busy", count = names.len())),
        };
        Some(Self {
            interrupts,
            label,
            target: CloseTarget::CoreTab { tab },
            ends_panes: Some(panes.len()),
            confirm_selected: false,
            confirming: false,
            do_not_ask_again: false,
            error: None,
        })
    }

    /// A confirmation for `herdr`, named by `label` as its dialog prints it.
    fn of_herdr(snapshot: &ClientShellSnapshot, herdr: HerdrClose, label: String) -> Self {
        Self {
            interrupts: herdr.interrupted(snapshot),
            label,
            target: CloseTarget::Herdr(herdr),
            ends_panes: None,
            confirm_selected: false,
            confirming: false,
            do_not_ask_again: false,
            error: None,
        }
    }

    /// A confirmation for ending a Rex workspace, named by `label` as Rex
    /// lists it and warned by `interrupts` when agents are busy there.
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-21: the Rex end action exists only where Rex connects"
        )
    )]
    pub(super) fn of_rex(
        target: Option<String>,
        session_id: String,
        label: String,
        interrupts: Option<String>,
    ) -> Self {
        Self {
            interrupts,
            label,
            target: CloseTarget::RexSession { target, session_id },
            ends_panes: None,
            confirm_selected: false,
            confirming: false,
            do_not_ask_again: false,
            error: None,
        }
    }

    /// Whether the user confirmed: the dialog is closing its target, not only
    /// itself.
    pub(super) fn confirming(&self) -> bool {
        self.confirming
    }

    /// The name the dialog prints for its target.
    #[cfg(test)]
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-21: the Rex end action exists only where Rex connects"
        )
    )]
    pub(super) fn label(&self) -> &str {
        &self.label
    }

    /// Whether the destructive button holds the selection. Cancel is the
    /// default on every confirmation.
    #[cfg(test)]
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-21: the Rex end action exists only where Rex connects"
        )
    )]
    pub(super) fn confirm_selected(&self) -> bool {
        self.confirm_selected
    }

    /// The Core pane this dialog names, even if its view has since changed.
    pub(super) fn core_pane(&self) -> Option<(TabId, &TerminalId)> {
        match &self.target {
            CloseTarget::Core { tab, terminal, .. } => Some((*tab, terminal)),
            CloseTarget::Herdr(_)
            | CloseTarget::CoreTab { .. }
            | CloseTarget::RexSession { .. } => None,
        }
    }

    /// The herdr-core tab this dialog closes whole, even if its view has since
    /// changed.
    pub(super) fn core_tab(&self) -> Option<TabId> {
        match &self.target {
            CloseTarget::CoreTab { tab } => Some(*tab),
            CloseTarget::Herdr(_) | CloseTarget::Core { .. } | CloseTarget::RexSession { .. } => {
                None
            }
        }
    }

    /// What the dialog says confirming ends, in this window's words.
    pub(super) fn note(&self) -> String {
        match &self.target {
            CloseTarget::Herdr(herdr) if herdr.pane.is_some() => fl!("close-modal-pane-note"),
            CloseTarget::Herdr(_) => fl!("close-modal-tab-note"),
            // A herdr-core pane closes here; only its Core ends its terminal.
            CloseTarget::Core { .. } => fl!("close-modal-core-pane-note"),
            CloseTarget::CoreTab { .. } => fl!(
                "close-modal-core-tab-note",
                count = self.ends_panes.unwrap_or_default()
            ),
            CloseTarget::RexSession { .. } => fl!("close-modal-rex-session-note"),
        }
    }

    /// Whether this dialog closes `pick`, so a run of closes waits on it.
    fn targets(&self, pick: &Pick) -> bool {
        match pick {
            Pick::Herdr(tab) => self.herdr_tab() == Some(tab.as_str()),
            Pick::Page(id) => self.core_tab() == Some(*id),
        }
    }

    /// The Herdr target, while this closes one.
    fn herdr(&self) -> Option<&HerdrClose> {
        match &self.target {
            CloseTarget::Herdr(herdr) => Some(herdr),
            CloseTarget::Core { .. }
            | CloseTarget::CoreTab { .. }
            | CloseTarget::RexSession { .. } => None,
        }
    }

    /// Whether confirming closes a pane rather than a whole tab, so that
    /// `confirm_close_pane` governs it and it offers "Do not ask again".
    fn closes_pane(&self) -> bool {
        match &self.target {
            CloseTarget::Herdr(herdr) => herdr.pane.is_some(),
            CloseTarget::Core { .. } => true,
            CloseTarget::CoreTab { .. } | CloseTarget::RexSession { .. } => false,
        }
    }

    /// Whether this closes a herdr-core tab whole, which ends the terminal of
    /// every pane it drives.
    fn closes_core_tab(&self) -> bool {
        matches!(&self.target, CloseTarget::CoreTab { .. })
    }

    /// The Herdr tab this closes whole, for a run that closes several of them
    /// in order.
    fn herdr_tab(&self) -> Option<&str> {
        match &self.target {
            CloseTarget::Herdr(HerdrClose {
                pane: None, tab, ..
            }) => Some(tab),
            _ => None,
        }
    }

    /// The request this dialog sends, which only a Herdr close has: a
    /// herdr-core pane closes here in the window instead.
    fn request(&self, snapshot: &ClientShellSnapshot) -> Result<(Method, Value)> {
        match self.herdr() {
            Some(herdr) => herdr.request(snapshot),
            None => Err(Error::StaleCloseTarget),
        }
    }

    /// Whether closing this target could interrupt an agent mid-task: one
    /// working, or blocked on a prompt. Idle, done, and unknown agents, and
    /// tabs without any, have nothing in flight to lose. Pane closes ask
    /// unless `confirm_close_pane` is off, so this only matters for tabs.
    fn interrupts_agent(&self, snapshot: &ClientShellSnapshot) -> bool {
        self.herdr()
            .is_some_and(|herdr| herdr.interrupts_agent(snapshot))
    }
}

impl HerdrClose {
    /// The tab `id`, with the close this snapshot's own record of it starts
    /// from.
    fn of_tab<'a>(
        snapshot: &'a ClientShellSnapshot,
        id: &str,
    ) -> Option<(&'a ClientShellTab, Self)> {
        let tab = snapshot.tabs.iter().find(|tab| tab.tab_id == id)?;
        let close = Self {
            boot: snapshot.boot_id.clone(),
            pane: None,
            tab: tab.tab_id.clone(),
            workspace: tab.workspace_id.clone(),
        };
        Some((tab, close))
    }

    /// Names the agents in this pane or tab that are working or waiting on
    /// the user, so the dialog says what closing it stops; none when nothing
    /// is in flight.
    fn interrupted(&self, snapshot: &ClientShellSnapshot) -> Option<String> {
        let busy: Vec<_> = snapshot
            .agents
            .iter()
            .filter(|agent| {
                agent.tab_id == self.tab
                    && self.pane.as_ref().is_none_or(|pane| agent.pane_id == *pane)
                    && matches!(
                        agent.agent_status,
                        AgentStatus::Working | AgentStatus::Blocked
                    )
            })
            .collect();
        match busy.as_slice() {
            [] => None,
            [agent] => {
                let name = crate::sidebar::agent_name(agent);
                Some(if agent.agent_status == AgentStatus::Blocked {
                    fl!("close-modal-agent-waiting", agent = name)
                } else {
                    fl!("close-modal-agent-working", agent = name)
                })
            }
            agents => Some(fl!("close-modal-agents-busy", count = agents.len())),
        }
    }

    /// Whether closing this tab could interrupt an agent mid-task: one
    /// working, or blocked on a prompt. Idle, done, and unknown agents, and
    /// tabs without any, have nothing in flight to lose.
    fn interrupts_agent(&self, snapshot: &ClientShellSnapshot) -> bool {
        let busy = |status| matches!(status, AgentStatus::Working | AgentStatus::Blocked);
        // The tab's aggregate status may rank a finished agent above a
        // working one, so each agent in the tab is checked as well.
        snapshot
            .tabs
            .iter()
            .any(|tab| tab.tab_id == self.tab && busy(tab.agent_status))
            || snapshot
                .agents
                .iter()
                .any(|agent| agent.tab_id == self.tab && busy(agent.agent_status))
    }

    fn request(&self, snapshot: &ClientShellSnapshot) -> Result<(Method, Value)> {
        if snapshot.boot_id != self.boot
            || !snapshot
                .workspaces
                .iter()
                .any(|workspace| workspace.workspace_id == self.workspace)
            || !snapshot
                .tabs
                .iter()
                .any(|tab| tab.tab_id == self.tab && tab.workspace_id == self.workspace)
            || self.pane.as_ref().is_some_and(|id| {
                !snapshot.panes.iter().any(|pane| {
                    &pane.pane_id == id
                        && pane.tab_id == self.tab
                        && pane.workspace_id == self.workspace
                })
            })
        {
            return Err(Error::StaleCloseTarget);
        }
        Ok(if let Some(id) = &self.pane {
            (Method::PaneClose, json!({"pane_id": id}))
        } else {
            (Method::TabClose, json!({"tab_id": self.tab}))
        })
    }
}

impl SpaceportWindow {
    pub(super) fn open_tab_close(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let close = self
            .live
            .snapshot
            .as_ref()
            .and_then(|snapshot| CloseConfirmation::capture_tab(snapshot, id));
        self.show_close(close, window, cx);
    }

    pub(super) fn open_close_confirmation(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let close = self
            .live
            .snapshot
            .as_ref()
            .and_then(|snapshot| CloseConfirmation::capture(command, snapshot));
        self.show_close(close, window, cx);
    }

    /// Asks before closing the herdr-core pane in use, as a Herdr pane's close
    /// does; a pane whose tab no longer holds it closes nothing.
    pub(super) fn open_core_close(
        &mut self,
        tab: TabId,
        terminal: &TerminalId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let close = CloseConfirmation::capture_core(self, tab, terminal, cx);
        self.show_close(close, window, cx);
    }

    /// Closes the browser tab `id` as every tab-level close does — the tab
    /// strip's own button, a tab or group menu's Close, and a run of closes: a
    /// herdr-core tab that drives its panes asks first, once for the whole tab,
    /// since closing it ends each pane's terminal. A mirror only watches, so it
    /// asks nothing, and a page or a Herdr tab closes as it always has.
    pub(crate) fn close_tab(&mut self, id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        match CloseConfirmation::capture_core_tab(self, id, cx) {
            Some(close) => self.show_close(Some(close), window, cx),
            None => self.close_browser_tab(id, window, cx),
        }
    }

    fn show_close(
        &mut self,
        close: Option<CloseConfirmation>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(close) = close else {
            return;
        };
        if self.open_menu(window, cx) {
            self.present_close(close, window, cx);
        }
    }

    /// Shows the confirmation in a menu the caller has already opened and
    /// fenced, or closes straight away when confirmation is turned off for the
    /// target kind or a tab has no agent mid-task. The immediate close still
    /// goes through `confirm_close`, so its connection and target checks hold
    /// and a refusal stays visible in the dialog.
    pub(super) fn present_close(
        &mut self,
        close: CloseConfirmation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A close that ends terminals asks as a pane's does, once for whatever
        // goes; only a Herdr tab, whose panes the daemon owns, asks by whether
        // an agent is mid-task. A Rex end always asks: it destroys remote work.
        let immediate = if matches!(close.target, CloseTarget::RexSession { .. }) {
            false
        } else if close.closes_pane() || close.closes_core_tab() {
            !self.config.confirm_close_pane
        } else {
            !self.config.confirm_close_tab
                || !self
                    .live
                    .snapshot
                    .as_ref()
                    .is_some_and(|snapshot| close.interrupts_agent(snapshot))
        };
        self.menu.close = Some(close);
        self.menu.page = Some(Page::ConfirmClose);
        if immediate {
            self.confirm_close(window, cx);
        } else {
            cx.notify();
        }
    }

    fn confirm_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(close) = &mut self.menu.close {
            close.confirming = true;
        }
        if let Some(edit) = self.send_close(window, cx) {
            self.save_preference(
                move || Config::save_preference(edit).map_err(Error::from),
                cx,
            );
        }
    }

    /// Whether the open dialog offers "Do not ask again": only for a pane, and
    /// only while pane closes still ask. A refused immediate close falls back
    /// to the dialog with the option already off, so there is nothing to save.
    fn offers_do_not_ask_again(&self) -> bool {
        self.config.confirm_close_pane
            && self
                .menu
                .close
                .as_ref()
                .is_some_and(CloseConfirmation::closes_pane)
    }

    /// Sends the close, returning the preference "Do not ask again" asks to
    /// persist once the close actually went out. A refusal persists nothing,
    /// and neither does a Core pane whose terminal no Core was told to end:
    /// the next close still asks before anything is stirred up.
    pub(super) fn send_close(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Preference> {
        let (target, stop_asking) = self
            .menu
            .close
            .as_ref()
            .map(|close| (close.target.clone(), close.do_not_ask_again))?;
        let sent = match &target {
            CloseTarget::Herdr(herdr) => self.send_herdr_close(herdr, cx),
            CloseTarget::Core {
                owner,
                tab,
                terminal,
            } => self
                .send_core_close(*tab, terminal, owner.as_deref(), window, cx)
                .map(|end| end == core_terminals::CloseEnd::Ended),
            CloseTarget::CoreTab { tab } => {
                self.send_core_tab_close(*tab, window, cx).map(|()| true)
            }
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            CloseTarget::RexSession { target, session_id } => {
                return match self.send_rex_end(target.as_deref(), session_id, window, cx) {
                    Ok(()) => {
                        if self.menu.close.is_some() {
                            self.dismiss_menu(window, cx);
                        }
                        None
                    }
                    Err(error) => {
                        let message = crate::rex::workspace::end_message(&error);
                        if let Some(close) = &mut self.menu.close {
                            close.error = Some(message);
                        }
                        cx.notify();
                        None
                    }
                };
            }
            #[cfg(not(any(target_os = "macos", target_os = "linux")))]
            CloseTarget::RexSession { .. } => Err(Error::StaleCloseTarget),
        };
        match sent {
            Ok(sent) => {
                // A Core close already dismissed the dialog before removing the pane.
                if self.menu.close.is_some() {
                    self.dismiss_menu(window, cx);
                }
                (sent && stop_asking).then_some(Preference::ConfirmClosePane(false))
            }
            Err(error) => {
                if let Some(close) = &mut self.menu.close {
                    close.error = Some(error.to_string());
                }
                cx.notify();
                None
            }
        }
    }

    /// Sends a Herdr tab or pane close to its daemon, fenced by the connection
    /// and surface the dialog was opened under, and keeps what the close removes
    /// for reopening. Reports whether the request went out: a connection that
    /// moved on sends nothing, so that close saves no preference.
    fn send_herdr_close(&mut self, herdr: &HerdrClose, cx: &mut Context<Self>) -> Result<bool> {
        if !self.menu_target_current() || !self.input_ready() {
            return Err(Error::StaleConnection);
        }
        if herdr.pane.is_some()
            && self
                .live
                .surface
                .as_ref()
                .is_some_and(|s| s.popup.is_some())
        {
            return Err(Error::ConnectionNotReady);
        }
        let snapshot = self.live.snapshot.as_ref().ok_or(Error::NotConnected)?;
        let (method, params) = herdr.request(snapshot)?;
        // Closing a tab, or the last pane of one, closes the tab.
        let closing_tab = self.live.snapshot.as_ref().and_then(|snapshot| {
            let last_pane = snapshot
                .panes
                .iter()
                .filter(|p| p.tab_id == herdr.tab && p.workspace_id == herdr.workspace)
                .count()
                <= 1;
            (herdr.pane.is_none() || last_pane)
                .then(|| crate::browser::ClosedHerdrTab::capture(snapshot, &herdr.tab))
                .flatten()
        });
        let sent = self.request_focus_change(method.as_str(), None, |handle, boot| {
            handle.request(boot, method, params)
        });
        if sent && let Some(closed) = closing_tab {
            self.record_closed_herdr_tab(closed, cx);
        }
        if herdr.pane.is_none() {
            self.close_sent(&herdr.tab);
        }
        Ok(sent)
    }

    /// Refuses a Core close if the pane disappeared or changed owners.
    /// The dialog leaves first on success, giving the keys back to the
    /// pane it asked about, so closing that pane moves them to the pane or tab
    /// the close leaves instead of the dismissal taking them to the window.
    /// Whether the terminal's end was dispatched, or queued with the tab, comes
    /// back to the caller.
    fn send_core_close(
        &mut self,
        tab: TabId,
        terminal: &TerminalId,
        owner: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<core_terminals::CloseEnd> {
        if !core_terminals::layout(tab, cx).is_some_and(|(panes, _)| panes.contains(terminal))
            || cx.global::<Store>().terminal_core(tab, terminal) != owner
        {
            return Err(Error::StaleCloseTarget);
        }
        self.dismiss_menu(window, cx);
        self.close_core_pane(tab, terminal, window, cx)
            .ok_or(Error::StaleCloseTarget)
    }

    /// Closes the herdr-core tab the dialog asked about, if it still drives
    /// its panes: the store ends each pane's terminal as the close takes the
    /// tab out. The dialog leaves first, as a pane's does, so the keys go to
    /// what the close leaves behind.
    fn send_core_tab_close(
        &mut self,
        tab: TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        if !core_terminals::layout(tab, cx).is_some_and(|(_, observe)| !observe) {
            return Err(Error::StaleCloseTarget);
        }
        self.dismiss_menu(window, cx);
        self.close_browser_tab(tab, window, cx);
        Ok(())
    }

    pub(super) fn close_confirmation_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        window.prevent_default();
        match event.keystroke.key.as_str() {
            "escape" => self.dismiss_menu(window, cx),
            "tab" | "left" | "right" => {
                if let Some(close) = &mut self.menu.close {
                    close.confirm_selected = !close.confirm_selected;
                }
                cx.notify();
            }
            "space" => self.toggle_do_not_ask_again(cx),
            "enter" => {
                if self
                    .menu
                    .close
                    .as_ref()
                    .is_some_and(|close| close.confirm_selected)
                {
                    self.confirm_close(window, cx);
                } else {
                    self.dismiss_menu(window, cx);
                }
            }
            _ => {}
        }
    }

    fn toggle_do_not_ask_again(&mut self, cx: &mut Context<Self>) {
        if !self.offers_do_not_ask_again() {
            return;
        }
        if let Some(close) = &mut self.menu.close {
            close.do_not_ask_again = !close.do_not_ask_again;
            cx.notify();
        }
    }

    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 107 lines")]
    pub(super) fn render_close_confirmation(&self, cx: &mut Context<Self>) -> Div {
        let Some(close) = &self.menu.close else {
            return div();
        };
        let theme = &self.theme;
        let (title, note, confirm) = if matches!(close.target, CloseTarget::RexSession { .. }) {
            (
                fl!("close-modal-rex-session-title"),
                close.note(),
                fl!("close-modal-rex-session-confirm"),
            )
        } else if close.closes_pane() {
            (
                fl!("close-modal-pane-title"),
                close.note(),
                fl!("close-modal-close-pane"),
            )
        } else {
            (
                fl!("close-modal-tab-title"),
                close.note(),
                fl!("close-modal-close-tab"),
            )
        };
        div()
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(self.config.ui.size * 1.35))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(div().child(close.label.clone()))
            .when_some(close.interrupts.clone(), |panel, interrupts| {
                panel.child(
                    div()
                        .debug_selector(|| "close-interrupts".into())
                        .text_color(crate::menu::danger(theme))
                        .child(interrupts),
                )
            })
            .child(div().text_color(rgb(theme.subtext())).child(note))
            .when_some(close.error.clone(), |panel, error| {
                panel.child(div().bg(rgb(theme.active)).p(px(8.)).child(error))
            })
            .when(self.offers_do_not_ask_again(), |panel| {
                let do_not_ask = fl!("close-modal-do-not-ask");
                panel.child(
                    checkbox_row(
                        theme,
                        div()
                            .id("close-do-not-ask")
                            .debug_selector(|| "close-do-not-ask".into()),
                        do_not_ask.clone(),
                        close.do_not_ask_again,
                        self.config.ui.size + 2.,
                        Role::CheckBox,
                    )
                    .text_color(rgb(theme.muted))
                    .child(do_not_ask)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_do_not_ask_again(cx))),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        div()
                            .id("close-cancel")
                            .debug_selector(|| "close-cancel".into())
                            .role(Role::Button)
                            .aria_label(fl!("close-modal-cancel"))
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(crate::config::corners::CONTROL))
                            .border_1()
                            .border_color(rgb(if close.confirm_selected {
                                theme.active
                            } else {
                                theme.foreground
                            }))
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(theme.active)))
                            .child(fl!("close-modal-cancel"))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.dismiss_menu(window, cx)),
                            ),
                    )
                    .child(
                        div()
                            .id("close-confirm")
                            .debug_selector(|| "close-confirm".into())
                            .role(Role::Button)
                            .aria_label(confirm.clone())
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(crate::config::corners::CONTROL))
                            .border_1()
                            .border_color(rgb(if close.confirm_selected {
                                theme.foreground
                            } else {
                                theme.active
                            }))
                            .bg(rgb(theme.active))
                            .text_color(crate::menu::danger(theme))
                            .cursor_pointer()
                            .child(confirm)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.confirm_close(window, cx)),
                            ),
                    ),
            )
    }
}

#[cfg(test)]
mod tests;
