//! How a daemon snapshot becomes counts, and how several hosts' counts add up.
use super::*;

#[test]
fn counts_map_the_reported_status_with_counts_agent_and_count_each_pane_once() {
    let snapshot = snapshot(
        "boot-v1",
        &["p1", "p2", "p2"],
        &[
            ("p1", AgentStatus::Working),
            ("p1", AgentStatus::Blocked),
            ("p2", AgentStatus::Done),
            ("p3", AgentStatus::Idle),
            ("", AgentStatus::Unknown),
        ],
    );

    assert_eq!(
        from_snapshots::of(&snapshot),
        Counts {
            working: 1,
            blocked: 1,
            done: 1,
            idle: 1,
            unknown: 1,
            sessions: 3,
        }
    );
}

#[test]
fn an_empty_snapshot_counts_nothing() {
    assert_eq!(
        from_snapshots::of(&snapshot("boot-v1", &[], &[])),
        Counts::default()
    );
}

#[test]
fn adding_counts_sums_each_field_and_saturates() {
    let mut total = counted(1, 2, 3, 4);
    from_snapshots::add(
        &mut total,
        Counts {
            working: 1,
            blocked: 1,
            done: 1,
            idle: 1,
            unknown: 1,
            sessions: 1,
        },
    );
    assert_eq!(
        total,
        Counts {
            working: 2,
            blocked: 3,
            done: 4,
            idle: 1,
            unknown: 1,
            sessions: 5,
        }
    );

    let mut maxed = Counts {
        working: u32::MAX,
        ..Counts::default()
    };
    from_snapshots::add(
        &mut maxed,
        Counts {
            working: 1,
            ..Counts::default()
        },
    );
    assert_eq!(maxed.working, u32::MAX);
}
