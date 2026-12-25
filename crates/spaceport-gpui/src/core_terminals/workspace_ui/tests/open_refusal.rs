// ABOUTME: Checks that opening a Core group member says why it cannot open.
// ABOUTME: A click that changes nothing on screen leaves the reader guessing.
use super::*;
use crate::{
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
/// The terminal the group holds, and Core may or may not report.
const MEMBER: &str = "t7";

fn never_join(_: Start) -> Result<CoreBackend, HubError> {
    Err(HubError::NotInstalled)
}

fn info(id: &str) -> TerminalInfo {
    TerminalInfo {
        agent: AgentStatus::Unknown,
        child_agents: None,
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

fn flash(view: &crate::SpaceportWindow) -> Option<String> {
    view.flash.as_ref().map(|(flash, _)| flash.text.to_string())
}

/// Gives `cx` a current document whose only group holds `MEMBER`, and Core
/// reporting exactly `terminals`.
fn hold(view: &gpui::Entity<crate::SpaceportWindow>, cx: &mut gpui::App, terminals: &[&str]) {
    observation::set_document_for_test_as(
        cx,
        HUB,
        Doc {
            value: serde_json::json!({"schema_version": 1, "workspaces": [{
                "id": GROUP, "label": "One",
                "members": [{"core_id": HUB, "terminal_id": MEMBER}]
            }]}),
            version: 3,
        },
    );
    observation::set_terminals_for_test(cx, terminals.iter().map(|id| info(id)).collect());
    view.update(cx, |view, _| {
        view.core_terminals.hub = Hub::new(true);
        view.core_terminals.hub.set_join_for_test(never_join);
    });
}

/// Gives the window a live Core of `HUB`; the returned peer holds it up.
fn connect(view: &gpui::Entity<crate::SpaceportWindow>, cx: &mut gpui::App) -> UnixStream {
    let (backend, peer) = scripted_core::connect(HUB);
    view.update(cx, |view, _| {
        view.core_terminals.hub.set_backend_for_test(backend);
    });
    peer
}

/// Without its own Core connected, a member says so rather than doing nothing.
#[gpui::test]
fn opening_a_member_without_its_core_flashes_that(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    cx.update(|window, cx| {
        hold(&view, cx, &[MEMBER]);
        view.update(cx, |view, cx| {
            view.clear_flash(false);
            view.open_core_workspace_member(GROUP, HUB, MEMBER, window, cx);
            assert_eq!(
                flash(view),
                Some(fl!("core-workspace-member-no-core", terminal = MEMBER))
            );
            assert!(view.selected_core_group().is_none());
        });
    });
}

/// A group document the window cannot trust flashes the stale advice the
/// editing rows use.
#[gpui::test]
fn opening_a_member_from_a_stale_document_flashes_that(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    cx.update(|window, cx| {
        hold(&view, cx, &[MEMBER]);
        let _peer = connect(&view, cx);
        // The Core's answer is older than the click, so the group it names
        // cannot be trusted.
        observation::set_document_stale_for_test(cx);
        view.update(cx, |view, cx| {
            view.clear_flash(false);
            view.open_core_workspace_member(GROUP, HUB, MEMBER, window, cx);
            assert_eq!(
                flash(view),
                Some(fl!("core-workspace-member-stale", terminal = MEMBER))
            );
        });
    });
}

/// A member the Core has not reported running cannot open toward it yet.
#[gpui::test]
fn opening_an_unseen_member_flashes_that(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_core_window);
    cx.update(|window, cx| {
        hold(&view, cx, &["t8"]);
        let _peer = connect(&view, cx);
        view.update(cx, |view, cx| {
            view.clear_flash(false);
            view.open_core_workspace_member(GROUP, HUB, MEMBER, window, cx);
            assert_eq!(
                flash(view),
                Some(fl!("core-workspace-member-unseen", terminal = MEMBER))
            );
            assert!(view.selected_core_group().is_none());
        });
    });
}
