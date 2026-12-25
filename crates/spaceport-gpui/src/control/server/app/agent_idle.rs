// ABOUTME: Reads the chosen pane's idle observation from the window that owns its workspace.
// ABOUTME: Uses the sidebar's confirmation time so a cached observation keeps its last age.
use super::{Caller, Reply, Response, SpaceportWindow};
use crate::control::{
    protocol::app::AgentIdleAge,
    server::{herdr_pane, not_found, work},
};
use spaceport_client::agent_idle::{IdleAgeGroup, now_ms};

pub(super) fn read(view: &SpaceportWindow, caller: &Caller, pane: Option<&str>) -> Response {
    let found = match work::find(view, caller) {
        Ok(found) => found,
        Err(response) => return response,
    };
    // A caller in a herdr-core terminal names that terminal's address, which
    // is nobody's Herdr pane, so the workspace's focused pane answers instead.
    let named = pane.or_else(|| herdr_pane(found.snapshot, caller.pane_id.as_deref()));
    let Some(pane) = named.or(found.snapshot.focused_pane_id.as_deref()) else {
        return not_found("This workspace has no focused pane");
    };
    if !found
        .snapshot
        .panes
        .iter()
        .any(|p| p.pane_id == pane && p.workspace_id == found.workspace.workspace_id)
    {
        return not_found("This workspace does not contain the requested pane");
    }
    // A pane no agent runs in has no idle spell to time, so saying so answers
    // the question: a null age would read as one merely not measured yet.
    if !found
        .snapshot
        .agents
        .iter()
        .any(|agent| agent.pane_id == pane)
    {
        return not_found(format!("No agent is listed in pane {pane}"));
    }
    let live = view.live_of(found.index);
    let confirmed = live.agent_confirmed_at(now_ms());
    let age = live
        .agent_idle(pane)
        .filter(|idle| idle.minimum_group(confirmed) != IdleAgeGroup::Unplaced)
        .map(|idle| AgentIdleAge {
            seconds: confirmed.saturating_sub(idle.first_observed_ms) / 1000,
            lower_bound: !idle.onset_observed,
        });
    Response::App {
        reply: Reply::AgentIdle {
            pane: pane.to_owned(),
            age,
        },
    }
}
