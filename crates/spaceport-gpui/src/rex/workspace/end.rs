// ABOUTME: End one Rex workspace only after its own confirmation, and report the receipt.
// ABOUTME: Keep pre-dispatch refusals out of the ledger and settle the answer on the device that asked.
use crate::{
    SpaceportWindow,
    close_modal::CloseConfirmation,
    i18n::fl,
    menu::devices::RexDevices,
    rex::{Health, Monitor},
    window::Flash,
};
use gpui::{AppContext, Context, Window};
use spaceport_rex_client::State;
use spaceport_rex_runtime::operation::{self, Applied, Error, Intent, Receipt, Ticket};

/// The sentence a person reads for an end this window refused before asking
/// Rex. The sidebar words its own states; the busy and pending states are the
/// runtime's `Display`.
pub(crate) fn message(error: &Error) -> String {
    match error {
        Error::Busy => error.to_string(),
        // An end targets a workspace and nothing else, so a tab or a
        // destination it never names reads as the same gone workspace.
        Error::Gone | Error::NoDestination | Error::TabGone => fl!("sidebar-rex-end-gone"),
        Error::Pending => error.to_string(),
        Error::Unverified => fl!("sidebar-rex-end-reconnect"),
    }
}

impl Monitor {
    /// Whether this device's last verified roster holds `session_id`.
    pub(crate) fn holds_session(&self, session_id: &str) -> bool {
        self.observation.as_ref().is_some_and(|observation| {
            observation
                .spaces
                .iter()
                .any(|space| space.id.as_ref() == session_id)
        })
    }

    /// The label a roster gave `session_id`, already bounded and stripped of
    /// controls when the observation was prepared.
    pub(crate) fn space_label(&self, session_id: &str) -> Option<String> {
        self.observation.as_ref().and_then(|observation| {
            observation
                .spaces
                .iter()
                .find(|space| space.id.as_ref() == session_id)
                .map(|space| space.label.clone())
        })
    }

    /// What a confirmation warns about ending this workspace: the busy agents
    /// the roster already reports, named as the close dialogs name them.
    fn busy_agents(&self, session_id: &str) -> Option<String> {
        let busy: Vec<_> = self
            .observation
            .as_ref()?
            .rows
            .iter()
            .filter(|row| {
                row.key.0.as_ref() == session_id
                    && matches!(
                        row.state,
                        Some(State::Working | State::Blocked | State::Error)
                    )
            })
            .collect();
        match busy.as_slice() {
            [] => None,
            [row] => {
                let name = row.agent.clone().unwrap_or_else(|| row.title.clone());
                Some(match row.state {
                    Some(State::Blocked | State::Error) => {
                        fl!("close-modal-agent-waiting", agent = name)
                    }
                    _ => fl!("close-modal-agent-working", agent = name),
                })
            }
            rows => Some(fl!("close-modal-agents-busy", count = rows.len())),
        }
    }

    /// Record an end of `session_id` on the fleet this device last verified.
    /// Refuses when the device is not live or has no verified identity, when
    /// the session is already gone, or when another request is out.
    fn reserve_end(&mut self, session_id: &str) -> Result<Ticket, Error> {
        if self.session.health() != Health::Live {
            return Err(Error::Unverified);
        }
        let Some(observation) = self.observation.as_ref() else {
            return Err(Error::Unverified);
        };
        if !observation
            .spaces
            .iter()
            .any(|space| space.id.as_ref() == session_id)
        {
            return Err(Error::Gone);
        }
        let pin = self.session.identity().ok_or(Error::Unverified)?;
        let target = self
            .device
            .as_ref()
            .map(|device| device.as_str().to_owned())
            .ok_or(Error::Unverified)?;
        let intent = Intent::record_end(
            target,
            pin,
            session_id.into(),
            observation.spaces.iter().map(|space| space.id.clone()),
        );
        self.session.begin(intent).ok_or(Error::Unverified)
    }
}

impl SpaceportWindow {
    /// Ask before ending a Rex workspace. Opening the dialog sends nothing:
    /// `send_rex_end` only runs once the user picks the destructive button.
    pub(crate) fn open_rex_end_confirmation(
        &mut self,
        target: Option<&str>,
        session_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(monitor) = Monitor::find(target, cx) else {
            return false;
        };
        let Some(label) = monitor.space_label(session_id) else {
            return false;
        };
        let interrupts = monitor.busy_agents(session_id);
        let target = monitor
            .device
            .as_ref()
            .map(|device| device.as_str().to_owned());
        let close = CloseConfirmation::of_rex(target, session_id.to_owned(), label, interrupts);
        if self.open_menu(window, cx) {
            self.present_close(close, window, cx);
            true
        } else {
            false
        }
    }

    /// Send the confirmed end once, under the operation ledger, and report any
    /// refusal before dispatch. The answer settles on the device that asked.
    pub(crate) fn send_rex_end(
        &mut self,
        target: Option<&str>,
        session_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), Error> {
        let prepared = {
            let Some(monitor) = Monitor::find_mut(target, cx) else {
                return Err(Error::Unverified);
            };
            if monitor.operation().ticket().is_some() {
                Err(Error::Pending)
            } else {
                let device = monitor
                    .device
                    .as_ref()
                    .map(|device| device.as_str().to_owned());
                match monitor.reserve_end(session_id) {
                    Ok(ticket) => Ok((device, ticket)),
                    Err(error) => {
                        monitor.session.refuse(error.clone());
                        Err(error)
                    }
                }
            }
        };
        let (device, ticket) = prepared?;
        let Some(finished) = cx.global_mut::<RexDevices>().track_input() else {
            if let Some(monitor) = Monitor::find_mut(device.as_deref(), cx) {
                monitor.session.refuse(Error::Busy);
            }
            return Err(Error::Busy);
        };
        let job_ticket = ticket.clone();
        let job = cx.background_spawn(async move {
            let _finished = finished;
            operation::apply(job_ticket.intent(), &job_ticket.reservation())
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            if this
                .update_in(cx, |this, _window, cx| {
                    this.finish_rex_end(device.as_deref(), &ticket, &result, cx);
                })
                .is_err()
            {
                gpui::AsyncApp::update(cx, |cx| {
                    Monitor::settle_detached(device.as_deref(), &ticket, &result, cx);
                });
            }
        })
        .detach();
        self.show_flash(Flash::hint(fl!("sidebar-rex-end-pending")), cx);
        Ok(())
    }

    /// Record what became of the end on the device that asked, then show one
    /// notice. Only the current request's answer is recorded; a replaced
    /// generation or released ticket writes nothing.
    pub(super) fn finish_rex_end(
        &mut self,
        device: Option<&str>,
        ticket: &Ticket,
        result: &Result<Applied, Receipt>,
        cx: &mut Context<Self>,
    ) {
        let Some(monitor) = Monitor::find_mut(device, cx) else {
            return;
        };
        if !monitor.session.settle(ticket, result) {
            return;
        }
        monitor.session.release();
        let flash = match result {
            Ok(Applied::Ended(_)) => Flash::success(fl!("sidebar-rex-end-applied")),
            // An end settles as an end: any other answer this window can only
            // read is an outcome it cannot confirm.
            Ok(Applied::Created(_) | Applied::Moved(_))
            | Err(Receipt::NeedsReview | Receipt::Unconfirmed(_) | Receipt::DestinationGone) => {
                Flash::warning(fl!("sidebar-rex-end-unknown"))
            }
            Err(Receipt::Undispatched) => Flash::warning(fl!("sidebar-rex-end-reconnect")),
            Err(Receipt::Rejected) => Flash::warning(fl!("sidebar-rex-end-refused")),
        };
        self.show_flash(flash, cx);
    }
}
