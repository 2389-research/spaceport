// ABOUTME: Verify both Rex streams and the initial roster before saving a Rex device.
// ABOUTME: The monitor owns the connection and both UI tasks until explicit disconnect.
use super::*;
use crate::rex::hosts::{self, Host};
use spaceport_rex_client::ssh;
use std::sync::Weak;

pub(crate) struct Ready {
    /// The generation this attempt's streams deliver under, which the monitor
    /// holds once the device is installed.
    epoch: Epoch,
    guard: ssh::Guard,
    pub(crate) host: Host,
    identity: control::Pin,
    initial: Observation,
    receive: Feed<Observation, Error>,
    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    screen_socket: Option<UnixStream>,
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
        #[cfg(all(target_os = "macos", feature = "integration-test"))]
        let screen_socket = match &screens {
            spaceport_rex_client::device::Channel::Unix(socket) => Some(socket.try_clone()?),
            _ => None,
        };
        let screens = screens::Channel::start(control::Screens::open(screens, &pin)?)?;
        // The runtime mints this attempt's generation before either stream
        // starts, so everything they deliver is stamped with it.
        let (epoch, send, receive) = open(DeviceKey::new(target));
        std::thread::Builder::new()
            .name("rex-device".into())
            .spawn(move || {
                if let Err(error) = watch(observer, &pin, &send) {
                    let _ = send.publish(Delivered::Ended(error));
                }
            })?;
        let initial = match receive.first() {
            Some(Delivered::Roster(initial)) => initial,
            Some(Delivered::Ended(error)) => return Err(error),
            None => return Err(Error::Disconnected),
        };
        let _authorized = ticket.upgrade().ok_or(Error::Disconnected)?;
        guard.activate()?;
        Ok(Self {
            epoch,
            guard,
            host,
            identity,
            initial,
            receive,
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            screen_socket,
            screens,
        })
    }

    pub(crate) fn save(&self) -> std::result::Result<(), hosts::Error> {
        hosts::save(&self.host)
    }

    pub(crate) fn may_resume(&self, old: &Monitor) -> bool {
        old.resume_input && old.same_pane(&self.initial, &self.identity)
    }

    pub(crate) fn install(self, cx: &mut App) {
        let target = Some(self.host.target);
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = target.as_deref().map(DeviceKey::new);
        monitor.session.connect(self.epoch);
        monitor.session.hold_guard(self.guard);
        #[cfg(all(target_os = "macos", feature = "integration-test"))]
        {
            monitor.screen_socket = self.screen_socket;
        }
        if let Some(old) = Monitor::find_mut(target.as_deref(), cx) {
            monitor.inherit(old, &self.initial, &self.identity);
        }
        monitor.session.hold_pin(self.identity.into());
        monitor.publish(self.initial);
        // The roster this device was verified with is read into the inbox at
        // once, so an agent blocked before it was added is found too.
        let initial = monitor.fleet_device();
        let instance = monitor
            .observation
            .as_ref()
            .and_then(Observation::instance_id)
            .map(str::to_owned);
        crate::rex::attention::Attention::note(cx, initial, instance.as_deref());
        monitor.register(cx);
        self.screens.install(target.clone(), cx);
        receive_observations(self.receive, target, cx);
    }
}

impl Monitor {
    /// Carries what the previous record for this device held into a fresh
    /// connect: its collapsed state and recovery history always, its saved
    /// scroll only for the same pane, and the device's place, its windows'
    /// surfaces and its last roster only when the verified pin is the same.
    pub(super) fn inherit(&mut self, old: &mut Self, fresh: &Observation, identity: &control::Pin) {
        self.collapsed = old.collapsed;
        self.recovery = std::mem::take(&mut old.recovery);
        if old.same_pane(fresh, identity) {
            self.restore_scroll = old.restore_scroll.take();
        }
        if old.session.pin() == Some(identity) {
            self.own = std::mem::take(&mut old.own);
            self.surfaces = std::mem::take(&mut old.surfaces);
            self.observation = old.observation.take();
        }
    }
}
