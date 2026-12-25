// ABOUTME: Verifies that the mobile projection publishes local idle evidence through UniFFI.
// ABOUTME: Keeps a newly discovered idle agent distinct from a witnessed state change.
use super::*;

#[test]
fn first_seen_idle_has_a_minimum_age_even_in_the_first_hour() {
    let first = 1_000;
    assert_eq!(
        idle_age_group(Some(first), false, first + 2_207_978),
        IdleAgeGroup::Recent
    );
    assert_eq!(
        idle_age_group(Some(first), false, first),
        IdleAgeGroup::Recent
    );
    assert_eq!(
        idle_age_group(Some(first), false, first - 1),
        IdleAgeGroup::Unplaced
    );
    assert_eq!(
        idle_age_group(Some(0), false, first),
        IdleAgeGroup::Unplaced
    );
    assert_eq!(
        idle_age_group(Some(first), false, first + 3_600_000),
        IdleAgeGroup::OneToFiveHours
    );
}

#[test]
fn agent_report_compares_signals_and_excludes_private_data() {
    let mut state = Projection::new(geometry(3, 2, 8, 16).unwrap());
    assert!(state.diagnostic_agents().is_none());
    let mut snap = snapshot();
    snap.agents.truncate(1);
    let agent = &mut snap.agents[0];
    agent.name = Some("private name".into());
    agent.terminal_title = Some("private terminal title".into());
    agent.agent_status = AgentStatus::Working;
    agent.tokens = vec![("other".into(), "private text".into())];
    state.snapshot_at(Arc::new(snap.clone()), 1_000);
    snap.revision += 1;
    snap.agents[0].agent_status = AgentStatus::Done;
    snap.agents[0].state_change_seq = 42;
    snap.agents[0].tokens.push((
        "spaceport_osc7501".into(),
        r#"["blocked","permission",27,1999,"working"]"#.into(),
    ));
    state.snapshot_at(Arc::new(snap.clone()), 2_000);
    let report = state.diagnostic_agents().unwrap();
    assert!(!report.contains("private") && !report.contains("pane_id"));
    let data: serde_json::Value = serde_json::from_str(&report).unwrap();
    assert_eq!(data["confirmed_ms"], 2_000);
    let row = &data["agents"][0];
    assert_eq!(row["status"], "done");
    assert_eq!(row["sequence"], 42);
    assert_eq!(row["change"]["previous"]["status"], "working");
    assert_eq!(row["idle"]["onset_observed"], true);
    assert_eq!(row["osc7501"]["state"], "blocked");
    assert_eq!(row["osc7501"]["kind"], "permission");
    assert_eq!(row["osc7501"]["progress"], 27);
    assert_eq!(state.view().panes[0].status, "done");
    snap.revision += 1;
    snap.agents[0].tokens[1].1 = r#"["private",null,null,2000,null]"#.into();
    state.snapshot_at(Arc::new(snap), 3_000);
    let report = state.diagnostic_agents().unwrap();
    assert!(!report.contains("private"));
    let data: serde_json::Value = serde_json::from_str(&report).unwrap();
    assert!(data["agents"][0]["osc7501"].is_null());
    state.park();
    assert!(state.diagnostic_agents().is_none());
}

#[test]
fn agent_report_caps_rows_and_includes_the_total() {
    let mut state = Projection::new(geometry(3, 2, 8, 16).unwrap());
    let mut snap = snapshot();
    snap.agents = (0..65)
        .map(|i| {
            let mut a = snap.agents[0].clone();
            a.pane_id = format!("p{i}");
            a
        })
        .collect();
    state.snapshot(Arc::new(snap));
    let data: serde_json::Value =
        serde_json::from_str(&state.diagnostic_agents().unwrap()).unwrap();
    assert_eq!(data["total"], 65);
    assert_eq!(data["agents"].as_array().unwrap().len(), 64);
    state.disconnected = true;
    assert!(state.diagnostic_agents().is_none());
}

#[test]
fn mobile_rows_publish_idle_provenance_and_shared_age_bands() {
    let mut state = Projection::new(geometry(3, 2, 8, 16).unwrap());
    let mut snap = snapshot();
    snap.agents[0].agent_status = AgentStatus::Idle;
    state.snapshot(Arc::new(snap.clone()));
    let initial = state.view();
    let already_idle = &initial.panes[0];
    assert!(already_idle.idle_first_observed_ms.is_some());
    assert!(!already_idle.idle_onset_observed);

    snap.revision += 1;
    snap.agents[0].agent_status = AgentStatus::Working;
    state.snapshot(Arc::new(snap.clone()));
    assert!(state.view().panes[0].idle_first_observed_ms.is_none());
    snap.revision += 1;
    snap.agents[0].state_change_seq += 1;
    snap.agents[0].agent_status = AgentStatus::Done;
    state.snapshot(Arc::new(snap));
    let observed = state.view();
    let done = &observed.panes[0];
    assert!(done.idle_onset_observed);
    let start = done.idle_first_observed_ms.unwrap();
    assert_eq!(
        idle_age_group(Some(start), true, start + 3_600_000),
        IdleAgeGroup::OneToFiveHours
    );
    assert_eq!(idle_age_group(None, false, start), IdleAgeGroup::Unplaced);
}

#[test]
fn reconnect_only_restores_valid_evidence_for_the_same_idle_spell() {
    let saved = IdleSample {
        identity: Some("pi".into()),
        status: "idle".into(),
        sequence: Some(9),
        first_ms: Some(100),
        witnessed: false,
        confirmed_ms: 200,
    };
    let current = IdleSample {
        first_ms: Some(21_600_100),
        confirmed_ms: 21_600_100,
        ..saved.clone()
    };
    assert!(use_saved_idle(saved.clone(), current.clone()));
    let done = IdleSample {
        status: "done".into(),
        ..saved.clone()
    };
    assert!(use_saved_idle(done, current.clone()));
    for status in ["working", "blocked", "unknown", ""] {
        let changed = IdleSample {
            status: status.into(),
            ..current.clone()
        };
        assert!(!use_saved_idle(saved.clone(), changed));
    }
    for changed in [
        IdleSample {
            identity: Some("codex".into()),
            ..current.clone()
        },
        IdleSample {
            identity: None,
            ..current.clone()
        },
        IdleSample {
            sequence: Some(10),
            ..current.clone()
        },
        IdleSample {
            witnessed: true,
            ..current.clone()
        },
        IdleSample {
            confirmed_ms: 199,
            ..current.clone()
        },
    ] {
        assert!(!use_saved_idle(saved.clone(), changed));
    }
    for sequence in [None, Some(0)] {
        assert!(!use_saved_idle(
            IdleSample {
                sequence,
                ..saved.clone()
            },
            IdleSample {
                sequence,
                ..current.clone()
            }
        ));
    }
    for first_ms in [None, Some(0), Some(201)] {
        assert!(!use_saved_idle(
            IdleSample {
                first_ms,
                ..saved.clone()
            },
            current.clone()
        ));
    }
    let precise = IdleSample {
        witnessed: true,
        ..saved
    };
    assert!(use_saved_idle(precise.clone(), current.clone()));
    assert!(!use_saved_idle(
        precise,
        IdleSample {
            witnessed: true,
            ..current
        }
    ));
}
