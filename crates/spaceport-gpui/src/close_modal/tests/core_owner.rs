// ABOUTME: Checks that "when busy" judges the terminal the close ends, by its Core and address.
// ABOUTME: Another Core or machine can list an idle terminal of the same local ID.
use super::*;
use crate::{
    browser::{CoreGroupKey, Location, Store},
    core_terminals,
    sidebar::layout_tests::fixture_core_window,
};
use spaceport_backend::{Foreground, RunState, TerminalId, TerminalInfo};
use spaceport_client::protocol::AgentStatus;
use spaceport_core_client::wire::Doc;
use spaceport_panes::Panes;
use uuid::Uuid;

/// A terminal whose shell waits at its prompt, or whose agent works.
fn listed(address: &str, working: bool) -> TerminalInfo {
    TerminalInfo {
        agent: if working {
            AgentStatus::Working
        } else {
            AgentStatus::Unknown
        },
        close_status: working.then_some(AgentStatus::Working),
        cwd: None,
        foreground: Some(Box::new(Foreground {
            argv: vec!["-zsh".into()],
            cwd: None,
            name: None,
            pid: 7,
        })),
        id: TerminalId::new(address).unwrap(),
        labels: Default::default(),
        name: None,
        pid: Some(7),
        state: RunState::Running,
        title: None,
    }
}

/// A window observing `observed`, which lists `terminals`, and pane `t7` of a
/// group that `hub-a` holds, on `machine` when one is named.
fn window<'a>(
    cx: &'a mut TestAppContext,
    machine: Option<&str>,
    observed: &str,
    terminals: Vec<TerminalInfo>,
) -> (
    Entity<SpaceportWindow>,
    &'a mut VisualTestContext,
    CloseTarget,
) {
    let key = CoreGroupKey::new("hub-a", machine, "spaceport", Uuid::from_u128(91)).unwrap();
    let terminal = TerminalId::new("t7").unwrap();
    let tab = cx.update(|cx| {
        let value = serde_json::json!({"schema_version":1,"workspaces":[]});
        core_terminals::set_document_for_test_as(cx, observed, Doc { value, version: 3 });
        core_terminals::set_terminals_for_test(cx, terminals);
        let location = Location::CoreTerminal {
            panes: Panes::single(terminal.clone()),
            observe: false,
            name: None,
        };
        Store::update(cx, |store| store.open_core(&key, Some(location))).unwrap()
    });
    let (view, cx) = cx.add_window_view(fixture_core_window);
    let owner = Some("hub-a".into());
    let pane = CloseTarget::Core {
        owner,
        tab,
        terminal,
    };
    (view, cx, pane)
}

/// Whether "when busy" asks before closing that pane. Closing its whole tab
/// must give the same answer.
fn asks(
    cx: &mut TestAppContext,
    machine: Option<&str>,
    observed: &str,
    terminals: Vec<TerminalInfo>,
) -> bool {
    let (view, cx, pane) = window(cx, machine, observed, terminals);
    let CloseTarget::Core { tab, .. } = pane else {
        unreachable!("a pane of a Core tab")
    };
    view.update(cx, |view, cx| {
        let asks = view.close_at_risk(&pane, cx);
        assert_eq!(view.close_at_risk(&CloseTarget::CoreTab { tab }, cx), asks);
        asks
    })
}

#[gpui::test]
fn an_unfamiliar_report_on_a_waiting_shell_asks_for_both_pane_and_tab(cx: &mut TestAppContext) {
    let mut shell = listed("t7", false);
    shell.close_status = Some(AgentStatus::Unknown);
    assert!(asks(cx, None, "hub-a", vec![shell]));
}

#[gpui::test]
fn a_waiting_shell_on_the_owning_core_closes_without_asking(cx: &mut TestAppContext) {
    assert!(!asks(cx, None, "hub-a", vec![listed("t7", false)]));
}

/// An observation that stopped updating may describe a shell that has since
/// started work.
#[gpui::test]
fn an_out_of_date_observation_vouches_for_nothing(cx: &mut TestAppContext) {
    let (view, cx, pane) = window(cx, None, "hub-a", vec![listed("t7", false)]);
    view.update(cx, |view, cx| {
        assert!(!view.close_at_risk(&pane, cx));
        core_terminals::set_document_stale_for_test(cx);
        assert!(view.close_at_risk(&pane, cx));
    });
}

#[gpui::test]
fn another_cores_terminal_of_the_same_id_vouches_for_nothing(cx: &mut TestAppContext) {
    assert!(asks(cx, None, "hub-b", vec![listed("t7", false)]));
}

#[gpui::test]
fn a_machines_terminal_is_judged_at_the_address_the_close_ends(cx: &mut TestAppContext) {
    let listing = vec![listed("t7", false), listed("box/t7", true)];
    assert!(asks(cx, Some("box"), "hub-a", listing));
}

#[gpui::test]
fn a_machines_waiting_shell_closes_without_asking(cx: &mut TestAppContext) {
    let listing = vec![listed("t7", true), listed("box/t7", false)];
    assert!(!asks(cx, Some("box"), "hub-a", listing));
}
