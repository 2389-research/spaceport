// ABOUTME: Shares the pane and tab move picker's choices, submit and settle flow.
// ABOUTME: Keeps each target's validation, request and destination rows its own.
//! Moving a pane or a tab: both menus list destinations in one picker, start one
//! move at a time and settle it when Herdr answers, so that flow lives here.
//! What each target validates, the request it sends and the rows it offers stay
//! with `crate::pane_menu` and `crate::tab_menu`.

use crate::SpaceportWindow;
use crate::direction::Logical;
use crate::i18n::{Localize, fl};
use crate::menu::{Page, Target};
use crate::pane_move::{self, Choice, Destination};
use gpui::{prelude::*, *};
use spaceport_client::protocol::ClientShellSnapshot;
use spaceport_remote::host_script::Host;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Tells one move's result from another's, so a late answer never settles a
/// menu reopened since.
static NEXT_MOVE: AtomicU64 = AtomicU64::new(0);

impl Target {
    /// The page that shows `target`'s move picker.
    fn move_page(self) -> Page {
        match self {
            Self::Pane => Page::MovePane,
            Self::Tab => Page::MoveTab,
        }
    }

    /// The page that edits `target`'s name.
    fn rename_page(self) -> Page {
        match self {
            Self::Pane => Page::RenamePane,
            Self::Tab => Page::RenameTab,
        }
    }

    /// Whether `page` lists rows the arrow keys walk: the menu itself or its
    /// move picker.
    fn walks_rows(self, page: Option<Page>) -> bool {
        match self {
            Self::Pane => matches!(page, Some(Page::Pane | Page::MovePane)),
            Self::Tab => matches!(page, Some(Page::Tab | Page::MoveTab)),
        }
    }

    /// The heading above `target`'s move picker.
    fn move_heading(self) -> String {
        match self {
            Self::Pane => fl!("pane-menu-move-heading"),
            Self::Tab => fl!("tab-menu-move-heading"),
        }
    }

    /// What `target`'s menu says while its move runs.
    fn moving_message(self) -> String {
        match self {
            Self::Pane => fl!("pane-menu-moving"),
            Self::Tab => fl!("tab-menu-moving"),
        }
    }

    /// The debug selector of `target`'s pending-move line.
    fn pending_selector(self) -> &'static str {
        match self {
            Self::Pane => "pane-move-pending",
            Self::Tab => "tab-move-pending",
        }
    }

    /// The element id prefix of a picker row in `target`'s menu.
    fn row_id(self) -> &'static str {
        match self {
            Self::Pane => "pane-move-destination",
            Self::Tab => "tab-move-destination",
        }
    }

    /// The debug selector prefix of a picker row in `target`'s menu.
    fn row_selector(self) -> &'static str {
        match self {
            Self::Pane => "pane-move-",
            Self::Tab => "tab-move-",
        }
    }

    /// Pane picker rows mirror under RTL through `.row()`; tab picker rows
    /// have always stayed plain left-to-right.
    fn row_direction<E: Logical>(self, row: E) -> E {
        match self {
            Self::Pane => row.row(),
            Self::Tab => row.flex(),
        }
    }
}

/// The move a menu is waiting on, run on a background worker.
enum Job {
    Pane(pane_move::Request),
    Tab(pane_move::TabRequest),
}

impl Job {
    fn run(self, host: &Host, cancelled: &AtomicBool) -> Outcome {
        match self {
            Self::Pane(request) => Outcome::Pane(request.run(host, cancelled)),
            Self::Tab(request) => Outcome::Tab(request.run(host, cancelled)),
        }
    }
}

/// One target's finished move, with its own success type and warning.
enum Outcome {
    Pane(pane_move::Result<()>),
    Tab(pane_move::Result<pane_move::TabMoved>),
}

impl SpaceportWindow {
    /// The destinations `target`'s move picker lists, in the order the keys
    /// walk them.
    fn move_choices(&self, target: Target) -> Vec<Choice> {
        match target {
            Target::Pane => self
                .menu
                .pane
                .as_ref()
                .map(|pane| pane.destinations())
                .unwrap_or_default(),
            Target::Tab => self
                .menu
                .tab
                .as_ref()
                .map(|tab| tab.choices.clone())
                .unwrap_or_default(),
        }
    }

    /// The row `target`'s menu has selected, when it has one.
    fn selected_row(&self, target: Target) -> Option<usize> {
        match target {
            Target::Pane => self.menu.pane.as_ref().and_then(|pane| pane.selected),
            Target::Tab => self.menu.tab.as_ref().and_then(|tab| tab.selected),
        }
    }

    /// Selects `selected` in `target`'s menu; false when that menu is closed.
    fn set_selected_row(&mut self, target: Target, selected: Option<usize>) -> bool {
        match target {
            Target::Pane => match &mut self.menu.pane {
                Some(pane) => {
                    pane.selected = selected;
                    true
                }
                None => false,
            },
            Target::Tab => match &mut self.menu.tab {
                Some(tab) => {
                    tab.selected = selected;
                    true
                }
                None => false,
            },
        }
    }

    /// The picker's scroll handle, when `target`'s menu is open.
    fn move_scroll(&self, target: Target) -> Option<&ScrollHandle> {
        match target {
            Target::Pane => self.menu.pane.as_ref().map(|pane| &pane.scroll),
            Target::Tab => self.menu.tab.as_ref().map(|tab| &tab.scroll),
        }
    }

    /// Whether `target`'s menu is open at all.
    fn move_menu_open(&self, target: Target) -> bool {
        match target {
            Target::Pane => self.menu.pane.is_some(),
            Target::Tab => self.menu.tab.is_some(),
        }
    }

    /// Whether `target`'s menu is running a move.
    fn move_underway(&self, target: Target) -> bool {
        match target {
            Target::Pane => self
                .menu
                .pane
                .as_ref()
                .is_some_and(|pane| pane.moving.is_some()),
            Target::Tab => self
                .menu
                .tab
                .as_ref()
                .is_some_and(|tab| tab.moving.is_some()),
        }
    }

    /// Whether `target`'s menu is closed or already running a move, so a new
    /// one must not start.
    fn move_busy(&self, target: Target) -> bool {
        match target {
            Target::Pane => self
                .menu
                .pane
                .as_ref()
                .is_none_or(|pane| pane.moving.is_some()),
            Target::Tab => self
                .menu
                .tab
                .as_ref()
                .is_none_or(|tab| tab.moving.is_some()),
        }
    }

    /// Records the move `target`'s menu now waits on, and clears its last
    /// error.
    fn begin_move_wait(&mut self, target: Target, id: u64) {
        match target {
            Target::Pane => {
                if let Some(pane) = &mut self.menu.pane {
                    pane.moving = Some(id);
                    pane.error = None;
                }
            }
            Target::Tab => {
                if let Some(tab) = &mut self.menu.tab {
                    tab.moving = Some(id);
                    tab.error = None;
                }
            }
        }
    }

    /// Clears the move `target`'s menu was waiting on.
    fn end_move_wait(&mut self, target: Target) {
        match target {
            Target::Pane => {
                if let Some(pane) = &mut self.menu.pane {
                    pane.moving = None;
                }
            }
            Target::Tab => {
                if let Some(tab) = &mut self.menu.tab {
                    tab.moving = None;
                }
            }
        }
    }

    /// Shows `error` under `target`'s menu and redraws it.
    fn set_move_error(
        &mut self,
        target: Target,
        error: impl std::fmt::Display,
        cx: &mut Context<Self>,
    ) {
        let error = error.to_string();
        match target {
            Target::Pane => {
                if let Some(pane) = &mut self.menu.pane {
                    pane.error = Some(error);
                }
            }
            Target::Tab => {
                if let Some(tab) = &mut self.menu.tab {
                    tab.error = Some(error);
                }
            }
        }
        cx.notify();
    }

    /// The error `target`'s menu is showing, if any.
    fn move_error(&self, target: Target) -> Option<String> {
        match target {
            Target::Pane => self.menu.pane.as_ref().and_then(|pane| pane.error.clone()),
            Target::Tab => self.menu.tab.as_ref().and_then(|tab| tab.error.clone()),
        }
    }

    /// Shows `target`'s move picker in place of its menu rows.
    pub(crate) fn open_move_picker(&mut self, target: Target, cx: &mut Context<Self>) {
        match target {
            Target::Pane => {
                if let Some(pane) = &mut self.menu.pane {
                    pane.selected = None;
                    pane.error = None;
                }
            }
            Target::Tab => {
                if let Some(tab) = &mut self.menu.tab {
                    tab.selected = None;
                    tab.error = None;
                }
            }
        }
        self.menu.page = Some(target.move_page());
        cx.notify();
    }

    /// Moves the pane menu's pane to `destination`.
    pub(crate) fn move_pane(
        &mut self,
        destination: Destination,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_to(Target::Pane, destination, window, cx);
    }

    /// Moves the tab menu's tab to `destination`.
    pub(crate) fn move_tab(
        &mut self,
        destination: Destination,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_to(Target::Tab, destination, window, cx);
    }

    /// Starts the move to the selected picker row of `target`'s menu.
    fn submit_move_picker(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.selected_row(target) else {
            return;
        };
        let Some(destination) = self
            .move_choices(target)
            .get(index)
            .map(|choice| choice.destination.clone())
        else {
            return;
        };
        match target {
            Target::Pane => self.move_pane(destination, window, cx),
            Target::Tab => self.move_tab(destination, window, cx),
        }
    }

    /// Moves `target` to `destination` through the `herdr` CLI on a background
    /// thread. The menu stays open, saying so, until Herdr answers; a failure
    /// shows in the menu, or in the window's status once the menu has closed.
    fn move_to(
        &mut self,
        target: Target,
        destination: Destination,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.move_busy(target) {
            return;
        }
        let (job, host) = match self.start_move(target, destination) {
            Ok(started) => started,
            Err(error) => {
                self.set_move_error(target, error.localize(), cx);
                return;
            }
        };
        let id = NEXT_MOVE.fetch_add(1, Ordering::Relaxed);
        self.begin_move_wait(target, id);
        // The CLI is a child process, possibly over SSH: never on this thread.
        let job = cx
            .background_executor()
            .spawn(async move { job.run(&host, &AtomicBool::new(false)) });
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            let _ = this.update_in(cx, |this, window, cx| match result {
                Outcome::Pane(result) => this.finish_pane_move(id, result, window, cx),
                Outcome::Tab(result) => this.finish_tab_move(id, result, window, cx),
            });
        })
        .detach();
        cx.notify();
    }

    /// Validates `destination` for `target` and builds the request and host
    /// its move runs with.
    fn start_move(&self, target: Target, destination: Destination) -> crate::Result<(Job, Host)> {
        match target {
            Target::Pane => {
                let target = self.validate_pane_target()?;
                let snapshot = self
                    .live
                    .snapshot
                    .as_ref()
                    .ok_or(crate::Error::NotConnected)?;
                check_destination(&destination, snapshot)?;
                let request = pane_move::Request::new(target.pane.clone(), destination)?;
                let host = self.move_host()?;
                Ok((Job::Pane(request), host))
            }
            Target::Tab => {
                let target = self.validate_tab_target()?;
                let snapshot = self
                    .live
                    .snapshot
                    .as_ref()
                    .ok_or(crate::Error::NotConnected)?;
                target.validate_move(snapshot)?;
                check_destination(&destination, snapshot)?;
                let label = snapshot
                    .tabs
                    .iter()
                    .find(|t| t.tab_id == target.tab && t.workspace_id == target.workspace)
                    .map(|t| t.label.as_str())
                    .unwrap_or(target.label.as_str());
                let label = (!label.trim().is_empty()).then(|| label.to_owned());
                let request = pane_move::TabRequest::new(target.panes.clone(), destination, label)?;
                let host = self.move_host()?;
                Ok((Job::Tab(request), host))
            }
        }
    }

    /// The host script route for this endpoint's move.
    fn move_host(&self) -> pane_move::Result<Host> {
        pane_move::host_for(&self.endpoints[self.selected_endpoint].connection.target)
    }

    /// Settles the pane's move with Herdr's answer to the request it waits on.
    pub(crate) fn finish_pane_move(
        &mut self,
        id: u64,
        result: pane_move::Result<()>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.finish_move(Target::Pane, id, Outcome::Pane(result), window, cx);
    }

    /// Settles the tab's move with Herdr's answer to the request it waits on.
    pub(crate) fn finish_tab_move(
        &mut self,
        id: u64,
        result: pane_move::Result<pane_move::TabMoved>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.finish_move(Target::Tab, id, Outcome::Tab(result), window, cx);
    }

    fn finish_move(
        &mut self,
        target: Target,
        id: u64,
        outcome: Outcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = match target {
            Target::Pane => self
                .menu
                .pane
                .as_ref()
                .is_some_and(|pane| pane.moving == Some(id)),
            Target::Tab => self
                .menu
                .tab
                .as_ref()
                .is_some_and(|tab| tab.moving == Some(id)),
        };
        let warning = match outcome {
            Outcome::Pane(Ok(())) => {
                if open {
                    self.dismiss_menu(window, cx);
                }
                None
            }
            Outcome::Tab(Ok(moved)) => {
                if open {
                    self.dismiss_menu(window, cx);
                }
                // The panes all moved, so the menu closes either way; a lost
                // name is reported on the window rather than in a closed menu.
                moved.warning
            }
            Outcome::Pane(Err(error)) | Outcome::Tab(Err(error)) => {
                if open {
                    self.end_move_wait(target);
                    self.set_move_error(target, error.to_string(), cx);
                } else {
                    self.notices
                        .show(crate::notice::Cause::Command, error.to_string());
                    cx.notify();
                }
                return;
            }
        };
        if let Some(warning) = warning {
            self.notices
                .show(crate::notice::Cause::Command, warning.to_string());
            cx.notify();
        }
    }

    /// The pane and tab menus' shared keys: Escape closes, the arrows walk the
    /// menu or the move picker, and Enter submits a rename or the selected
    /// move. Returns whether it handled `key`; the caller takes a selected
    /// menu row otherwise.
    pub(crate) fn menu_navigation_key(
        &mut self,
        target: Target,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match key {
            "escape" => {
                self.dismiss_menu(window, cx);
                true
            }
            "enter" if self.menu.page == Some(target.rename_page()) => {
                self.submit_rename(target, window, cx);
                true
            }
            "up" | "down" if target.walks_rows(self.menu.page) => {
                let count = self.menu_row_count(target);
                if count == 0 {
                    return true;
                }
                let selected = Some(match (self.selected_row(target), key) {
                    (None, "up") => count - 1,
                    (None, _) => 0,
                    (Some(index), "up") => (index + count - 1) % count,
                    (Some(index), _) => (index + 1) % count,
                });
                self.set_selected_row(target, selected);
                // The picker's heading is the panel's first child.
                if self.menu.page == Some(target.move_page())
                    && let Some(selected) = selected
                    && let Some(scroll) = self.move_scroll(target)
                {
                    scroll.scroll_to_item(selected + 1);
                }
                cx.notify();
                true
            }
            "enter" if self.menu.page == Some(target.move_page()) => {
                self.submit_move_picker(target, window, cx);
                true
            }
            _ => false,
        }
    }

    /// How many rows `target`'s current page lists.
    fn menu_row_count(&self, target: Target) -> usize {
        match target {
            Target::Pane => self
                .menu
                .pane
                .as_ref()
                .map_or(0, |pane| pane.rows(self.menu.page)),
            Target::Tab => self
                .menu
                .tab
                .as_ref()
                .map_or(0, |tab| tab.rows(self.menu.page)),
        }
    }

    /// The line `target`'s menu shows while its move runs.
    pub(crate) fn render_move_pending(&self, target: Target) -> Div {
        let selector = target.pending_selector();
        div().flex().flex_col().child(
            div()
                .debug_selector(move || selector.into())
                .p(px(8.))
                .text_color(rgb(self.theme.muted))
                .child(target.moving_message()),
        )
    }

    /// Fills `panel` with `target`'s move picker. The heading and rows are the
    /// panel's own children, which its scroll handle addresses by index, so a
    /// row the keyboard selects in a long list scrolls into view.
    pub(crate) fn render_move_picker(
        &self,
        target: Target,
        panel: Stateful<Div>,
        row_content: impl Fn(usize, &Choice) -> Div,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if !self.move_menu_open(target) {
            return panel;
        }
        if self.move_underway(target) {
            return panel.child(self.render_move_pending(target));
        }
        let choices = self.move_choices(target);
        let selected = self.selected_row(target);
        let error = self.move_error(target);
        let Some(scroll) = self.move_scroll(target) else {
            return panel;
        };
        let heading = target.move_heading();
        let mut body = panel.track_scroll(scroll).flex().flex_col().child(
            div()
                .flex_none()
                .px(px(8.))
                .py(px(4.))
                .text_color(rgb(self.theme.muted))
                .child(heading),
        );
        for (index, choice) in choices.iter().enumerate() {
            let destination = choice.destination.clone();
            let row_id = target.row_id();
            let row_selector = target.row_selector();
            let row = div()
                .id((row_id, index))
                .flex_none()
                .debug_selector(move || format!("{row_selector}{index}"))
                .min_h(px(self.config.ui.line_height() + 12.))
                .px(px(8.));
            body = body.child(
                target
                    .row_direction(row)
                    .items_center()
                    .overflow_hidden()
                    .cursor_pointer()
                    .when(selected == Some(index), |row| {
                        row.bg(rgb(self.theme.active))
                    })
                    .hover(|row| row.bg(rgb(self.theme.active)))
                    .on_hover(cx.listener(move |this, hovered, _, cx| {
                        if *hovered && this.set_selected_row(target, Some(index)) {
                            cx.notify();
                        }
                    }))
                    .child(row_content(index, choice))
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        // The picker replaces the menu under the pointer, and
                        // snapping it into the window can shift its rows, so
                        // a double-click's second click would otherwise pick
                        // whatever row it lands on.
                        if event.click_count() > 1 {
                            return;
                        }
                        this.move_to(target, destination.clone(), window, cx)
                    })),
            );
        }
        body.when_some(error, |body, error| {
            body.child(div().flex_none().p(px(8.)).child(error))
        })
    }
}

/// Refuses `destination` when it no longer exists in `snapshot`.
fn check_destination(
    destination: &Destination,
    snapshot: &ClientShellSnapshot,
) -> crate::Result<()> {
    if destination.exists(snapshot) {
        return Ok(());
    }
    Err(match destination {
        Destination::NewTab { .. } => crate::Error::StaleWorkspace,
        Destination::Tab { .. } | Destination::NewWorkspace => crate::Error::StaleTab,
    })
}
