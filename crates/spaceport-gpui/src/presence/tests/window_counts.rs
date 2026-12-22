//! What every window's hosts contribute to this instance's counts: connected
//! enabled hosts once each, and never a disabled or disconnected host's
//! retained snapshot.
use super::*;
use crate::{SpaceportWindow, endpoint::Endpoint, sidebar::layout_tests::fixture_window};
use gpui::{Entity, TestAppContext};
use spaceport_client::ConnectTarget;

fn hosting(
    id: &str,
    label: &str,
    target: ConnectTarget,
    snapshot: ClientShellSnapshot,
) -> Endpoint {
    let mut endpoint = Endpoint::new(id.into(), label.into(), target, true);
    endpoint.read_snapshot_for_test(snapshot);
    endpoint
}

fn showing(cx: &mut TestAppContext, endpoints: Vec<Endpoint>) -> Entity<SpaceportWindow> {
    let (view, _) = cx.add_window_view(fixture_window);
    cx.update(|cx| {
        view.update(cx, |view, _| {
            view.endpoints = endpoints;
            view.selected_endpoint = 0;
        });
    });
    view
}

#[gpui::test]
fn app_counts_sums_connected_hosts_once_and_ignores_disabled_or_disconnected_ones(
    cx: &mut TestAppContext,
) {
    let local = hosting(
        "local",
        "Local",
        ConnectTarget::Local,
        snapshot("boot-v1", &["p1"], &[("p1", AgentStatus::Working)]),
    );
    let mut disabled = hosting(
        "disabled",
        "Disabled",
        ConnectTarget::Ssh {
            target: "disabled".into(),
            session: "default".into(),
        },
        snapshot("boot-v2", &["a1"], &[("a1", AgentStatus::Blocked)]),
    );
    disabled.set_enabled_for_test(false);
    let mut disconnected = hosting(
        "disconnected",
        "Disconnected",
        ConnectTarget::Ssh {
            target: "disconnected".into(),
            session: "default".into(),
        },
        snapshot("boot-v3", &["b1"], &[("b1", AgentStatus::Done)]),
    );
    disconnected.live_mut().status = crate::state::ConnectionStatus::Disconnected;
    showing(cx, vec![local, disabled, disconnected]);

    // A second window showing the same host contributes nothing extra.
    showing(
        cx,
        vec![hosting(
            "local",
            "Local",
            ConnectTarget::Local,
            snapshot("boot-v1", &["p1"], &[("p1", AgentStatus::Working)]),
        )],
    );

    let counts = cx.update(app::app_counts);
    assert_eq!(
        counts,
        Counts {
            working: 1,
            sessions: 1,
            ..Counts::default()
        }
    );
}

#[gpui::test]
fn app_counts_adds_distinct_hosts(cx: &mut TestAppContext) {
    let remote_target = ConnectTarget::Ssh {
        target: "studio".into(),
        session: "default".into(),
    };
    let local = hosting(
        "local",
        "Local",
        ConnectTarget::Local,
        snapshot("boot-v1", &["p1"], &[("p1", AgentStatus::Working)]),
    );
    let remote = hosting(
        "studio",
        "Studio",
        remote_target,
        snapshot(
            "boot-v2",
            &["p2", "p3"],
            &[("p2", AgentStatus::Blocked), ("p3", AgentStatus::Idle)],
        ),
    );
    showing(cx, vec![local, remote]);

    let counts = cx.update(app::app_counts);
    assert_eq!(
        counts,
        Counts {
            working: 1,
            blocked: 1,
            idle: 1,
            sessions: 3,
            ..Counts::default()
        }
    );
}
