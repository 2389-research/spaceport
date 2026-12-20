// ABOUTME: Start a default shell on the device selected by New Workspace.
// ABOUTME: Follow the receipt, and a lost reply, only while its original device and selection remain active.
use super::{Health, Key, Monitor};
use crate::{SpaceportWindow, i18n::fl, menu::devices::RexDevices, window::Flash};
use gpui::{AppContext, Context, FocusHandle, Window};
use spaceport_control_protocol::protocol::rex::Receipt as Record;
use spaceport_rex_client::control::{self, Pin};
use std::{
    sync::{Arc, Weak},
    time::Duration,
};

mod error;
pub(crate) use error::Error;
mod mutation;
use mutation::{Intent, Settled};
mod receipt;

#[cfg(test)]
mod tests;

struct Request {
    intent: Intent,
    origin: Origin,
    ticket: Weak<()>,
}

/// Where the selection and the keyboard sat when New Workspace was asked for.
/// A reply opens its terminal only while both still stand there.
#[derive(Clone)]
struct Origin {
    selected: Option<Arc<str>>,
    focus: Option<FocusHandle>,
}

/// What became of a creation this window asked for. Refusing to ask at all is
/// [`Error`], and these are what follows: a request that never left, a request
/// Rex answered and refused, one whose answer was lost and could not be settled
/// from Rex's own list, and one where a workspace appeared that the list cannot
/// prove is this request's. Only a reply that names the workspace is a
/// creation, and a reservation is held through all of them, so nothing is
/// asked twice while any of this is open. Every one of them is kept as a
/// receipt, which is what the control socket reports.
enum Receipt {
    /// The request never left this window, so nothing was created and asking
    /// again is safe.
    Undispatched,
    /// Rex answered and refused it.
    Rejected,
    /// Rex may have created it. The reply was lost and one roster read could
    /// not settle it, so the user reviews the list before asking again.
    NeedsReview,
    /// One workspace the fleet did not hold appeared, and nothing proves it is
    /// this request's. The user opens that workspace before asking again.
    Unconfirmed(Arc<str>),
}

impl Monitor {
    /// The receipt the control socket reports: the request still out, else the
    /// last one that answered, else that this run asked for nothing. Only a
    /// confirmation or one named workspace carries an ID, so a reader never
    /// takes an older answer for a creation.
    pub(crate) fn workspace_receipt(&self) -> Record {
        if self.pending_workspace.is_some() {
            return receipt::in_flight();
        }
        self.receipt.clone().unwrap_or_else(receipt::none)
    }

    fn reserve_workspace(&mut self, focus: Option<FocusHandle>) -> Option<Request> {
        if !self.visible()
            || self.session.health() != Health::Live
            || self.pending_workspace.is_some()
        {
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
        let origin = Origin {
            selected: self.selected.clone(),
            focus,
        };
        let ticket = Arc::downgrade(self.pending_workspace.insert(Arc::new(())));
        Some(Request {
            intent,
            origin,
            ticket,
        })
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
        let selection = match &self.selected {
            Some(id) => monitor.selected.as_ref() == Some(id) && monitor.space().is_some(),
            None => monitor.selected.is_none(),
        };
        selection && window.focused(cx).as_ref() == self.focus.as_ref()
    }
}

impl Request {
    /// Ask Rex exactly once. A reply names what it created or refuses the
    /// request; a reply lost after the request left is read back instead.
    fn create(&self) -> Result<Key, Receipt> {
        // Leave the connection under its setup deadline, and give its streams
        // back before any read that follows: dropping the selection cancels them.
        let created = {
            let connection = spaceport_rex_client::device::connect_pending(
                &self.intent.target,
                self.ticket.clone(),
            )
            .map_err(|_| Receipt::Undispatched)?;
            if Pin::decode(&connection.pin).map_err(|_| Receipt::Undispatched)? != *self.intent.pin
            {
                return Err(Receipt::Undispatched);
            }
            control::create_session(connection.observer, &connection.pin, None, || {
                self.ticket.strong_count() == 0
            })
        };
        match created {
            Ok(created) => Ok((created.session_id.into(), created.block_id.into())),
            Err(spaceport_rex_client::Error::Control(
                control::Error::Denied | control::Error::Refused(_) | control::Error::Moving,
            )) => Err(Receipt::Rejected),
            Err(spaceport_rex_client::Error::Control(control::Error::CreationUnknown(_))) => {
                self.reconcile()
            }
            Err(_) => Err(Receipt::Undispatched),
        }
    }

    /// Read the same verified device once more, on a fresh connection, because
    /// the reply to a request that may have run never arrived. The read is
    /// Rex's own roster, so a workspace it confirms is the one it made.
    fn reconcile(&self) -> Result<Key, Receipt> {
        let connection =
            spaceport_rex_client::device::connect_pending(&self.intent.target, self.ticket.clone())
                .map_err(|_| Receipt::NeedsReview)?;
        if Pin::decode(&connection.pin).map_err(|_| Receipt::NeedsReview)? != *self.intent.pin {
            return Err(Receipt::NeedsReview);
        }
        let spaceport_rex_client::device::Connection {
            guard,
            observer,
            pin,
            screens,
        } = connection;
        let mut settled = Settled::Unsettled;
        let read = control::observe(observer, &pin, |observed| {
            let control::Observed::Settled(roster) = observed else {
                return Ok(true);
            };
            settled = self.intent.settle(roster);
            // One complete roster is all a reconcile asks for.
            Ok(false)
        });
        drop((guard, screens));
        match (read, settled) {
            (Ok(()), Settled::Created(key)) => Ok(key),
            (Ok(()), Settled::Unconfirmed(session)) => Err(Receipt::Unconfirmed(session)),
            _ => Err(Receipt::NeedsReview),
        }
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
        if Monitor::current_mut(cx).pending_workspace.is_some() {
            // The request that is out keeps the receipt: this refusal replaces
            // nothing it will not settle itself.
            self.show_flash(Flash::hint(fl!("sidebar-rex-workspace-pending")), cx);
            return Err(Error::Pending);
        }
        let Some(request) = Monitor::current_mut(cx).reserve_workspace(focus) else {
            Monitor::current_mut(cx).receipt = Some(receipt::refused(Error::Unverified));
            self.show_flash(Flash::warning(fl!("sidebar-rex-workspace-reconnect")), cx);
            return Err(Error::Unverified);
        };
        let Some(finished) = cx.global_mut::<RexDevices>().track_input() else {
            Monitor::current_mut(cx).pending_workspace = None;
            Monitor::current_mut(cx).receipt = Some(receipt::refused(Error::Busy));
            self.show_flash(Flash::warning(fl!("sidebar-rex-workspace-busy")), cx);
            return Err(Error::Busy);
        };
        let ticket = request.ticket.clone();
        let origin = request.origin.clone();
        let job = cx.background_spawn(async move {
            let _finished = finished;
            request.create()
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
        ticket: &Weak<()>,
        origin: &Origin,
        result: &Result<Key, Receipt>,
        expired: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // Read first: the guard looks at the same monitor this function borrows.
        let kept = origin.held(window, cx);
        let Some(monitor) = Monitor::try_current(cx) else {
            return true;
        };
        // Only the current request's answer is this request's: an older reply
        // changes nothing, including what the record says.
        if !monitor
            .pending_workspace
            .as_ref()
            .is_some_and(|token| Weak::ptr_eq(ticket, &Arc::downgrade(token)))
        {
            return true;
        }
        let live = monitor.session.health() == Health::Live;
        // Whatever this window does next, the answer is a fact now, so it is
        // recorded before any path below releases the reservation.
        Monitor::current_mut(cx).receipt = Some(receipt::of(result));
        if !self.rex_visible(cx) || !live || self.menu.page.is_some() {
            Monitor::current_mut(cx).pending_workspace = None;
            return true;
        }
        if let Ok(key) = result {
            // A search, another pane or another session took the keyboard while
            // the request was in flight. The new workspace stays in the list for
            // the user to open, and nothing here tries to win the focus back.
            if !kept {
                Monitor::current_mut(cx).pending_workspace = None;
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
                return true;
            }
            if !expired {
                return false;
            }
        }
        Monitor::current_mut(cx).pending_workspace = None;
        let message = match result {
            Ok(_) => fl!("sidebar-rex-workspace-missing"),
            Err(Receipt::Undispatched) => fl!("sidebar-rex-workspace-reconnect"),
            Err(Receipt::Rejected) => fl!("sidebar-rex-workspace-refused"),
            Err(Receipt::NeedsReview | Receipt::Unconfirmed(_)) => {
                fl!("sidebar-rex-workspace-unknown")
            }
        };
        self.show_flash(Flash::warning(message), cx);
        true
    }
}
