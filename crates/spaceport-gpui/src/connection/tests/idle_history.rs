// ABOUTME: Exercises idle evidence across real bridge inbox replacements.
// ABOUTME: Checks late readers, contended resets, and explicit target changes.
use super::*;
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};

fn snapshot(revision: u64, status: AgentStatus) -> Arc<ClientShellSnapshot> {
    let mut snap = crate::sidebar::layout_tests::snapshot(1);
    snap.revision = revision;
    snap.agents.truncate(1);
    snap.agents[0].state_change_seq = revision;
    snap.agents[0].agent_status = status;
    Arc::new(snap)
}

#[test]
fn a_same_host_reset_keeps_confirmed_idle_without_sharing_the_retired_inbox() {
    let mut bridge = ConnectionBridge::new(ConnectTarget::Local);
    let retired = bridge.inbox.clone();
    {
        let mut reader = retired.lock().unwrap();
        reader.apply(
            ClientEvent::Snapshot(snapshot(1, AgentStatus::Working)),
            crate::state::describe,
            crate::state::localize,
        );
        reader.apply(
            ClientEvent::Snapshot(snapshot(2, AgentStatus::Idle)),
            crate::state::describe,
            crate::state::localize,
        );
    }
    let idle = bridge.take_update().unwrap().agent_idle("p0").unwrap();
    assert!(idle.onset_observed);
    let mut reader = retired.lock().unwrap();
    bridge.detach(true);
    reader.apply(
        ClientEvent::Snapshot(snapshot(3, AgentStatus::Working)),
        crate::state::describe,
        crate::state::localize,
    );
    drop(reader);

    bridge.reset(ConnectionStatus::Connecting, true);
    bridge.inbox.lock().unwrap().apply(
        ClientEvent::Snapshot(snapshot(2, AgentStatus::Idle)),
        crate::state::describe,
        crate::state::localize,
    );
    assert_eq!(bridge.take_update().unwrap().agent_idle("p0"), Some(idle));

    bridge.target = ConnectTarget::Socket("/unrelated-test-client.sock".into());
    bridge.reset(ConnectionStatus::Connecting, true);
    bridge.inbox.lock().unwrap().apply(
        ClientEvent::Snapshot(snapshot(2, AgentStatus::Idle)),
        crate::state::describe,
        crate::state::localize,
    );
    assert!(
        !bridge
            .take_update()
            .unwrap()
            .agent_idle("p0")
            .unwrap()
            .onset_observed
    );
}

fn deliver(bridge: &ConnectionBridge, snap: Arc<ClientShellSnapshot>, at: u64) -> LiveState {
    {
        let mut state = bridge.inbox.lock().unwrap();
        state.status = ConnectionStatus::Connected;
        state.idle_tracker.observe(&snap, at);
        state.apply(
            ClientEvent::Snapshot(snap),
            crate::state::describe,
            crate::state::localize,
        );
        state.last_agent_snapshot_ms = at;
    }
    bridge.take_update().unwrap()
}

fn launch(path: &std::path::Path, target: ConnectTarget) -> (idle::History, ConnectionBridge) {
    let history = idle::History::at(path.to_owned());
    let mut bridge = ConnectionBridge::new(target);
    bridge.history = history.session(&bridge.target);
    bridge.reset(ConnectionStatus::Connecting, true);
    (history, bridge)
}

#[test]
fn a_cold_launch_restores_only_confirmed_idle_and_retires_working_rows() {
    use spaceport_client::agent_idle::IdleAgeGroup;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("idle.json");
    let target = ConnectTarget::Ssh {
        target: "private-server".into(),
        session: "private-session".into(),
    };
    let (history, bridge) = launch(&path, target.clone());
    deliver(&bridge, snapshot(1, AgentStatus::Working), 10);
    let snap = snapshot(2, AgentStatus::Idle);
    let original = deliver(&bridge, snap.clone(), 20).agent_idle("p0").unwrap();
    assert!(original.onset_observed);
    history.finish();
    let record = std::fs::read_to_string(&path).unwrap();
    for text in [
        "private-server",
        "private-session",
        "layout-test",
        "p0",
        spaceport_client::text::agent_name(&snap.agents[0]),
    ] {
        assert!(!record.contains(text), "{text}");
    }

    let later = 21_600_020;
    let (history, bridge) = launch(&path, target.clone());
    assert!(bridge.inbox.lock().unwrap().agent_idle("p0").is_none());
    let live = deliver(&bridge, snap.clone(), later);
    let restored = live.agent_idle("p0").unwrap();
    assert_eq!(restored, original);
    assert_eq!(restored.group(later), IdleAgeGroup::FiveHoursOrMore);
    assert!(
        deliver(&bridge, snapshot(3, AgentStatus::Working), later + 1)
            .agent_idle("p0")
            .is_none()
    );
    history.finish();
    let (history, bridge) = launch(&path, target);
    let fresh = deliver(&bridge, snap, later + 2).agent_idle("p0").unwrap();
    assert_eq!(fresh.first_observed_ms, later + 2);
    assert!(!fresh.onset_observed);
    history.finish();
}

#[test]
fn a_cold_launch_rejects_unproven_continuity() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("idle.json");
    let target = ConnectTarget::Socket(dir.path().join("a.sock"));
    let (history, bridge) = launch(&path, target.clone());
    let snap = snapshot(2, AgentStatus::Idle);
    deliver(&bridge, snap.clone(), 300);
    history.finish();
    let saved = std::fs::read(&path).unwrap();
    for case in [
        "unchanged",
        "socket",
        "boot",
        "pane",
        "name",
        "kind",
        "worked",
        "no sequence",
        "clock",
        "corrupt",
    ] {
        std::fs::write(&path, &saved).unwrap();
        let mut current = (*snap).clone();
        let mut at = 20_000_000;
        let mut host = target.clone();
        match case {
            "unchanged" => current.revision += 1,
            "socket" => host = ConnectTarget::Socket(dir.path().join("b.sock")),
            "boot" => current.boot_id = "other".into(),
            "pane" => current.agents[0].pane_id = "other".into(),
            "name" => current.agents[0].display_agent = Some("other".into()),
            "kind" => current.agents[0].agent = Some("other".into()),
            "worked" => current.agents[0].state_change_seq += 2,
            "no sequence" => current.agents[0].state_change_seq = 0,
            "clock" => at = 299,
            "corrupt" => std::fs::write(&path, b"{").unwrap(),
            _ => unreachable!(),
        }
        let (history, bridge) = launch(&path, host);
        let pane = current.agents[0].pane_id.clone();
        let live = deliver(&bridge, Arc::new(current), at);
        let idle = live.agent_idle(&pane).unwrap();
        assert!(!idle.onset_observed, "{case}");
        assert_eq!(
            idle.first_observed_ms,
            if case == "unchanged" { 300 } else { at },
            "{case}"
        );
        history.finish();
    }
}

#[test]
fn late_parked_readings_cannot_reset_the_primary_windows_clock() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("idle.json");
    let target = ConnectTarget::Socket(dir.path().join("private.sock"));
    let (history, first) = launch(&path, target.clone());
    let snap = snapshot(2, AgentStatus::Idle);
    let original = deliver(&first, snap.clone(), 20).agent_idle("p0").unwrap();
    history.finish();

    let (history, primary) = launch(&path, target.clone());
    let mut parked = ConnectionBridge::new(target.clone());
    parked.history = history.session(&target);
    let later = 21_600_020;
    assert_eq!(
        deliver(&primary, snap.clone(), later + 1).agent_idle("p0"),
        Some(original)
    );
    assert_eq!(
        deliver(&parked, snap.clone(), later).agent_idle("p0"),
        Some(original)
    );
    history.finish();
    let (history, reader) = launch(&path, target.clone());
    assert_eq!(
        deliver(&reader, snap.clone(), later + 2).agent_idle("p0"),
        Some(original)
    );

    let mut behind = ConnectionBridge::new(target.clone());
    behind.history = history.session(&target);
    deliver(&reader, snapshot(3, AgentStatus::Working), later + 3);
    deliver(&behind, snap.clone(), later + 4);
    history.finish();
    let (history, reader) = launch(&path, target);
    let fresh = deliver(&reader, snap, later + 5).agent_idle("p0").unwrap();
    assert_eq!(fresh.first_observed_ms, later + 5);
    history.finish();
}

#[test]
fn reconnect_saves_new_idle_even_when_the_previous_client_had_more_snapshots() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("idle.json");
    let target = ConnectTarget::Socket(dir.path().join("private.sock"));
    let (history, old) = launch(&path, target.clone());
    // Working panes do not consume the saved idle budget or hide later changes.
    let report = |revision, sequence, status| {
        let mut snap = snapshot(revision, status);
        let agents = &mut Arc::make_mut(&mut snap).agents;
        let mut tracked = agents.pop().unwrap();
        tracked.state_change_seq = sequence;
        for i in 1..=idle::MAX_AGENTS {
            let mut other = tracked.clone();
            other.pane_id = format!("p{i}");
            other.agent_status = AgentStatus::Working;
            other.state_change_seq = 1;
            agents.push(other);
        }
        agents.push(tracked);
        snap
    };
    deliver(&old, report(50, 50, AgentStatus::Working), 100);

    let mut current = ConnectionBridge::new(target.clone());
    current.history = history.session(&target);
    let idle = report(1, 51, AgentStatus::Idle);
    let expected = deliver(&current, idle.clone(), 200)
        .agent_idle("p0")
        .unwrap();
    // A parked client can deliver an older report with a higher local revision.
    deliver(&old, report(52, 50, AgentStatus::Working), 300);
    history.finish();

    let (history, reader) = launch(&path, target);
    assert_eq!(deliver(&reader, idle, 400).agent_idle("p0"), Some(expected));
    history.finish();
}

#[test]
fn history_limits_do_not_hide_live_agents() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("idle.json");
    let target = ConnectTarget::Socket(dir.path().join("active.sock"));
    let (history, bridge) = launch(&path, target.clone());
    let mut many = (*snapshot(2, AgentStatus::Idle)).clone();
    let template = many.agents[0].clone();
    many.agents = (0..=idle::MAX_AGENTS)
        .map(|i| {
            let mut agent = template.clone();
            agent.pane_id = format!("p{i}");
            agent
        })
        .collect();
    let many = Arc::new(many);
    let overflow = format!("p{}", idle::MAX_AGENTS);
    let live = deliver(&bridge, many.clone(), 20);
    assert!(live.agent_idle(&overflow).is_some());
    history.finish();

    let (history, bridge) = launch(&path, target);
    let live = deliver(&bridge, many, 30);
    assert_eq!(live.agent_idle("p0").unwrap().first_observed_ms, 20);
    assert_eq!(live.agent_idle(&overflow).unwrap().first_observed_ms, 30);
    history.finish();
}

#[test]
fn queued_snapshots_from_a_retired_boot_cannot_replace_a_new_daemon() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("idle.json");
    let target = ConnectTarget::Socket(dir.path().join("private.sock"));
    let (history, old) = launch(&path, target.clone());
    deliver(&old, snapshot(1, AgentStatus::Idle), 10);
    let mut current = ConnectionBridge::new(target.clone());
    current.history = history.session(&target);
    let mut restarted = (*snapshot(1, AgentStatus::Idle)).clone();
    restarted.boot_id = "restart".into();
    let restarted = Arc::new(restarted);
    let expected = deliver(&current, restarted.clone(), 20)
        .agent_idle("p0")
        .unwrap();
    assert_eq!(expected.first_observed_ms, 20);
    deliver(&old, snapshot(2, AgentStatus::Idle), 30);
    history.finish();

    let (history, reader) = launch(&path, target);
    assert_eq!(
        deliver(&reader, restarted, 40).agent_idle("p0"),
        Some(expected)
    );
    history.finish();
}

#[test]
fn explicit_socket_launches_do_not_overwrite_each_others_state() {
    let dir = tempfile::tempdir().unwrap();
    let connect = |target: ConnectTarget| {
        let history = idle::History::for_launch(dir.path(), &target).unwrap();
        let mut bridge = ConnectionBridge::new(target);
        bridge.history = history.session(&bridge.target);
        (history, bridge)
    };
    let target = ConnectTarget::Socket(dir.path().join("private.sock"));
    let (normal, first) = connect(ConnectTarget::Local);
    let (explicit, other) = connect(target.clone());
    let snap = snapshot(2, AgentStatus::Idle);
    deliver(&first, snap.clone(), 10);
    normal.finish();
    deliver(&other, snap.clone(), 20);
    explicit.finish();
    for (host, start) in [(ConnectTarget::Local, 10), (target, 20)] {
        let (history, reader) = connect(host);
        assert_eq!(
            deliver(&reader, snap.clone(), 30)
                .agent_idle("p0")
                .unwrap()
                .first_observed_ms,
            start
        );
        history.finish();
    }
}
