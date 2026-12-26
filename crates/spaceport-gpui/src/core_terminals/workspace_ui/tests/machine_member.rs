// ABOUTME: Checks a Core group can hold a terminal another Core machine runs.
// ABOUTME: Uses a scripted private Core socket, so no installed runtime is dialed.
use super::*;
use crate::{
    browser::{CoreGroupKey, Location, Store},
    core_terminals::{Error as HubError, Hub, Start, tests::scripted_core},
    i18n::fl,
};
use gpui::TestAppContext;
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_client::protocol::AgentStatus;
use spaceport_core_client::CoreBackend;
use std::os::unix::net::UnixStream;

const HUB: &str = "hub-a";
const GROUP: Uuid = Uuid::from_u128(71);
/// A terminal on this computer.
const LOCAL: &str = "t7";
/// A terminal on the Core machine `box` this Core added.
const REMOTE: &str = "box/t7";
/// The permanent id Core gives the machine it calls `box`.
const MACHINE: &str = "core-2";

fn never_join(_: Start) -> Result<CoreBackend, HubError> {
    Err(HubError::NotInstalled)
}

fn info(id: &str) -> TerminalInfo {
    TerminalInfo {
        agent: AgentStatus::Unknown,
        close_status: None,
        cwd: None,
        foreground: None,
        id: TerminalId::new(id).unwrap(),
        labels: Default::default(),
        name: None,
        pid: None,
        state: RunState::Running,
        title: None,
    }
}

/// Gives `view` a live scripted Core reporting `terminals`, with a fresh
/// observation of one group holding `members`. The returned peer holds it up.
fn hold(
    view: &gpui::Entity<crate::SpaceportWindow>,
    cx: &mut gpui::App,
    members: &[&str],
    terminals: &[&str],
) -> UnixStream {
    let members: Vec<_> = members.iter().map(|id| (*id, None)).collect();
    hold_group(view, cx, &members, terminals, &[])
}

/// The same, with each member's permanent machine id and the machine catalog
/// Core reports, so a test can move or lose the machine a member was added on.
fn hold_group(
    view: &gpui::Entity<crate::SpaceportWindow>,
    cx: &mut gpui::App,
    members: &[(&str, Option<&str>)],
    terminals: &[&str],
    machines: &[(&str, &str)],
) -> UnixStream {
    let members: Vec<_> = members
        .iter()
        .map(|(terminal_id, machine_id)| {
            let mut member = serde_json::json!({"core_id": HUB, "terminal_id": terminal_id});
            if let Some(machine_id) = machine_id {
                member["machine_id"] = serde_json::json!(machine_id);
            }
            member
        })
        .collect();
    observation::set_document_for_test_as(
        cx,
        HUB,
        Doc {
            value: serde_json::json!({"schema_version": 1, "workspaces": [{
                "id": GROUP, "label": "One", "members": members
            }]}),
            version: 3,
        },
    );
    observation::add_machines_for_test(
        cx,
        machines
            .iter()
            .map(|(id, name)| machine(id, name))
            .collect(),
    );
    observation::set_terminals_for_test(cx, terminals.iter().map(|id| info(id)).collect());
    let (backend, peer) = scripted_core::connect(HUB);
    view.update(cx, |view, _| {
        view.core_terminals.hub = Hub::new(true);
        view.core_terminals.hub.set_join_for_test(never_join);
        view.core_terminals.hub.set_backend_for_test(backend);
    });
    peer
}

/// A machine as Core's catalog reports it: a permanent id and the name Core
/// spells its terminal addresses with.
fn machine(id: &str, name: &str) -> spaceport_core_client::wire::MachineView {
    spaceport_core_client::wire::MachineView {
        machine: spaceport_core_client::wire::Machine {
            host: "fixture.invalid".into(),
            id: id.into(),
            name: name.into(),
            session: None,
            target: "fixture.invalid".into(),
            temporary: false,
            version: "0.1.18".into(),
            via: false,
        },
        since_ms: None,
        state: "connected".into(),
        why: None,
    }
}

#[gpui::test]
fn a_live_terminal_on_another_machine_is_offered_to_a_group(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let _peer = cx.update(|_, cx| {
        let peer = hold(&view, cx, &[LOCAL], &[LOCAL, REMOTE]);
        view.update(cx, |view, cx| view.select_core_workspace(GROUP, cx));
        peer
    });
    cx.update(|window, cx| sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(
        cx.debug_bounds(format!("core-member-add-{GROUP}-{HUB}-{REMOTE}").leak())
            .is_some()
    );
}

#[gpui::test]
fn adding_a_member_on_another_machine_names_its_address(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let _peer = cx.update(|_, cx| {
        let peer = hold(&view, cx, &[LOCAL], &[LOCAL, REMOTE]);
        view.update(cx, |view, cx| {
            view.toggle_core_workspace_member(GROUP, HUB.into(), REMOTE.into(), None, true, cx);
            let pending = view
                .core_terminals
                .workspace_ui
                .pending
                .as_ref()
                .expect("a live Core and an observed machine terminal must submit the add");
            assert_eq!(
                pending.notice.as_deref(),
                Some(
                    fl!(
                        "core-workspace-member-added",
                        terminal = REMOTE,
                        group = "One"
                    )
                    .as_str()
                )
            );
        });
        peer
    });
}

/// A member Core no longer reports cannot be added: a click that lands
/// between Core dropping the terminal and the next redraw refuses it.
#[gpui::test]
fn a_member_core_no_longer_reports_cannot_be_added(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let _peer = cx.update(|_, cx| {
        let peer = hold(&view, cx, &[LOCAL], &[LOCAL]);
        view.update(cx, |view, cx| {
            view.clear_flash(false);
            view.toggle_core_workspace_member(GROUP, HUB.into(), REMOTE.into(), None, true, cx);
        });
        peer
    });
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert!(
            view.core_terminals.workspace_ui.pending.is_none(),
            "no edit submitted"
        );
        assert_eq!(
            view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
            Some(fl!("core-workspace-stale"))
        );
    });
}

#[gpui::test]
fn a_member_on_another_machine_opens_a_tab_for_its_address(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    cx.update(|window, cx| {
        let _peer = hold(&view, cx, &[REMOTE], &[LOCAL, REMOTE]);
        view.update(cx, |view, cx| {
            view.open_core_workspace_member(GROUP, HUB, REMOTE, window, cx);
        });
        let key = CoreGroupKey::new(HUB, None, "spaceport", GROUP).unwrap();
        let store = cx.global::<Store>();
        let tabs: Vec<_> = store.in_core_group(&key).collect();
        assert_eq!(tabs.len(), 1, "the member opened exactly one tab");
        match &tabs[0].location {
            Some(Location::CoreTerminal { panes, .. }) => {
                assert!(panes.contains(&TerminalId::new(REMOTE).unwrap()));
            }
            other => panic!("the member's tab holds the member's terminal: {other:?}"),
        }
    });
}

/// The member row of `terminal_id` exists in the drawn sidebar.
fn member_row(cx: &mut gpui::VisualTestContext, terminal_id: &str) -> bool {
    cx.debug_bounds(format!("core-member-{HUB}-{terminal_id}").leak())
        .is_some()
}

#[gpui::test]
fn a_member_on_a_renamed_machine_opens_where_that_machine_moved(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let _peer = cx.update(|_, cx| {
        // The ref kept the permanent id, so the member follows the same
        // machine to the name Core spells its addresses with now.
        let peer = hold_group(
            &view,
            cx,
            &[(REMOTE, Some(MACHINE))],
            &[LOCAL, "work/t7"],
            &[(MACHINE, "work")],
        );
        view.update(cx, |view, cx| view.select_core_workspace(GROUP, cx));
        peer
    });
    cx.update(|window, cx| sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(
        member_row(cx, REMOTE),
        "the stored address still has its row"
    );
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_core_workspace_member(GROUP, HUB, REMOTE, window, cx);
        });
        let key = CoreGroupKey::new(HUB, None, "spaceport", GROUP).unwrap();
        let store = cx.global::<Store>();
        let tabs: Vec<_> = store.in_core_group(&key).collect();
        assert_eq!(tabs.len(), 1, "the member opened exactly one tab");
        match &tabs[0].location {
            Some(Location::CoreTerminal { panes, .. }) => {
                assert!(
                    panes.contains(&TerminalId::new("work/t7").unwrap()),
                    "the tab follows the machine's current name"
                );
            }
            other => panic!("the member's tab holds the member's terminal: {other:?}"),
        }
    });
}

#[gpui::test]
fn a_member_whose_machine_name_was_reused_never_opens_on_the_other_machine(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    cx.update(|window, cx| {
        // Another machine took the name this member's machine was stored
        // under. Opening by that name would reach the wrong terminal.
        let _peer = hold_group(
            &view,
            cx,
            &[(REMOTE, Some(MACHINE))],
            &[LOCAL, REMOTE],
            &[("core-9", "box")],
        );
        view.update(cx, |view, cx| {
            view.clear_flash(false);
            view.open_core_workspace_member(GROUP, HUB, REMOTE, window, cx);
        });
        assert!(
            view.read(cx).browser_tab_ids(cx).is_empty(),
            "no tab opens on the machine that took the name"
        );
        assert_eq!(
            view.read(cx)
                .flash
                .as_ref()
                .map(|(flash, _)| flash.text.to_string()),
            Some(fl!("core-workspace-member-machine-gone", terminal = REMOTE).to_string())
        );
    });
}

#[gpui::test]
fn a_renamed_members_terminal_is_not_offered_to_the_group_again(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let _peer = cx.update(|_, cx| {
        let peer = hold_group(
            &view,
            cx,
            &[(REMOTE, Some(MACHINE))],
            &[LOCAL, "work/t7", "work/t8"],
            &[(MACHINE, "work")],
        );
        view.update(cx, |view, cx| view.select_core_workspace(GROUP, cx));
        peer
    });
    cx.update(|window, cx| sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(
        cx.debug_bounds(format!("core-member-add-{GROUP}-{HUB}-work/t7").leak())
            .is_none(),
        "the member's own terminal is already in the group"
    );
    assert!(
        cx.debug_bounds(format!("core-member-add-{GROUP}-{HUB}-work/t8").leak())
            .is_some(),
        "another terminal on that machine is still offered"
    );
}
