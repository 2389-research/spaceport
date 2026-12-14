// ABOUTME: Verify both SSH streams and the initial roster before saving a Rex device.
// ABOUTME: The monitor owns the connection and both UI tasks until explicit disconnect.
use super::*;
use crate::rex::hosts::{self, Host};
use spaceport_rex_client::ssh;
use std::sync::Weak;

pub(crate) struct Ready {
    guard: ssh::Guard,
    pub(crate) host: Host,
    initial: Observation,
    receive: mpsc::Receiver<Result<Observation>>,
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
        let ssh::Connection {
            guard,
            observer,
            pin,
            screens,
        } = ssh::connect_pending(target, ticket.clone())?;
        let host = if let Some(saved) = saved {
            if saved.target != target {
                return Err(Error::Identity);
            }
            saved.verify(&pin).map_err(|_| Error::Identity)?;
            saved.clone()
        } else {
            Host::new(target, label, &pin).map_err(|_| Error::Identity)?
        };
        let screens = screens::Channel::start(control::Screens::open(screens, &pin)?)?;
        let (send, receive) = mpsc::sync_channel(4);
        std::thread::Builder::new()
            .name("rex-device".into())
            .spawn(move || {
                if let Err(error) = watch(&observer, &pin, &send) {
                    let _ = send.try_send(Err(error));
                }
            })?;
        let initial = receive
            .recv_timeout(Duration::from_secs(30))
            .map_err(|_| Error::Disconnected)??;
        let _authorized = ticket.upgrade().ok_or(Error::Disconnected)?;
        guard.activate()?;
        Ok(Self {
            host,
            guard,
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
        monitor.device = Some(self.host.target);
        monitor.publish(self.initial);
        cx.set_global(monitor);
        self.screens.install(cx);
        receive_observations(self.receive, cx);
    }
}
