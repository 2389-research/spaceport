// ABOUTME: Starts and presents ACP chats in Core terminal panes.
// ABOUTME: Preserves runtime labels and reports refused spawn requests.
//! Chats in herdr-core (Herdr 2) panes. herdr-core keeps no pane metadata
//! a program could report its endpoint through, so the window chooses the
//! endpoint itself when it starts `herdr-acp` in a terminal: it passes the
//! id in [`ENDPOINT_ENV`] and labels the terminal with it under [`TOKEN`].
//! herdr-core keeps the label, so this window finds the chat again after a
//! restart, as any other window does.
//!
//! A chat here runs with `HERDR_PANE_ID` set to the empty string, so a Herdr 1
//! pane id inherited from a core started in one cannot mislead the agent.
//!
//! The label is daemon data like Herdr's token: the address is derived from
//! the id in this user's own directory, and only the core on this machine is
//! attached. That core also lists the terminals of the machines it added
//! (`box/t7`); each is keyed by its whole address, so the chat in a machine's
//! terminal is never the one drawn over a local terminal with the same local
//! id. Its program listens on that machine, out of this window's reach, so the
//! pane keeps its terminal.

use super::view::Place;
use super::{MAX_CHATS, Route, Source, Surface, Target};
use crate::{
    SpaceportWindow,
    browser::TabId,
    core_terminals::{CoreTerminalView, Mismatch, Purpose},
};
use spaceport_backend::{Spawn, TerminalId, TerminalInfo};
use spaceport_chat_protocol::{Agent, ENDPOINT_ENV, EndpointId, TOKEN};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};

/// The variable naming the Herdr pane `herdr-acp` reports to.
const PANE_ENV: &str = "HERDR_PANE_ID";

/// The window's key for the chat in `terminal`. Herdr pane ids have no
/// `core:` workspace, and a clash is dropped rather than shared. The whole
/// address is kept, so a terminal a machine runs cannot take a local
/// terminal's key.
pub(crate) fn key(terminal: &TerminalId) -> String {
    format!("core:{terminal}")
}

/// The chats among `terminals`, in their order, one per terminal and at most
/// [`MAX_CHATS`], each keyed and drawn by its whole address: a terminal on
/// another machine this core added (`box/t7`) is a target of its own, never
/// the local terminal with that local id. Its program runs there, so the dial
/// this machine makes finds none and the pane keeps its terminal.
pub(super) fn targets<'a>(terminals: impl IntoIterator<Item = &'a TerminalInfo>) -> Vec<Target> {
    let mut seen = HashSet::new();
    terminals
        .into_iter()
        .filter_map(|info| {
            let endpoint: EndpointId = info.labels.get(TOKEN)?.parse().ok()?;
            Some(Target {
                pane_id: key(&info.id),
                route: Route::Local,
                source: Source::Program(endpoint),
                surface: Surface::Core(info.id.clone()),
            })
        })
        .filter(|target| seen.insert(target.pane_id.clone()))
        .take(MAX_CHATS)
        .collect()
}

/// `herdr` followed by as many of `core` as fit under [`MAX_CHATS`], each
/// whose key no Herdr chat already holds.
pub(super) fn with_core(mut herdr: Vec<Target>, core: Vec<Target>) -> Vec<Target> {
    for target in core {
        if herdr.len() >= MAX_CHATS {
            break;
        }
        if !herdr.iter().any(|known| known.pane_id == target.pane_id) {
            herdr.push(target);
        }
    }
    herdr
}

/// The terminal that runs `program` as a chat with `agent`, listening on
/// `endpoint` and labelled with it, with the `[chat.env]` variables `extra`.
pub(super) fn spawn(
    agent: Agent,
    program: &Path,
    endpoint: &EndpointId,
    extra: &BTreeMap<String, String>,
) -> Spawn {
    let mut env: Vec<(String, String)> = extra
        .iter()
        .filter(|(name, _)| name.as_str() != ENDPOINT_ENV && name.as_str() != PANE_ENV)
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    env.push((ENDPOINT_ENV.to_owned(), endpoint.to_string()));
    // A core started from a Herdr pane passes that pane on; the chat must
    // not report itself there.
    env.push((PANE_ENV.to_owned(), String::new()));
    Spawn {
        argv: vec![program.to_string_lossy().into_owned(), agent.to_string()],
        env,
        labels: BTreeMap::from([(TOKEN.to_owned(), endpoint.to_string())]),
        // herdr-core names are unique handles, so two chats with one agent
        // could not share one; the program titles its pane instead.
        ..Spawn::default()
    }
}

impl SpaceportWindow {
    /// The chats in the panes this window drives, including the stand-in
    /// shell's, which is no tab and so lies outside every tab's panes.
    pub(super) fn core_chat_targets(&self, cx: &gpui::App) -> Vec<Target> {
        targets(self.core_terminals.chat_terminals(cx))
    }

    /// A retained chat must still name the current terminal's complete target after a Core reconnect.
    pub(crate) fn core_chat_matches_terminal(&self, info: &TerminalInfo) -> bool {
        let current = targets([info]).pop();
        self.chats
            .panes()
            .filter(|pane| matches!(&pane.target.surface, Surface::Core(id) if id == &info.id))
            .all(|pane| current.as_ref() == Some(&pane.target))
    }

    /// Splits `tab`'s pane in use with a chat running `agent`, beside it in
    /// its folder.
    pub(crate) fn start_core_chat(
        &mut self,
        agent: Agent,
        tab: TabId,
        cx: &gpui::App,
    ) -> Result<crate::core_terminals::Receipt, super::StartError> {
        if !self.config.features.acp_chats {
            return Err(super::StartError::Disabled);
        }
        if self.chat_agent_missing(agent) {
            return Err(super::StartError::AgentMissing(agent));
        }
        let program = self.chats.program.found()?.to_owned();
        let at = self
            .core_terminals
            .chat_split_at(tab, cx)
            .ok_or(super::StartError::NoWorkspace)?;
        let spawn = spawn(
            agent,
            &program,
            &EndpointId::random(),
            &self.config.chat.env,
        );
        let receipt = self
            .start_core_program(
                Purpose::Split {
                    tab,
                    at,
                    axis: spaceport_panes::Axis::Row,
                },
                spawn,
                cx,
            )
            .map_err(|error| super::StartError::Start(std::sync::Arc::new(error)))?;
        self.chats.last_started = Some(agent);
        Ok(receipt)
    }

    /// `terminal`'s pane in `tab`: its view, with its chat drawn over it when
    /// one is attached, or the button that brings the chat back over a pane
    /// turned to its terminal. A mirror only watches, so it keeps the view.
    pub(crate) fn core_pane_body(
        &self,
        tab: TabId,
        terminal: &TerminalId,
        view: &gpui::Entity<CoreTerminalView>,
        cx: &mut gpui::Context<Self>,
    ) -> gpui::AnyElement {
        use gpui::{IntoElement as _, ParentElement as _, Styled as _, div};
        let pane_id = key(terminal);
        let chat = self
            .core_terminals
            .drives(tab, cx)
            .then(|| self.chats.pane(&pane_id))
            .flatten()
            .filter(|chat| chat.available());
        let Some(chat) = chat else {
            return self.core_pane_element(tab, terminal, view, cx);
        };
        // The cells' last size shapes the chat's rail; it covers the pane.
        let size = view
            .read(cx)
            .bounds()
            .map(|bounds| bounds.size)
            .unwrap_or_default();
        let overlay = if self.chats.raw(&pane_id) {
            self.render_chat_switch(&pane_id, Place::Fill(size), cx)
        } else {
            self.render_chat(chat, Place::Fill(size), cx)
        };
        div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .size_full()
            .child(view.clone())
            .child(overlay)
            .into_any_element()
    }

    /// `view` as its pane draws it, with the menu a right-click opens when
    /// the program in it does not read the mouse itself, as in Herdr.
    fn core_pane_element(
        &self,
        tab: TabId,
        terminal: &TerminalId,
        view: &gpui::Entity<CoreTerminalView>,
        cx: &mut gpui::Context<Self>,
    ) -> gpui::AnyElement {
        use gpui::{MouseButton, div, prelude::*};
        let target = crate::core_terminals::menu::Target::Pane {
            tab,
            terminal: terminal.clone(),
        };
        let reads_mouse = view.read(cx).reads_mouse();
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .size_full()
            .child(view.clone())
            .when(!reads_mouse, |pane| {
                pane.on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        this.open_core_menu(target.clone(), event.position, window, cx);
                        this.menu.opening_right_click =
                            this.menu.page == Some(crate::menu::Page::CoreMenu);
                    }),
                )
            })
            .into_any_element()
    }

    /// The herdr-core tab whose pane the chat keyed `pane_id` is drawn
    /// over, when it is a herdr-core pane's.
    pub(crate) fn core_chat_tab(&self, pane_id: &str, cx: &gpui::App) -> Option<TabId> {
        match &self.chats.pane(pane_id)?.target.surface {
            Surface::Core(terminal) => self.core_terminals.tab_of(terminal, cx),
            Surface::Herdr => None,
        }
    }

    /// What takes the keyboard in `terminal`'s pane of `tab` when its chat
    /// shows: an open viewer, the conversation being read, or the composer.
    /// None in a mirror, which shows no chat.
    pub(crate) fn core_chat_focus(
        &self,
        tab: TabId,
        terminal: &TerminalId,
        window: &gpui::Window,
        cx: &gpui::App,
    ) -> Option<gpui::FocusHandle> {
        let pane_id = key(terminal);
        if !self.core_terminals.drives(tab, cx) || self.chats.raw(&pane_id) {
            return None;
        }
        let pane = self.chats.pane(&pane_id).filter(|pane| pane.available())?;
        if let Some(focus) = pane.viewer.as_ref().and_then(|viewer| viewer.open_focus()) {
            return Some(focus.clone());
        }
        if pane.reading(window) {
            return pane.text_focus.clone();
        }
        pane.input_focus(cx)
    }

    /// Whether `terminal`'s pane of `tab` shows a chat of its own, which
    /// keeps the pane open when its program ends: a chat whose agent exited
    /// starts the agent again with the next prompt, so the pane it is drawn
    /// over is still in use. A mirror shows no chat, and a pane switched back
    /// to its terminal is only a terminal.
    pub(crate) fn core_pane_has_chat(
        &self,
        tab: TabId,
        terminal: &TerminalId,
        cx: &gpui::App,
    ) -> bool {
        let pane_id = key(terminal);
        self.core_terminals.drives(tab, cx)
            && !self.chats.raw(&pane_id)
            && self
                .chats
                .pane(&pane_id)
                .is_some_and(|pane| pane.available())
    }

    /// Moves the keyboard from a herdr-core pane's terminal view to the chat
    /// drawn over it, as when the chat attaches while the pane has focus.
    pub(super) fn follow_core_chat_focus(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let Some((tab, terminal)) = self.core_terminals.focused_pane(window, cx) else {
            return;
        };
        if let Some(focus) = self.core_chat_focus(tab, &terminal, window, cx) {
            window.focus(&focus, cx);
        }
    }

    /// The key of the chat in the herdr-core pane that holds the keyboard,
    /// through its chat or its terminal view, in a tab that drives it.
    pub(crate) fn focused_core_chat_key(
        &self,
        window: &gpui::Window,
        cx: &gpui::App,
    ) -> Option<String> {
        let (tab, terminal) = self
            .focused_core_chat(window, cx)
            .or_else(|| self.core_terminals.focused_pane(window, cx))?;
        let pane_id = key(&terminal);
        (self.core_terminals.drives(tab, cx) && self.chats.pane(&pane_id).is_some())
            .then_some(pane_id)
    }

    /// The herdr-core tab and pane whose chat holds the keyboard.
    pub(crate) fn focused_core_chat(
        &self,
        window: &gpui::Window,
        cx: &gpui::App,
    ) -> Option<(TabId, TerminalId)> {
        self.chats.panes().find_map(|pane| {
            let Surface::Core(terminal) = &pane.target.surface else {
                return None;
            };
            pane.focus_handles(cx)
                .any(|focus| focus.is_focused(window))
                .then(|| Some((self.core_terminals.tab_of(terminal, cx)?, terminal.clone())))
                .flatten()
        })
    }

    /// Makes the pane under the chat keyed `pane_id` the one in use, as a
    /// click on its terminal does: Herdr's focused pane once its frame is
    /// ready for input, or the herdr-core tab's active one, which needs no
    /// Herdr connection.
    pub(super) fn focus_chat_surface(&mut self, pane_id: &str, cx: &mut gpui::Context<Self>) {
        let surface = self
            .chats
            .pane(pane_id)
            .map(|pane| pane.target.surface.clone());
        match surface {
            Some(Surface::Core(terminal)) => {
                if let Some(tab) = self.core_terminals.tab_of(&terminal, cx)
                    && self.core_terminals.set_active(tab, terminal, cx)
                {
                    cx.notify();
                }
            }
            Some(Surface::Herdr) if self.input_ready() => self.focus_clicked_pane(pane_id, cx),
            Some(Surface::Herdr) => {}
            None => {}
        }
    }

    /// The herdr-core tab `group` shows, else the active group, that a new
    /// chat splits rather than opening a Herdr tab.
    pub(crate) fn core_chat_group_tab(
        &self,
        group: Option<crate::browser::GroupId>,
        cx: &gpui::App,
    ) -> Option<TabId> {
        if let Some(key) = self.selected_core_group() {
            match self.core_terminals.hub.backend_for(key.hub_core_id()) {
                Ok(_) => {}
                // A chat splits a group's tab only on that group's live Core.
                Err(Mismatch::Absent | Mismatch::Lost | Mismatch::Other) => return None,
            }
        }
        let group = group.or_else(|| self.active_group())?;
        match self.group_shown(group, cx) {
            crate::browser::Shown::Page(tab) => {
                self.core_terminals.chat_split_at(tab, cx).map(|_| tab)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;
