// ABOUTME: Compares Herdr with optional program evidence only on an explicit diagnostics request.
// ABOUTME: Limits the report to typed facts from the active roster without names, IDs or terminal text.
use super::Projection;
use serde_json::json;
use spaceport_backend::program::Evidence;

impl Projection {
    pub(crate) fn diagnostic_agents(&self) -> Option<String> {
        let snapshot = self.snapshot.as_ref()?;
        if self.disconnected || !self.is_active() || snapshot.agents.is_empty() {
            return None;
        }
        let rows: Vec<_> = snapshot
            .agents
            .iter()
            .take(64)
            .map(|agent| {
                json!({
                    "focused": agent.focused,
                    "status": agent.agent_status,
                    "sequence": agent.state_change_seq,
                    "change": self.idle.change(&agent.pane_id),
                    "idle": self.idle.get(&agent.pane_id),
                    "osc7501": Evidence::from_tokens(&agent.tokens),
                })
            })
            .collect();
        Some(
            json!({
                "agents": rows,
                "total": snapshot.agents.len(),
                "confirmed_ms": snapshot.observed_at_ms,
            })
            .to_string(),
        )
    }
}
