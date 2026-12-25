// ABOUTME: Checks which terminals a Core group offers to add as members.
// ABOUTME: A closed tab's finished terminal leaves the list; a live one stays.
use super::*;
use crate::{
    core_terminals::{connect_backend_for_test, set_terminals_for_test},
    sidebar,
};
use spaceport_backend::{Exit, RunState, TerminalId, TerminalInfo};
use spaceport_client::protocol::AgentStatus;

const HUB: &str = "core-test";
const GROUP: Uuid = Uuid::from_u128(71);
/// A terminal the group already holds.
const MEMBER: &str = "t7";
/// A terminal Core still reports as running.
const LIVE: &str = "t8";
/// A closed tab's terminal, which Core keeps until it removes the record.
const FINISHED: &str = "t9";
/// A terminal whose program ended but which Core keeps for a fresh shell.
const LOST: &str = "t10";

fn info(id: &str, state: RunState) -> TerminalInfo {
    TerminalInfo {
        agent: AgentStatus::Unknown,
        child_agents: None,
        cwd: None,
        foreground: None,
        id: TerminalId::new(id).unwrap(),
        labels: Default::default(),
        name: None,
        pid: None,
        state,
        title: None,
    }
}

#[gpui::test]
fn a_finished_terminal_is_not_offered_to_a_group(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    // The scripted Core's end stays open for the whole test, so the hub keeps
    // the connection that makes the group's members draw.
    let (backend, _peer) = connect_backend_for_test(HUB);
    cx.update(|_, cx| {
        observation::set_document_for_test_as(
            cx,
            HUB,
            Doc {
                value: serde_json::json!({"schema_version": 1, "workspaces": [{
                    "id": GROUP, "label": "One",
                    "members": [{"core_id": HUB, "terminal_id": MEMBER}]
                }]}),
                version: 1,
            },
        );
        set_terminals_for_test(
            cx,
            vec![
                info(MEMBER, RunState::Running),
                info(LIVE, RunState::Running),
                info(FINISHED, RunState::Exited(Exit { code: Some(0) })),
                info(LOST, RunState::Lost),
            ],
        );
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            view.select_core_workspace(GROUP, cx);
        });
    });
    cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(900.)));
    cx.update(|window, cx| sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let mut offered = |id: &str| {
        let selector = format!("core-member-add-{GROUP}-{HUB}-{id}");
        cx.debug_bounds(Box::leak(selector.into_boxed_str()))
            .is_some()
    };
    assert!(offered(LIVE), "a running terminal can join the group");
    assert!(
        !offered(FINISHED),
        "a finished terminal cannot join the group"
    );
    assert!(!offered(LOST), "a lost terminal cannot join the group");
    assert!(!offered(MEMBER), "a member is not offered again");
}

/// A click that lands after a terminal ended but before the next redraw drops
/// its row cannot add the finished terminal to the group.
#[gpui::test]
fn a_stale_click_cannot_add_a_finished_terminal(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let (backend, _peer) = connect_backend_for_test(HUB);
    cx.update(|_, cx| {
        observation::set_document_for_test_as(
            cx,
            HUB,
            Doc {
                value: serde_json::json!({"schema_version": 1, "workspaces": [{
                    "id": GROUP, "label": "One",
                    "members": [{"core_id": HUB, "terminal_id": MEMBER}]
                }]}),
                version: 1,
            },
        );
        set_terminals_for_test(
            cx,
            vec![
                info(MEMBER, RunState::Running),
                info(FINISHED, RunState::Exited(Exit { code: Some(0) })),
            ],
        );
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            view.clear_flash(false);
            view.toggle_core_workspace_member(
                GROUP,
                HUB.to_owned(),
                FINISHED.to_owned(),
                None,
                true,
                cx,
            );
        });
    });
    // The guard refuses it: nothing is queued for the document, and the
    // window says the terminal is gone.
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert!(
            view.core_terminals.workspace_ui.pending.is_none(),
            "no edit submitted"
        );
    });
}
