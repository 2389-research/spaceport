// ABOUTME: Verifies that the mobile projection publishes local idle evidence through UniFFI.
// ABOUTME: Keeps a newly discovered idle agent distinct from a witnessed state change.
use super::*;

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
