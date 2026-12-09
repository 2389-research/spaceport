//! `load`: each host's CPU and memory, as the sidebar shows it, read from the
//! sample the window already takes.
use crate::{
    SpaceportWindow,
    control::protocol::{
        Response,
        hosts::{HostLoad, Reply},
    },
    host_load::Memory,
};
use spaceport_remote::Host;

pub(super) fn list(view: &SpaceportWindow) -> Response {
    let hosts: Vec<HostLoad> = view
        .endpoints
        .iter()
        .map(|endpoint| {
            let load =
                Host::of(&endpoint.connection.target).and_then(|host| view.host_load.get(&host));
            let (cpu, memory) =
                load.map_or((None, Memory::Unavailable), |load| (load.cpu, load.memory));
            let (memory_percent, memory_pressure) = match memory {
                Memory::Percent(percent) => (Some(percent), None),
                Memory::Pressure(pressure) => (None, Some(pressure)),
                Memory::Unavailable => (None, None),
            };
            HostLoad {
                id: endpoint.id.clone(),
                label: endpoint.label.clone(),
                cpu_percent: cpu,
                memory_percent,
                memory_pressure,
            }
        })
        .collect();
    let note = (!view.config.show_host_load)
        .then(|| "Spaceport does not sample host load: show_host_load is off".to_owned());
    Response::Host {
        reply: Reply::Load { hosts, note },
    }
}
