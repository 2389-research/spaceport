//! The right-click menus of herdr-core (Herdr 2) tabs and panes. Herdr's own
//! menus act through its daemon; these act on a tab of this app's store and
//! the panes its tree holds, in the rows and order Herdr offers where the
//! action exists: a new tab, renaming, splitting, zooming, mirroring, and
//! closing. A mirror only watches, so it offers Close alone.
//!
//! A tab's name is this app's, saved with its tab, because a tab exists only
//! here. A pane's name is a label on its herdr-core terminal, under
//! [`NAME_LABEL`], so every window of that core reads one name and the name
//! outlives this app's tab store.

use super::{
    Purpose, layout,
    workspace_ui::movement::{MovePlace, Movement},
};
use crate::{
    SpaceportWindow,
    browser::{Location, Store, TabId},
    i18n::{Localize, fl},
    menu::{Page, labels},
    search_input::SearchInput,
    window::Flash,
};
use gpui::{prelude::*, *};
use spaceport_backend::{Spawn, TerminalId, TerminalInfo};
use spaceport_menu::{form, rows::Row};
use spaceport_panes::Axis;
use std::collections::BTreeMap;

/// The most characters a name the user gives keeps.
pub(super) const MAX_NAME_CHARS: usize = 128;

/// The label a renamed pane's name is kept under on its herdr-core terminal.
/// Absent, or empty, the pane shows what its program titles it.
pub(crate) const NAME_LABEL: &str = "spaceport.name";

/// The most rows the move page lists, so one crowded group cannot push the
/// rows of another off the page.
const MAX_MOVE_ROWS: usize = 50;

/// What a herdr-core menu acts on: a tab of this app's store, or one pane of
/// its tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Tab(TabId),
    Pane { tab: TabId, terminal: TerminalId },
}

impl Target {
    /// The tab the menu's rows read and act on.
    pub(crate) fn tab(&self) -> TabId {
        match self {
            Self::Tab(tab) | Self::Pane { tab, .. } => *tab,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    NewTab,
    Rename,
    SplitRight,
    SplitDown,
    Zoom,
    Unzoom,
    /// Opens a watch-only view of the pane in a tab of its own.
    Mirror,
    /// Moves the pane to another herdr-core tab, of its group or another.
    MoveToTab,
    /// Opens the pane menu's process page over this pane's terminal.
    Processes,
    Close,
}

/// The state one herdr-core menu keeps while it is open.
pub(crate) struct CoreMenu {
    pub(super) target: Target,
    pub(super) selected: Option<usize>,
    /// The name being typed on the rename form.
    pub(super) input: Option<Entity<SearchInput>>,
    /// What held the keyboard as the menu opened, given back as it closes: a
    /// chat's composer over the pane still takes the keys back.
    pub(super) return_focus: Option<FocusHandle>,
    /// Whether `return_focus` was a pane's of this window, which may have
    /// ended while the menu was open.
    pub(super) from_pane: bool,
}

/// `name` as a tab or pane keeps it: one safe, bounded line, or none when
/// what is left is blank, which gives the program's title back.
pub(crate) fn clean_name(name: &str) -> Option<String> {
    let name: String = spaceport_client::text::safe_text(name, MAX_NAME_CHARS * 4)
        .chars()
        .take(MAX_NAME_CHARS)
        .collect();
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

impl SpaceportWindow {
    /// The rows the menu offers, in Herdr's order. A mirror only watches, so
    /// it offers Close alone, and a lone pane has nothing to zoom.
    pub(crate) fn core_menu_actions(&self, target: &Target, cx: &App) -> Vec<Action> {
        let tab = target.tab();
        let Some((panes, observe)) = layout(tab, cx) else {
            return Vec::new();
        };
        match target {
            Target::Tab(_) => vec![Action::NewTab, Action::Rename, Action::Close],
            Target::Pane { terminal, .. } if observe => vec![Action::Close],
            Target::Pane { terminal, .. } => {
                let mut actions = vec![Action::Rename, Action::SplitRight, Action::SplitDown];
                if panes.len() > 1 {
                    let zoomed = self
                        .core_terminals
                        .tabs
                        .get(&tab)
                        .is_some_and(|shown| shown.zoomed.as_ref() == Some(terminal));
                    actions.push(match zoomed {
                        true => Action::Unzoom,
                        false => Action::Zoom,
                    });
                }
                // A move needs a tab left behind it — the last pane stays
                // until its tab closes — and another tab, of this group or
                // another one, to take it.
                if panes.len() > 1 && !self.core_move_rows(tab, terminal, cx).is_empty() {
                    actions.push(Action::MoveToTab);
                }
                // A pane whose program the core reported a pid for can be
                // listed; one it did not has ended, and has no tree to show.
                if self
                    .core_terminal_info(terminal)
                    .is_some_and(|info| info.pid.is_some())
                {
                    actions.push(Action::Processes);
                }
                actions.extend([Action::Mirror, Action::Close]);
                actions
            }
        }
    }

    /// Opens the menu of `target` at `anchor`, as a right-click on a
    /// herdr-core tab or pane does.
    pub(crate) fn open_core_menu(
        &mut self,
        target: Target,
        anchor: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((panes, _)) = layout(target.tab(), cx) else {
            return;
        };
        // Another window may have closed the pane since the menu was asked for.
        if let Target::Pane { terminal, .. } = &target
            && !panes.contains(terminal)
        {
            return;
        }
        // Read before the menu takes the keyboard.
        let return_focus = window.focused(cx);
        let from_pane = return_focus
            .as_ref()
            .is_some_and(|focus| self.core_pane_focus(focus, cx));
        if !self.open_menu(window, cx) {
            return;
        }
        self.menu.anchor = anchor;
        self.menu.page = Some(Page::CoreMenu);
        self.menu.core = Some(CoreMenu {
            target,
            selected: None,
            input: None,
            return_focus,
            from_pane,
        });
    }

    /// Whether `focus` is a herdr-core pane's this window still shows.
    fn core_pane_focus(&self, focus: &FocusHandle, cx: &App) -> bool {
        self.core_terminals
            .views
            .values()
            .any(|view| view.read(cx).focus_handle() == focus)
    }

    /// Where the keyboard goes back to as a herdr-core menu closes: what held
    /// it as the menu opened, else the pane in use of the menu's tab, rather
    /// than the window, whose keys no pane would take.
    pub(crate) fn core_menu_return_focus(&self, cx: &App) -> Option<FocusHandle> {
        let menu = self.menu.core.as_ref()?;
        if let Some(focus) = &menu.return_focus
            && (!menu.from_pane || self.core_pane_focus(focus, cx))
        {
            return Some(focus.clone());
        }
        let shown = self.core_terminals.tabs.get(&menu.target.tab())?;
        let view = self
            .core_terminals
            .views
            .get(&(menu.target.tab(), shown.active.clone()))?;
        Some(view.read(cx).focus_handle().clone())
    }

    /// A close dialog can outlive its pane or just its view. Check the tab's
    /// current layout too: a removed pane's view can linger until the next tick.
    /// Confirming removes the pane, so the terminal takes the keys back and the
    /// removal moves them on to what it leaves. Cancelling only closes the
    /// dialog, so a chat drawn over the pane keeps them.
    pub(crate) fn core_close_return_focus(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        let close = self.menu.close.as_ref()?;
        let (tab, terminal) = close.core_pane()?;
        let (active, panes) = self.core_terminals.driven(tab, cx)?;
        if panes.contains(terminal) {
            if !close.confirming()
                && let Some(focus) = self.core_chat_focus(tab, terminal, window, cx)
            {
                return Some(focus);
            }
            if let Some(focus) = self.core_terminals.pane_focus(tab, terminal, cx) {
                return Some(focus);
            }
        }
        self.core_terminals.pane_focus(tab, active, cx)
    }

    pub(crate) fn activate_core_menu(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.menu.core.as_ref().map(|menu| menu.target.clone()) else {
            return;
        };
        let tab = target.tab();
        if action == Action::Rename {
            self.open_core_rename(target, window, cx);
            return;
        }
        // The process page takes the popup's body, so the menu stays open.
        if action == Action::Processes {
            if let Target::Pane { tab, terminal } = target {
                self.open_core_pane_processes(tab, terminal, cx);
            }
            return;
        }
        // So does the move page: it lists the tabs the pane can move to in
        // place of the menu's rows, and reads the pane it moves from the menu.
        if action == Action::MoveToTab && matches!(target, Target::Pane { .. }) {
            self.open_core_move(cx);
            return;
        }
        self.dismiss_menu(window, cx);
        // A pane whose program ended while the menu was open is no longer the
        // tab's: splitting, zooming, or closing would act on what is left.
        if let Target::Pane { terminal, .. } = &target
            && !layout(tab, cx).is_some_and(|(panes, _)| panes.contains(terminal))
        {
            return;
        }
        match (action, &target) {
            (Action::NewTab, _) => self.new_core_terminal(window, cx),
            (Action::Close, Target::Tab(_)) => self.close_tab(tab, window, cx),
            (Action::Close, Target::Pane { terminal, .. }) => {
                // A pane closes the way the shortcut's close does: a driving
                // pane asks first, and a mirror stops watching. Only a mirror's
                // last pane leaves the tab to close, which it does here.
                if !self.core_close_command(tab, terminal, window, cx) {
                    self.close_core_pane(tab, terminal, window, cx);
                }
            }
            (Action::SplitRight | Action::SplitDown, Target::Pane { terminal, .. }) => {
                let axis = match action {
                    Action::SplitRight => Axis::Row,
                    _ => Axis::Column,
                };
                let purpose = Purpose::Split {
                    tab,
                    at: terminal.clone(),
                    axis,
                };
                if let Err(error) = self.start_core_program(purpose, Spawn::default(), cx) {
                    self.show_flash(Flash::warning(error.localize()), cx);
                }
            }
            (Action::Zoom | Action::Unzoom, Target::Pane { terminal, .. }) => {
                if let Some(shown) = self.core_terminals.tabs.get_mut(&tab) {
                    shown.active = terminal.clone();
                    shown.set_zoom((action == Action::Zoom).then(|| terminal.clone()));
                }
                self.focus_core_terminal(tab, window, cx);
                cx.notify();
            }
            (Action::Mirror, Target::Pane { terminal, .. }) => {
                self.mirror_core_pane(tab, terminal.clone(), window, cx);
            }
            _ => {}
        }
    }

    /// What the core last reported about `terminal`, while this window knows
    /// it.
    pub(crate) fn core_terminal_info(&self, terminal: &TerminalId) -> Option<&TerminalInfo> {
        self.core_terminals.infos.get(terminal)
    }

    /// Whether `terminal` is still one of `tab`'s panes, so a page opened over
    /// it still names the pane it did.
    pub(crate) fn core_pane_shown(&self, tab: TabId, terminal: &TerminalId, cx: &App) -> bool {
        self.menu_target_current()
            && layout(tab, cx).is_some_and(|(panes, _)| panes.contains(terminal))
    }

    /// The move page's rows: where the menu's pane can go, by the tab each row
    /// moves it to and the label it prints. The pane's own group's tabs come
    /// first, in the order their strip holds them; the tabs of other groups of
    /// the same scope follow in the store's order, each named by its group so
    /// two tabs of one title stay apart. A mirror only watches, so a pane moved
    /// into one would never be typed into: only a tab that drives its panes
    /// takes one. A cross-group tab is a row only while a fresh document holds
    /// its group, that group does not already count the pane, and the pane's
    /// own group does — otherwise there is nothing to move and the sidebar's
    /// `+` is the right row.
    pub(super) fn core_move_rows(
        &self,
        tab: TabId,
        terminal: &TerminalId,
        cx: &App,
    ) -> Vec<(TabId, String)> {
        let Some(store) = cx.try_global::<Store>() else {
            return Vec::new();
        };
        let Some(held) = store.get(tab) else {
            return Vec::new();
        };
        let own = held.core_group();
        let counted = own
            .as_ref()
            .is_some_and(|key| self.core_group_holds(key, terminal, cx) == Some(true));
        let mut here = Vec::new();
        let mut elsewhere = Vec::new();
        for other in store.tabs() {
            if other.id == tab || other.scope != held.scope {
                continue;
            }
            if !matches!(
                &other.location,
                Some(Location::CoreTerminal { observe: false, .. })
            ) {
                continue;
            }
            let named = crate::browser::drawn_label(other);
            match self.core_move_place(tab, other.id, cx) {
                MovePlace::OwnGroup => here.push((other.id, named)),
                MovePlace::OtherGroup { to, .. }
                    if counted && self.core_group_holds(&to, terminal, cx) == Some(false) =>
                {
                    let Some(group) = self.core_group_workspace(&to, cx) else {
                        continue;
                    };
                    let label = format!(
                        "{}\u{a0}{}\u{a0}{named}",
                        group.label,
                        crate::direction::glyph("\u{203a}")
                    );
                    elsewhere.push((other.id, label));
                }
                _ => {}
            }
        }
        here.into_iter()
            .chain(elsewhere)
            .take(MAX_MOVE_ROWS)
            .collect()
    }

    /// Shows the group's other core tabs in place of the menu's rows, so the
    /// menu's pane can move into one.
    pub(super) fn open_core_move(&mut self, cx: &mut Context<Self>) {
        if let Some(menu) = &mut self.menu.core {
            menu.selected = None;
        }
        self.menu.page = Some(Page::MoveCorePane);
        cx.notify();
    }

    /// Moves the menu's pane into the tab whose row the keyboard selected.
    fn submit_core_move(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = &self.menu.core else {
            return;
        };
        let Some(index) = menu.selected else {
            return;
        };
        let Target::Pane { tab, terminal } = menu.target.clone() else {
            return;
        };
        let Some(to) = self
            .core_move_rows(tab, &terminal, cx)
            .get(index)
            .map(|(to, _)| *to)
        else {
            return;
        };
        self.pick_core_move(to, window, cx);
    }

    /// Moves the menu's pane into `to`, as clicking that tab's row in the move
    /// page does, and closes the menu. A tab of another group moves the
    /// membership in the document first, and the layout follows that write.
    pub(super) fn pick_core_move(
        &mut self,
        to: TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = &self.menu.core else {
            return;
        };
        let Target::Pane { tab, terminal } = menu.target.clone() else {
            return;
        };
        let place = self.core_move_place(tab, to, cx);
        self.dismiss_menu(window, cx);
        match place {
            MovePlace::OwnGroup => {
                if !self.move_core_pane(tab, &terminal, to, window, cx) {
                    self.show_flash(Flash::warning(fl!("core-terminals-move-failed")), cx);
                }
            }
            // A pick the layout cannot make writes nothing: the rows offer no
            // mirror and no tab's last pane, and a tab another window closed is
            // not a place at all.
            MovePlace::OtherGroup { from, to: group }
                if self.core_move_layout_holds(tab, &terminal, to, cx) =>
            {
                let movement = Movement {
                    from: tab,
                    terminal,
                    to,
                };
                self.submit_core_move_to_group(movement, from, group, cx);
            }
            MovePlace::OtherGroup { .. } | MovePlace::Nowhere => {
                self.show_flash(Flash::warning(fl!("core-terminals-move-failed")), cx);
            }
        }
    }

    /// The name the user gave `target`, if any.
    fn core_name(&self, target: &Target, cx: &App) -> Option<String> {
        match target {
            Target::Tab(tab) => cx
                .try_global::<Store>()?
                .get(*tab)?
                .location
                .as_ref()?
                .name()
                .map(str::to_owned),
            Target::Pane { terminal, .. } => self
                .core_terminals
                .infos
                .get(terminal)?
                .labels
                .get(NAME_LABEL)
                .cloned(),
        }
    }

    /// Opens the rename form of `target`, its field holding the name it has.
    fn open_core_rename(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.core_name(&target, cx).unwrap_or_default();
        let is_tab = matches!(target, Target::Tab(_));
        let input = cx.new(SearchInput::new);
        input.update(cx, |input, cx| {
            input.set_appearance(self.config.ui.clone(), self.theme.clone(), cx);
            if is_tab {
                input.set_placeholder_with(|| fl!("tab-menu-rename-placeholder"), cx);
            } else {
                input.set_placeholder_with(|| fl!("pane-menu-rename-placeholder"), cx);
            }
            input.set_text_selected(&current, cx);
            window.focus(&input.focus, cx);
        });
        if let Some(menu) = &mut self.menu.core {
            menu.input = Some(input);
        }
        self.menu.page = Some(Page::RenameCore);
        cx.notify();
    }

    /// Names the menu's tab or pane what was typed, or clears its name. A
    /// pane's name is a label written to its terminal, which answers off this
    /// thread; the menu closes either way and a refusal shows on the window.
    pub(crate) fn submit_core_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = &self.menu.core else {
            return;
        };
        let Some(input) = &menu.input else {
            return;
        };
        if input.read(cx).is_composing() {
            return;
        }
        let name = clean_name(input.read(cx).text());
        let target = menu.target.clone();
        let labels = BTreeMap::from([(NAME_LABEL.to_owned(), name.clone().unwrap_or_default())]);
        self.dismiss_menu(window, cx);
        match target {
            Target::Tab(tab) => {
                Store::update(cx, |store| store.named(tab, name.as_deref()));
            }
            Target::Pane { terminal, .. } => {
                let Some(backend) = self.core_terminals.hub.backend().cloned() else {
                    self.show_flash(
                        Flash::warning(crate::Error::ConnectionNotReady.to_string()),
                        cx,
                    );
                    return;
                };
                // The core answers over a socket: never on this thread.
                let job = cx
                    .background_executor()
                    .spawn(async move { backend.label(&terminal, &labels) });
                cx.spawn_in(window, async move |this, cx| {
                    let failure = job.await.err();
                    let _ = this.update_in(cx, |this, _, cx| {
                        if let Some(error) = failure {
                            this.show_flash(
                                Flash::warning(fl!(
                                    "core-terminals-rename-failed",
                                    reason = error.to_string()
                                )),
                                cx,
                            );
                        }
                    });
                })
                .detach();
            }
        }
    }

    /// Keys on the menu's page: the rows it walks and runs, or the form's
    /// Escape and Enter, which the name field leaves to it.
    pub(crate) fn core_menu_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = &self.menu.core else {
            return;
        };
        let key = event.keystroke.key.as_str();
        let renaming = self.menu.page == Some(Page::RenameCore);
        // The name field takes every key but Escape and Enter, and those too
        // while an input method composes.
        if renaming
            && (menu
                .input
                .as_ref()
                .is_some_and(|input| input.read(cx).is_composing())
                || !matches!(key, "escape" | "enter"))
        {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
        let moving = self.menu.page == Some(Page::MoveCorePane);
        // The move page lists the group's other tabs; the menu lists its rows.
        let actions = if moving {
            Vec::new()
        } else {
            self.core_menu_actions(&menu.target.clone(), cx)
        };
        let rows = if moving {
            match &menu.target {
                Target::Pane { tab, terminal } => self.core_move_rows(*tab, terminal, cx).len(),
                Target::Tab(_) => 0,
            }
        } else {
            actions.len()
        };
        let selected = menu.selected;
        match key {
            "escape" => self.dismiss_menu(window, cx),
            "enter" if renaming => self.submit_core_rename(window, cx),
            "up" | "down" if rows > 0 => {
                let next = match (selected, key) {
                    (None, "up") => rows - 1,
                    (None, _) => 0,
                    (Some(index), "up") => (index + rows - 1) % rows,
                    (Some(index), _) => (index + 1) % rows,
                };
                if let Some(menu) = &mut self.menu.core {
                    menu.selected = Some(next);
                }
                cx.notify();
            }
            "enter" if moving => self.submit_core_move(window, cx),
            "enter" => {
                if let Some(action) = selected.and_then(|index| actions.get(index).copied()) {
                    self.activate_core_menu(action, window, cx);
                }
            }
            _ => {}
        }
    }

    /// The move page: where the pane can go, titled by the heading and each row
    /// showing the name its strip draws — and, for another group's tab, the
    /// group's name before it. A tab closed while the page is open leaves its
    /// row out, so the keyboard never lands on nothing.
    fn render_core_move(&self, body: Div, cx: &mut Context<Self>) -> Div {
        let Some(menu) = &self.menu.core else {
            return body;
        };
        let Target::Pane { tab, terminal } = &menu.target else {
            return body;
        };
        let targets = self.core_move_rows(*tab, terminal, cx);
        let rows: Vec<Row> = targets
            .iter()
            .enumerate()
            .map(|(index, (_, label))| Row {
                label: label.clone(),
                selector: format!("core-move-{index}"),
                label_selector: Some(format!("core-move-label-{index}")),
                ..Row::default()
            })
            .collect();
        let tabs: Vec<TabId> = targets.into_iter().map(|(tab, _)| tab).collect();
        body.child(
            div()
                .flex_none()
                .px(px(8.))
                .py(px(4.))
                .text_color(rgb(self.theme.muted))
                .child(fl!("pane-menu-move-heading")),
        )
        .children(spaceport_menu::rows::list(
            &crate::menu::chrome::text(&self.config.ui),
            &self.theme,
            &rows,
            menu.selected,
            |index, row| {
                let to = tabs[index];
                row.on_hover(cx.listener(move |this, hovered, _, cx| {
                    if *hovered && let Some(menu) = &mut this.menu.core {
                        menu.selected = Some(index);
                        cx.notify();
                    }
                }))
                .on_click(
                    cx.listener(move |this, _, window, cx| this.pick_core_move(to, window, cx)),
                )
            },
        ))
    }

    /// The menu's page: its rows, or the form naming its tab or pane.
    pub(crate) fn render_core_menu(&self, cx: &mut Context<Self>) -> Div {
        let Some(menu) = &self.menu.core else {
            return div();
        };
        let body = div().flex().flex_col();
        if self.menu.page == Some(Page::RenameCore) {
            let title = match menu.target {
                Target::Tab(_) => fl!("tab-menu-rename-title"),
                Target::Pane { .. } => fl!("pane-menu-rename-title"),
            };
            let rename = form::Rename {
                buttons: form::Buttons {
                    cancel: fl!("pane-menu-cancel"),
                    submit: fl!("pane-menu-rename-submit"),
                },
                error: None,
                hint: None,
                selector: "core",
                title,
            };
            let draft = menu.input.clone().map(|input| input.into_any_element());
            return form::rename(
                body,
                &rename,
                &self.theme,
                draft,
                |button, element| match button {
                    form::Button::Cancel => element
                        .on_click(cx.listener(|this, _, window, cx| this.dismiss_menu(window, cx))),
                    form::Button::Submit => element.on_click(
                        cx.listener(|this, _, window, cx| this.submit_core_rename(window, cx)),
                    ),
                },
            );
        }
        if self.menu.page == Some(Page::MoveCorePane) {
            return self.render_core_move(body, cx);
        }
        let actions = self.core_menu_actions(&menu.target, cx);
        let rows: Vec<Row> = actions
            .iter()
            .enumerate()
            .map(|(index, action)| Row {
                label: labels::core_action(*action, &menu.target),
                selector: format!("core-menu-{index}"),
                label_selector: Some(format!("core-menu-label-{index}")),
                ..Row::default()
            })
            .collect();
        body.children(spaceport_menu::rows::list(
            &crate::menu::chrome::text(&self.config.ui),
            &self.theme,
            &rows,
            menu.selected,
            |index, row| {
                let action = actions[index];
                row.on_hover(cx.listener(move |this, hovered, _, cx| {
                    if *hovered && let Some(menu) = &mut this.menu.core {
                        menu.selected = Some(index);
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.activate_core_menu(action, window, cx)
                }))
            },
        ))
    }
}
