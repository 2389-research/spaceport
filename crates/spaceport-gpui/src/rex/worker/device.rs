// ABOUTME: Verify both Rex streams and the initial roster before saving a Rex device.
// ABOUTME: The monitor owns the connection and both UI tasks until explicit disconnect.
use super::*;
use crate::rex::hosts::{self, Host};
use spaceport_rex_client::ssh;
use std::sync::Weak;

pub(crate) struct Ready {
    guard: ssh::Guard,
    pub(crate) host: Host,
    identity: control::Pin,
    initial: Observation,
    receive: Feed,
    screens: screens::Channel,
}

impl Ready {
    /// Run only on the background executor. A saved host must match before
    /// either stream receives a control request.
    pub(crate) fn connect(
        target: &str,
        label: &str,
        saved: Option<&Host>,
        ticket: Weak<()>,
    ) -> Result<Self> {
        let spaceport_rex_client::device::Connection {
            guard,
            observer,
            pin,
            screens,
        } = spaceport_rex_client::device::connect_pending(target, ticket.clone())?;
        let host = if let Some(saved) = saved {
            if saved.target != target {
                return Err(Error::Identity);
            }
            saved.verify(&pin).map_err(|_| Error::Identity)?;
            saved.clone()
        } else {
            Host::new(target, label, &pin).map_err(|_| Error::Identity)?
        };
        let identity = control::Pin::decode(&pin)?;
        let screens = screens::Channel::start(control::Screens::open(screens, &pin)?)?;
        let (send, receive) = feed();
        std::thread::Builder::new()
            .name("rex-device".into())
            .spawn(move || {
                if let Err(error) = watch(observer, &pin, &send) {
                    let _ = send.publish(Err(error));
                }
            })?;
        let initial = receive.initial()?;
        let _authorized = ticket.upgrade().ok_or(Error::Disconnected)?;
        guard.activate()?;
        Ok(Self {
            host,
            guard,
            identity,
            initial,
            receive,
            screens,
        })
    }

    pub(crate) fn save(&self) -> std::result::Result<(), hosts::Error> {
        hosts::save(&self.host)
    }

    pub(crate) fn install(self, cx: &mut App) {
        let mut monitor = Monitor::alongside_herdr();
        monitor.guard = Some(self.guard);
        let target = Some(self.host.target);
        monitor.device = target.clone();
        monitor.pin = Some(self.identity.into());
        monitor.publish(self.initial);
        // The roster this device was verified with is read into the inbox at
        // once, so an agent blocked before it was added is found too.
        let initial = monitor.fleet_device();
        crate::rex::attention::Attention::note(cx, initial);
        monitor.register(cx);
        self.screens.install(target.clone(), cx);
        receive_observations(self.receive, target, cx);
    }
}
