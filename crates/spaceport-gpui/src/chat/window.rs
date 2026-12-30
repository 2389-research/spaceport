// ABOUTME: Connects window input and focus to the selected chat pane.
// ABOUTME: Polls bounded chat work and presents command failures.
//! The window's side of chat panes: attaching to the panes its daemon
//! reports, moving the keyboard between a chat's composer and the terminal
//! as Herdr's focus moves, and sending what the user asks.

mod composer;
mod questions;
mod recall;

use super::{
    Source,
    chats::{self, ChatInput, ChatPane, Connect},
    discovery,
    draft_store::Store,
    visual::{DiagramStyle, Output, VisualId},
};
use crate::{
    SpaceportWindow, i18n::fl, multiline_input::MultilineInput, search_input::SearchInput,
};
use gpui::{prelude::*, *};
use spaceport_chat_core::status::Primary;
use spaceport_chat_protocol::{Attachment, Command, CommandId, MAX_PROMPT_SIZE, Status, assist};
use std::time::Instant;

impl SpaceportWindow {
    /// Runs every tick: attaches to the selected daemon's chat panes when it
    /// is local, applies what their programs sent, and keeps each composer
    /// styled and holding the keyboard while its pane is focused.
    pub(crate) fn poll_chats(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let program = self.chats.program.clone();
        self.poll_chats_with(
            &mut |target, since| chats::connect(target, &program, since),
            window,
            cx,
        );
    }

    /// The one status `chat` shows: what needs the user, then this client's
    /// stop, then the turn, then how the program settled. Every surface draws
    /// this rather than reading the transcript's status itself, so a turn
    /// waiting on a decision is never shown working.
    ///
    /// An observed agent's own question or approval stays in its terminal, and
    /// so does the answer: the daemon's blocked report is the attention there,
    /// never the mirrored transcript, which cannot carry it.
    pub(crate) fn chat_primary(&self, chat: &ChatPane) -> Primary {
        let blocked = matches!(chat.target.source, Source::Observed(_))
            && self.live.agent_status(&chat.target.pane_id)
                == Some(spaceport_client::protocol::AgentStatus::Blocked);
        Primary::of(chat.session.transcript(), blocked, chat.session.stopping())
    }

    /// [`Self::poll_chats`], connecting through `connect`.
    #[allow(
        clippy::too_many_lines,
        reason = "2026-12-15: 135 lines; one pass over every chat's connections, drafts, and focus"
    )]
    pub(super) fn poll_chats_with(
        &mut self,
        connect: &mut Connect<'_>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A window opened during the final write must not get a new composer.
        if Store::of(cx).is_some_and(Store::is_quitting) {
            return;
        }
        // Off, every chat is let go and its pane shows its terminal again.
        let enabled = self.config.features.acp_chats;
        let route = self
            .endpoints
            .get(self.selected_endpoint)
            .filter(|_| enabled)
            .and_then(|endpoint| discovery::route(&endpoint.connection.target, &self.live));
        let now = Instant::now();
        let scope = self
            .endpoints
            .get(self.selected_endpoint)
            .filter(|_| self.config.chat.render_existing && route.is_some())
            .and_then(|endpoint| {
                self.live
                    .snapshot
                    .as_ref()
                    .map(|snapshot| super::existing::Scope {
                        target: endpoint.connection.target.clone(),
                        boot: snapshot.boot_id.clone(),
                        selection: self.selection_epoch,
                        connection: endpoint.generation,
                    })
            });
        let agents = self
            .live
            .snapshot
            .as_deref()
            .map(super::existing::candidates)
            .unwrap_or_default();
        let candidates: Vec<_> = agents.iter().map(|agent| agent.pane_id.clone()).collect();
        // A new conversation usually moves its pane's reported state, so the
        // daemon's change counters bring the next discovery probe forward.
        let activity = {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            for agent in &agents {
                (&agent.pane_id, &agent.agent, agent.state_change_seq).hash(&mut hasher);
            }
            hasher.finish()
        };
        let discovered = self.chats.existing.poll(scope, &candidates, activity, now);
        if discovered && let Some(error) = self.chats.existing.error() {
            tracing::debug!(%error, "Existing agent discovery unavailable");
        }
        let targets = self
            .live
            .snapshot
            .as_deref()
            .map(|snapshot| {
                discovery::with_existing(
                    discovery::targets(snapshot, route.as_ref()),
                    snapshot,
                    route.as_ref(),
                    self.chats.existing.bindings(),
                )
            })
            .unwrap_or_default();
        let core = enabled.then(|| self.core_chat_targets(cx));
        let targets = super::core_pane::with_core(targets, core.unwrap_or_default());
        if enabled {
            self.locate_chat_program(cx);
            self.probe_chat_agents(cx);
        }
        self.poll_chat_start(cx);
        let searching = self
            .chats
            .panes()
            .find(|pane| pane.menu_search_focused(window, cx))
            .map(|pane| pane.target.pane_id.clone());
        let mut changed = self.chats.reconcile(targets, now, connect) || discovered;
        // A layout saved from Settings or the command line arrives here.
        changed |= self.chats.relayout(self.config.chat.layout);
        changed |= self.chats.rewidth(self.config.chat.max_width);
        changed |= self.chats.relocale(crate::i18n::shown_locale());
        changed |= self.chats.poll(now);
        changed |= self.poll_chat_searches();
        changed |= self.sync_chat_queue_focus(window, cx);
        // A connection that ended closed its pane's menu, and the search
        // field that held the keyboard went with it. A chat still drawn
        // takes it in its input; otherwise what the pane shows instead does:
        // the terminal, or the original editor of an observed agent.
        let closed = searching
            .and_then(|pane_id| self.chats.pane(&pane_id))
            .filter(|pane| pane.menu_search().is_none())
            .map(|pane| {
                let input = pane.available().then(|| pane.input_focus(cx));
                (pane.target.surface.clone(), input.flatten())
            });
        if let Some((surface, input)) = closed {
            self.restore_chat_input(surface, input, window, cx);
        }
        // Observed panes, whether a discovered agent or a `[chat.mirrors]`
        // entry, take their status from the daemon; live chats ignore it.
        for pane in self.chats.panes_mut() {
            use spaceport_client::protocol::AgentStatus;
            let status = match self.live.agent_status(&pane.target.pane_id) {
                Some(AgentStatus::Idle | AgentStatus::Done) => Status::Idle,
                Some(AgentStatus::Working | AgentStatus::Blocked) => Status::Working,
                _ => Status::Starting,
            };
            changed |= pane.session.set_observed_status(status);
        }
        self.prepare_chat_visuals(window, cx);
        let now_ms = super::now_ms();
        changed |= self.restore_chat_drafts(cx, now_ms);
        changed |= self.sync_chat_composers(cx);
        self.save_chat_drafts_at(cx, now_ms);
        // A running turn's timer moves once a second.
        let second = now_ms / 1000;
        if self
            .chats
            .panes()
            .any(|pane| pane.session.transcript().turn.is_some())
            && self.chats.ticked != second
        {
            self.chats.ticked = second;
            changed = true;
        }
        self.follow_chat_focus(window, cx);
        self.follow_core_chat_focus(window, cx);
        // The views are drawn with the terminal, so a surface redraw shows
        // them without rebuilding the cached sidebar.
        if changed {
            self.redraw_terminal(cx);
        }
    }

    /// Starts the pictures and diagrams each chat waits for on the
    /// background executor, and drops the textures no entry draws any more.
    pub(super) fn prepare_chat_visuals(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for texture in self.chats.take_released() {
            cx.drop_image(texture, Some(window));
        }
        let font = self.chat_font();
        let style = DiagramStyle::of(&self.theme, &font);
        let renderer = cx.svg_renderer();
        let mut restore = None;
        for pane in self.chats.panes_mut() {
            if let Some(viewer) = pane.release_missing_viewer() {
                if viewer.focus().is_focused(window) {
                    restore = Some((pane.target.surface.clone(), pane.input_focus(cx)));
                }
                cx.notify();
            }
            for texture in pane.prepared.visuals.take_released() {
                cx.drop_image(texture, Some(window));
            }
            for job in pane.prepared.visuals.jobs(&style, &renderer) {
                let pane_id = pane.target.pane_id.clone();
                let task = cx.background_spawn(async move { job.run() });
                cx.spawn(async move |this, cx| {
                    let (id, ticket, drawn) = task.await;
                    let _ = this.update(cx, |this, cx| {
                        this.finish_chat_visual(&pane_id, id, ticket, drawn, cx);
                    });
                })
                .detach();
            }
        }
        if let Some((surface, input)) = restore {
            self.restore_chat_input(surface, input, window, cx);
        }
    }

    pub(super) fn restore_chat_input(
        &mut self,
        surface: super::Surface,
        input: Option<FocusHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match (surface, input) {
            (_, Some(input)) => window.focus(&input, cx),
            (super::Surface::Herdr, None) => window.focus(&self.focus, cx),
            (super::Surface::Core(terminal), None) => {
                if let Some(tab) = self.core_terminals.tab_of(&terminal, cx) {
                    self.focus_core_terminal(tab, window, cx);
                }
            }
        }
    }

    fn finish_chat_visual(
        &mut self,
        pane_id: &str,
        id: VisualId,
        ticket: u64,
        drawn: super::visual::Result<Output>,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        if !pane.prepared.visuals.finish(id, ticket, drawn) {
            return;
        }
        // The row's height changed with what it now draws.
        let entries: Vec<_> = pane.prepared.drawing(id).collect();
        for entry in entries {
            pane.remeasure(entry);
        }
        self.redraw_terminal(cx);
    }

    /// The keyboard destination of the visible, Herdr-focused chat. A mirror
    /// uses an inert focus target so its hidden terminal cannot receive input.
    fn focused_chat_handle(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        let surface = self.live.surface.as_deref()?;
        if surface.popup.is_some() || !self.live.surface_ready() {
            return None;
        }
        let pane_id = self.live.snapshot.as_ref()?.focused_pane_id.as_deref()?;
        if !self.chats.shown(pane_id) || !surface.panes.iter().any(|p| p.pane_id == pane_id) {
            return None;
        }
        let pane = self.chats.pane(pane_id)?;
        if let Some(focus) = pane.viewer.as_ref().and_then(|viewer| viewer.open_focus()) {
            return Some(focus.clone());
        }
        if pane.reading(window) {
            return pane.text_focus.clone();
        }
        pane.input_focus(cx)
    }

    /// Gives every waiting queued prompt the keyboard handles of its row and
    /// its Copy control, and drops the handles of prompts that left. A control
    /// whose prompt leaves hands the keyboard back to the chat's own input.
    fn sync_chat_queue_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let mut changed = false;
        for pane in self.chats.panes_mut() {
            let queued: Vec<CommandId> = pane
                .session
                .transcript()
                .queued
                .iter()
                .map(|prompt| prompt.id)
                .collect();
            let (synced, lost) = pane.queue.sync(&queued, window, cx);
            changed |= synced;
            if lost && let Some(focus) = pane.input_focus(cx) {
                window.focus(&focus, cx);
                changed = true;
            }
        }
        changed
    }

    /// A visible chat owns the keyboard through its composer or inert mirror
    /// focus. Give it back once Herdr's focus moves on or a popup covers it.
    fn follow_chat_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A question form or a queued prompt's control holding the keyboard
        // keeps it: the next keystroke belongs to the person there.
        if self
            .chats
            .panes()
            .any(|pane| pane.questions_focused(window, cx) || pane.queue.focused(window))
        {
            return;
        }
        let target = self.focused_chat_handle(window, cx);
        // A herdr-core pane's chat keeps the keyboard as its terminal view
        // would; Herdr's focused pane has no say over it.
        //
        // The chat holds the keyboard through its composer, its reader or the
        // field of an open search bar, and the pane it belongs to decides
        // whether Herdr's focus has moved on: a bar still open over the pane
        // Herdr now focuses keeps its field.
        let holding = self
            .chats
            .panes()
            .filter(|pane| pane.target.surface == super::Surface::Herdr)
            .find_map(|pane| {
                let focused = pane.focus_handles(cx).any(|focus| focus.is_focused(window))
                    || pane.search.focused(window, cx);
                focused.then(|| pane.target.pane_id.clone())
            });
        let daemon = self
            .live
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.focused_pane_id.clone());
        // A click or a selection in another chat gives it the keyboard at
        // once and asks Herdr to focus its pane. Until Herdr answers, its
        // focused pane is still the old one: keep the keyboard where the user
        // put it, or Cmd-C would go to the old pane's composer. A chat that
        // ended in the meantime is not on screen, so its keys go back to the
        // window at the next tick as before.
        if let Some(pane_id) = &holding
            && self
                .chats
                .pane(pane_id)
                .is_some_and(|pane| pane.available())
            && self.chat_focus_landing(pane_id)
        {
            return;
        }
        match (holding, target) {
            (Some(holding), target) if daemon.as_deref() != Some(holding.as_str()) => {
                let focus = target.unwrap_or_else(|| self.focus.clone());
                window.focus(&focus, cx);
            }
            (None, Some(target))
                if self.focus.is_focused(window)
                    && self.menu.page.is_none()
                    && !self.copy_mode_active() =>
            {
                window.focus(&target, cx);
            }
            _ => {}
        }
    }

    /// Whether a focus change to `pane_id` is on its way to Herdr and has
    /// not failed: the barrier is sent or acknowledged, or the queue was full
    /// and still holds the same destination to send again.
    fn chat_focus_landing(&self, pane_id: &str) -> bool {
        use crate::state::activation::Fence;
        let focus = match &self.live.activation {
            Fence::Sent { request, .. } | Fence::Acknowledged { request, .. } => {
                request.focus.as_ref()
            }
            Fence::Retry { focus, .. } => focus.as_ref(),
            _ => None,
        };
        matches!(focus, Some(crate::NavigationTarget::Pane(id)) if id.as_str() == pane_id)
    }

    /// Whether a chat owns the keyboard, so its hidden terminal cannot act
    /// on a keystroke bubbling out of the overlay or one of its fields.
    pub(crate) fn chat_focused(&self, window: &Window, cx: &App) -> bool {
        self.chats.panes().any(|pane| {
            pane.focus_handles(cx).any(|focus| focus.is_focused(window))
                || pane.search.focused(window, cx)
                || pane.menu_search_focused(window, cx)
                || pane.widgets.focused(window, cx)
                || pane.questions_focused(window, cx)
                || pane.queue.focused(window)
        })
    }

    /// Browser-style zoom while reading a rich conversation or typing in its
    /// original terminal editor. Other terminal panes keep their Ctrl keys,
    /// so these are fixed aliases beside the commands' keymap shortcuts.
    pub(crate) fn chat_zoom_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        let modifiers = key.modifiers;
        if !crate::controls::CTRL_SHORTCUTS
            || !modifiers.control
            || modifiers.alt
            || modifiers.platform
            || modifiers.function
            || event.prefer_character_input
        {
            return;
        }
        let command = match key.key.as_str() {
            "=" | "+" => crate::controls::Command::IncreaseFontSize,
            "-" if !modifiers.shift => crate::controls::Command::DecreaseFontSize,
            "0" if !modifiers.shift => crate::controls::Command::ResetFontSize,
            _ => return,
        };
        if self.menu.page.is_some()
            || self.copy_mode_active()
            || !(self.focus.is_focused(window) || self.chat_focused(window, cx))
            || self.keymap().pane_key(key).is_some()
        {
            return;
        }
        let Some(pane_id) = self
            .live
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.focused_pane_id.as_deref())
            .filter(|pane_id| self.chats.shown(pane_id))
        else {
            return;
        };
        if !self.live.surface.as_ref().is_some_and(|surface| {
            surface.popup.is_none() && surface.panes.iter().any(|pane| pane.pane_id == pane_id)
        }) {
            return;
        }
        self.command(command, window, cx);
        cx.stop_propagation();
        window.prevent_default();
    }

    /// Enter in a menu's search field picks the first match; Escape
    /// closes the menu.
    fn chat_menu_search_key(
        &mut self,
        pane_id: &str,
        search: &Entity<SearchInput>,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if search.read(cx).is_composing() || event.keystroke.modifiers.modified() {
            return;
        }
        let Some(pane) = self.chats.pane(pane_id) else {
            return;
        };
        let Some(menu) = pane.menu().cloned() else {
            return;
        };
        match event.keystroke.key.as_str() {
            "enter" => {
                let query = search.read(cx).text().to_owned();
                let picked = match &menu {
                    chats::Menu::Setting(id) => pane
                        .session
                        .transcript()
                        .options
                        .iter()
                        .find(|option| &option.id == id),
                    _ => None,
                }
                .and_then(|option| match &option.kind {
                    spaceport_chat_protocol::OptionKind::Select { choices, .. } => {
                        super::view::matching(choices, &query)
                            .next()
                            .map(|(_, choice)| Command::SetOption {
                                id: option.id.clone(),
                                value: spaceport_chat_protocol::OptionValue::Choice {
                                    id: choice.id.clone(),
                                },
                            })
                    }
                    spaceport_chat_protocol::OptionKind::Toggle { .. } => None,
                });
                self.toggle_chat_menu(pane_id, menu, window, cx);
                if let Some(command) = picked {
                    self.chat_send(pane_id, command, cx);
                }
            }
            "escape" => self.toggle_chat_menu(pane_id, menu, window, cx),
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
    }

    /// Sends `command` to the chat over `pane_id`; a failure shows in the view.
    pub(super) fn chat_send(&mut self, pane_id: &str, command: Command, cx: &mut Context<Self>) {
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        pane.error = pane.send(command).err().map(|error| error.to_string());
        cx.notify();
    }

    /// Enter sends the draft, Shift-Enter starts a new line of it, and
    /// Escape stops a running turn without dropping the draft or the queue.
    pub(super) fn chat_key_down(
        &mut self,
        pane_id: &str,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.chat_search_key(pane_id, event, window, cx) {
            return;
        }
        // While the search field holds the keyboard, printable keys belong to
        // it and the composer or mirror below takes none of them.
        if self
            .chats
            .pane(pane_id)
            .is_some_and(|pane| pane.search.focused(window, cx))
        {
            return;
        }
        if self.chat_reader_key(pane_id, event, window, cx) {
            return;
        }
        // A question form or a queued prompt's control owns the keyboard while
        // one of its controls does.
        if self
            .chats
            .pane(pane_id)
            .is_some_and(|pane| pane.questions_focused(window, cx) || pane.queue.focused(window))
        {
            return;
        }
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        if pane.widgets.focused(window, cx) {
            return;
        }
        match pane.input() {
            ChatInput::Composer => {}
            ChatInput::ReadOnly => {
                cx.stop_propagation();
                window.prevent_default();
                return;
            }
            ChatInput::Terminal => return,
        }
        if let Some(search) = pane
            .menu_search()
            .filter(|_| pane.menu_search_focused(window, cx))
            .cloned()
        {
            self.chat_menu_search_key(pane_id, &search, event, window, cx);
            return;
        }
        let Some(input) = pane.composer.clone() else {
            return;
        };
        if input.read(cx).is_composing() {
            return;
        }
        let modifiers = event.keystroke.modifiers;
        let shift_only =
            modifiers.shift && !modifiers.control && !modifiers.alt && !modifiers.platform;
        match event.keystroke.key.as_str() {
            "enter" if shift_only => {
                input.update(cx, |input, cx| {
                    input.replace_text_in_range(None, "\n", window, cx)
                });
            }
            "enter" if !modifiers.modified() => self.submit_chat_prompt(pane_id, &input, cx),
            "escape"
                if !modifiers.modified() && pane.session.transcript().status == Status::Working =>
            {
                self.chat_send(pane_id, Command::Stop, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
        cx.notify();
    }

    /// Keys the composer would otherwise take: Tab and Up/Down choose a
    /// slash command while some match, and Up/Down recall earlier prompts
    /// from an empty composer.
    pub(super) fn chat_capture_key(
        &mut self,
        pane_id: &str,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A picture shown large takes the keyboard: Escape closes it, and
        // nothing typed reaches the composer hidden behind it.
        if self.chat_viewer_open(pane_id) {
            if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                self.close_chat_viewer(pane_id, window, cx);
            }
            cx.stop_propagation();
            window.prevent_default();
            return;
        }
        if self.chat_search_key(pane_id, event, window, cx) {
            return;
        }
        if self.chat_reader_key(pane_id, event, window, cx) {
            return;
        }
        if self.question_key(pane_id, event, window, cx) {
            return;
        }
        if self.chats.pane(pane_id).is_some_and(|pane| {
            pane.questions_focused(window, cx)
                || pane.queue.focused(window)
                || pane.widgets.focused(window, cx)
                || pane.input() != ChatInput::Composer
        }) {
            return;
        }
        if crate::actions::edit_modifiers(event.keystroke.modifiers)
            && event.keystroke.key == "v"
            && self.chat_paste(pane_id, window, cx)
        {
            cx.stop_propagation();
            window.prevent_default();
            return;
        }
        if event.keystroke.modifiers.modified() {
            return;
        }
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        // The menu's search field takes its own keys.
        if pane.menu_search_focused(window, cx) || pane.search.focused(window, cx) {
            return;
        }
        let Some(input) = pane.composer.clone() else {
            return;
        };
        if input.read(cx).is_composing() {
            return;
        }
        let text = input.read(cx).text().to_owned();
        let found = assist::completions(pane.session.transcript(), &text).len();
        let key = event.keystroke.key.as_str();
        match key {
            "tab" if found > 0 => {
                let Some(name) = assist::completions(pane.session.transcript(), &text)
                    .get(pane.completion)
                    .map(|command| command.name.clone())
                else {
                    return;
                };
                self.complete_chat_command(pane_id, &name, window, cx);
            }
            "up" | "down" if found > 0 => {
                pane.completion = if key == "up" {
                    pane.completion.saturating_sub(1)
                } else {
                    (pane.completion + 1).min(found - 1)
                };
            }
            "up" | "down" if text.is_empty() || pane.history.recalling() => {
                self.recall_chat_prompt(pane_id, &input, key, window, cx);
            }
            _ => {
                // Enter is the send's own: it ends the browse with the files
                // the browse shows alone, never the ones it kept out of sight.
                if key != "up" && key != "down" && key != "enter" {
                    self.take_chat_recall(pane_id, cx);
                }
                return;
            }
        }
        cx.stop_propagation();
        window.prevent_default();
        cx.notify();
    }

    /// Pastes the clipboard's text into the composer when it holds several
    /// lines, which the field takes as several lines. Whether it took
    /// the paste.
    pub(super) fn chat_paste(
        &mut self,
        pane_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // Nothing pastes into the composer hidden behind a picture.
        if self.chat_viewer_open(pane_id) {
            return true;
        }
        if self.chat_reader_focused(pane_id, window) {
            return true;
        }
        // An inert mirror focus still belongs to the chat. Consume Paste so
        // the terminal's action handler cannot paste beneath the overlay.
        if self.chats.pane(pane_id).is_some_and(|pane| {
            pane.input() == ChatInput::ReadOnly
                && pane
                    .input_focus(cx)
                    .is_some_and(|focus| focus.is_focused(window))
        }) {
            return true;
        }
        let Some(input) = self
            .chats
            .pane(pane_id)
            .and_then(|pane| pane.composer.clone())
        else {
            return false;
        };
        if !input.read(cx).focus.is_focused(window) {
            return false;
        }
        let Some(item) = cx.read_from_clipboard() else {
            return false;
        };
        // Files copied in a file manager carry their names as text too; they
        // attach as a drop would instead.
        if let Some(paths) = item.entries().iter().find_map(|entry| match entry {
            ClipboardEntry::ExternalPaths(paths) if !paths.paths().is_empty() => {
                Some(paths.paths().to_vec())
            }
            _ => None,
        }) {
            self.attach_chat_files(pane_id, paths, window, cx);
            return true;
        }
        let Some(text) = item.text() else {
            // A picture alone, such as a copied screenshot, attaches as a file.
            let Some(image) = item.into_entries().find_map(|entry| match entry {
                ClipboardEntry::Image(image) => Some(image),
                _ => None,
            }) else {
                return false;
            };
            self.attach_chat_image(pane_id, image, window, cx);
            return true;
        };
        if !text.contains(['\n', '\r']) {
            return false;
        }
        // Newlines paste as newlines into the multi-line field.
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, &text, window, cx)
        });
        // Pasted words make the prompt a browse showed the person's own.
        self.take_chat_recall(pane_id, cx);
        self.redraw_terminal(cx);
        cx.notify();
        true
    }

    /// Puts `text` in the composer, replacing it; `text` may hold several lines.
    fn set_chat_prompt(
        &mut self,
        input: &Entity<MultilineInput>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        input.update(cx, |input, cx| {
            input.clear(cx);
            input.replace_text_in_range(None, text, window, cx);
        });
        self.redraw_terminal(cx);
        cx.notify();
    }

    /// Replaces the composer's text with `/name `, ready for its input.
    pub(super) fn complete_chat_command(
        &mut self,
        pane_id: &str,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        pane.completion = 0;
        let Some(input) = pane.composer.clone() else {
            return;
        };
        let text = format!("/{name} ");
        input.update(cx, |input, cx| {
            input.clear(cx);
            input.replace_text_in_range(None, &text, window, cx);
        });
        let focus = input.read(cx).focus.clone();
        window.focus(&focus, cx);
        cx.notify();
    }

    /// Adds files to the next prompt of the chat over `pane_id`. A chat on
    /// an SSH host takes copies made there, since this machine's paths name
    /// nothing on that host.
    pub(crate) fn attach_chat_files(
        &mut self,
        pane_id: &str,
        paths: Vec<std::path::PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .chats
            .pane(pane_id)
            .is_some_and(|pane| pane.input() != ChatInput::Composer)
        {
            return;
        }
        // A file added to the prompt a browse shows makes it the person's
        // own, so the browse ends before it joins the files already shown.
        self.take_chat_recall(pane_id, cx);
        let host = match self.chats.pane(pane_id).map(|pane| &pane.target.route) {
            Some(super::Route::Ssh(host)) => host.clone(),
            Some(super::Route::Local) => return self.add_chat_files(pane_id, paths, window, cx),
            None => return,
        };
        self.upload_chat_files(pane_id, host, paths, window, cx);
    }

    /// Takes a file back off the next prompt.
    pub(super) fn detach_chat_file(&mut self, pane_id: &str, index: usize, cx: &mut Context<Self>) {
        // Taking one of the files a browse showed makes its prompt the
        // person's own, as writing in it does.
        self.take_chat_recall(pane_id, cx);
        if let Some(pane) = self.chats.pane_mut(pane_id)
            && index < pane.attachments.len()
        {
            pane.attachments.remove(index);
            self.redraw_terminal(cx);
            cx.notify();
        }
    }

    /// Sends what the composer holds, as Enter does.
    pub(super) fn send_chat_composer(&mut self, pane_id: &str, cx: &mut Context<Self>) {
        let Some(input) = self
            .chats
            .pane(pane_id)
            .and_then(|pane| pane.composer.clone())
        else {
            return;
        };
        self.submit_chat_prompt(pane_id, &input, cx);
        cx.notify();
    }

    fn submit_chat_prompt(
        &mut self,
        pane_id: &str,
        input: &Entity<MultilineInput>,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self.chats.pane_mut(pane_id) else {
            return;
        };
        let text = input.read(cx).text().to_owned();
        if text.trim().is_empty() && pane.attachments.is_empty() && pane.uploading() == 0 {
            return;
        }
        // Files still copying to an SSH host belong to this prompt; sending
        // now would leave them for the next one.
        if pane.uploading() > 0 {
            pane.error = Some(fl!("chat-files-copying"));
            return;
        }
        if text.len() > MAX_PROMPT_SIZE {
            pane.error = Some(fl!("chat-prompt-too-long"));
            return;
        }
        let attachments = pane
            .attachments
            .iter()
            .map(|path| Attachment {
                path: path.to_string_lossy().into_owned(),
            })
            .collect();
        let sent = match pane.send(Command::Prompt {
            text: text.clone(),
            attachments,
        }) {
            Ok(()) => {
                // Only a prompt that reached the link is one this window
                // sent: one it could not send stays in the composer alone. Its
                // step names the exact submit it went out as, so its files are
                // recalled from that submit and no other prompt with the same
                // words.
                let id = pane.outbox.newest(&pane.target);
                pane.history.push(&text, id, pane.session.transcript());
                // A browse ends with the send: the box spends the payload it
                // showed, so it is never recalled twice, and the draft's own
                // files come back to the composer the send clears. What went
                // out is only the files the browse showed.
                Self::end_chat_recall(pane);
                pane.attachments.clear();
                Self::release_parked(pane);
                pane.error = None;
                // The reply to a new prompt lands below what the reader
                // left: the list goes back to its end and follows, and a
                // selection lets go of it.
                pane.selection.clear();
                pane.text_drag = Default::default();
                pane.glide.reset(&pane.list);
                input.update(cx, |input, cx| input.clear(cx));
                true
            }
            Err(error) => {
                pane.error = Some(error.to_string());
                false
            }
        };
        // The box holds the prompt until the program answers, and the send
        // cleared the composer that held it. The file keeps it now, not at the
        // next poll: a launch that ends here would lose the only copy of it.
        if sent {
            self.save_chat_drafts(cx);
        }
    }

    /// Shows the terminal under the chat over `pane_id`, or the chat again;
    /// `false` when the pane has no chat.
    pub(crate) fn set_chat_raw(
        &mut self,
        pane_id: &str,
        raw: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.chats.set_raw(pane_id, raw) {
            return false;
        }
        // A herdr-core pane gives the keyboard to whichever it shows now.
        if let Some(tab) = self.core_chat_tab(pane_id, cx) {
            self.focus_core_terminal(tab, window, cx);
        } else if raw && self.chat_focused(window, cx) {
            window.focus(&self.focus, cx);
        }
        self.follow_chat_focus(window, cx);
        cx.notify();
        true
    }
}
