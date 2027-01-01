// ABOUTME: Move one Rex tab into another workspace on the same device, exactly once.
// ABOUTME: Reopen the pane through the destination, never reading the old stream's end as an exit.
//! Rex moves a tab, not a client: `session.transfer_window` names the tab's own
//! window ID and the workspace asked to take it, and Rex reports the tab closed
//! in one workspace and created in the other with its block IDs unchanged. This
//! window therefore writes that one request, follows the receipt the runtime
//! keeps, and settles a lost reply from Rex's own roster instead of asking
//! again — there is no idempotency key to ask with, so a second request would
//! move a tab that has already moved.
//!
//! The stream this window held ran through the source workspace and ends with
//! the tab. It is released rather than read: its end is a move, not a program
//! exiting, and the pane types again only once a fresh stream through the
//! destination has painted a frame.

use super::{Health, Key, Monitor, tab_menu::Target};
use crate::{SpaceportWindow, i18n::fl, window::Flash};
use gpui::{AppContext, Context, Window};
use spaceport_rex_runtime::operation::{self, Applied, Error, Intent, Receipt, Ticket};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

/// The most panes one device remembers as moving, and the most workspaces it
/// remembers emptying: both describe tabs that just moved, so a device that
/// keeps moving tabs cannot grow them without bound.
const MAX_MOVING: usize = 64;
const MAX_EMPTIED: usize = 8;

/// The identity of the move a window started, so an answer is recorded only
/// for the menu that asked for that move.
static NEXT_MOVE: AtomicU64 = AtomicU64::new(1);

/// What one move was asked of: the tab and the workspace it leaves, captured
/// when the request was recorded, and the workspace it goes to. The answer is
/// read against these even when the menu closed while Rex was working.
pub(super) struct Asked {
    pub(super) target: Target,
    /// Whether the tab was the only one there, so the workspace is left empty.
    pub(super) emptied: bool,
    pub(super) to_label: String,
}

/// The sentence a person reads for a move this window refused before asking
/// Rex. A tab or workspace another client took is named, because where it is
/// now is the thing to look at.
fn refused(error: &Error, tab: &Target, to: &str) -> String {
    match error {
        Error::Busy | Error::Pending => error.to_string(),
        Error::Gone | Error::TabGone => fl!(
            "rex-tab-menu-move-elsewhere",
            tab = tab.label.clone(),
            source = tab.space_label.clone()
        ),
        Error::NoDestination => fl!(
            "rex-tab-menu-move-no-destination",
            destination = to.to_owned(),
            tab = tab.label.clone(),
            source = tab.space_label.clone()
        ),
        Error::Unverified => fl!("rex-tab-menu-move-reconnect"),
    }
}

impl Monitor {
    /// Record a move of the tab `tab` names into the workspace `to`, on the
    /// fleet this device last verified. Refuses when the device is not live or
    /// has no verified identity, when another client took the tab out of its
    /// workspace, when the destination left the roster, or while a request is
    /// already out.
    pub(super) fn reserve_move(&mut self, tab: &Target, to: &str) -> Result<Ticket, Error> {
        if self.session.health() != Health::Live {
            return Err(Error::Unverified);
        }
        let Some(observation) = self.observation.as_ref() else {
            return Err(Error::Unverified);
        };
        let Some(window) = tab.window.clone() else {
            return Err(Error::TabGone);
        };
        // The tab is only there if the roster still files one of its panes in
        // that window of that workspace: another client may have moved it.
        let holds_tab = observation.spaces.iter().any(|space| {
            space.id == tab.space
                && space
                    .tabs
                    .iter()
                    .any(|candidate| candidate.id.as_deref() == Some(window.as_ref()))
                && space.tabs.iter().any(|candidate| candidate.holds(&tab.key))
        });
        if !holds_tab {
            return Err(Error::TabGone);
        }
        // Both workspaces are on this device, so the destination is one row of
        // the roster this request is recorded against.
        if !observation
            .spaces
            .iter()
            .any(|space| space.id.as_ref() == to && space.id != tab.space)
        {
            return Err(Error::NoDestination);
        }
        let pin = self.session.identity().ok_or(Error::Unverified)?;
        let target = self
            .device
            .as_ref()
            .map(|device| device.as_str().to_owned())
            .ok_or(Error::Unverified)?;
        let intent = Intent::record_transfer(
            target,
            pin,
            tab.space.clone(),
            window,
            to.into(),
            observation.spaces.iter().map(|space| space.id.clone()),
        );
        self.session.begin(intent).ok_or(Error::Unverified)
    }

    /// Whether `key` is a pane whose tab is being moved, so its stream's end
    /// is the move and never a program exiting.
    pub(super) fn moving(&self, key: &Key) -> bool {
        self.moving.iter().any(|moved| moved == key)
    }

    /// Stop treating `key` as moving, once its stream's end has been read as
    /// the move it is.
    pub(super) fn moved_away(&mut self, key: &Key) {
        self.moving.retain(|moved| moved != key);
    }

    /// Whether the block `key` belongs to is one a move reopened, whose keys
    /// reach the shell only after the new stream paints.
    pub(super) fn reopening(&self, key: &Key) -> bool {
        self.reopening.iter().any(|block| block == &key.1)
    }

    /// The new stream painted, so the pane types again: nothing about it is a
    /// reopened stream any more.
    pub(super) fn reopened(&mut self, key: &Key) {
        self.reopening.retain(|block| block != &key.1);
    }

    /// Record what a moved tab means for this device: its panes' streams end
    /// as a move, the destination's stream is the one that types, and the
    /// workspace left behind says what became of its only tab.
    pub(super) fn moved_tab(&mut self, asked: &Asked) {
        self.moving.extend(asked.target.panes.iter().cloned());
        trim(&mut self.moving, MAX_MOVING);
        self.reopening
            .extend(asked.target.panes.iter().map(|key| key.1.clone()));
        trim(&mut self.reopening, MAX_MOVING);
        if asked.emptied {
            let emptied = super::Emptied {
                from: asked.target.space.clone(),
                to: asked.to_label.clone(),
            };
            self.emptied.retain(|left| left.from != emptied.from);
            self.emptied.push(emptied);
            trim(&mut self.emptied, MAX_EMPTIED);
        }
    }

    /// What the workspace `window` draws says when its only tab moved away:
    /// Rex kept the workspace, and nothing was closed to empty it.
    pub(super) fn emptied_space(&self, window: gpui::WindowId) -> Option<String> {
        let space = self.place(window)?.space()?;
        let listed = self
            .observation
            .as_ref()?
            .spaces
            .iter()
            .find(|candidate| &candidate.id == space)?;
        if !listed.tabs.is_empty() {
            return None;
        }
        let emptied = self
            .emptied
            .iter()
            .rev()
            .find(|emptied| &emptied.from == space)?;
        Some(fl!("sidebar-rex-space-emptied", other = emptied.to.clone()))
    }

    /// Forget what a fresh roster has filled again: a workspace that holds a
    /// tab is no workspace a tab moved out of.
    pub(super) fn forget_filled(&mut self) {
        let Some(observation) = self.observation.as_ref() else {
            return;
        };
        let filled: Vec<Arc<str>> = observation
            .spaces
            .iter()
            .filter(|space| !space.tabs.is_empty())
            .map(|space| space.id.clone())
            .collect();
        self.emptied
            .retain(|emptied| !filled.iter().any(|id| id == &emptied.from));
    }
}

/// Keep the newest `most` entries of a bounded record.
fn trim<T>(record: &mut Vec<T>, most: usize) {
    if record.len() > most {
        record.drain(..record.len() - most);
    }
}

/// Settle and release a move whose originating window closed before Rex replied.
fn settle_detached_move(
    device: Option<&str>,
    asked: &Asked,
    ticket: &Ticket,
    result: &Result<Applied, Receipt>,
    cx: &mut gpui::App,
) {
    if Monitor::settle_detached(device, ticket, result, cx)
        && matches!(result, Ok(Applied::Moved(_)))
        && let Some(monitor) = Monitor::find_mut(device, cx)
    {
        monitor.moved_tab(asked);
        monitor.release_moved_input();
    }
}

impl SpaceportWindow {
    /// Send the move the picker names once, under the device's operation
    /// ledger, and report a refusal before dispatch. The answer settles on the
    /// device that asked and in the menu that asked for it.
    pub(crate) fn send_rex_move(
        &mut self,
        device: Option<&str>,
        target: &Target,
        to: &Arc<str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), Error> {
        if self
            .menu
            .rex_tab
            .as_ref()
            .is_some_and(|tab| tab.moving.is_some())
        {
            return Err(Error::Pending);
        }
        let to_label = Monitor::find(device, cx)
            .and_then(|monitor| monitor.space_label(to))
            .unwrap_or_else(|| to.to_string());
        let prepared = {
            let Some(monitor) = Monitor::find_mut(device, cx) else {
                let message = refused(&Error::Unverified, target, &to_label);
                self.show_flash(Flash::warning(message), cx);
                return Err(Error::Unverified);
            };
            if monitor.operation().ticket().is_some() {
                Err(Error::Pending)
            } else {
                let resolved = monitor
                    .device
                    .as_ref()
                    .map(|device| device.as_str().to_owned());
                // Read before the roster changes: after the move the workspace
                // has no tab left to count.
                let emptied = monitor.holds_one_tab(&target.space);
                match monitor.reserve_move(target, to) {
                    Ok(ticket) => Ok((resolved, emptied, ticket)),
                    Err(error) => {
                        monitor.session.refuse(error.clone());
                        Err(error)
                    }
                }
            }
        };
        let (device, emptied, ticket) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                let message = refused(&error, target, &to_label);
                self.show_flash(Flash::warning(message), cx);
                return Err(error);
            }
        };
        let Some(finished) = cx
            .has_global::<crate::menu::devices::RexDevices>()
            .then(|| {
                cx.global_mut::<crate::menu::devices::RexDevices>()
                    .track_input()
            })
            .flatten()
        else {
            if let Some(monitor) = Monitor::find_mut(device.as_deref(), cx) {
                monitor.session.refuse(Error::Busy);
            }
            let message = refused(&Error::Busy, target, &to_label);
            self.show_flash(Flash::warning(message), cx);
            return Err(Error::Busy);
        };
        let asked = Asked {
            target: target.clone(),
            emptied,
            to_label,
        };
        let id = NEXT_MOVE.fetch_add(1, Ordering::Relaxed);
        if let Some(tab) = &mut self.menu.rex_tab {
            tab.moving = Some(id);
        }
        cx.notify();
        let job = cx.background_spawn({
            let ticket = ticket.clone();
            async move {
                let _finished = finished;
                operation::apply(ticket.intent(), &ticket.reservation())
            }
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            let updated = this.update_in(cx, |this, window, cx| {
                this.finish_rex_move(device.as_deref(), id, &asked, &ticket, &result, window, cx);
            });
            if updated.is_err() {
                gpui::AsyncApp::update(cx, |cx| {
                    settle_detached_move(device.as_deref(), &asked, &ticket, &result, cx);
                });
            }
        })
        .detach();
        Ok(())
    }

    /// Move the tab a command names by exact IDs on the device that owns them:
    /// the sidebar's own gesture, asked for from outside the window.
    pub(crate) fn move_rex_tab(
        &mut self,
        device: Option<&str>,
        session_id: &str,
        window_id: &str,
        to_session_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), Error> {
        let Some(monitor) = Monitor::find(device, cx) else {
            return Err(Error::Unverified);
        };
        let Some(target) = monitor.move_target(session_id, window_id) else {
            return Err(Error::TabGone);
        };
        let to: Arc<str> = to_session_id.into();
        self.send_rex_move(device, &target, &to, window, cx)
    }

    /// Record what became of the move on the device that asked, then show what
    /// a person reads: the workspace the move left, or the sentence for the
    /// answer Rex gave. Only the menu that asked for this move is closed by it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn finish_rex_move(
        &mut self,
        device: Option<&str>,
        id: u64,
        asked: &Asked,
        ticket: &Ticket,
        result: &Result<Applied, Receipt>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = self
            .menu
            .rex_tab
            .as_ref()
            .is_some_and(|tab| tab.moving == Some(id));
        if open && let Some(tab) = &mut self.menu.rex_tab {
            tab.moving = None;
        }
        let Some(monitor) = Monitor::find_mut(device, cx) else {
            if open {
                self.dismiss_menu(window, cx);
            }
            return;
        };
        if !monitor.session.settle(ticket, result) {
            if open {
                cx.notify();
            }
            return;
        }
        monitor.session.release();
        let flash = match result {
            Ok(Applied::Moved(_)) => {
                // The pane's old stream ends with the tab, so it is released
                // here instead of being read as a program that exited.
                monitor.moved_tab(asked);
                monitor.release_moved_input();
                None
            }
            Ok(Applied::Created(_) | Applied::Ended(_)) => {
                Some(Flash::warning(fl!("rex-tab-menu-move-unconfirmed")))
            }
            Err(Receipt::DestinationGone) => Some(Flash::warning(fl!(
                "rex-tab-menu-move-destination-gone",
                destination = asked.to_label.clone()
            ))),
            Err(Receipt::Rejected) => Some(Flash::warning(fl!(
                "rex-tab-menu-move-full",
                destination = asked.to_label.clone(),
                tab = asked.target.label.clone(),
                source = asked.target.space_label.clone()
            ))),
            Err(Receipt::Undispatched) => Some(Flash::warning(fl!("rex-tab-menu-move-reconnect"))),
            Err(Receipt::NeedsReview | Receipt::Unconfirmed(_)) => {
                Some(Flash::warning(fl!("rex-tab-menu-move-unconfirmed")))
            }
        };
        if open {
            self.dismiss_menu(window, cx);
        }
        if let Some(flash) = flash {
            self.show_flash(flash, cx);
        }
    }
}
