use super::*;
use core::prelude::v1::test;
use spaceport_client::protocol::AgentStatus;

mod weather;

/// One agent per `status`, in the order given: what a scene may read about an
/// agent, and nothing else about it.
fn fleet_of(statuses: &[AgentStatus]) -> Fleet {
    Fleet::new(
        statuses
            .iter()
            .enumerate()
            .map(|(index, status)| Creature {
                endpoint: "local".into(),
                pane: format!("p{index}").into(),
                status: *status,
            })
            .collect(),
    )
}

/// The fleet lists the agents the snapshot gave it, in its own order, and counts
/// the blocked ones among them.
#[test]
fn the_fleet_lists_its_agents_and_counts_the_blocked_ones() {
    let fleet = fleet_of(&[
        AgentStatus::Working,
        AgentStatus::Blocked,
        AgentStatus::Idle,
        AgentStatus::Blocked,
        AgentStatus::Done,
    ]);
    let panes: Vec<&str> = fleet
        .agents()
        .iter()
        .map(|agent| agent.pane.as_ref())
        .collect();
    assert_eq!(panes, ["p0", "p1", "p2", "p3", "p4"]);
    assert_eq!(fleet.blocked(), 2);
    assert_eq!(Fleet::default().blocked(), 0);
    assert!(Fleet::default().agents().is_empty());
}

/// The fleet counted by the state each agent's row announces: every status the
/// daemon reports has a count, so no agent goes uncounted, and the total is the
/// fleet's own length.
#[test]
fn the_fleet_counts_its_agents_by_state() {
    let fleet = fleet_of(&[
        AgentStatus::Working,
        AgentStatus::Blocked,
        AgentStatus::Idle,
        AgentStatus::Blocked,
        AgentStatus::Done,
        AgentStatus::Unknown,
        AgentStatus::Working,
    ]);
    let counts = fleet.counts();
    assert_eq!(counts, FleetCounts::of(&fleet));
    assert_eq!(counts.blocked, 2);
    assert_eq!(counts.working, 2);
    assert_eq!(counts.idle, 1);
    assert_eq!(counts.done, 1);
    assert_eq!(counts.unknown, 1);
    assert_eq!(counts.total(), 7);
    assert_eq!(counts.blocked, fleet.blocked());
    for (status, count) in [
        (AgentStatus::Blocked, 2),
        (AgentStatus::Working, 2),
        (AgentStatus::Idle, 1),
        (AgentStatus::Done, 1),
        (AgentStatus::Unknown, 1),
    ] {
        assert_eq!(counts.count(status), count, "{status:?}");
    }
    assert_eq!(Fleet::default().counts(), FleetCounts::default());
    assert_eq!(FleetCounts::default().total(), 0);
}

/// The counts read the states and nothing else: a fleet whose agents were
/// renamed, or that the daemon lists in another order, counts the same, so no
/// name, title or pane reaches the weather.
#[test]
fn the_counts_read_the_states_and_nothing_else() {
    let fleet = fleet_of(&[AgentStatus::Working, AgentStatus::Blocked]);
    let renamed = Fleet::new(
        fleet
            .agents()
            .iter()
            .map(|agent| Creature {
                endpoint: "another".into(),
                pane: format!("{}x", agent.pane).into(),
                status: agent.status,
            })
            .collect(),
    );
    let reordered = Fleet::new(fleet.agents().iter().rev().cloned().collect());
    assert_eq!(fleet.counts(), renamed.counts());
    assert_eq!(fleet.counts(), reordered.counts());
}
