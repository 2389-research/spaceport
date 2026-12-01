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

use super::{Purpose, layout};
use crate::{
    SpaceportWindow,
    browser::{Store, TabId},
    i18n::{Localize, fl},
    menu::{Page, labels},
    search_input::SearchInput,
};
use gpui::{prelude::*, *};
use spaceport_backend::{Spawn, TerminalId};
use spaceport_menu::{form, rows::Row};
use spaceport_panes::Axis;
use std::collections::BTreeMap;

/// The most characters a name the user gives keeps.
pub(super) const MAX_NAME_CHARS: usize = 128;

/// The label a renamed pane's name is kept under on its herdr-core terminal.
/// Absent, or empty, the pane shows what its program titles it.
pub(super) const NAME_LABEL: &str = "spaceport.name";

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
            (Action::Close, Target::Tab(_)) => self.close_browser_tab(tab, window, cx),
            (Action::Close, Target::Pane { terminal, .. }) => {
                self.close_core_pane(tab, terminal, window, cx);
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
                    self.show_flash(crate::window::Flash::warning(error.localize()), cx);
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

    /// Closes a pane: its terminal ends, unless the tab only mirrors it. The
    /// last pane closes as its tab does.
    fn close_core_pane(
        &mut self,
        tab: TabId,
        terminal: &TerminalId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((panes, mirror)) = layout(tab, cx) else {
            return;
        };
        let last = panes.len() <= 1;
        if last {
            self.close_browser_tab(tab, window, cx);
            return;
        }
        if self.remove_core_pane(tab, terminal, window, cx) && !mirror {
            self.end_core_terminal(terminal.clone());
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
                        crate::window::Flash::warning(fl!("error-connection-not-ready")),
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
                                crate::window::Flash::warning(fl!(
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
        let rows = self.core_menu_actions(&menu.target.clone(), cx);
        let selected = menu.selected;
        match key {
            "escape" => self.dismiss_menu(window, cx),
            "enter" if renaming => self.submit_core_rename(window, cx),
            "up" | "down" if !rows.is_empty() => {
                let count = rows.len();
                let next = match (selected, key) {
                    (None, "up") => count - 1,
                    (None, _) => 0,
                    (Some(index), "up") => (index + count - 1) % count,
                    (Some(index), _) => (index + 1) % count,
                };
                if let Some(menu) = &mut self.menu.core {
                    menu.selected = Some(next);
                }
                cx.notify();
            }
            "enter" => {
                if let Some(action) = selected.and_then(|index| rows.get(index).copied()) {
                    self.activate_core_menu(action, window, cx);
                }
            }
            _ => {}
        }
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
