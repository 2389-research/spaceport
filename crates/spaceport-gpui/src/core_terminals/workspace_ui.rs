// ABOUTME: Presents Core workspace documents and coordinates bounded edits.
// ABOUTME: Keeps exact runtime ownership and opt-in checks at view entry points.
//! Shows Core's watched Spaceport groups and edits one group from a dialog.
//! The UI reads the shared observation and sends blocking CAS work to a worker.

mod render;
// `move` is a keyword, so the module keeps the file the design note names and
// takes the word its own meaning reads as.
#[path = "workspace_ui/move.rs"]
pub(in crate::core_terminals) mod movement;

use super::{
    Mismatch, observation,
    workspace_document::{VersionedDocument, Workspace as CoreWorkspace, edit},
};
use crate::{
    SpaceportWindow,
    browser::{CoreGroupKey, Location, Store},
    dialog_input::DialogInput,
    i18n::fl,
    menu::Page,
    notifications::safe_text,
    window::Flash,
};
use gpui::{prelude::*, *};
use spaceport_backend::{TerminalId, TerminalInfo};
use spaceport_panes::Panes;
use std::sync::{
    Arc, Mutex, MutexGuard,
    mpsc::{self, Receiver, TryRecvError},
};
use uuid::Uuid;

#[derive(Default)]
pub(super) struct State {
    dialog_generation: u64,
    pending: Option<Pending>,
    selected: MenuAction,
    pub(crate) selected_group: Option<CoreGroupKey>,
    target: Option<DialogTarget>,
}

impl State {
    fn open(&mut self, target: Option<DialogTarget>) {
        self.dialog_generation = self.dialog_generation.wrapping_add(1);
        self.selected = MenuAction::Rename;
        self.target = target;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum MenuAction {
    #[default]
    Rename,
    Archive,
    Delete,
}

impl MenuAction {
    fn step(self, forward: bool) -> Self {
        match (self, forward) {
            (Self::Rename, true) | (Self::Delete, false) => Self::Archive,
            (Self::Archive, true) => Self::Delete,
            (Self::Archive, false) => Self::Rename,
            (Self::Delete, true) => Self::Rename,
            (Self::Rename, false) => Self::Delete,
        }
    }
}

struct Pending {
    dialog_generation: u64,
    dismiss_page: Option<Page>,
    /// A pane move waiting on the write, which the answer lays out.
    movement: Option<movement::Movement>,
    /// What the window says once a membership write confirms, since the row
    /// that gained the member only changes its glyph.
    notice: Option<SharedString>,
    receiver: Receiver<edit::Result<()>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DialogTarget {
    epoch: u64,
    id: Uuid,
    version: u64,
}

#[derive(Default)]
struct EditGuard {
    shared: Arc<Mutex<GuardState>>,
}

impl Global for EditGuard {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum GuardState {
    #[default]
    Idle,
    // Any in-flight edit can rebase, so its eventual write version is unknown.
    Pending(u64),
    // Only a newer observed document version can fence this CAS attempt.
    Uncertain(u64),
}

impl EditGuard {
    fn blocks(cx: &App, version: u64) -> bool {
        cx.try_global::<Self>()
            .is_some_and(|guard| Self::blocked(*Self::lock(&guard.shared), version))
    }

    fn blocked(state: GuardState, version: u64) -> bool {
        match state {
            GuardState::Idle => false,
            GuardState::Pending(_) => true,
            GuardState::Uncertain(attempted) => version <= attempted,
        }
    }

    fn begin(cx: &mut App, version: u64) -> Option<Arc<Mutex<GuardState>>> {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::default());
        }
        let shared = Arc::clone(&cx.global::<Self>().shared);
        let mut state = Self::lock(&shared);
        if Self::blocked(*state, version) {
            return None;
        }
        *state = GuardState::Pending(version);
        drop(state);
        Some(shared)
    }

    fn finish(shared: &Arc<Mutex<GuardState>>, version: u64, outcome: &edit::Result<()>) {
        let mut state = Self::lock(shared);
        if *state != GuardState::Pending(version) {
            return;
        }
        *state = match outcome {
            Err(edit::Error::WriteUnknown { version, .. }) => GuardState::Uncertain(*version),
            _ => GuardState::Idle,
        };
    }

    fn clear(shared: &Arc<Mutex<GuardState>>, version: u64) {
        let mut state = Self::lock(shared);
        if *state == GuardState::Pending(version) {
            *state = GuardState::Idle;
        }
    }

    fn lock(shared: &Arc<Mutex<GuardState>>) -> MutexGuard<'_, GuardState> {
        match shared.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        }
    }
}

enum Access<'a> {
    Missing,
    Error(&'a observation::Error),
    Ready(&'a VersionedDocument),
}

impl<'a> Access<'a> {
    fn of(projection: Option<&'a observation::Projection>) -> Self {
        match projection {
            Some(projection) => {
                if let Some(error) = projection.error() {
                    Self::Error(error)
                } else if projection.fresh() {
                    projection.document().map_or(Self::Missing, Self::Ready)
                } else {
                    Self::Missing
                }
            }
            _ => Self::Missing,
        }
    }
}

impl SpaceportWindow {
    pub(crate) fn selected_core_group(&self) -> Option<&CoreGroupKey> {
        self.core_terminals.selected_group()
    }

    pub(crate) fn leave_core_group(&mut self, cx: &mut Context<Self>) {
        if self
            .core_terminals
            .workspace_ui
            .selected_group
            .take()
            .is_some()
        {
            self.core_terminals.hub.clear_exact();
            cx.notify();
        }
    }

    pub(crate) fn core_workspace_epoch(cx: &App) -> Option<u64> {
        cx.try_global::<observation::Observation>()
            .map(|observation| observation.projection().epoch())
    }

    fn core_workspace_access<'a>(&self, cx: &'a App) -> Access<'a> {
        Access::of(
            cx.try_global::<observation::Observation>()
                .map(|observation| observation.projection()),
        )
    }

    /// What a dialog opened now on group `id` targets, and the group's row:
    /// the current document's version and the observation's epoch. A target
    /// taken earlier still holds only while this returns an equal one.
    fn core_workspace_target<'a>(
        &self,
        id: Uuid,
        cx: &'a App,
    ) -> Option<(DialogTarget, &'a CoreWorkspace)> {
        let Access::Ready(document) = self.core_workspace_access(cx) else {
            return None;
        };
        let row = document
            .value
            .workspaces()
            .iter()
            .find(|row| row.id == id)?;
        let target = DialogTarget {
            epoch: Self::core_workspace_epoch(cx)?,
            id,
            version: document.version,
        };
        Some((target, row))
    }

    fn select_core_workspace(&mut self, id: Uuid, cx: &mut Context<Self>) {
        let Some(key) = cx
            .try_global::<observation::Observation>()
            .and_then(|observation| observation.projection().group_key(id))
        else {
            return;
        };
        if !self.core_group_available(&key, cx) {
            return;
        }
        if self.selected_core_group() == Some(&key) {
            self.core_terminals.workspace_ui.selected_group = None;
            self.core_terminals.hub.clear_exact();
        } else {
            if let Err(error) = self.core_terminals.hub.bind_exact(key.hub_core_id()) {
                self.show_flash(
                    Flash::warning(fl!(
                        "core-workspace-target-error",
                        reason = safe_text(&error.to_string(), 160)
                    )),
                    cx,
                );
                return;
            }
            self.core_terminals.workspace_ui.selected_group = Some(key);
        }
        self.drop_group_terminals();
        cx.notify();
    }

    pub(crate) fn core_group_available(&self, key: &CoreGroupKey, cx: &App) -> bool {
        self.core_group_workspace(key, cx).is_some()
    }

    /// Whether `key`'s group is gone as far as this window can tell: an
    /// observation covers it and it no longer resolves here, whose hub identity
    /// counts too. A group nothing has observed yet is unknown, not gone, so a
    /// restored window keeps the group it opened on until a document drops it.
    pub(crate) fn core_group_gone(&self, key: &CoreGroupKey, cx: &App) -> bool {
        super::core_observed(cx) && !self.core_group_available(key, cx)
    }

    /// The group `key` names, as a fresh observation this window can address
    /// holds it: what a cross-group move reads before it writes.
    pub(super) fn core_group_workspace<'a>(
        &self,
        key: &CoreGroupKey,
        cx: &'a App,
    ) -> Option<&'a CoreWorkspace> {
        match self.core_terminals.hub.backend_for(key.hub_core_id()) {
            // Reading needs no connection of this window's: the observation
            // is shared by every window, and a group is shown before its
            // window joins that group's Core.
            Ok(_) | Err(Mismatch::Absent) => {}
            Err(Mismatch::Lost | Mismatch::Other) => return None,
        }
        super::core_group_workspace(key, cx)
    }

    pub(crate) fn selected_core_workspace_label<'a>(&self, cx: &'a App) -> Option<&'a str> {
        let key = self.selected_core_group()?;
        self.core_group_workspace(key, cx)
            .map(|row| row.label.as_str())
    }

    pub(crate) fn show_core_group(&mut self, key: &CoreGroupKey, cx: &mut Context<Self>) -> bool {
        if !self.core_enabled() {
            return false;
        }
        // A group this launch has not observed yet is not gone: a window opened
        // for one binds its Core and shows the group's panes once the document
        // arrives. A Core this window cannot bind, such as another one's, says
        // why through the flash below.
        if super::core_group_gone(key, cx) {
            return false;
        }
        if let Err(error) = self.core_terminals.hub.bind_exact(key.hub_core_id()) {
            self.show_flash(
                Flash::warning(fl!(
                    "core-workspace-target-error",
                    reason = safe_text(&error.to_string(), 160)
                )),
                cx,
            );
            return false;
        }
        self.core_terminals.workspace_ui.selected_group = Some(key.clone());
        self.drop_group_terminals();
        cx.notify();
        true
    }

    pub(super) fn clear_stale_core_group(&mut self, cx: &mut Context<Self>) {
        let stale = self
            .selected_core_group()
            .is_some_and(|key| self.core_group_gone(key, cx));
        if stale {
            self.core_terminals.workspace_ui.selected_group = None;
            self.core_terminals.hub.clear_exact();
            cx.notify();
        }
    }

    /// Runs on every window tick. A restored window whose group a fresh
    /// observation no longer lists opens the launch target it was restored from
    /// and closes, so it ends up where a launch with no saved group would have
    /// opened it. Any other window drops the group instead, and stays on Core's
    /// own workspaces.
    pub(crate) fn fall_back_from_gone_core_group(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let gone = self
            .selected_core_group()
            .is_some_and(|key| self.core_group_gone(key, cx));
        if !gone {
            return;
        }
        // Only a restored window names the launch target to fall back to.
        let restored = self
            .core_fallback
            .take()
            .zip(window.window_handle().downcast::<SpaceportWindow>());
        let Some((target, restored)) = restored else {
            self.clear_stale_core_group(cx);
            return;
        };
        // The launch target's window opens in a deferred update, so this one
        // closes only once that window is there: closing first would leave the
        // app with no main window for a moment, which quits it.
        crate::open_additional_window_then(
            target,
            None,
            move |_, _, cx| {
                // The restored window closes on a later turn. Closing it during
                // this window's update hands its tabs back by updating this one,
                // which is already being updated.
                cx.spawn(async move |_, cx| {
                    cx.update(|cx| {
                        let _ = restored.update(cx, |_, window, _| window.remove_window());
                    });
                })
                .detach();
            },
            // The launch target did not open: this window stays, showing
            // Core's workspaces rather than closing into nothing.
            |_| {},
            cx,
        );
    }

    fn toggle_core_workspace_member(
        &mut self,
        group: Uuid,
        core_id: String,
        terminal_id: String,
        member: bool,
        cx: &mut Context<Self>,
    ) {
        let document = match self.core_workspace_access(cx) {
            Access::Ready(document) => document,
            _ => {
                self.show_flash(Flash::warning(fl!("core-workspace-stale")), cx);
                return;
            }
        };
        let Some(workspace) = document
            .value
            .workspaces()
            .iter()
            .find(|row| row.id == group)
        else {
            return;
        };
        let present = workspace
            .members
            .iter()
            .any(|item| item.core_id == core_id && item.terminal_id == terminal_id);
        if present == member {
            return;
        }
        if member {
            let local = match self.core_terminals.hub.backend_for(&core_id) {
                // Identity only: the edit refuses a dropped connection
                // itself, and says to connect rather than to wait.
                Ok(_) | Err(Mismatch::Lost) => true,
                Err(Mismatch::Absent | Mismatch::Other) => false,
            };
            // Only a terminal that still runs can join: a click can land
            // between a program ending and the next redraw dropping its row.
            let observed = cx
                .try_global::<observation::Observation>()
                .is_some_and(|observation| {
                    let projection = observation.projection();
                    projection.observes(&core_id, &terminal_id)
                        && projection
                            .terminals()
                            .iter()
                            .find(|info| info.id.as_str() == terminal_id.as_str())
                            .is_some_and(|info| info.state.live())
                });
            if !local || !observed {
                self.show_flash(Flash::warning(fl!("core-workspace-stale")), cx);
                return;
            }
        }
        let notice = member.then(|| {
            let terminal = cx
                .try_global::<observation::Observation>()
                .and_then(|observation| {
                    observation
                        .projection()
                        .terminals()
                        .iter()
                        .find(|info| info.id.as_str() == terminal_id)
                })
                .map_or_else(
                    || terminal_id.clone(),
                    |info| terminal_label(info, &terminal_id),
                );
            SharedString::from(fl!(
                "core-workspace-member-added",
                terminal = terminal,
                group = workspace.label.as_str()
            ))
        });
        let edit = if member {
            edit::Edit::AddMember {
                id: group,
                core_id,
                terminal_id,
            }
        } else {
            edit::Edit::RemoveMember {
                id: group,
                core_id,
                terminal_id,
            }
        };
        self.submit_core_workspace_edit(edit, None, notice, cx);
        if let Some(error) = self.menu.error.take() {
            self.show_flash(Flash::warning(error), cx);
        }
    }

    /// Opens a member's own terminal, and says why when it cannot: a click
    /// that changes nothing on screen leaves the reader guessing.
    fn open_core_workspace_member(
        &mut self,
        group: Uuid,
        core_id: &str,
        terminal_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.core_terminals.hub.backend_for(core_id) {
            Ok(_) => {}
            // A member opens only on its own live Core, already joined.
            Err(Mismatch::Absent | Mismatch::Lost | Mismatch::Other) => {
                self.show_flash(
                    Flash::warning(fl!("core-workspace-member-no-core", terminal = terminal_id)),
                    cx,
                );
                return;
            }
        }
        let Access::Ready(document) = self.core_workspace_access(cx) else {
            self.show_member_stale(terminal_id, cx);
            return;
        };
        if !document.value.workspaces().iter().any(|workspace| {
            workspace.id == group
                && workspace
                    .members
                    .iter()
                    .any(|member| member.core_id == core_id && member.terminal_id == terminal_id)
        }) {
            self.show_member_stale(terminal_id, cx);
            return;
        }
        let observed = cx
            .try_global::<observation::Observation>()
            .is_some_and(|observation| observation.projection().observes(core_id, terminal_id));
        if !observed {
            self.show_flash(
                Flash::warning(fl!("core-workspace-member-unseen", terminal = terminal_id)),
                cx,
            );
            return;
        }
        let Ok(terminal) = TerminalId::new(terminal_id.to_owned()) else {
            self.show_member_stale(terminal_id, cx);
            return;
        };
        let Some(key) = cx
            .try_global::<observation::Observation>()
            .and_then(|observation| observation.projection().group_key(group))
        else {
            self.show_member_stale(terminal_id, cx);
            return;
        };
        if !self.show_core_group(&key, cx) {
            return;
        }
        let existing = cx.try_global::<Store>().and_then(|store| {
            store
                .in_core_group(&key)
                .find_map(|tab| match &tab.location {
                    Some(Location::CoreTerminal {
                        panes,
                        observe: false,
                        ..
                    }) if panes.contains(&terminal) => Some(tab.id),
                    _ => None,
                })
        });
        let tab = existing.or_else(|| {
            Store::update(cx, |store| {
                store.open_core(
                    &key,
                    Some(Location::CoreTerminal {
                        panes: Panes::single(terminal.clone()),
                        observe: false,
                        name: None,
                    }),
                )
            })
        });
        if let Some(tab) = tab {
            self.sync_core_views(cx);
            self.show_core_pane(tab, &terminal, window, cx);
        } else {
            self.show_flash(
                crate::browser::tab_open_failure(cx, fl!("core-terminals-too-many-tabs")),
                cx,
            );
        }
    }

    /// The click's group document does not list the member yet, so the row it
    /// came from is older than the Core's answer.
    fn show_member_stale(&mut self, terminal_id: &str, cx: &mut Context<Self>) {
        self.show_flash(
            Flash::warning(fl!("core-workspace-member-stale", terminal = terminal_id)),
            cx,
        );
    }

    pub(crate) fn open_core_workspace_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.open_menu(window, cx) {
            return;
        }
        self.menu.page = Some(Page::CoreWorkspaceCreate);
        self.core_terminals.workspace_ui.open(None);
        let mut input = DialogInput::new(String::new());
        input.label = Some(fl!("workspace-dialog-name").into());
        self.menu.input = Some(input);
        cx.notify();
    }

    pub(crate) fn open_core_workspace_rename(
        &mut self,
        id: Uuid,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((target, label)) = self
            .core_workspace_target(id, cx)
            .map(|(target, row)| (target, row.label.clone()))
        else {
            return;
        };
        if !self.open_menu(window, cx) {
            return;
        }
        self.menu.page = Some(Page::CoreWorkspaceRename);
        self.core_terminals.workspace_ui.open(Some(target));
        let mut input = DialogInput::new(label);
        input.label = Some(fl!("workspace-dialog-name").into());
        self.menu.input = Some(input);
        cx.notify();
    }

    pub(crate) fn open_core_workspace_delete(
        &mut self,
        id: Uuid,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((target, _)) = self.core_workspace_target(id, cx) else {
            return;
        };
        if !self.open_menu(window, cx) {
            return;
        }
        self.menu.page = Some(Page::CoreWorkspaceDelete);
        self.core_terminals.workspace_ui.open(Some(target));
        cx.notify();
    }

    pub(crate) fn open_core_workspace_actions(
        &mut self,
        id: Uuid,
        anchor: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((target, _)) = self.core_workspace_target(id, cx) else {
            return;
        };
        if !self.open_menu(window, cx) {
            return;
        }
        self.menu.anchor = anchor;
        self.menu.page = Some(Page::CoreWorkspaceActions);
        self.core_terminals.workspace_ui.open(Some(target));
        cx.notify();
    }

    pub(crate) fn cycle_core_workspace_action(&mut self, forward: bool, cx: &mut Context<Self>) {
        if self.menu.page != Some(Page::CoreWorkspaceActions) {
            return;
        }
        let state = &mut self.core_terminals.workspace_ui;
        state.selected = state.selected.step(forward);
        cx.notify();
    }

    fn hover_core_workspace_action(
        &mut self,
        action: MenuAction,
        hovered: bool,
        cx: &mut Context<Self>,
    ) {
        if hovered && self.menu.page == Some(Page::CoreWorkspaceActions) {
            self.core_terminals.workspace_ui.selected = action;
            cx.notify();
        }
    }

    /// Whether an edit this window submitted is still waiting on its worker.
    /// A move's answer lays the pane out afterwards, so a test reads the same
    /// state the tick does. Its only readers are the unix-gated move tests.
    #[cfg(all(test, unix))]
    pub(crate) fn core_workspace_edit_pending(&self) -> bool {
        self.core_terminals.workspace_ui.pending.is_some()
    }

    pub(crate) fn core_workspace_delete_selected(&self) -> bool {
        self.menu.page == Some(Page::CoreWorkspaceActions)
            && self.core_terminals.workspace_ui.selected == MenuAction::Delete
    }

    pub(crate) fn activate_selected_core_workspace_action(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.activate_core_workspace_action(self.core_terminals.workspace_ui.selected, window, cx);
    }

    fn activate_core_workspace_action(
        &mut self,
        action: MenuAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu.page != Some(Page::CoreWorkspaceActions) {
            return;
        }
        let Some(target) = self.core_terminals.workspace_ui.target else {
            return;
        };
        let archived = match self.core_workspace_target(target.id, cx) {
            Some((current, row)) if current == target => row.archived,
            _ => return,
        };
        match action {
            MenuAction::Rename => self.open_core_workspace_rename(target.id, window, cx),
            MenuAction::Archive => {
                if self.core_terminals.workspace_ui.pending.is_some() {
                    self.menu.error = Some(fl!("core-workspace-editing"));
                    cx.notify();
                    return;
                }
                self.toggle_core_workspace_archive(target.id, archived, cx);
                if self.core_terminals.workspace_ui.pending.is_some() {
                    self.dismiss_menu(window, cx);
                }
            }
            MenuAction::Delete => self.open_core_workspace_delete(target.id, window, cx),
        }
    }

    fn toggle_core_workspace_archive(
        &mut self,
        id: Uuid,
        was_archived: bool,
        cx: &mut Context<Self>,
    ) {
        let current = match self.core_workspace_access(cx) {
            Access::Ready(document) => document
                .value
                .workspaces()
                .iter()
                .find(|row| row.id == id)
                .map(|row| row.archived),
            Access::Error(_) | Access::Missing => None,
        };
        if current != Some(was_archived) {
            self.menu.error = Some(fl!("core-workspace-changed"));
            cx.notify();
            return;
        }
        self.submit_core_workspace_edit(
            edit::Edit::Archive {
                id,
                archived: !was_archived,
            },
            None,
            None,
            cx,
        );
    }

    pub(crate) fn submit_core_workspace_dialog(&mut self, cx: &mut Context<Self>) {
        if self.core_terminals.workspace_ui.pending.is_some() {
            return;
        }
        let edit = match self.menu.page {
            Some(Page::CoreWorkspaceCreate | Page::CoreWorkspaceRename) => {
                let Some(input) = self
                    .menu
                    .input
                    .as_ref()
                    .filter(|input| input.marked.is_none() && !input.text.trim().is_empty())
                else {
                    return;
                };
                let label = input.text.trim().to_owned();
                if self.menu.page == Some(Page::CoreWorkspaceCreate) {
                    edit::Edit::Create {
                        id: Uuid::new_v4(),
                        label,
                    }
                } else {
                    let Some(target) = self.core_terminals.workspace_ui.target else {
                        return;
                    };
                    edit::Edit::Rename {
                        id: target.id,
                        label,
                    }
                }
            }
            Some(Page::CoreWorkspaceDelete) => {
                let Some(target) = self.core_terminals.workspace_ui.target else {
                    return;
                };
                edit::Edit::Delete { id: target.id }
            }
            _ => return,
        };
        self.submit_core_workspace_edit(edit, None, None, cx);
    }

    /// Sends one edit to the `core-workspace-edit` worker. A pane move carries
    /// the layout its answer applies, and an add the notice its answer shows;
    /// every other edit's answer is the write itself.
    fn submit_core_workspace_edit(
        &mut self,
        edit: edit::Edit,
        movement: Option<movement::Movement>,
        notice: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        if self.core_terminals.workspace_ui.pending.is_some() {
            self.menu.error = Some(fl!("core-workspace-editing"));
            cx.notify();
            return;
        }
        let base = match self.core_workspace_access(cx) {
            Access::Ready(base) => base,
            Access::Error(error) => {
                self.menu.error = Some(fl!(
                    "core-workspace-error",
                    reason = bounded(&error.to_string())
                ));
                cx.notify();
                return;
            }
            Access::Missing => {
                self.menu.error = Some(fl!("core-workspace-stale"));
                cx.notify();
                return;
            }
        };
        if let Some(target) = self.core_terminals.workspace_ui.target
            && matches!(edit, edit::Edit::Rename { .. } | edit::Edit::Delete { .. })
            && self
                .core_workspace_target(target.id, cx)
                .is_none_or(|(current, _)| current != target)
        {
            self.menu.error = Some(fl!("core-workspace-changed"));
            cx.notify();
            return;
        }
        let version = base.version;
        let base = base.clone();
        let Some(backend) = self
            .core_terminals
            .hub
            .backend()
            .filter(|backend| !backend.core().is_lost())
            .cloned()
        else {
            self.menu.error = Some(fl!("core-workspace-connect"));
            cx.notify();
            return;
        };
        let (sender, receiver) = mpsc::sync_channel(1);
        let Some(guard) = EditGuard::begin(cx, version) else {
            self.menu.error = Some(fl!("core-workspace-uncertain"));
            cx.notify();
            return;
        };
        let dismiss_page = match &edit {
            edit::Edit::AddMember { .. }
            | edit::Edit::Archive { .. }
            | edit::Edit::MoveMember { .. }
            | edit::Edit::RemoveMember { .. } => None,
            edit::Edit::Create { .. } => Some(Page::CoreWorkspaceCreate),
            edit::Edit::Delete { .. } => Some(Page::CoreWorkspaceDelete),
            edit::Edit::Rename { .. } => Some(Page::CoreWorkspaceRename),
        };
        let dialog_generation = self.core_terminals.workspace_ui.dialog_generation;
        let worker_guard = Arc::clone(&guard);
        match std::thread::Builder::new()
            .name("core-workspace-edit".into())
            .spawn(move || {
                let outcome = edit::apply(backend.core(), base, &edit).map(|_| ());
                EditGuard::finish(&worker_guard, version, &outcome);
                let _ = sender.send(outcome);
            }) {
            Ok(_) => {
                self.core_terminals.workspace_ui.pending = Some(Pending {
                    dialog_generation,
                    dismiss_page,
                    movement,
                    notice,
                    receiver,
                });
                self.menu.error = None;
            }
            Err(error) => {
                EditGuard::clear(&guard, version);
                self.core_workspace_edit_error(
                    fl!(
                        "core-workspace-worker-error",
                        reason = bounded(&error.to_string())
                    ),
                    dismiss_page,
                    dialog_generation,
                    cx,
                );
            }
        }
        cx.notify();
    }

    pub(crate) fn poll_core_workspace_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pending) = self.core_terminals.workspace_ui.pending.as_ref() else {
            return;
        };
        let dismiss_page = pending.dismiss_page;
        let dialog_generation = pending.dialog_generation;
        let movement = pending.movement.clone();
        let notice = pending.notice.clone();
        let outcome = match pending.receiver.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.core_terminals.workspace_ui.pending = None;
                self.core_workspace_edit_error(
                    fl!("core-workspace-worker-lost"),
                    dismiss_page,
                    dialog_generation,
                    cx,
                );
                return;
            }
        };
        self.core_terminals.workspace_ui.pending = None;
        match outcome {
            // A move's layout waits for this answer: the write has confirmed, so
            // the pane may arrive in its new group now.
            Ok(()) if movement.is_some() => {
                if let Some(movement) = movement {
                    self.finish_core_move(movement, window, cx);
                }
            }
            Ok(())
                if dismiss_page.is_some()
                    && self.menu.page == dismiss_page
                    && self.core_terminals.workspace_ui.dialog_generation == dialog_generation =>
            {
                self.dismiss_menu(window, cx)
            }
            Ok(()) => {
                if let Some(notice) = notice {
                    self.show_flash(Flash::success(notice), cx);
                }
                cx.notify();
            }
            Err(error) => {
                let unknown = matches!(&error, edit::Error::WriteUnknown { .. });
                self.core_workspace_edit_error(
                    if unknown {
                        fl!(
                            "core-workspace-unknown",
                            reason = bounded(&error.to_string())
                        )
                    } else {
                        bounded(&error.to_string())
                    },
                    dismiss_page,
                    dialog_generation,
                    cx,
                );
            }
        }
    }

    fn core_workspace_edit_error(
        &mut self,
        message: String,
        dismiss_page: Option<Page>,
        dialog_generation: u64,
        cx: &mut Context<Self>,
    ) {
        if dismiss_page.is_some()
            && self.menu.page == dismiss_page
            && self.core_terminals.workspace_ui.dialog_generation == dialog_generation
        {
            self.menu.error = Some(message);
            cx.notify();
        } else {
            self.show_flash(Flash::warning(message), cx);
        }
    }
}

fn bounded(message: &str) -> String {
    message.chars().take(300).collect()
}

/// The name a Core terminal row shows: its name, then its title, then its id.
fn terminal_label(info: &TerminalInfo, terminal_id: &str) -> String {
    safe_text(
        info.name
            .as_deref()
            .or(info.title.as_deref())
            .unwrap_or(terminal_id),
        300,
    )
}

#[cfg(test)]
mod tests;
