//! Moving a pane into a tab of another Core group. Grouping is presentation:
//! the document's membership moves in one compare-and-set write, and the pane
//! is laid out once Core confirms it, keeping its view and its worker. Nothing
//! here starts, ends or re-attaches a terminal.

use super::super::{Mismatch, layout, observation};
use super::member_address;
use crate::{
    SpaceportWindow,
    browser::{CoreGroupKey, Store, TabId},
    i18n::fl,
    window::Flash,
};
use gpui::{prelude::*, *};
use spaceport_backend::TerminalId;

/// A pane move whose layout waits for the document write to confirm: the pane,
/// the tab it leaves, and the tab it lands in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::core_terminals) struct Movement {
    pub(in crate::core_terminals) from: TabId,
    pub(in crate::core_terminals) terminal: TerminalId,
    pub(in crate::core_terminals) to: TabId,
}

/// Where a pick in the move page sends the pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::core_terminals) enum MovePlace {
    /// A tab of the pane's own group, which the layout moves now.
    OwnGroup,
    /// A tab of another group of the same scope: the document moves the
    /// membership first, and the layout follows the confirmed write.
    OtherGroup {
        from: CoreGroupKey,
        to: CoreGroupKey,
    },
    /// A tab this pane cannot go to.
    Nowhere,
}

impl SpaceportWindow {
    /// Where a pick of `to` in the move page sends the pane shown in `from`.
    pub(in crate::core_terminals) fn core_move_place(
        &self,
        from: TabId,
        to: TabId,
        cx: &App,
    ) -> MovePlace {
        let Some(store) = cx.try_global::<Store>() else {
            return MovePlace::Nowhere;
        };
        let (Some(source), Some(target)) = (store.get(from), store.get(to)) else {
            return MovePlace::Nowhere;
        };
        // Two scopes are two documents: no one edit moves a member between them.
        if source.scope != target.scope {
            return MovePlace::Nowhere;
        }
        match (source.core_group(), target.core_group()) {
            (Some(from), Some(to)) if from != to => MovePlace::OtherGroup { from, to },
            (Some(_), Some(_)) => MovePlace::OwnGroup,
            // A legacy scope keeps no groups: the tab's workspace is its group.
            (None, None) if source.workspace_id == target.workspace_id => MovePlace::OwnGroup,
            _ => MovePlace::Nowhere,
        }
    }

    /// What a fresh observation says `key`'s group counts of `terminal`:
    /// `Some(true)` a member, `Some(false)` not one, and `None` when no fresh
    /// observation holds the group, which is no place to name a member for.
    pub(in crate::core_terminals) fn core_group_holds(
        &self,
        key: &CoreGroupKey,
        terminal: &TerminalId,
        cx: &App,
    ) -> Option<bool> {
        let row = self.core_group_workspace(key, cx)?;
        // The pane's address spells a machine's current name, so the member it
        // matches is the one that kept the same permanent machine id.
        let machine_id = member_address::permanent_id(
            terminal.as_str(),
            crate::core_terminals::machine_catalog(cx),
        );
        Some(row.members.iter().any(|member| {
            member.same_terminal(key.hub_core_id(), machine_id.as_deref(), terminal.as_str())
        }))
    }

    /// Whether the layout can take `terminal` out of `from` and into `to` as
    /// [`Self::move_core_pane`] reads it: both tabs drive their panes, and the
    /// tab it leaves keeps one. A pick this refuses writes no document, so a
    /// mirror or a lone pane never leaves the membership disagreeing.
    pub(in crate::core_terminals) fn core_move_layout_holds(
        &self,
        from: TabId,
        terminal: &TerminalId,
        to: TabId,
        cx: &App,
    ) -> bool {
        let Some((panes, mirror)) = layout(from, cx) else {
            return false;
        };
        if mirror || panes.len() <= 1 || !panes.contains(terminal) {
            return false;
        }
        layout(to, cx).is_some_and(|(_, mirror)| !mirror)
    }

    /// Submits the one document edit that takes `movement`'s membership from
    /// `from_group` and gives it to `to_group`. The pane is laid out only once
    /// Core confirms the write, so no frame shows a membership it does not hold.
    pub(in crate::core_terminals) fn submit_core_move_to_group(
        &mut self,
        movement: Movement,
        from_group: CoreGroupKey,
        to_group: CoreGroupKey,
        cx: &mut Context<Self>,
    ) {
        let core_id = from_group.hub_core_id();
        // Identity only: the edit refuses a dropped connection itself, and says
        // to connect rather than to wait. A member the observation lists is one
        // this window can name.
        let local = matches!(
            self.core_terminals.hub.backend_for(core_id),
            Ok(_) | Err(Mismatch::Lost)
        );
        let observed = cx
            .try_global::<observation::Observation>()
            .is_some_and(|observation| {
                observation
                    .projection()
                    .observes(core_id, movement.terminal.as_str())
            });
        if !local || !observed {
            self.show_flash(Flash::warning(fl!("core-workspace-stale")), cx);
            return;
        }
        let edit = super::edit::Edit::MoveMember {
            from: from_group.group_id(),
            to: to_group.group_id(),
            core_id: core_id.to_owned(),
            terminal_id: movement.terminal.to_string(),
            machine_id: member_address::permanent_id(
                movement.terminal.as_str(),
                crate::core_terminals::machine_catalog(cx),
            ),
        };
        self.submit_core_workspace_edit(edit, Some(movement), None, cx);
        // The menu closed as the row was picked, so a refusal answered here has
        // no field to show it in.
        if let Some(error) = self.menu.error.take() {
            self.show_flash(Flash::warning(error), cx);
        }
    }

    /// Lays out a move Core confirmed: the pane arrives in its new group's tab
    /// and the window shows that group. A tab closed in the tick the write took
    /// leaves the pane where it is, and the sidebar's rows repair the document.
    pub(in crate::core_terminals) fn finish_core_move(
        &mut self,
        movement: Movement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.move_core_pane(movement.from, &movement.terminal, movement.to, window, cx) {
            self.show_flash(Flash::warning(fl!("core-terminals-move-failed")), cx);
        }
        cx.notify();
    }
}
