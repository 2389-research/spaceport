//! Running a chosen row: commands, Go To destinations, projects, and the
//! daemon custom commands a shortcut also reaches.

use super::{
    Action, Error, Frecency, Palette, Target, core_row_ready, destination_exists, frecency,
};
use crate::{NavigationTarget, Result, SpaceportWindow, browser::TabId};
use gpui::*;
use spaceport_client::{Method, protocol::ClientShellCommandAction};

impl SpaceportWindow {
    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 122 lines")]
    pub(super) fn activate_palette(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A click chooses a row without moving the selection there, so
        // select it now: Resume Palette reopens on the row actually chosen.
        if let Some(palette) = &mut self.menu.palette {
            let chosen = action.identity();
            if let Some(row) = palette
                .filtered
                .iter()
                .position(|hit| palette.entries[hit.index].action.identity() == chosen)
            {
                palette.selected = row;
            }
        }
        let action = match action {
            Action::Note {
                endpoint,
                boot,
                workspace,
            } => Action::Go {
                endpoint,
                boot,
                target: NavigationTarget::Workspace(workspace),
            },
            action => action,
        };
        if self.menu.palette.as_ref().is_none_or(Palette::busy) {
            return;
        }
        // Found by identity, so a note row counts as its workspace.
        let identity = action.identity();
        let remembered = self.menu.palette.as_ref().and_then(|palette| {
            palette
                .entries
                .iter()
                .find(|entry| entry.action.identity() == identity)
                .and_then(|entry| entry.frecency.clone())
        });
        let remember = |cx: &mut Context<Self>| {
            if let Some(key) = remembered {
                Frecency::update(cx, |history| history.visit(key, frecency::now()));
            }
        };
        if !self.menu_target_current() {
            if let Some(palette) = &mut self.menu.palette {
                palette.error = Some(crate::i18n::fl!("palette-go-to-connection-changed"));
            }
            cx.notify();
            return;
        }
        if self.rex_visible(cx) && !matches!(action, Action::Native(_) | Action::Go { .. }) {
            if let Some(palette) = &mut self.menu.palette {
                palette.error = Some(crate::i18n::fl!("sidebar-rex-title"));
            }
            cx.notify();
            return;
        }
        if let Action::Native(command) = action {
            self.dismiss_menu(window, cx);
            self.command(command, window, cx);
            return;
        }
        if let Action::Project(project) = action {
            remember(cx);
            self.activate_project(project, window, cx);
            return;
        }
        if let Action::NewProject(project) = action {
            self.create_project(project, window, cx);
            return;
        }
        if let Action::Go {
            endpoint,
            boot,
            target,
        } = &action
        {
            match self.go_to_ready(endpoint, boot, target.as_deref()) {
                Ok(selected) => {
                    remember(cx);
                    self.dismiss_menu(window, cx);
                    if selected && !self.rex_visible(cx) {
                        self.navigate(target.as_deref(), cx);
                    } else {
                        self.navigate_endpoint(endpoint, target.as_deref(), cx);
                    }
                }
                Err(error) => {
                    if let Some(palette) = &mut self.menu.palette {
                        palette.error = Some(error.to_string());
                    }
                    cx.notify();
                }
            }
            return;
        }
        if let Action::Core {
            endpoint,
            tab,
            terminal,
        } = &action
        {
            match core_row_ready(endpoint, *tab, terminal.as_deref(), self, cx) {
                Ok(destination) => {
                    self.dismiss_menu(window, cx);
                    match destination {
                        Some((tab, terminal)) => {
                            self.show_core_pane(tab, &terminal, window, cx);
                        }
                        None => self.show_browser_tab(TabId::from(*tab), window, cx),
                    }
                }
                Err(error) => {
                    if let Some(palette) = &mut self.menu.palette {
                        palette.error = Some(error.to_string());
                    }
                    cx.notify();
                }
            }
            return;
        }
        let result: Result<_> = (|| {
            if !self.input_ready() {
                return Err(Error::ConnectionNotReady.into());
            }
            let snapshot = self
                .live
                .snapshot
                .as_ref()
                .ok_or(crate::Error::NoSnapshot)?;
            let target = self
                .menu
                .palette
                .as_ref()
                .and_then(|p| p.target.as_ref())
                .ok_or(Error::NoSession)?;
            match &action {
                Action::Configured(id, action) => Ok(target.invocation(snapshot, id, *action)?),
                Action::Native(_)
                | Action::Go { .. }
                | Action::Core { .. }
                | Action::Project(_)
                | Action::NewProject(_)
                | Action::Note { .. } => unreachable!(),
            }
        })();
        match result {
            Ok(params) => {
                self.request_focus_change(Method::CommandInvoke.as_str(), None, |handle, boot| {
                    handle.request(boot, Method::CommandInvoke, params)
                });
                self.dismiss_menu(window, cx);
            }
            Err(error) => {
                if let Some(palette) = &mut self.menu.palette {
                    palette.error = Some(error.to_string());
                }
                cx.notify();
            }
        }
    }

    /// Runs a daemon custom command on the focused workspace, tab, and pane,
    /// as choosing it in the palette does; a shortcut has no palette to
    /// report a refusal in, so it reads as a local error instead.
    pub(crate) fn invoke_custom_command(
        &mut self,
        id: &str,
        action: ClientShellCommandAction,
        cx: &mut Context<Self>,
    ) {
        if self.rex_visible(cx)
            || self.live.activation.fenced()
            || !self
                .selected_endpoint()
                .is_some_and(crate::endpoint::Endpoint::surface_requested)
        {
            return;
        }
        let result: Result<_> = (|| {
            if !self.input_ready() {
                return Err(Error::ConnectionNotReady.into());
            }
            let snapshot = self
                .live
                .snapshot
                .as_ref()
                .ok_or(crate::Error::NoSnapshot)?;
            Ok(Target::capture(snapshot).invocation(snapshot, id, action)?)
        })();
        match result {
            Ok(params) => {
                self.request_focus_change(Method::CommandInvoke.as_str(), None, |handle, boot| {
                    handle.request(boot, Method::CommandInvoke, params)
                });
                self.discard_composition(cx);
            }
            Err(error) => self
                .notices
                .show(crate::notice::Cause::Command, error.to_string()),
        }
        cx.notify();
    }

    /// Checks a Go To destination against its host's current snapshot, and
    /// reports whether that host is the selected one. Another host is selected
    /// by the navigation itself, which waits for its surface when needed.
    fn go_to_ready(
        &self,
        endpoint: &str,
        boot: &str,
        target: NavigationTarget<&str>,
    ) -> Result<bool> {
        let index = self
            .endpoints
            .iter()
            .position(|e| e.id == endpoint && e.enabled())
            .ok_or(Error::HostUnavailable)?;
        let selected = index == self.selected_endpoint;
        let live = self.live_of(index);
        let snapshot = live.snapshot.as_ref().ok_or(Error::HostUnavailable)?;
        destination_exists(snapshot, boot, target)?;
        if selected && !self.input_ready() {
            return Err(Error::ConnectionNotReady.into());
        }
        Ok(selected)
    }
}
