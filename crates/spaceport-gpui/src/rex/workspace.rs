// ABOUTME: Start a default shell on the device selected by New Workspace.
// ABOUTME: Follow the receipt only while its original device and selection remain active.
use super::{Health, Key, Monitor};
use crate::{SpaceportWindow, i18n::fl, menu::devices::RexDevices, window::Flash};
use gpui::{AppContext, Context, Window};
use spaceport_rex_client::control::{self, Pin};
use std::{
    sync::{Arc, Weak},
    time::Duration,
};

mod error;
pub(crate) use error::Error;

#[cfg(test)]
mod tests;

struct Request {
    pin: Arc<Pin>,
    target: String,
    ticket: Weak<()>,
}

/// What Rex answered a creation this window asked for. Refusing to ask at all
/// is [`Error`]; these are the outcomes of a request Rex received, and the
/// last one stays unknown rather than becoming a success or a failure.
enum Receipt {
    Refused,
    Unavailable,
    Unknown,
}

impl Monitor {
    fn reserve_workspace(&mut self) -> Option<Request> {
        if !self.visible() || self.health != Health::Live || self.pending_workspace.is_some() {
            return None;
        }
        let pin = self.pin.clone()?;
        let target = self.device.clone()?;
        let ticket = Arc::downgrade(self.pending_workspace.insert(Arc::new(())));
        Some(Request {
            pin,
            target,
            ticket,
        })
    }
}

impl Request {
    fn create(self) -> Result<Key, Receipt> {
        let connection =
            spaceport_rex_client::device::connect_pending(&self.target, self.ticket.clone())
                .map_err(|_| Receipt::Unavailable)?;
        if Pin::decode(&connection.pin).map_err(|_| Receipt::Unavailable)? != *self.pin {
            return Err(Receipt::Unavailable);
        }
        // Leave the connection under its setup deadline. Dropping the selection cancels both streams.
        let created = control::create_session(connection.observer, &connection.pin, None, || {
            self.ticket.strong_count() == 0
        })
        .map_err(|error| match error {
            spaceport_rex_client::Error::Control(control::Error::CreationUnknown(_)) => {
                Receipt::Unknown
            }
            spaceport_rex_client::Error::Control(
                control::Error::Denied | control::Error::Refused(_) | control::Error::Moving,
            ) => Receipt::Refused,
            _ => Receipt::Unavailable,
        })?;
        Ok((created.session_id.into(), created.block_id.into()))
    }
}

impl SpaceportWindow {
    /// Asks Rex for a workspace, and says why when it does not even ask. A
    /// dispatched request is not a created workspace: Rex's own list confirms
    /// it, and [`Self::finish_rex_workspace`] reports a lost receipt as
    /// unknown.
    pub(crate) fn new_rex_workspace(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), Error> {
        if cx.global_mut::<Monitor>().pending_workspace.is_some() {
            self.show_flash(Flash::hint(fl!("sidebar-rex-workspace-pending")), cx);
            return Err(Error::Pending);
        }
        let Some(request) = cx.global_mut::<Monitor>().reserve_workspace() else {
            self.show_flash(Flash::warning(fl!("sidebar-rex-workspace-reconnect")), cx);
            return Err(Error::Unverified);
        };
        let Some(finished) = cx.global_mut::<RexDevices>().track_input() else {
            cx.global_mut::<Monitor>().pending_workspace = None;
            self.show_flash(Flash::warning(fl!("sidebar-rex-workspace-busy")), cx);
            return Err(Error::Busy);
        };
        let ticket = request.ticket.clone();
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
                    this.finish_rex_workspace(&ticket, &result, attempt == 50, window, cx)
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
        result: &Result<Key, Receipt>,
        expired: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(monitor) = cx.try_global::<Monitor>() else {
            return true;
        };
        if !monitor
            .pending_workspace
            .as_ref()
            .is_some_and(|token| Weak::ptr_eq(ticket, &Arc::downgrade(token)))
        {
            return true;
        }
        if !monitor.visible() || monitor.health != Health::Live || self.menu.page.is_some() {
            cx.global_mut::<Monitor>().pending_workspace = None;
            return true;
        }
        if let Ok(key) = result {
            let ready = monitor.observation.as_ref().is_some_and(|o| {
                o.rows
                    .iter()
                    .any(|row| &row.key == key && !row.detached && row.state.is_some())
            });
            if ready && self.select_rex_pane(key, window, cx) {
                return true;
            }
            if !expired {
                return false;
            }
        }
        cx.global_mut::<Monitor>().pending_workspace = None;
        let message = match result {
            Ok(_) => fl!("sidebar-rex-workspace-missing"),
            Err(Receipt::Unavailable) => fl!("sidebar-rex-workspace-reconnect"),
            Err(Receipt::Refused) => fl!("sidebar-rex-workspace-refused"),
            Err(Receipt::Unknown) => fl!("sidebar-rex-workspace-unknown"),
        };
        self.show_flash(Flash::warning(message), cx);
        true
    }
}
