//! Every pane the window can address, listed once: a tab's driving panes, a
//! mirror tab's, and the stand-in shell shown in place of Herdr 1. The shell
//! is no tab, so before this list a chat in it was found by nobody and the
//! agent it runs showed no status anywhere.

use crate::{
    SpaceportWindow,
    browser::{Scope, Store, TabId},
    core_terminals::{CoreTerminals, panes::PaneOwner, sidebar::workspace_rows},
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{App, TestAppContext, WindowHandle};
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_client::protocol::AgentStatus;
use spaceport_panes::Panes;
use std::collections::BTreeMap;

/// The endpoint a chat in a terminal reports under its label.
const ENDPOINT: &str = "0123456789abcdef0123456789abcdef";

/// The name the stand-in shell is spawned with, as `fallback::SHELL` has it.
const SHELL: &str = "herdr-ui";

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn info(name: &str, agent: AgentStatus, endpoint: Option<&str>) -> TerminalInfo {
    TerminalInfo {
        agent,
        close_status: (agent != AgentStatus::Unknown).then_some(agent),
        cwd: None,
        foreground: None,
        id: id(name),
        labels: endpoint
            .map(|endpoint| {
                BTreeMap::from([(
                    spaceport_chat_protocol::TOKEN.to_owned(),
                    endpoint.to_owned(),
                )])
            })
            .unwrap_or_default(),
        name: Some(name.to_owned()),
        pid: None,
        state: RunState::Running,
        title: None,
    }
}

/// A window showing a stand-in shell that holds a chat, a tab that drives one
/// pane holding a chat, and a mirror tab watching a plain one; the tab that
/// drives its pane.
fn fixture(cx: &mut TestAppContext) -> (WindowHandle<SpaceportWindow>, TabId) {
    let window = cx.add_window(fixture_core_window);
    let driven = window
        .update(cx, |view, _, cx| {
            let driven = view.core_terminals.show_for_test(
                Panes::single(id("t1")),
                false,
                vec![info("t1", AgentStatus::Working, Some(ENDPOINT))],
                cx,
            );
            view.core_terminals.show_for_test(
                Panes::single(id("t2")),
                true,
                vec![info("t2", AgentStatus::Unknown, None)],
                cx,
            );
            view.show_core_shell_for_test(info(SHELL, AgentStatus::Working, Some(ENDPOINT)), cx);
            driven
        })
        .unwrap();
    (window, driven)
}

/// Each listed pane as its terminal, whether the window drives it, and
/// whether the stand-in shell holds it.
fn listed(terminals: &CoreTerminals, cx: &App) -> Vec<(String, bool, bool)> {
    let mut listed: Vec<(String, bool, bool)> = terminals
        .panes(cx)
        .map(|pane| {
            (
                pane.terminal.to_string(),
                pane.drives,
                pane.owner == PaneOwner::Shell,
            )
        })
        .collect();
    listed.sort();
    listed
}

#[gpui::test]
fn a_shell_a_driven_pane_and_a_mirror_are_all_listed(cx: &mut TestAppContext) {
    let (window, _) = fixture(cx);
    window
        .update(cx, |view, _, cx| {
            assert_eq!(
                listed(&view.core_terminals, cx),
                [
                    (SHELL.to_owned(), true, true),
                    ("t1".to_owned(), true, false),
                    ("t2".to_owned(), false, false),
                ],
                "a mirror is listed, flagged as one, and the shell beside the tabs"
            );
            // What a chat's targets are built from: the shell and the pane the
            // window drives, never the mirror it only watches.
            let chats: Vec<&str> = view
                .core_terminals
                .chat_terminals(cx)
                .map(|info| info.id.as_str())
                .collect();
            assert_eq!(chats, ["t1", SHELL]);
        })
        .unwrap();
}

#[gpui::test]
fn the_rows_list_the_shell_and_leave_the_mirror_out(cx: &mut TestAppContext) {
    let (window, _) = fixture(cx);
    window
        .update(cx, |view, _, cx| {
            let store = cx.global::<Store>();
            let mut rows: Vec<(String, bool)> = workspace_rows(
                view.core_terminals.panes(cx),
                &Scope::endpoint("test"),
                "w",
                store,
            )
            .map(|pane| (pane.terminal.to_string(), pane.owner == PaneOwner::Shell))
            .collect();
            rows.sort();
            assert_eq!(
                rows,
                [(SHELL.to_owned(), true), ("t1".to_owned(), false)],
                "the mirror's terminal is listed where it types"
            );
        })
        .unwrap();
}

#[gpui::test]
fn the_shells_label_reports_the_agent_the_core_lists(cx: &mut TestAppContext) {
    let (window, driven) = fixture(cx);
    window
        .update(cx, |view, _, cx| {
            let (title, status) = view.core_pane_label(PaneOwner::Shell, &id(SHELL), cx);
            assert_eq!(status, AgentStatus::Working);
            assert_eq!(title, SHELL);
            // A tab's pane reports the same way: one rule for both.
            let (_, pane) = view.core_pane_label(PaneOwner::Tab(driven), &id("t1"), cx);
            assert_eq!(pane, AgentStatus::Working);
        })
        .unwrap();
}
