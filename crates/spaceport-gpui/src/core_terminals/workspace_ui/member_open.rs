//! Opening a Core group member's own terminal in this window: the tab that
//! already shows it, or a new Core terminal tab on its Core. Every refusal
//! says why, since a click that changes nothing on screen leaves a reader
//! guessing whether the member is gone, unobserved, or off a dropped Core.

use super::super::{Mismatch, observation, workspace_document::TerminalRef};
use super::{Access, member_address};
use crate::{
    SpaceportWindow,
    browser::{Location, Store},
    i18n::fl,
    window::Flash,
};
use gpui::{prelude::*, *};
use spaceport_backend::TerminalId;
use spaceport_panes::Panes;
use uuid::Uuid;

/// The Core group a member's tab is opened in, and the terminal it shows.
impl SpaceportWindow {
    /// Opens a member's own terminal, and says why when it cannot: a click
    /// that changes nothing on screen leaves the reader guessing.
    pub(super) fn open_core_workspace_member(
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
        let member = document
            .value
            .workspaces()
            .iter()
            .find(|workspace| workspace.id == group)
            .and_then(|workspace| {
                workspace
                    .members
                    .iter()
                    .find(|member| member.core_id == core_id && member.terminal_id == terminal_id)
            })
            .cloned();
        let Some(address) = self.core_member_address(member.as_ref(), terminal_id, cx) else {
            return;
        };
        let terminal_id = address.as_str();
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

    /// The address Core spells now for the member the click named, or `None`
    /// with the refusal said: the group no longer lists it, or the machine it
    /// kept an id for is not one this Core reports.
    fn core_member_address(
        &mut self,
        member: Option<&TerminalRef>,
        terminal_id: &str,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let Some(member) = member else {
            self.show_member_stale(terminal_id, cx);
            return None;
        };
        match member_address::resolve(member, crate::core_terminals::machine_catalog(cx)) {
            member_address::MemberAddress::Current(address) => Some(address),
            member_address::MemberAddress::MachineGone => {
                // Opening by the stored name could reach another machine that
                // took it, so the member fails closed instead.
                self.show_flash(
                    Flash::warning(fl!(
                        "core-workspace-member-machine-gone",
                        terminal = terminal_id
                    )),
                    cx,
                );
                None
            }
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
}
