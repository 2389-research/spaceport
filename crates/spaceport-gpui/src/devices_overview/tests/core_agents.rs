// ABOUTME: Counts a core terminal's agent beside a Herdr daemon's on two devices.
// ABOUTME: Checks that clicking the core agent's row shows its pane.
//! A herdr-core agent counted on the device that runs the core, beside a
//! Herdr daemon's agent on another device, and shown by its row's click.

use super::*;
use crate::{
    core_terminals::{self, Hub, Start},
    devices_overview::{
        Tally,
        model::{AgentTarget, online_tally},
    },
    endpoint::{Endpoint, LOCAL},
    state::LiveState,
};
use gpui::TestAppContext;
use spaceport_backend::{AgentStatus, TerminalId, TerminalInfo};
use spaceport_client::ConnectTarget;
use spaceport_panes::Panes as TerminalPanes;
use std::sync::{Arc, Mutex};

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).expect("a terminal ID")
}

fn info(name: &str, agent: AgentStatus) -> TerminalInfo {
    TerminalInfo {
        agent,
        cwd: None,
        foreground: None,
        id: id(name),
        labels: Default::default(),
        name: None,
        pid: None,
        state: spaceport_backend::RunState::Running,
        title: None,
    }
}

/// A snapshot naming one agent only, for a device that must count one.
fn one_agent() -> Arc<spaceport_client::protocol::ClientShellSnapshot> {
    let mut shown = snapshot(1);
    shown.focused_workspace_id = Some("w0".into());
    shown.focused_tab_id = Some("t0".into());
    shown.agents.truncate(1);
    Arc::new(shown)
}

/// The window's core, answered by a scripted peer that names it `core-a`.
fn join_core(view: &Entity<SpaceportWindow>, cx: &mut TestAppContext) {
    static NEXT: Mutex<Option<spaceport_core_client::CoreBackend>> = Mutex::new(None);
    let (backend, _peer) = core_terminals::connect_backend_for_test("core-a");
    *NEXT.lock().expect("the peer's mailbox") = Some(backend);
    view.update(cx, |view, _| {
        view.core_terminals.hub = Hub::new(true);
        view.core_terminals.hub.set_join_for_test(|_| {
            NEXT.lock()
                .expect("the peer's mailbox")
                .take()
                .ok_or(core_terminals::Error::NotInstalled)
        });
        view.core_terminals.hub.connect(Start::Join);
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while view.update(cx, |view, _| {
        view.core_terminals.hub.poll();
        view.core_terminals.hub.backend().is_none()
    }) {
        assert!(
            std::time::Instant::now() < deadline,
            "the core never answered"
        );
        std::thread::yield_now();
    }
}

/// The window's own device as this computer: the fixture names a socket no
/// test dials, and a device that runs the core is a real local one.
fn this_computer(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.endpoints[0].connection.target = ConnectTarget::Local;
        });
    });
}

#[gpui::test]
fn a_core_agents_tally_counts_both_backends_and_its_row_shows_its_pane(cx: &mut TestAppContext) {
    cx.update(|cx| crate::core_feature::install(true, cx));
    let (view, cx) = window(cx);
    this_computer(&view, cx);
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            // This computer runs the core; the other device is a daemon's.
            view.live.snapshot = Some(one_agent());
            view.live.status = ConnectionStatus::Connected;
            *view.endpoints[0].live_mut() = view.live.clone();
            view.endpoints[0].sync_live();
            let mut other = Endpoint::new(
                "ssh:box".into(),
                "box".into(),
                ConnectTarget::Ssh {
                    target: "box".into(),
                    session: "default".into(),
                },
                true,
            );
            *other.live_mut() = LiveState {
                snapshot: Some(one_agent()),
                status: ConnectionStatus::Connected,
                ..LiveState::default()
            };
            other.sync_live();
            view.endpoints.push(other);
            cx.notify();
        })
    });
    join_core(&view, cx);
    let tab = cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.show_for_test(
                TerminalPanes::single(id("t1")),
                false,
                vec![info("t1", AgentStatus::Working)],
                cx,
            )
        })
    });
    cx.update(|_, cx| view.update(cx, |view, cx| view.poll_devices_overview(cx)));

    let (devices, rows) = view.read_with(cx, |view, _| {
        let devices = view.overview_devices();
        let rows = devices
            .iter()
            .find(|device| device.id == LOCAL)
            .map(|device| device.agents.clone())
            .unwrap_or_default();
        (devices, rows)
    });
    assert_eq!(devices.len(), 2, "this computer and the daemon's box");
    // One agent of each backend, on the device that runs it.
    assert_eq!(devices[0].id, LOCAL);
    assert_eq!(devices[0].tally.total(), 2, "a Herdr agent and a core's");
    assert_eq!(devices[1].tally.total(), 1, "its daemon's alone");
    assert_eq!(Tally::sum(&devices).total(), 3);
    assert_eq!(rows.len(), 2);

    // The core's row opens its pane, which a Herdr pane's opens through its
    // daemon.
    open(&view, cx);
    let row = cx
        .debug_bounds("devices-row-local")
        .expect("the device row");
    cx.simulate_click(row.center(), gpui::Modifiers::default());
    draw(cx);
    let agent = cx
        .debug_bounds("devices-agent-local-t1")
        .expect("the core agent's row");
    cx.simulate_click(agent.center(), gpui::Modifiers::default());
    draw(cx);
    // The tab the fixture opened belongs to no group the window shows, so
    // what a click is proved by is its pane in use, which the tab draws from
    // and takes the keyboard to.
    assert_eq!(
        view.read_with(cx, |view, _| view.core_terminals.active_pane(tab).cloned()),
        Some(id("t1")),
        "the tab shows the terminal whose row was clicked"
    );
}

/// Decision D58: a socket the user named may forward a daemon on another
/// machine, so this computer's core agents are not listed on it, in a row or
/// in the tally the headers and the tick read.
#[gpui::test]
fn a_forwarded_socket_lists_none_of_this_computers_core_agents(cx: &mut TestAppContext) {
    cx.update(|cx| crate::core_feature::install(true, cx));
    let (view, cx) = window(cx);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.endpoints[0].connection.target =
                ConnectTarget::Socket("/tmp/forwarded-remote.sock".into());
        });
    });
    join_core(&view, cx);
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.show_for_test(
                TerminalPanes::single(id("t1")),
                false,
                vec![info("t1", AgentStatus::Working)],
                cx,
            )
        })
    });
    cx.update(|_, cx| view.update(cx, |view, cx| view.poll_devices_overview(cx)));

    let (daemons, device) = view.read_with(cx, |view, _| {
        let daemons = view
            .live
            .snapshot
            .as_ref()
            .map_or(0, |shown| shown.agents.len());
        (daemons, view.overview_devices()[0].clone())
    });
    assert_eq!(device.id, LOCAL);
    assert!(
        !device
            .agents
            .iter()
            .any(|agent| matches!(agent.target, AgentTarget::Core { .. })),
        "a forwarded socket lists none of this computer's core agents"
    );
    assert_eq!(device.tally.total(), daemons, "its daemon's agents alone");
    let tally = view.read_with(cx, |view, _| {
        online_tally(
            &view.endpoints[0],
            view.endpoints[0].live(),
            &view.devices_overview.core,
        )
    });
    assert_eq!(tally.map(Tally::total), Some(daemons));
}
