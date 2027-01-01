//! Launch the one workspace a preset asks for, under the operation ledger.
//!
//! Rex revision 31 creates one default shell and nothing more, so a launch is
//! the request New Workspace already makes: one `session.create` on the device
//! the preset's binding resolved to, recorded as an intent before it is sent
//! and reported as a receipt after. The caller refuses every preset whose
//! preview names another step, so nothing larger reaches this module.
//! Only a receipt proves which workspace the launch created.

use crate::{
    SpaceportWindow,
    i18n::fl,
    menu::devices::RexDevices,
    rex::{Health, Monitor},
    window::Flash,
};
use gpui::{AppContext, Context, Window};
use spaceport_rex_runtime::operation::{self, Applied, Error, Intent, Receipt, Ticket};

/// The sentence a person reads for a launch this window refused before asking
/// Rex. The busy and pending states are the runtime's `Display`, and the rest
/// ask for the connection a creation needs.
pub(crate) fn message(error: &Error) -> String {
    match error {
        Error::Busy | Error::Pending => error.to_string(),
        // A launch has no workspace or tab to be gone, so these arms are the
        // same connection refusal as an unverified one.
        Error::Gone | Error::NoDestination | Error::TabGone | Error::Unverified => {
            fl!("sidebar-rex-workspace-reconnect")
        }
    }
}

/// The notice one launch's answer earns, in the words New Workspace uses for
/// the same creation. A workspace that appeared without proof of the request
/// is reported as unknown rather than asked for again.
fn outcome(preset: &str, result: &Result<Applied, Receipt>) -> Flash {
    match result {
        Ok(Applied::Created(_)) => {
            Flash::success(fl!("sidebar-rex-preset-launched", preset = preset))
        }
        Ok(Applied::Ended(_) | Applied::Moved(_))
        | Err(Receipt::NeedsReview | Receipt::Unconfirmed(_) | Receipt::DestinationGone) => {
            Flash::warning(fl!("sidebar-rex-workspace-unknown"))
        }
        Err(Receipt::Undispatched) => Flash::warning(fl!("sidebar-rex-workspace-reconnect")),
        Err(Receipt::Rejected) => Flash::warning(fl!("sidebar-rex-workspace-refused")),
    }
}

impl Monitor {
    /// Record a launch of one preset's workspace on this device: one creation,
    /// judged against the fleet this device last verified. Refuses when the
    /// device is not live, has no verified identity or fleet, or when another
    /// request is already out.
    fn reserve_launch(&mut self) -> Result<Ticket, Error> {
        if self.operation().ticket().is_some() {
            return Err(Error::Pending);
        }
        if self.session.health() != Health::Live {
            return Err(Error::Unverified);
        }
        let target = self
            .device
            .as_ref()
            .map(|device| device.as_str().to_owned())
            .ok_or(Error::Unverified)?;
        let pin = self.session.identity().ok_or(Error::Unverified)?;
        let observation = self.observation.as_ref().ok_or(Error::Unverified)?;
        let intent = Intent::record(
            target,
            pin,
            observation.spaces.iter().map(|space| space.id.clone()),
        );
        self.session.begin(intent).ok_or(Error::Unverified)
    }
}

impl SpaceportWindow {
    /// Record the launch before dispatch. Refuse a second launch until this
    /// one finishes. Only a server with verified retry support gets a key.
    pub(crate) fn launch_rex_preset(
        &mut self,
        target: Option<&str>,
        preset: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), Error> {
        let prepared = {
            let Some(monitor) = Monitor::find_mut(target, cx) else {
                return Err(Error::Unverified);
            };
            let device = monitor
                .device
                .as_ref()
                .map(|device| device.as_str().to_owned());
            match monitor.reserve_launch() {
                Ok(ticket) => Ok((device, ticket)),
                // A request that is out keeps its own receipt: refusing it here
                // would release a genuinely out request and overwrite what it
                // will report.
                Err(error @ Error::Pending) => Err(error),
                Err(error) => {
                    monitor.session.refuse(error.clone());
                    Err(error)
                }
            }
        };
        let (device, ticket) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                self.show_flash(Flash::warning(message(&error)), cx);
                return Err(error);
            }
        };
        let preset = preset.to_owned();
        let Some(finished) = cx.global_mut::<RexDevices>().track_input() else {
            if let Some(monitor) = Monitor::find_mut(device.as_deref(), cx) {
                monitor.session.refuse(Error::Busy);
            }
            self.show_flash(Flash::warning(Error::Busy.to_string()), cx);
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
                    this.finish_rex_preset_launch(device.as_deref(), &preset, &ticket, &result, cx);
                })
                .is_err()
            {
                gpui::AsyncApp::update(cx, |cx| {
                    Monitor::settle_detached(device.as_deref(), &ticket, &result, cx);
                });
            }
        })
        .detach();
        self.show_flash(Flash::hint(fl!("sidebar-rex-workspace-pending")), cx);
        Ok(())
    }

    /// Record what became of the launch on the device that asked, then show
    /// one notice. Only the current request's answer is recorded, and a
    /// released or replaced request writes nothing.
    fn finish_rex_preset_launch(
        &mut self,
        device: Option<&str>,
        preset: &str,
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
        let flash = outcome(preset, result);
        // The panel that launched a preset shows the same receipt under its
        // preview, as the flash does over the terminal.
        self.report_rex_preset_launch(preset, flash.clone(), cx);
        self.show_flash(flash, cx);
    }
}

#[cfg(test)]
mod tests;
