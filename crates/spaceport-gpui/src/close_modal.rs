// i18n: migrated
use crate::i18n::fl;
use crate::{
    Error, Result, SpaceportWindow,
    browser::{Pick, Store, TabId},
    config::{ClosePrompt, Config, preferences::Preference},
    controls::{self, Command},
    core_terminals::{self, panes::PaneOwner},
    menu::Page,
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use spaceport_backend::TerminalId;
use spaceport_client::{
    Method,
    protocol::{ClientShellPane, ClientShellSnapshot, ClientShellTab},
};
use spaceport_sidebar::agents::PANE_CAPTION_LIMIT;
use spaceport_widgets::controls::checkbox_row;

mod focus;
mod risk;
mod sequence;

use focus::stop_ring;
pub(crate) use focus::{CloseStop, ShownWarning};

#[derive(Clone, Debug)]
pub(super) struct CloseConfirmation {
    /// What confirming closes.
    target: CloseTarget,
    label: String,
    /// The busy agents a Rex end would interrupt, as the dialog names them.
    /// Every other target reads its own from what the window holds now.
    rex_agents: Option<String>,
    /// How many panes a herdr-core tab's close ends, which its note states;
    /// none for a target that closes one pane or a Herdr tab.
    ends_panes: Option<usize>,
    /// The stop the dialog's keyboard holds. Cancel is the default on every
    /// confirmation.
    focused: CloseStop,
    /// The warning the dialog showed when it opened, for a live update.
    shown_warning: ShownWarning,
    /// Set once the user confirms. Dismissing then hands the keys to the pane
    /// the close removes, which passes them to what the removal leaves;
    /// cancelling hands them back to whatever held them, a chat included.
    confirming: bool,
    /// Pane closes only: confirming also saves `confirm_close_pane` as when
    /// busy.
    only_when_busy: bool,
    error: Option<String>,
}

/// Two confirmations are the same dialog when they name the same close and
/// hold the same choice. The warning recorded when the dialog was shown is
/// presentation state, not part of what a confirmation is.
impl PartialEq for CloseConfirmation {
    fn eq(&self, other: &Self) -> bool {
        self.target == other.target
            && self.label == other.label
            && self.rex_agents == other.rex_agents
            && self.ends_panes == other.ends_panes
            && self.focused == other.focused
            && self.confirming == other.confirming
            && self.only_when_busy == other.only_when_busy
            && self.error == other.error
    }
}

impl Eq for CloseConfirmation {}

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
        let close = Self::of_herdr(herdr, label);
        close.request(snapshot).ok()?;
        Some(close)
    }

    pub(super) fn capture_tab(snapshot: &ClientShellSnapshot, id: &str) -> Option<Self> {
        let (tab, herdr) = HerdrClose::of_tab(snapshot, id)?;
        Some(Self::of_herdr(herdr, tab.label.clone()))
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
        Some(Self::of_herdr(herdr, label))
    }

    /// The herdr-core pane `terminal` of `tab`, or none when that tab no
    /// longer holds it.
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
        let (label, _) = window.core_pane_label(PaneOwner::Tab(tab), terminal, cx);
        // The pane's name is herdr-core and terminal text, as a Herdr pane's
        // label is, so it takes the same bound.
        let label = caption(Some(&label)).unwrap_or_else(|| terminal.to_string());
        Some(Self {
            rex_agents: None,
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
            focused: CloseStop::Cancel,
            shown_warning: ShownWarning::Unrecorded,
            confirming: false,
            only_when_busy: false,
            error: None,
        })
    }

    /// The herdr-core tab `tab`, or none when it drives no terminal: a mirror
    /// only watches, so closing it ends nothing to ask about. Its name is the
    /// one its strip draws.
    fn capture_core_tab(tab: TabId, cx: &App) -> Option<Self> {
        let (panes, observe) = core_terminals::layout(tab, cx)?;
        if observe {
            return None;
        }
        let held = cx.try_global::<Store>()?.get(tab)?;
        let label = caption(Some(&crate::browser::drawn_label(held)))
            .unwrap_or_else(|| fl!("close-modal-untitled-pane"));
        Some(Self {
            rex_agents: None,
            label,
            target: CloseTarget::CoreTab { tab },
            ends_panes: Some(panes.len()),
            focused: CloseStop::Cancel,
            shown_warning: ShownWarning::Unrecorded,
            confirming: false,
            only_when_busy: false,
            error: None,
        })
    }

    /// A confirmation for `herdr`, named by `label` as its dialog prints it.
    fn of_herdr(herdr: HerdrClose, label: String) -> Self {
        Self {
            rex_agents: None,
            label,
            target: CloseTarget::Herdr(herdr),
            ends_panes: None,
            focused: CloseStop::Cancel,
            shown_warning: ShownWarning::Unrecorded,
            confirming: false,
            only_when_busy: false,
            error: None,
        }
    }

    /// A confirmation for ending a Rex workspace, named by `label` as Rex
    /// lists it and warned by `rex_agents` when agents are busy there.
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
        rex_agents: Option<String>,
    ) -> Self {
        Self {
            rex_agents,
            label,
            target: CloseTarget::RexSession { target, session_id },
            ends_panes: None,
            focused: CloseStop::Cancel,
            shown_warning: ShownWarning::Unrecorded,
            confirming: false,
            only_when_busy: false,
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

    /// The stop the dialog's keyboard holds. Cancel is the default on every
    /// confirmation.
    #[cfg(test)]
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-21: the Rex end action exists only where Rex connects"
        )
    )]
    pub(super) fn focused(&self) -> CloseStop {
        self.focused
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
        match CloseConfirmation::capture_core_tab(id, cx) {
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
        mut close: CloseConfirmation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        close.shown_warning = ShownWarning::AtOpen(self.close_warning(&close, cx));
        let immediate = !self.close_asks(&close, cx);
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

    /// Whether the open dialog offers to ask only when busy: only for a pane,
    /// and only while every pane close asks. Under any other choice there is
    /// nothing to save.
    fn offers_only_when_busy(&self) -> bool {
        self.config.confirm_close_pane == ClosePrompt::Always
            && self
                .menu
                .close
                .as_ref()
                .is_some_and(CloseConfirmation::closes_pane)
    }

    /// Sends the close, returning the preference its checkbox asks to
    /// persist once the close actually went out. A refusal persists nothing,
    /// and neither does a Core pane whose terminal no Core was told to end:
    /// the next close still asks before anything is stirred up.
    pub(super) fn send_close(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Preference> {
        let (target, only_when_busy) = self
            .menu
            .close
            .as_ref()
            .map(|close| (close.target.clone(), close.only_when_busy))?;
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
                (sent && only_when_busy)
                    .then_some(Preference::ConfirmClosePane(ClosePrompt::WhenBusy))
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
            // Tab and the arrows walk the dialog's stops in order: Cancel, the
            // checkbox while the dialog offers it, and the destructive button.
            // Shift-Tab and Left walk back.
            "tab" => self.step_close_focus(event.keystroke.modifiers.shift, cx),
            "left" => self.step_close_focus(true, cx),
            "right" => self.step_close_focus(false, cx),
            // Space ticks the "do not ask again" box while the keyboard
            // holds that stop, and does nothing from the buttons.
            "space" => {
                if self
                    .menu
                    .close
                    .as_ref()
                    .is_some_and(|close| close.focused == CloseStop::OnlyWhenBusy)
                {
                    self.toggle_only_when_busy(cx);
                }
            }
            // Cancel is the default, so Enter confirms only from the
            // destructive button and cancels from any other stop.
            "enter" => {
                if self
                    .menu
                    .close
                    .as_ref()
                    .is_some_and(|close| close.focused == CloseStop::Confirm)
                {
                    self.confirm_close(window, cx);
                } else {
                    self.dismiss_menu(window, cx);
                }
            }
            _ => {}
        }
    }

    /// The stops the close dialog's keyboard walks, in order: Cancel first,
    /// the "do not ask again" checkbox while the dialog offers it, and the
    /// destructive button last.
    fn close_stops(&self) -> Vec<CloseStop> {
        let mut stops = vec![CloseStop::Cancel];
        if self.offers_only_when_busy() {
            stops.push(CloseStop::OnlyWhenBusy);
        }
        stops.push(CloseStop::Confirm);
        stops
    }

    /// Moves the close dialog's keyboard one stop round, wrapping at both
    /// ends.
    fn step_close_focus(&mut self, back: bool, cx: &mut Context<Self>) {
        let stops = self.close_stops();
        let Some(close) = &mut self.menu.close else {
            return;
        };
        let at = stops
            .iter()
            .position(|stop| *stop == close.focused)
            .unwrap_or(0);
        let count = stops.len();
        close.focused = stops[if back {
            (at + count - 1) % count
        } else {
            (at + 1) % count
        }];
        cx.notify();
    }

    fn toggle_only_when_busy(&mut self, cx: &mut Context<Self>) {
        if !self.offers_only_when_busy() {
            return;
        }
        if let Some(close) = &mut self.menu.close {
            close.only_when_busy = !close.only_when_busy;
            cx.notify();
        }
    }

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
            .when_some(self.close_warning(close, cx), |panel, warning| {
                let live = close.shown_warning.live(&warning);
                panel.child(
                    div()
                        .id("close-interrupts")
                        .debug_selector(|| "close-interrupts".into())
                        .role(Role::Status)
                        .aria_label(warning.clone())
                        .text_color(crate::menu::danger(theme))
                        .child(warning.clone())
                        // AccessKit reads the value for a live announcement,
                        // and only speaks it while the line is live.
                        .a11y_synthetic_children(move |builder| {
                            let node = builder.parent_node();
                            node.set_value(warning);
                            node.set_live(live);
                        }),
                )
            })
            .child(div().text_color(rgb(theme.subtext())).child(note))
            .when_some(close.error.clone(), |panel, error| {
                panel.child(div().bg(rgb(theme.active)).p(px(8.)).child(error))
            })
            .when(self.offers_only_when_busy(), |panel| {
                let only_when_busy = fl!("close-modal-only-when-busy");
                panel.child(self.close_only_when_busy_stop(
                    only_when_busy,
                    close.only_when_busy,
                    close.focused == CloseStop::OnlyWhenBusy,
                    cx,
                ))
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(self.close_cancel_stop(close.focused == CloseStop::Cancel, cx))
                    .child(self.close_confirm_stop(
                        confirm,
                        close.focused == CloseStop::Confirm,
                        cx,
                    )),
            )
    }

    /// The Cancel button of the close dialog: the default stop, so Enter on it
    /// closes nothing. While the dialog's keyboard holds it, it draws the
    /// chrome's focus ring. It claims no active descendant: on open the
    /// dialog's own node holds focus, so a screen reader reads the dialog's
    /// name and its warning description before it hears any button.
    fn close_cancel_stop(&self, focused: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = &self.theme;
        let ring = stop_ring(theme, focused);
        div()
            .id("close-cancel")
            .debug_selector(|| "close-cancel".into())
            .role(Role::Button)
            .aria_label(fl!("close-modal-cancel"))
            .px(px(12.))
            .py(px(6.))
            .rounded(px(crate::config::corners::CONTROL))
            .border_1()
            .border_color(rgb(theme.active))
            .when(!ring.is_empty(), |stop| stop.shadow(ring))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(theme.active)))
            .child(fl!("close-modal-cancel"))
            .on_click(cx.listener(|this, _, window, cx| this.dismiss_menu(window, cx)))
    }

    /// The destructive button of the close dialog, drawn with the focus ring
    /// while the dialog's keyboard holds it.
    fn close_confirm_stop(
        &self,
        confirm: String,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let theme = &self.theme;
        let ring = stop_ring(theme, focused);
        div()
            .id("close-confirm")
            .debug_selector(|| "close-confirm".into())
            .role(Role::Button)
            .aria_label(confirm.clone())
            .when(focused, |stop| stop.aria_active_descendant())
            .px(px(12.))
            .py(px(6.))
            .rounded(px(crate::config::corners::CONTROL))
            .border_1()
            .border_color(rgb(theme.active))
            .when(!ring.is_empty(), |stop| stop.shadow(ring))
            .bg(rgb(theme.active))
            .text_color(crate::menu::danger(theme))
            .cursor_pointer()
            .child(confirm)
            .on_click(cx.listener(|this, _, window, cx| this.confirm_close(window, cx)))
    }

    /// The "do not ask again" checkbox of a pane close: a stop of the dialog's
    /// keyboard, ringed while it holds it.
    fn close_only_when_busy_stop(
        &self,
        label: String,
        checked: bool,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let theme = &self.theme;
        let ring = stop_ring(theme, focused);
        checkbox_row(
            theme,
            div()
                .id("close-only-when-busy")
                .debug_selector(|| "close-only-when-busy".into()),
            label.clone(),
            checked,
            self.config.ui.size + 2.,
            Role::CheckBox,
        )
        .when(focused, |row| row.aria_active_descendant())
        .text_color(rgb(theme.muted))
        .px(px(6.))
        .py(px(4.))
        .rounded(px(crate::config::corners::CONTROL))
        .when(!ring.is_empty(), |row| row.shadow(ring))
        .child(div().flex_1().min_w_0().child(label))
        .on_click(cx.listener(|this, _, _, cx| this.toggle_only_when_busy(cx)))
    }
}

#[cfg(test)]
mod tests;
