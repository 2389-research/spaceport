// ABOUTME: Decides whether closing a pane or tab could lose work, for the "when busy" prompt.
// ABOUTME: Counts what cannot be told as a risk, except that a Herdr tab asks only for a busy agent.
use super::{CloseConfirmation, CloseTarget, HerdrClose, caption};
use crate::{
    SpaceportWindow,
    browser::TabId,
    config::ClosePrompt,
    core_terminals::{self, panes::PaneOwner},
};
use gpui::App;
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_client::protocol::{AgentStatus, ClientShellAgent, ClientShellSnapshot};
use spaceport_i18n::fl;

fn busy(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Working | AgentStatus::Blocked)
}

/// What closing a herdr-core terminal could lose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum CoreRisk {
    /// The program, or something it reports on, is not finished with.
    Agent(AgentStatus),
    /// A program runs, named as the daemon names it.
    Program(String),
    /// Nothing says whether anything runs.
    Unclear,
}

/// What closing one herdr-core terminal could lose, or none when it is known
/// to wait. Without a known agent, its foreground job tells a waiting shell
/// from a running program.
pub(super) fn core_risk(info: Option<&TerminalInfo>, stale: bool) -> Option<CoreRisk> {
    let Some(info) = info.filter(|_| !stale) else {
        return Some(CoreRisk::Unclear);
    };
    if info.state != RunState::Running {
        return None;
    }
    let reported = [Some(info.agent), info.child_agents];
    let unfinished = [
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Done,
    ]
    .into_iter()
    .find(|status| reported.contains(&Some(*status)));
    if let Some(status) = unfinished {
        return Some(CoreRisk::Agent(status));
    }
    if info.child_agents == Some(AgentStatus::Unknown) {
        return Some(CoreRisk::Unclear);
    }
    if info.agent == AgentStatus::Idle {
        return None;
    }
    let (Some(job), Some(own)) = (&info.foreground, info.pid) else {
        return Some(CoreRisk::Unclear);
    };
    // The terminal's own program is in front at a prompt, and also when the
    // terminal was started for one command, which is no shell.
    if job.pid == own && waiting_shell(&job.argv) {
        return None;
    }
    let name = job.name.as_deref().or(job.argv.first().map(String::as_str));
    Some(caption(name).map_or(CoreRisk::Unclear, CoreRisk::Program))
}

/// Whether `argv` is a shell reading a prompt. A shell given a command or a
/// script is running it, so only options known to leave a prompt pass.
fn waiting_shell(argv: &[String]) -> bool {
    let Some((program, options)) = argv.split_first() else {
        return false;
    };
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    // A login shell is started under its name with a dash in front.
    let name = name.trim_start_matches('-').to_ascii_lowercase();
    SHELLS.contains(&name.trim_end_matches(".exe"))
        && options
            .iter()
            .all(|option| PROMPT_OPTIONS.contains(&option.to_ascii_lowercase().as_str()))
}

const SHELLS: &[&str] = &[
    // keep-sorted start
    "bash",
    "cmd",
    "csh",
    "dash",
    "elvish",
    "fish",
    "ksh",
    "nu",
    "powershell",
    "pwsh",
    "sh",
    "tcsh",
    "xonsh",
    "zsh",
    // keep-sorted end
];

const PROMPT_OPTIONS: &[&str] = &[
    // keep-sorted start
    "--interactive",
    "--login",
    "-i",
    "-il",
    "-l",
    "-li",
    "-login",
    "-nologo",
    // keep-sorted end
];

impl HerdrClose {
    /// Whether closing this could lose work. A tab asks as it always has:
    /// only while an agent in it is mid-task. A pane also asks for an agent
    /// whose result nobody has read, or whose status is unknown. Herdr reports
    /// no agent for a plain shell, and nothing about what else runs there.
    pub(super) fn at_risk(&self, snapshot: &ClientShellSnapshot) -> bool {
        let mut agents = self.agents(snapshot);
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

    fn agents<'a>(
        &'a self,
        snapshot: &'a ClientShellSnapshot,
    ) -> impl Iterator<Item = &'a ClientShellAgent> {
        snapshot.agents.iter().filter(|agent| {
            agent.tab_id == self.tab && self.pane.as_ref().is_none_or(|pane| agent.pane_id == *pane)
        })
    }

    /// What closing this would lose, in the dialog's words: the agents mid-task
    /// here, and for a pane also a result nobody has read or a status nobody
    /// knows.
    pub(super) fn warning(&self, snapshot: &ClientShellSnapshot) -> Option<String> {
        let named = |agent: &ClientShellAgent| {
            (
                crate::sidebar::agent_name(agent).to_owned(),
                agent.agent_status,
            )
        };
        let busy: Vec<_> = self
            .agents(snapshot)
            .filter(|agent| busy(agent.agent_status))
            .map(named)
            .collect();
        if self.pane.is_none() || !busy.is_empty() {
            return busy_warning(&busy);
        }
        let (agent, status) = self.agents(snapshot).map(named).next()?;
        match status {
            AgentStatus::Done => Some(fl!("close-modal-agent-unread", agent = agent)),
            AgentStatus::Unknown => Some(fl!("close-modal-agent-unclear", agent = agent)),
            AgentStatus::Idle | AgentStatus::Working | AgentStatus::Blocked => None,
        }
    }
}

/// Names one agent that is mid-task, or counts several.
fn busy_warning(busy: &[(String, AgentStatus)]) -> Option<String> {
    match busy {
        [] => None,
        [(agent, AgentStatus::Blocked)] => {
            Some(fl!("close-modal-agent-waiting", agent = agent.clone()))
        }
        [(agent, _)] => Some(fl!("close-modal-agent-working", agent = agent.clone())),
        agents => Some(fl!("close-modal-agents-busy", count = agents.len())),
    }
}

/// What closing these herdr-core terminals would lose, each named as its pane
/// is. Agents mid-task come first, then one other risk or a count of them.
fn core_warning(risks: &[(String, CoreRisk)]) -> Option<String> {
    let busy: Vec<_> = risks
        .iter()
        .filter_map(|(pane, risk)| match risk {
            CoreRisk::Agent(status) if busy(*status) => Some((pane.clone(), *status)),
            _ => None,
        })
        .collect();
    if !busy.is_empty() {
        return busy_warning(&busy);
    }
    match risks {
        [] => None,
        [(pane, CoreRisk::Agent(_))] => {
            Some(fl!("close-modal-agent-finished", agent = pane.clone()))
        }
        [(_, CoreRisk::Program(program))] => Some(fl!(
            "close-modal-program-running",
            program = program.clone()
        )),
        [(_, CoreRisk::Unclear)] => Some(fl!("close-modal-unclear")),
        panes => Some(fl!("close-modal-panes-at-risk", count = panes.len())),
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
        match target {
            CloseTarget::Herdr(herdr) => self
                .live
                .snapshot
                .as_ref()
                .is_some_and(|snapshot| herdr.at_risk(snapshot)),
            CloseTarget::Core { .. } | CloseTarget::CoreTab { .. } => self
                .core_risks(target, cx)
                .is_none_or(|risks| !risks.is_empty()),
            CloseTarget::RexSession { .. } => true,
        }
    }

    /// The herdr-core panes `target` closes that could lose work, each by its
    /// name, or none when their tab is gone.
    fn core_risks(&self, target: &CloseTarget, cx: &App) -> Option<Vec<(String, CoreRisk)>> {
        let stale = core_terminals::machine_catalog_stale(cx);
        let risk = |tab: TabId, terminal: &TerminalId| {
            let risk = core_risk(self.core_terminal_info(terminal), stale)?;
            let (label, _) = self.core_pane_label(PaneOwner::Tab(tab), terminal, cx);
            let label = caption(Some(&label)).unwrap_or_else(|| terminal.to_string());
            Some((label, risk))
        };
        match target {
            CloseTarget::Core { tab, terminal, .. } => {
                Some(risk(*tab, terminal).into_iter().collect())
            }
            CloseTarget::CoreTab { tab } => {
                let (panes, _) = core_terminals::layout(*tab, cx)?;
                let terminals = panes.terminals().into_iter();
                Some(
                    terminals
                        .filter_map(|terminal| risk(*tab, terminal))
                        .collect(),
                )
            }
            CloseTarget::Herdr(_) | CloseTarget::RexSession { .. } => Some(Vec::new()),
        }
    }

    /// What closing the dialog's target would lose now. The dialog asks on
    /// every draw, so a status that changes while it is open changes this too.
    pub(super) fn close_warning(&self, close: &CloseConfirmation, cx: &App) -> Option<String> {
        match &close.target {
            CloseTarget::Herdr(herdr) => herdr.warning(self.live.snapshot.as_ref()?),
            CloseTarget::Core { .. } | CloseTarget::CoreTab { .. } => {
                core_warning(&self.core_risks(&close.target, cx)?)
            }
            CloseTarget::RexSession { .. } => close.rex_agents.clone(),
        }
    }
}
