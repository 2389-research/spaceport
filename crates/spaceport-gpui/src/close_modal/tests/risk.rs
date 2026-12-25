// ABOUTME: Tables what "when busy" asks about for every agent status, in both backends.
// ABOUTME: Holds a Herdr tab to the rule it had before there was a choice.
use super::*;
use crate::close_modal::risk::{CoreRisk, core_risk};
use core::prelude::v1::test;
use spaceport_backend::{Foreground, RunState, TerminalInfo};
use std::collections::BTreeMap;

const STATUSES: [AgentStatus; 5] = [
    AgentStatus::Idle,
    AgentStatus::Working,
    AgentStatus::Blocked,
    AgentStatus::Done,
    AgentStatus::Unknown,
];

fn terminal(agent: AgentStatus, pid: Option<u32>, job: Option<u32>) -> TerminalInfo {
    TerminalInfo {
        agent,
        child_agents: None,
        cwd: None,
        foreground: job.map(|pid| {
            Box::new(Foreground {
                argv: vec!["-zsh".into()],
                cwd: None,
                name: None,
                pid,
            })
        }),
        id: TerminalId::new("one").unwrap(),
        labels: BTreeMap::new(),
        name: None,
        pid,
        state: RunState::Running,
        title: None,
    }
}

#[test]
fn a_core_pane_asks_unless_it_is_known_to_wait() {
    let asks = [
        None,
        Some(CoreRisk::Agent(AgentStatus::Working)),
        Some(CoreRisk::Agent(AgentStatus::Blocked)),
        Some(CoreRisk::Agent(AgentStatus::Done)),
        None,
    ];
    for (status, asks) in STATUSES.into_iter().zip(asks) {
        // The shell is its own foreground job, so nothing else runs.
        let info = terminal(status, Some(7), Some(7));
        assert_eq!(core_risk(Some(&info), false), asks, "{status:?}");
        let stale = core_risk(Some(&info), true);
        assert_eq!(stale, Some(CoreRisk::Unclear), "{status:?} is out of date");
    }
    let unknown = |pid, job| core_risk(Some(&terminal(AgentStatus::Unknown, pid, job)), false);
    assert_eq!(
        unknown(Some(7), Some(8)),
        Some(CoreRisk::Program("-zsh".into())),
        "a shell started inside the shell may be a script"
    );
    assert_eq!(unknown(Some(7), None), Some(CoreRisk::Unclear));
    assert_eq!(unknown(None, None), Some(CoreRisk::Unclear));
    assert_eq!(core_risk(None, false), Some(CoreRisk::Unclear));
    let mut lost = terminal(AgentStatus::Working, None, None);
    lost.state = RunState::Lost;
    assert_eq!(core_risk(Some(&lost), false), None, "nothing runs in it");
}

/// A terminal started for one command is its own foreground job, as a shell at
/// its prompt is. Only the shell is waiting.
#[test]
fn a_program_that_is_the_terminals_own_process_still_asks() {
    let risk = |argv: &[&str]| {
        let mut info = terminal(AgentStatus::Unknown, Some(7), Some(7));
        let job = info.foreground.as_mut().unwrap();
        job.argv = argv.iter().map(ToString::to_string).collect();
        core_risk(Some(&info), false)
    };
    for shell in [
        &["-zsh"][..],
        &["/bin/bash", "-l"],
        &["fish"],
        &["/opt/homebrew/bin/fish", "--login", "-i"],
        &[r"C:\Program Files\PowerShell\7\pwsh.exe", "-NoLogo"],
    ] {
        assert_eq!(risk(shell), None, "{shell:?} waits");
    }
    for program in [
        &["cargo", "build"][..],
        &["claude"],
        &["sh", "-c", "make"],
        &["bash", "deploy.sh"],
        &["/usr/bin/fishing"],
    ] {
        assert_eq!(
            risk(program),
            Some(CoreRisk::Program(program[0].to_owned())),
            "{program:?} runs"
        );
    }
    assert_eq!(risk(&[]), Some(CoreRisk::Unclear), "nothing names it");
}

#[test]
fn an_idle_core_program_asks_while_something_it_reports_on_is_not_finished() {
    for (child, asks) in STATUSES.into_iter().zip([
        None,
        Some(CoreRisk::Agent(AgentStatus::Working)),
        Some(CoreRisk::Agent(AgentStatus::Blocked)),
        Some(CoreRisk::Agent(AgentStatus::Done)),
        Some(CoreRisk::Unclear),
    ]) {
        let mut info = terminal(AgentStatus::Idle, Some(7), Some(8));
        info.child_agents = Some(child);
        assert_eq!(core_risk(Some(&info), false), asks, "{child:?}");
    }
}

/// The question stays open while the agent it warns about changes.
#[gpui::test]
fn the_open_question_follows_the_agents_status(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    let warning = |cx: &mut VisualTestContext, status| {
        view.update_in(cx, |view, window, cx| {
            let mut snapshot = snapshot(status);
            let pane = snapshot.panes[0].clone();
            snapshot.focused_pane_id = Some(pane.pane_id);
            snapshot.focused_tab_id = Some(pane.tab_id);
            snapshot.focused_workspace_id = Some(pane.workspace_id);
            view.live.snapshot = Some(Arc::new(snapshot));
            if view.menu.close.is_none() {
                view.open_close_confirmation(Command::ClosePane, window, cx);
                view.toggle_only_when_busy(cx);
            }
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(view.read_with(cx, |view, _| {
            view.menu.close.as_ref().unwrap().only_when_busy
        }));
        cx.debug_bounds("close-interrupts").is_some()
    };
    assert!(warning(cx, Some(AgentStatus::Working)));
    assert!(
        !warning(cx, Some(AgentStatus::Idle)),
        "it finished and was read"
    );
    assert!(warning(cx, Some(AgentStatus::Blocked)));
}

fn snapshot(status: Option<AgentStatus>) -> ClientShellSnapshot {
    let mut snapshot: ClientShellSnapshot = serde_json::from_str(include_str!(
        "../../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))
    .unwrap();
    let pane = snapshot.panes[0].clone();
    let mut agent = snapshot.agents[0].clone();
    agent.pane_id = pane.pane_id;
    agent.tab_id = pane.tab_id;
    for tab in &mut snapshot.tabs {
        tab.agent_status = AgentStatus::Unknown;
    }
    snapshot.agents = status
        .map(|status| {
            agent.agent_status = status;
            agent
        })
        .into_iter()
        .collect();
    snapshot
}

#[test]
fn a_herdr_pane_asks_for_unread_results_and_a_tab_only_for_busy_agents() {
    let statuses = STATUSES.into_iter().map(Some).chain([None]);
    let pane = [false, true, true, true, true, false];
    let tab = [false, true, true, false, false, false];
    for ((status, pane), tab) in statuses.zip(pane).zip(tab) {
        let snapshot = snapshot(status);
        let (_, mut close) = HerdrClose::of_tab(&snapshot, &snapshot.panes[0].tab_id).unwrap();
        assert_eq!(close.at_risk(&snapshot), tab, "tab {status:?}");
        close.pane = Some(snapshot.panes[0].pane_id.clone());
        assert_eq!(close.at_risk(&snapshot), pane, "pane {status:?}");
        close.pane = Some("another".into());
        assert!(!close.at_risk(&snapshot), "another pane's agent");
    }
}

/// The choice reaches the dialog. The disconnected fixture refuses an
/// immediate close, which is how one that did not ask shows.
#[gpui::test]
fn each_choice_decides_whether_a_pane_asks(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for (prompt, status, asks) in [
        (ClosePrompt::Always, None, true),
        (ClosePrompt::WhenBusy, None, false),
        (ClosePrompt::WhenBusy, Some(AgentStatus::Idle), false),
        (ClosePrompt::WhenBusy, Some(AgentStatus::Working), true),
        (ClosePrompt::Never, Some(AgentStatus::Working), false),
    ] {
        view.update_in(cx, |view, window, cx| {
            let mut snapshot = snapshot(status);
            let pane = snapshot.panes[0].clone();
            snapshot.focused_pane_id = Some(pane.pane_id);
            snapshot.focused_tab_id = Some(pane.tab_id);
            snapshot.focused_workspace_id = Some(pane.workspace_id);
            view.live.snapshot = Some(Arc::new(snapshot));
            view.config.confirm_close_pane = prompt;
            view.open_close_confirmation(Command::ClosePane, window, cx);
            let asked = view.menu.close.as_ref().unwrap().error.is_none();
            assert_eq!(asked, asks, "{prompt:?} {status:?}");
            view.dismiss_menu(window, cx);
        });
    }
}
