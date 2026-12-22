//! Counts from the Herdr 1 snapshots the app holds: sessions and agents by
//! the status their daemon reported, and nothing a person typed.
use spaceport_client::protocol::ClientShellSnapshot;
use spaceport_control_protocol::presence::Counts;

/// `snapshot` as counts: one session for each pane it lists (including a pane
/// only an agent names, the same rows `observe` calls sessions), and one agent
/// for each agent entry tallied with [`Counts::agent`].
pub(super) fn of(snapshot: &ClientShellSnapshot) -> Counts {
    let mut counts = Counts {
        sessions: sessions(snapshot),
        ..Counts::default()
    };
    for agent in &snapshot.agents {
        counts.agent(agent.agent_status);
    }
    counts
}

/// Distinct panes the snapshot lists: a pane named twice counts once, and an
/// empty id names no pane.
fn sessions(snapshot: &ClientShellSnapshot) -> u32 {
    let listed = snapshot
        .panes
        .iter()
        .map(|pane| pane.pane_id.as_str())
        .chain(snapshot.agents.iter().map(|agent| agent.pane_id.as_str()));
    let mut panes: Vec<&str> = Vec::new();
    for pane in listed {
        if !pane.is_empty() && !panes.contains(&pane) {
            panes.push(pane);
        }
    }
    u32::try_from(panes.len()).unwrap_or(u32::MAX)
}

/// Adds `found` to `into`, saturating rather than wrapping a total no
/// snapshot could reach.
pub(super) fn add(into: &mut Counts, found: Counts) {
    into.working = into.working.saturating_add(found.working);
    into.blocked = into.blocked.saturating_add(found.blocked);
    into.done = into.done.saturating_add(found.done);
    into.idle = into.idle.saturating_add(found.idle);
    into.unknown = into.unknown.saturating_add(found.unknown);
    into.sessions = into.sessions.saturating_add(found.sessions);
}
