//! The listening-port scanners, port forwards, and host load samplers the
//! window polls as it ticks. Hosts remain selected through the existing
//! endpoint connections.
// i18n: migrated

use super::{Flash, SpaceportWindow};
use gpui::Context;

impl SpaceportWindow {
    /// Listening ports are scanned on the connected hosts.
    pub(super) fn update_listening_ports(&mut self) -> bool {
        if !self.config.show_listening_ports {
            self.port_forwards.close_all_listed();
            return self.listening_ports.poll(Vec::new());
        }
        let hosts = self.watched_hosts();
        let changed = self.listening_ports.poll(hosts);
        // A listed tunnel lives as long as its remote port is listed at the
        // address it dials and its SSH child runs; either ending removes its
        // close button.
        let ports = &self.listening_ports;
        let closed = self
            .port_forwards
            .retain_listed(|key| ports.tunnels_to(key));
        changed || closed
    }

    /// Every connected host's CPU and memory are sampled, as its ports are.
    pub(super) fn update_host_load(&mut self) -> bool {
        if !self.config.show_host_load {
            return self.host_load.poll(Vec::new());
        }
        self.host_load.poll(self.watched_hosts())
    }

    /// The machines background monitors watch: this one always, a remote
    /// host while it is connected, so a dropped host is not dialled every
    /// few seconds. A window showing only Herdr 2 has no endpoint to scan this
    /// computer for, and a herdr-core terminal runs here, so its ports come
    /// from this machine's own scan.
    pub(super) fn watched_hosts(&self) -> Vec<spaceport_remote::Host> {
        let mut hosts = self.connected_hosts(spaceport_remote::Host::of);
        if self.core_enabled() && !hosts.contains(&spaceport_remote::Host::Local) {
            hosts.push(spaceport_remote::Host::Local);
        }
        hosts
    }

    /// The hosts `host` finds for the enabled endpoints `watched_hosts` would
    /// watch. Only connected hosts are sampled by a monitor.
    fn connected_hosts(
        &self,
        host: fn(&spaceport_client::ConnectTarget) -> Option<spaceport_remote::Host>,
    ) -> Vec<spaceport_remote::Host> {
        self.endpoints
            .iter()
            .enumerate()
            .filter(|(index, endpoint)| {
                let live = self.live_of(*index);
                endpoint.enabled()
                    && (live.status.is_connected() || !endpoint.connection.target.is_remote())
            })
            .filter_map(|(_, endpoint)| host(&endpoint.connection.target))
            .collect()
    }

    /// Forwards outlive a dropped connection, since SSH may still reach the
    /// host, but end once their host is removed or disabled. A report the
    /// user did not just ask for is flashed.
    pub(crate) fn update_port_forwards(&mut self, cx: &mut Context<Self>) {
        let endpoints = &self.endpoints;
        let mut changed = self.port_forwards.retain_hosts(|target| {
            endpoints.iter().any(|endpoint| {
                endpoint.enabled()
                    && endpoint
                        .saved_ssh()
                        .is_some_and(|(saved, _)| saved == target)
            })
        });
        let notices = self.port_forwards.poll();
        if let Some(notice) = notices.last() {
            let flash = match notice {
                crate::port_forward::Notice::Listening { .. } => Flash::success(notice.text()),
                crate::port_forward::Notice::Ended { .. } => Flash::warning(notice.text()),
            };
            self.show_flash(flash, cx);
            changed = true;
        }
        if changed {
            cx.notify();
        }
    }
}
