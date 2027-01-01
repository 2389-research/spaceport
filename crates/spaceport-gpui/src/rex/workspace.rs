// ABOUTME: Start a default shell on the device selected by New Workspace.
// ABOUTME: Follow the receipt, and a lost reply, only while its original device and selection remain active.
use super::{Health, Monitor};
use crate::{SpaceportWindow, i18n::fl, menu::devices::RexDevices, window::Flash};
use gpui::{AppContext, Context, FocusHandle, Window};
use spaceport_control_protocol::protocol::rex::Receipt as Record;
use spaceport_rex_runtime::operation::{self, Applied, Intent, Ledger, Receipt, Ticket};
use std::{sync::Arc, time::Duration};

pub(crate) use spaceport_rex_runtime::operation::Error;

mod end;
pub(crate) use end::message as end_message;
#[cfg(test)]
mod tests;

/// One request this window has out for a workspace: the runtime's ticket and
/// where the selection and the keyboard sat when the user asked.
struct Request {
    origin: Origin,
    ticket: Ticket,
}

/// Where the selection and the keyboard sat when New Workspace was asked for.
/// A reply opens its terminal only while both still stand there.
#[derive(Clone)]
struct Origin {
    focus: Option<FocusHandle>,
    /// The workspace the asking window showed.
    space: Option<Arc<str>>,
    /// The window that asked, whose place in the roster the reply must find
    /// unchanged. Another window picking a pane never stands in for it.
    surface: gpui::WindowId,
}

impl Monitor {
    /// This device's operation ledger: the request it is waiting on and the
    /// receipt it last reported.
    pub(crate) fn operation(&self) -> &Ledger {
        self.session.operation()
    }

    /// The receipt the control socket reports: the request still out, else the
    /// last one that answered, else that this run asked for nothing. Only a
    /// confirmation or one named workspace carries an ID, so a reader never
    /// takes an older answer for a creation.
    pub(crate) fn workspace_receipt(&self) -> Record {
        self.operation().report()
    }

    fn reserve_workspace(
        &mut self,
        surface: gpui::WindowId,
        focus: Option<FocusHandle>,
    ) -> Option<Request> {
        if !self.visible() || self.session.health() != Health::Live {
            return None;
        }
        let pin = self.session.identity()?;
        let target = self.device.as_deref()?.to_owned();
        // The fleet as it stands now is what a lost reply is settled against,
        // so a verified observation is recorded with the intent, before the
        // request can leave.
        let intent = Intent::record(
            target,
            pin,
            self.observation
                .as_ref()?
                .spaces
                .iter()
                .map(|space| space.id.clone()),
        );
        // The one pending operation this device may hold, and the ticket the
        // runtime releases when the request settles or its epoch ends.
        let ticket = self.session.begin(intent)?;
        let origin = Origin {
            focus,
            space: self.space(surface).map(|space| space.id.clone()),
            surface,
        };
        Some(Request { origin, ticket })
    }
}

impl Origin {
    /// Whether the original session survives and the keyboard has not moved
    /// since the request. A vanished session keeps its id, so finding it in
    /// the roster is what proves the selection still means something.
    fn held(&self, window: &Window, cx: &gpui::App) -> bool {
        let Some(monitor) = Monitor::try_current(cx) else {
            return false;
        };
        let selection = monitor.space(self.surface).map(|space| &space.id) == self.space.as_ref();
        selection && window.focused(cx).as_ref() == self.focus.as_ref()
    }
}

impl SpaceportWindow {
    /// Asks Rex for a workspace, and says why when it does not even ask. A
    /// dispatched request is not a created workspace: Rex's own list confirms
    /// it, and [`Self::finish_rex_workspace`] reports a lost reply that its
    /// list could not settle as needing review.
    pub(crate) fn new_rex_workspace(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), Error> {
        let focus = window.focused(cx);
        let surface = self.window_id;
        if Monitor::current_mut(cx).operation().ticket().is_some() {
            // The request that is out keeps the receipt: this refusal replaces
            // nothing it will not settle itself.
            self.show_flash(Flash::hint(fl!("sidebar-rex-workspace-pending")), cx);
            return Err(Error::Pending);
        }
        let Some(request) = Monitor::current_mut(cx).reserve_workspace(surface, focus) else {
            Monitor::current_mut(cx).session.refuse(Error::Unverified);
            self.show_flash(Flash::warning(fl!("sidebar-rex-workspace-reconnect")), cx);
            return Err(Error::Unverified);
        };
        let Some(finished) = cx.global_mut::<RexDevices>().track_input() else {
            Monitor::current_mut(cx).session.refuse(Error::Busy);
            self.show_flash(Flash::warning(Error::Busy.to_string()), cx);
            return Err(Error::Busy);
        };
        let ticket = request.ticket.clone();
        let origin = request.origin.clone();
        let job = cx.background_spawn(async move {
            let _finished = finished;
            operation::apply(request.ticket.intent(), &request.ticket.reservation())
        });
        let timer = cx.background_executor().clone();
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            // The independent roster may arrive before or after the creation receipt.
            for attempt in 0..=50 {
                let done = this.update_in(cx, |this, window, cx| {
                    this.finish_rex_workspace(&ticket, &origin, &result, attempt == 50, window, cx)
                });
                if !matches!(done, Ok(false)) {
                    break;
                }
                timer.timer(Duration::from_millis(100)).await;
            }
        })
        .detach();
        Ok(())
    }

    fn finish_rex_workspace(
        &mut self,
        ticket: &Ticket,
        origin: &Origin,
        result: &Result<Applied, Receipt>,
        expired: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // Read first: the guard looks at the same monitor this function borrows.
        let kept = origin.held(window, cx);
        let Some(monitor) = Monitor::try_current(cx) else {
            return true;
        };
        let live = monitor.session.health() == Health::Live;
        // Whatever this window does next, the answer is a fact now, so it is
        // recorded before any path below releases the reservation. Only the
        // current request's answer is this request's: an answer for an older
        // or cancelled request changes nothing, including what the record says.
        if !Monitor::current_mut(cx).session.settle(ticket, result) {
            return true;
        }
        if !self.rex_visible(cx) || !live || self.menu.page.is_some() {
            Monitor::current_mut(cx).session.release();
            return true;
        }
        if let Ok(Applied::Created(key)) = result {
            // A search, another pane or another session took the keyboard while
            // the request was in flight. The new workspace stays in the list for
            // the user to open, and nothing here tries to win the focus back.
            if !kept {
                Monitor::current_mut(cx).session.release();
                return true;
            }
            let ready = Monitor::try_current(cx).is_some_and(|monitor| {
                monitor.observation.as_ref().is_some_and(|o| {
                    o.rows
                        .iter()
                        .any(|row| &row.key == key && !row.detached && row.state.is_some())
                })
            });
            if ready && self.select_rex_pane(key, window, cx) {
                Monitor::current_mut(cx).session.release();
                return true;
            }
            if !expired {
                return false;
            }
        }
        Monitor::current_mut(cx).session.release();
        let message = match result {
            Ok(_) => fl!("sidebar-rex-workspace-missing"),
            Err(Receipt::Undispatched) => fl!("sidebar-rex-workspace-reconnect"),
            Err(Receipt::Rejected) => fl!("sidebar-rex-workspace-refused"),
            Err(Receipt::NeedsReview | Receipt::Unconfirmed(_) | Receipt::DestinationGone) => {
                fl!("sidebar-rex-workspace-unknown")
            }
        };
        self.show_flash(Flash::warning(message), cx);
        true
    }
}
