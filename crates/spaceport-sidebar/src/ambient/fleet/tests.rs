use super::*;
use core::prelude::v1::test;
use spaceport_client::protocol::AgentStatus;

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
