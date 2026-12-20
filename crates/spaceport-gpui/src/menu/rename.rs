// ABOUTME: Shares the pane and tab rename dialog's submit and poll flow.
// ABOUTME: Keeps each target's validation, request method and inbox slot its own.
//! Renaming a pane or a tab: both menus edit one draft, send one request and
//! wait for one answer, so that flow lives here. What each target validates,
//! the request it sends and the inbox slot its answer lands in stay with
//! `crate::pane_menu` and `crate::tab_menu`.

use crate::SpaceportWindow;
use crate::search_input::SearchInput;
use crate::state::RenameResult;
use gpui::{prelude::*, *};
use spaceport_client::Method;

/// Which menu's rename dialog a submit or poll drives. It decides what the
/// target validates, which request is sent and where the answer lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Pane,
    Tab,
}

impl SpaceportWindow {
    /// The rename dialog's draft, when `target`'s menu opened one.
    fn rename_input(&self, target: Target) -> Option<&Entity<SearchInput>> {
        match target {
            Target::Pane => self.menu.pane.as_ref()?.input.as_ref(),
            Target::Tab => self.menu.tab.as_ref()?.input.as_ref(),
        }
    }

    /// The request `target`'s rename dialog is waiting on.
    fn rename_pending(&self, target: Target) -> Option<&str> {
        match target {
            Target::Pane => self.menu.pane.as_ref()?.pending.as_deref(),
            Target::Tab => self.menu.tab.as_ref()?.pending.as_deref(),
        }
    }

    /// Whether `target`'s menu still names what it captured, in this window's
    /// current connection and snapshot.
    fn rename_target_current(&self, target: Target) -> crate::Result<()> {
        match target {
            Target::Pane => self.validate_pane_target().map(drop),
            Target::Tab => self.validate_tab_target().map(drop),
        }
    }

    /// The boot and params `target`'s rename sends, validated against the
    /// snapshot this window still holds.
    fn rename_request(
        &self,
        target: Target,
        label: &str,
    ) -> crate::Result<(String, serde_json::Value)> {
        match target {
            Target::Pane => {
                let pane = self.validate_pane_target()?;
                Ok((pane.boot.clone(), pane.rename_params(label)))
            }
            Target::Tab => {
                let tab = self.validate_tab_target()?;
                Ok((tab.boot.clone(), tab.rename_params(label)?))
            }
        }
    }

    /// Sets the request `target`'s rename dialog waits on.
    fn set_rename_pending(&mut self, target: Target, request: String) {
        match target {
            Target::Pane => {
                if let Some(pane) = &mut self.menu.pane {
                    pane.pending = Some(request);
                }
            }
            Target::Tab => {
                if let Some(tab) = &mut self.menu.tab {
                    tab.pending = Some(request);
                }
            }
        }
    }

    /// Shows `error` under `target`'s menu, or clears the one its last submit
    /// earned, and redraws it.
    fn set_rename_error(&mut self, target: Target, error: Option<String>, cx: &mut Context<Self>) {
        match target {
            Target::Pane => {
                if let Some(pane) = &mut self.menu.pane {
                    pane.error = error;
                }
            }
            Target::Tab => {
                if let Some(tab) = &mut self.menu.tab {
                    tab.error = error;
                }
            }
        }
        cx.notify();
    }

    /// Drops `target`'s pending rename and puts the caret back in its draft,
    /// so a refusal reads where the name was typed.
    fn abandon_rename(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let input = match target {
            Target::Pane => self.menu.pane.as_mut().and_then(|pane| {
                pane.pending = None;
                pane.input.clone()
            }),
            Target::Tab => self.menu.tab.as_mut().and_then(|tab| {
                tab.pending = None;
                tab.input.clone()
            }),
        };
        if let Some(input) = input {
            window.focus(&input.read(cx).focus.clone(), cx);
        }
        cx.notify();
    }

    /// Submits the name `target`'s dialog edited, installing the request in
    /// the reducer's inbox under the same lock so even an immediate reply is
    /// retained.
    pub(crate) fn submit_rename(
        &mut self,
        target: Target,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(input) = self.rename_input(target).cloned() else {
            return;
        };
        if self.rename_pending(target).is_some() || input.read(cx).is_composing() {
            return;
        }
        let result = (|| {
            let (boot, params) = self.rename_request(target, input.read(cx).text())?;
            if !self.input_ready()
                || self
                    .live
                    .surface
                    .as_ref()
                    .is_some_and(|s| s.popup.is_some())
            {
                return Err(crate::Error::ConnectionNotReady);
            }
            let endpoint = &self.endpoints[self.selected_endpoint];
            let handle = endpoint
                .connection
                .handle
                .as_ref()
                .ok_or(crate::Error::NotConnected)?;
            let mut inbox = endpoint
                .connection
                .inbox
                .try_lock()
                .map_err(|_| crate::Error::ConnectionBusy)?;
            let method = match target {
                Target::Pane => Method::PaneRename,
                Target::Tab => Method::TabRename,
            };
            let request = handle.request(&boot, method, params)?;
            let slot = RenameResult {
                request: request.clone(),
                result: None,
            };
            match target {
                Target::Pane => inbox.pane_rename = Some(slot),
                Target::Tab => inbox.tab_rename = Some(slot),
            }
            Ok::<_, crate::Error>(request)
        })();
        match result {
            Ok(request) => {
                self.set_rename_pending(target, request);
                window.focus(&self.menu.focus, cx);
                self.set_rename_error(target, None, cx);
            }
            Err(error) => self.set_rename_error(target, Some(error.to_string()), cx),
        }
    }

    /// Settles `target`'s rename dialog with the daemon's answer to the
    /// request it is waiting on.
    pub(crate) fn poll_rename(
        &mut self,
        target: Target,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(request) = self.rename_pending(target) else {
            return;
        };
        // A target this window refuses is not the daemon's answer: report it
        // here, where the slot still holds no result.
        if let Err(error) = self.rename_target_current(target) {
            self.abandon_rename(target, window, cx);
            self.set_rename_error(target, Some(error.to_string()), cx);
            return;
        }
        let answer = match target {
            Target::Pane => self.live.pane_rename.as_ref(),
            Target::Tab => self.live.tab_rename.as_ref(),
        };
        let result = answer
            .filter(|rename| rename.request == request)
            .and_then(|rename| rename.result.clone());
        match result {
            Some(Ok(())) => self.dismiss_menu(window, cx),
            Some(Err(error)) => {
                self.abandon_rename(target, window, cx);
                self.set_rename_error(target, Some(error.to_string()), cx);
            }
            None => {}
        }
    }
}
