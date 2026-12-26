// ABOUTME: Checks that a confirmed membership add is visible, not only a changed glyph.
// ABOUTME: Uses a scripted private Core socket, so no installed runtime is dialed.
use super::*;
use crate::{
    core_terminals::{Error as HubError, Hub, Start, tests::scripted_core},
    i18n::fl,
};
use gpui::{SharedString, TestAppContext};
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_client::protocol::AgentStatus;
use spaceport_core_client::CoreBackend;
use std::os::unix::net::UnixStream;

const HUB: &str = "hub-a";
const GROUP: Uuid = Uuid::from_u128(71);
/// The terminal the group already holds.
const MEMBER: &str = "t7";
/// A terminal Core reports that the group does not hold.
const LOOSE: &str = "t8";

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

/// Gives `view` a live scripted Core with one group holding `members`, and
/// Core reporting both test terminals. The returned peer holds it up.
fn hold_group(
    view: &gpui::Entity<crate::SpaceportWindow>,
    cx: &mut gpui::App,
    members: &[&str],
) -> UnixStream {
    let members: Vec<_> = members
        .iter()
        .map(|terminal_id| serde_json::json!({"core_id": HUB, "terminal_id": terminal_id}))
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
    observation::set_terminals_for_test(cx, vec![info(MEMBER), info(LOOSE)]);
    let (backend, peer) = scripted_core::connect(HUB);
    view.update(cx, |view, _| {
        view.core_terminals.hub = Hub::new(true);
        view.core_terminals.hub.set_join_for_test(never_join);
        view.core_terminals.hub.set_backend_for_test(backend);
    });
    peer
}

#[gpui::test]
fn a_selected_group_lists_its_addable_terminals_under_a_hint(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let _peer = cx.update(|_, cx| {
        let peer = hold_group(&view, cx, &[MEMBER]);
        view.update(cx, |view, cx| view.select_core_workspace(GROUP, cx));
        peer
    });
    cx.update(|window, cx| sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("core-member-available").is_some());
    assert!(
        cx.debug_bounds(format!("core-member-add-{GROUP}-{HUB}-{LOOSE}").leak())
            .is_some()
    );
    assert!(
        cx.debug_bounds(format!("core-member-remove-{GROUP}-{HUB}-{MEMBER}").leak())
            .is_some()
    );
}

#[gpui::test]
fn a_group_holding_every_reported_terminal_offers_no_hint(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let _peer = cx.update(|_, cx| {
        let peer = hold_group(&view, cx, &[MEMBER, LOOSE]);
        view.update(cx, |view, cx| view.select_core_workspace(GROUP, cx));
        peer
    });
    cx.update(|window, cx| sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("core-member-available").is_none());
    assert!(
        cx.debug_bounds(format!("core-member-add-{GROUP}-{HUB}-{LOOSE}").leak())
            .is_none()
    );
}

/// The row an add changes shows the same name and glyph either side of the
/// write, so the confirmation the window shows on success is what says so.
#[gpui::test]
fn adding_a_member_carries_the_notice_its_write_confirms(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let _peer = cx.update(|_, cx| {
        let peer = hold_group(&view, cx, &[MEMBER]);
        view.update(cx, |view, cx| {
            view.toggle_core_workspace_member(GROUP, HUB.into(), LOOSE.into(), None, true, cx);
            let pending = view
                .core_terminals
                .workspace_ui
                .pending
                .as_ref()
                .expect("a live Core and an observed terminal must submit the add");
            assert_eq!(
                pending.notice.as_deref(),
                Some(
                    fl!(
                        "core-workspace-member-added",
                        terminal = LOOSE,
                        group = "One"
                    )
                    .as_str()
                )
            );
        });
        peer
    });
}

#[gpui::test]
fn a_confirmed_write_shows_its_notice_and_a_refused_one_keeps_the_error(cx: &mut TestAppContext) {
    let notice = fl!(
        "core-workspace-member-added",
        terminal = LOOSE,
        group = "One"
    );
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    cx.update(|window, cx| {
        observation::set_document_for_test(
            cx,
            Doc {
                value: serde_json::json!({"schema_version": 1, "workspaces": [{
                    "id": GROUP, "label": "One"
                }]}),
                version: 3,
            },
        );
        view.update(cx, |view, cx| {
            let generation = view.core_terminals.workspace_ui.dialog_generation;
            let held = |notice: Option<&str>| {
                let (sender, receiver) = std::sync::mpsc::sync_channel(1);
                let pending = super::super::Pending {
                    dialog_generation: generation,
                    dismiss_page: None,
                    movement: None,
                    notice: notice.map(SharedString::from),
                    receiver,
                };
                (sender, pending)
            };
            let (sender, pending) = held(Some(&notice));
            view.core_terminals.workspace_ui.pending = Some(pending);
            sender.send(Ok(())).unwrap();
            view.poll_core_workspace_edit(window, cx);
            assert_eq!(
                view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                Some(notice.clone())
            );
            let (sender, pending) = held(Some(&notice));
            view.core_terminals.workspace_ui.pending = Some(pending);
            view.clear_flash(false);
            sender
                .send(Err(super::super::edit::Error::Conflict))
                .unwrap();
            view.poll_core_workspace_edit(window, cx);
            assert_eq!(
                view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                Some(super::super::edit::Error::Conflict.to_string())
            );
        });
    });
}

/// The open control is announced with what it opens, not the Core/terminal
/// ids: a screen reader hears "Open {terminal}".
#[gpui::test]
fn the_open_control_is_announced_with_the_terminal_it_opens(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    let _peer = cx.update(|_, cx| {
        let peer = hold_group(&view, cx, &[MEMBER]);
        view.update(cx, |view, cx| view.select_core_workspace(GROUP, cx));
        peer
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let tree: serde_json::Value = serde_json::from_str(
        &cx.update(|window, _| window.debug_a11y_tree_json())
            .expect("accessibility was activated"),
    )
    .unwrap();
    let label = fl!("core-workspace-member-open", terminal = MEMBER);
    let found = tree["nodes"]
        .as_object()
        .expect("the dumped tree holds nodes")
        .values()
        .filter(|node| node["aria"]["label"] == label.as_str())
        .count();
    assert_eq!(found, 1, "the open control is announced once as {label}");
}
