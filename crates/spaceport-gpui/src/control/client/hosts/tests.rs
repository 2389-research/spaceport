#![allow(clippy::unwrap_used)]
use super::text;

use crate::control::protocol::{
    app::HostInfo,
    hosts::{ForwardInfo, HostLoad, MemoryPressure, PortInfo, Ports},
};

#[test]
fn hosts_read_one_per_entry() {
    let hosts = [
        HostInfo {
            id: "local".into(),
            label: "Local".into(),
            status: "online".into(),
            selected: true,
            muted: false,
            tags: Vec::new(),
        },
        HostInfo {
            id: "ssh:devbox".into(),
            label: "Devbox".into(),
            status: "offline".into(),
            selected: false,
            muted: true,
            tags: vec!["work".into(), "lab".into()],
        },
    ];
    assert_eq!(
        text::hosts(&hosts),
        "> Local (local): online\n  Devbox (ssh:devbox): offline, muted [work, lab]"
    );
}

#[test]
fn ports_list_listeners_forwards_and_why_none() {
    let reply = Ports {
        host: "Devbox".into(),
        workspace: "w_1".into(),
        listening: vec![PortInfo {
            port: 3000,
            bind: "*:3000".into(),
            process: Some("node".into()),
            local_url: Some("http://devbox:3000/".into()),
        }],
        forwards: vec![ForwardInfo {
            host: "me@devbox".into(),
            port: 5173,
            state: "ended".into(),
            local_url: None,
            reason: Some("ssh exited".into()),
        }],
        note: None,
    };
    assert_eq!(
        text::ports(&reply),
        "Workspace w_1 on Devbox listens on:\n  \
         *:3000                   node  http://devbox:3000/\n\
         Forwarded:\n  me@devbox:5173 ended (ssh exited)"
    );
    let empty = Ports {
        host: "Local".into(),
        workspace: "w_1".into(),
        listening: Vec::new(),
        forwards: Vec::new(),
        note: Some("Scanning is off".into()),
    };
    assert_eq!(
        text::ports(&empty),
        "Workspace w_1 on Local listens on no port\nScanning is off"
    );
}

#[test]
fn loads_read_one_per_host_and_say_what_is_missing() {
    let hosts = [
        HostLoad {
            id: "local".into(),
            label: "Local".into(),
            cpu_percent: Some(12.4),
            memory_percent: Some(34.),
            memory_pressure: None,
        },
        HostLoad {
            id: "ssh:studio".into(),
            label: "Studio".into(),
            cpu_percent: Some(2.),
            memory_percent: None,
            memory_pressure: Some(MemoryPressure::Warn),
        },
        HostLoad {
            id: "ssh:offline".into(),
            label: "Offline".into(),
            cpu_percent: None,
            memory_percent: None,
            memory_pressure: None,
        },
    ];
    assert_eq!(
        text::loads(&hosts, None),
        "Local (local): CPU 12%, memory 34%\n\
         Studio (ssh:studio): CPU 2%, memory warn\n\
         Offline (ssh:offline): load unknown"
    );
    assert_eq!(
        text::loads(&hosts[..1], Some("Sampling is off")),
        "Local (local): CPU 12%, memory 34%\nSampling is off"
    );
    assert_eq!(text::loads(&[], None), "The window has no hosts");
}

#[test]
fn sizes_use_binary_units() {
    assert_eq!(text::bytes(512), "512 B");
    assert_eq!(text::bytes(1536), "1.5 KiB");
    assert_eq!(text::bytes(3 << 30), "3.0 GiB");
}
