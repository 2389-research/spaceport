//! The checkbox is a keyboard stop, and a warning that changes while the
//! dialog is open is announced.

use super::*;
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use serde_json::Value;
use spaceport_client::protocol::AgentStatus;
use std::sync::Arc;

fn close_window(
    cx: &mut TestAppContext,
    command: Command,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        view.live.snapshot = Some(Arc::new(busy_snapshot(AgentStatus::Working)));
        view
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_close_confirmation(command, window, cx);
        });
    });
    (view, cx)
}

fn busy_snapshot(status: AgentStatus) -> ClientShellSnapshot {
    let mut snapshot: ClientShellSnapshot = serde_json::from_str(include_str!(
        "../../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))
    .unwrap();
    let pane = snapshot.panes[0].clone();
    let mut agent = snapshot.agents[0].clone();
    agent.pane_id = pane.pane_id.clone();
    agent.tab_id = pane.tab_id.clone();
    agent.agent_status = status;
    snapshot.focused_pane_id = Some(pane.pane_id);
    snapshot.focused_tab_id = Some(pane.tab_id);
    snapshot.focused_workspace_id = Some(pane.workspace_id);
    for tab in &mut snapshot.tabs {
        tab.agent_status = AgentStatus::Unknown;
    }
    snapshot.agents = Some(agent).into_iter().collect();
    snapshot
}

fn drawn_tree(cx: &mut VisualTestContext) -> Value {
    cx.update(|window, cx| {
        full_draw(window, cx).clear(cx);
    });
    let json = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    serde_json::from_str(&json).unwrap()
}

fn element<'a>(tree: &'a Value, id: &str) -> &'a Value {
    let name = format!(r#"Name("{id}")"#);
    tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .find(|node| node["element_id"] == name)
        .unwrap_or_else(|| panic!("no {id} in the tree"))
}

fn active_control(cx: &mut VisualTestContext) -> Value {
    let tree = drawn_tree(cx);
    let id = tree["active_descendant_focus"]
        .as_str()
        .unwrap_or_else(|| panic!("no control is announced as focused: {tree}"));
    tree["nodes"][id]["aria"].clone()
}

#[gpui::test]
fn tab_reaches_the_checkbox_and_enter_there_leaves_the_dialog_open(cx: &mut TestAppContext) {
    let (view, cx) = close_window(cx, Command::ClosePane);
    assert_eq!(active_control(cx)["label"], fl!("close-modal-cancel"));
    cx.simulate_keystrokes("tab space enter");
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::ConfirmClose));
        assert!(view.menu.close.as_ref().unwrap().only_when_busy);
    });
    let checkbox = active_control(cx);
    assert_eq!(checkbox["role"], "CheckBox");
    assert_eq!(checkbox["toggled"], "True");

    cx.simulate_keystrokes("right");
    assert_eq!(active_control(cx)["label"], fl!("close-modal-close-pane"));
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(active_control(cx)["role"], "CheckBox");
    cx.simulate_keystrokes("left");
    assert_eq!(active_control(cx)["label"], fl!("close-modal-cancel"));
}

#[gpui::test]
fn a_tab_close_still_reaches_close_on_the_first_tab(cx: &mut TestAppContext) {
    let (_, cx) = close_window(cx, Command::CloseTab);
    assert_eq!(active_control(cx)["label"], fl!("close-modal-cancel"));
    cx.simulate_keystrokes("tab");
    assert_eq!(active_control(cx)["label"], fl!("close-modal-close-tab"));
    assert!(cx.debug_bounds("close-only-when-busy").is_none());
}

#[gpui::test]
fn the_dialog_exposes_the_current_warning(cx: &mut TestAppContext) {
    let (view, cx) = close_window(cx, Command::ClosePane);
    let first = view.read_with(cx, |view, cx| {
        view.close_warning(view.menu.close.as_ref().unwrap(), cx)
            .unwrap()
    });
    let tree = drawn_tree(cx);
    assert_eq!(element(&tree, "menu-overlay")["aria"]["description"], first);
    assert_eq!(element(&tree, "close-interrupts")["aria"]["label"], first);

    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.live.snapshot = Some(Arc::new(busy_snapshot(AgentStatus::Done)));
            cx.notify();
        });
    });
    let second = view.read_with(cx, |view, cx| {
        view.close_warning(view.menu.close.as_ref().unwrap(), cx)
            .unwrap()
    });
    assert_ne!(first, second);
    let tree = drawn_tree(cx);
    assert_eq!(
        element(&tree, "menu-overlay")["aria"]["description"],
        second
    );
    let status = &element(&tree, "close-interrupts")["aria"];
    assert_eq!(status["role"], "Status");
    assert_eq!(status["label"], second);
    assert_eq!(status["value"], second);
}
