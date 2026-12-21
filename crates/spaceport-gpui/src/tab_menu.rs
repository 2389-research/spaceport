// i18n: migrated
use crate::i18n::fl;
use crate::{
    SpaceportWindow,
    browser::GroupId,
    controls::Command,
    menu::{Page, Target as MenuTarget, labels},
    notification_mutes::Scope,
    pane_move::{self, Choice},
    search_input::SearchInput,
};
use gpui::{prelude::*, *};
use spaceport_menu::form;
use spaceport_menu::rows::Row;
use spaceport_menu::tab::{Action, Offers, Target, render};

#[cfg(test)]
mod tests;

impl TabMenu {
    /// The rows this menu offers, in the order the keys walk them.
    fn actions(&self) -> Vec<Action> {
        self.target.actions(Offers {
            movable: self.movable,
            mute: self.mute,
        })
    }

    /// How many rows the current page lists.
    pub(crate) fn rows(&self, page: Option<Page>) -> usize {
        if page == Some(Page::MoveTab) {
            self.choices.len()
        } else {
            self.actions().len()
        }
    }
}

pub(super) struct TabMenu {
    target: Target,
    /// Destinations the tab can move to: a new workspace, then other workspaces.
    pub(super) choices: Vec<Choice>,
    /// The editor group whose strip opened the menu, if any. A new tab
    /// opens in it, and while split, closing removes the tab from it alone.
    group: Option<GroupId>,
    pub(super) selected: Option<usize>,
    pub(super) input: Option<Entity<SearchInput>>,
    pub(super) pending: Option<String>,
    pub(super) error: Option<String>,
    /// Whether this endpoint's host can run `herdr pane move`.
    movable: bool,
    /// The move in flight, which keeps the menu from starting another.
    pub(super) moving: Option<u64>,
    /// The move picker's panel scroll, so a row the keyboard selects in a
    /// long list of workspaces scrolls into view.
    pub(super) scroll: ScrollHandle,
    /// The mute row, as the tab and its workspace were muted when the menu
    /// opened.
    mute: Action,
}

impl SpaceportWindow {
    pub(super) fn open_tab_menu(
        &mut self,
        id: &str,
        group: Option<GroupId>,
        anchor: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((target, choices)) = self.live.snapshot.as_ref().and_then(|snapshot| {
            let target = Target::capture(snapshot, id)?;
            let choices = pane_move::workspace_choices(snapshot, &target.workspace);
            Some((target, choices))
        }) else {
            return;
        };
        if !self.open_menu(window, cx) {
            return;
        }
        let connect = &self.endpoints[self.selected_endpoint].connection.target;
        let movable = pane_move::refusal(connect).is_none();
        let mute = if self.selected_host_muted(cx) {
            Action::UnmuteDevice
        } else if self.muted_on_selected(Scope::Workspace, &target.workspace, cx) {
            Action::UnmuteWorkspace
        } else if self.muted_on_selected(Scope::Tab, &target.tab, cx) {
            Action::Unmute
        } else {
            Action::Mute
        };
        self.menu.anchor = anchor;
        self.menu.page = Some(Page::Tab);
        self.menu.tab = Some(TabMenu {
            target,
            choices,
            group,
            selected: None,
            input: None,
            pending: None,
            error: None,
            movable,
            moving: None,
            scroll: ScrollHandle::new(),
            mute,
        });
    }

    /// Opens the focused tab's rename dialog, as its menu's "Rename" row
    /// would, just below the tab strip.
    pub(super) fn rename_focused_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self
            .live
            .snapshot
            .as_ref()
            .and_then(|s| s.focused_tab_id.clone())
        else {
            return;
        };
        self.open_tab_menu(&id, None, self.bounds.origin, window, cx);
        if self.menu.page == Some(Page::Tab) {
            self.activate_tab_menu(Action::Rename, window, cx);
        }
    }

    pub(super) fn validate_tab_target(&self) -> crate::Result<&Target> {
        if !self.menu_target_current() {
            return Err(crate::Error::StaleConnection);
        }
        let target = &self.menu.tab.as_ref().ok_or(crate::Error::NoTab)?.target;
        target.validate(
            self.live
                .snapshot
                .as_ref()
                .ok_or(crate::Error::NotConnected)?,
        )?;
        Ok(target)
    }

    fn tab_error(&mut self, error: impl std::fmt::Display, cx: &mut Context<Self>) {
        if let Some(tab) = &mut self.menu.tab {
            tab.error = Some(error.to_string());
        }
        cx.notify();
    }

    fn activate_tab_menu(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .menu
            .tab
            .as_ref()
            .is_some_and(|tab| tab.moving.is_some())
        {
            return;
        }
        let target = match self.validate_tab_target() {
            Ok(target) => target.clone(),
            Err(error) => {
                self.tab_error(error, cx);
                return;
            }
        };
        let group = self.menu.tab.as_ref().and_then(|tab| tab.group);
        match action {
            Action::NewTab => {
                self.dismiss_menu(window, cx);
                if let Some(group) = group {
                    self.expect_new_tab_in(group);
                }
                self.command(Command::Tab, window, cx);
            }
            // As the tab's own close button: the close confirmation decides.
            Action::Close => self.open_tab_close(&target.tab, window, cx),
            Action::Mute | Action::Unmute | Action::UnmuteWorkspace => {
                let (scope, id) = match action {
                    Action::UnmuteWorkspace => (Scope::Workspace, &target.workspace),
                    _ => (Scope::Tab, &target.tab),
                };
                self.set_muted_on_selected(scope, id, &target.boot, action == Action::Mute, cx);
                self.dismiss_menu(window, cx);
            }
            Action::UnmuteDevice => {
                if self.menu_target_current() {
                    let id = self.endpoints[self.selected_endpoint].id.clone();
                    self.set_host_muted(&id, false, cx);
                }
                self.dismiss_menu(window, cx);
            }
            Action::MoveToWorkspace => self.open_move_picker(MenuTarget::Tab, cx),
            Action::Rename => {
                let input = cx.new(SearchInput::new);
                input.update(cx, |input, cx| {
                    input.set_appearance(self.config.ui.clone(), self.theme.clone(), cx);
                    input.set_placeholder_with(|| fl!("tab-menu-rename-placeholder"), cx);
                    input.set_text_selected(&target.label, cx);
                    window.focus(&input.focus, cx);
                });
                if let Some(tab) = &mut self.menu.tab {
                    tab.input = Some(input);
                    tab.error = None;
                }
                self.menu.page = Some(Page::RenameTab);
                cx.notify();
            }
        }
    }

    fn submit_tab_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.submit_rename(MenuTarget::Tab, window, cx);
    }

    pub(super) fn poll_tab_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.poll_rename(MenuTarget::Tab, window, cx);
    }

    pub(super) fn tab_menu_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = &self.menu.tab else {
            return;
        };
        let key = event.keystroke.key.as_str();
        if self.menu.page == Some(Page::RenameTab)
            && tab.pending.is_none()
            && (tab
                .input
                .as_ref()
                .is_some_and(|input| input.read(cx).is_composing())
                || !matches!(key, "escape" | "enter"))
        {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
        let handled = self.menu_navigation_key(MenuTarget::Tab, key, window, cx);
        if !handled
            && key == "enter"
            && let Some(action) = self.menu.tab.as_ref().and_then(|tab| {
                tab.selected
                    .and_then(|index| tab.actions().get(index).copied())
            })
        {
            self.activate_tab_menu(action, window, cx);
        }
    }

    /// Fills the menu's `panel` with the workspace picker. The shared flow
    /// draws the heading and rows; this owns each workspace row's label.
    pub(crate) fn render_tab_move_picker(
        &self,
        panel: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.render_move_picker(
            MenuTarget::Tab,
            panel,
            |index, choice| {
                div()
                    .debug_selector(move || format!("tab-move-place-{index}"))
                    .min_w(px(0.))
                    .truncate()
                    .child(choice.place.clone())
            },
            cx,
        )
    }

    pub(super) fn render_tab_menu(&self, cx: &mut Context<Self>) -> Div {
        let Some(tab) = &self.menu.tab else {
            return div();
        };
        let mut body = div().flex().flex_col();
        if tab.moving.is_some() {
            body = self.render_move_pending(MenuTarget::Tab);
        } else if self.menu.page == Some(Page::Tab) {
            let actions = tab.actions();
            let rows: Vec<Row> = actions
                .iter()
                .enumerate()
                .map(|(index, action)| Row {
                    label: labels::tab_action(*action),
                    selector: format!("tab-menu-{index}"),
                    label_selector: Some(format!("tab-menu-label-{index}")),
                    ..Row::default()
                })
                .collect();
            body = render::render_actions(
                body,
                &crate::menu::chrome::text(&self.config.ui),
                &self.theme,
                &rows,
                tab.selected,
                |index, row| {
                    let action = actions[index];
                    row.on_hover(cx.listener(move |this, hovered, _, cx| {
                        if *hovered && let Some(tab) = &mut this.menu.tab {
                            tab.selected = Some(index);
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate_tab_menu(action, window, cx)
                    }))
                },
            );
        } else {
            // The form draws the refusal its last submit earned under itself.
            let rename = form::Rename {
                buttons: form::Buttons {
                    cancel: fl!("tab-menu-cancel"),
                    submit: if tab.pending.is_some() {
                        fl!("tab-menu-renaming")
                    } else {
                        fl!("tab-menu-rename-submit")
                    },
                },
                error: tab.error.clone(),
                hint: None,
                selector: "tab",
                title: fl!("tab-menu-rename-title"),
            };
            let draft = tab.input.clone().map(|input| {
                if tab.pending.is_some() {
                    div()
                        .child(input.read(cx).text().to_owned())
                        .into_any_element()
                } else {
                    input.into_any_element()
                }
            });
            return form::rename(
                body,
                &rename,
                &self.theme,
                draft,
                |button, element| match button {
                    form::Button::Cancel => element
                        .on_click(cx.listener(|this, _, window, cx| this.dismiss_menu(window, cx))),
                    form::Button::Submit => element.on_click(
                        cx.listener(|this, _, window, cx| this.submit_tab_rename(window, cx)),
                    ),
                },
            );
        }
        body.when_some(tab.error.clone(), |body, error| {
            // No width of its own, so the labels set the panel's width and
            // the message wraps inside it.
            body.child(div().w_0().min_w_full().p(px(8.)).child(error))
        })
    }
}
