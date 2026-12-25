// ABOUTME: Decides whether closing a pane or tab could lose work, for the "when busy" prompt.
// ABOUTME: Counts what cannot be told as a risk, except that a Herdr tab asks only for a busy agent.
use super::{CloseConfirmation, CloseTarget, HerdrClose};
use crate::{SpaceportWindow, config::ClosePrompt, core_terminals};
use gpui::App;
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};

fn busy(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Working | AgentStatus::Blocked)
}

/// Whether closing one herdr-core terminal could lose work. Without a known
/// agent, its foreground job tells a waiting shell from a running program.
pub(super) fn core_risk(info: Option<&TerminalInfo>, stale: bool) -> bool {
    let Some(info) = info.filter(|_| !stale) else {
        return true;
    };
    if info.state != RunState::Running {
        return false;
    }
    match info.agent {
        AgentStatus::Idle => false,
        AgentStatus::Working | AgentStatus::Blocked | AgentStatus::Done => true,
        AgentStatus::Unknown => match (&info.foreground, info.pid) {
            (Some(job), Some(shell)) => job.pid != shell,
            _ => true,
        },
    }
}

impl HerdrClose {
    /// Whether closing this could lose work. A tab asks as it always has:
    /// only while an agent in it is mid-task. A pane also asks for an agent
    /// whose result nobody has read, or whose status is unknown. Herdr reports
    /// no agent for a plain shell, and nothing about what else runs there.
    pub(super) fn at_risk(&self, snapshot: &ClientShellSnapshot) -> bool {
        let mut agents = snapshot.agents.iter().filter(|agent| {
            agent.tab_id == self.tab && self.pane.as_ref().is_none_or(|pane| agent.pane_id == *pane)
        });
        if self.pane.is_some() {
            return agents.any(|agent| agent.agent_status != AgentStatus::Idle);
        }
        // The tab's aggregate status may rank a finished agent above a
        // working one, so each agent in the tab is checked as well.
        agents.any(|agent| busy(agent.agent_status))
            || snapshot
                .tabs
                .iter()
                .any(|tab| tab.tab_id == self.tab && busy(tab.agent_status))
    }
}

impl SpaceportWindow {
    /// Whether `close` asks first. A close that ends terminals asks as a
    /// pane's does, once for whatever goes. A Rex end always asks: it destroys
    /// remote work.
    pub(super) fn close_asks(&self, close: &CloseConfirmation, cx: &App) -> bool {
        let prompt = match &close.target {
            CloseTarget::RexSession { .. } => ClosePrompt::Always,
            _ if close.closes_pane() || close.closes_core_tab() => self.config.confirm_close_pane,
            _ => self.config.confirm_close_tab,
        };
        match prompt {
            ClosePrompt::Always => true,
            ClosePrompt::Never => false,
            ClosePrompt::WhenBusy => self.close_at_risk(&close.target, cx),
        }
    }

    fn close_at_risk(&self, target: &CloseTarget, cx: &App) -> bool {
        let stale = core_terminals::machine_catalog_stale(cx);
        let core = |terminal: &TerminalId| core_risk(self.core_terminal_info(terminal), stale);
        match target {
            CloseTarget::Herdr(herdr) => self
                .live
                .snapshot
                .as_ref()
                .is_some_and(|snapshot| herdr.at_risk(snapshot)),
            CloseTarget::Core { terminal, .. } => core(terminal),
            CloseTarget::CoreTab { tab } => core_terminals::layout(*tab, cx)
                .is_none_or(|(panes, _)| panes.terminals().into_iter().any(core)),
            CloseTarget::RexSession { .. } => true,
        }
    }
}
