// ABOUTME: Checks the folder a new herdr-core tab starts in.
// ABOUTME: Covers a Herdr workspace's launch root, a fenced shown pane, and home.

use super::super::{Purpose, TabPanes, workspace_document};
use crate::{
    SpaceportWindow,
    browser::{CoreGroupKey, Location, Scope, Store},
    core_terminals,
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{Entity, TestAppContext};
use spaceport_backend::{RunState, Spawn, TerminalId, TerminalInfo};
use spaceport_client::protocol::AgentStatus;
use spaceport_core_client::wire::Doc;
use spaceport_panes::{Axis, Panes};
use std::{path::Path, sync::Arc};
use uuid::Uuid;

/// Where the workspace started: absolute on this platform, as Herdr reports.
const ROOT: &str = if cfg!(windows) {
    r"C:\src\app"
} else {
    "/src/app"
};

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn info(name: &str, cwd: &str) -> TerminalInfo {
    TerminalInfo {
        agent: AgentStatus::Unknown,
        child_agents: None,
        cwd: Some(Path::new(cwd).to_path_buf()),
        foreground: None,
        id: id(name),
        labels: Default::default(),
        name: None,
        pid: None,
        state: RunState::Running,
        title: None,
    }
}

/// A window showing one core group — a workspace Herdr does not keep — whose
/// shown tab's pane `t1` is in `/work/repo`.
fn shown_core_group(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, CoreGroupKey) {
    let group = Uuid::from_u128(71);
    let key = CoreGroupKey::new("hub-a", None, workspace_document::NAME, group).unwrap();
    let (view, cx) = cx.add_window_view(fixture_core_window);
    cx.update(|window, cx| {
        core_terminals::set_document_for_test_as(
            cx,
            "hub-a",
            Doc {
                value: serde_json::json!({"schema_version":1,"workspaces":[
                    {"id":group,"label":"Core group"}
                ]}),
                version: 3,
            },
        );
        let at = id("t1");
        let tab = Store::update(cx, |store| {
            store.open_core(
                &key,
                Some(Location::CoreTerminal {
                    panes: Panes::single(at.clone()),
                    observe: false,
                    name: None,
                }),
            )
        })
        .unwrap();
        view.update(cx, |view, cx| {
            assert!(view.show_core_group(&key, cx));
            view.core_terminals
                .tabs
                .insert(tab, TabPanes::new(at.clone()));
            view.core_terminals.infos.insert(info("t1", "/work/repo"));
            view.show_browser_tab(tab, window, cx);
        });
    });
    (view, key)
}

#[gpui::test]
fn a_tab_in_a_herdr_workspace_starts_where_the_workspace_did(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
            snapshot.focused_workspace_id = Some("w0".into());
            snapshot.panes.push(
                serde_json::from_value(serde_json::json!({
                    "pane_id": "p0", "workspace_id": "w0", "tab_id": "t0", "label": null,
                    "cwd": ROOT, "foreground_cwd": Path::new(ROOT).join("sub"), "focused": true,
                    "right_click_passthrough": false
                }))
                .unwrap(),
            );
            let (scope, workspace) = view.browser_key().unwrap();
            let mut spawn = Spawn::default();
            view.give_core_folder(&Purpose::Tab { scope, workspace }, &mut spawn, cx);
            // Where the workspace started, as Herdr's own new tabs do, not
            // where its pane's program moved since.
            assert_eq!(spawn.cwd.as_deref(), Some(Path::new(ROOT)));
        })
    });
}

#[gpui::test]
fn a_tab_herdr_does_not_keep_starts_where_the_shown_core_pane_is(cx: &mut TestAppContext) {
    let (view, key) = shown_core_group(cx);
    cx.update(|cx| {
        view.update(cx, |view, cx| {
            let (scope, workspace) = key.parts();
            let mut spawn = Spawn::default();
            view.give_core_folder(&Purpose::Tab { scope, workspace }, &mut spawn, cx);
            assert_eq!(spawn.cwd.as_deref(), Some(Path::new("/work/repo")));
        })
    });
}

#[gpui::test]
fn a_shown_core_pane_in_another_scope_or_workspace_supplies_no_folder(cx: &mut TestAppContext) {
    let (view, key) = shown_core_group(cx);
    cx.update(|cx| {
        view.update(cx, |view, cx| {
            let (scope, workspace) = key.parts();
            // Another daemon's workspace can carry the same id, and the pane
            // the window shows is not its.
            let mut spawn = Spawn::default();
            view.give_core_folder(
                &Purpose::Tab {
                    scope: Scope::local(Path::new("/unused-layout-test.sock")),
                    workspace: workspace.clone(),
                },
                &mut spawn,
                cx,
            );
            assert_eq!(spawn.cwd, spaceport_client::local_path::home_dir());
            // The same daemon's other workspace holds no pane of its own yet.
            let mut spawn = Spawn::default();
            view.give_core_folder(
                &Purpose::Tab {
                    scope,
                    workspace: "w9".into(),
                },
                &mut spawn,
                cx,
            );
            assert_eq!(spawn.cwd, spaceport_client::local_path::home_dir());
        })
    });
}

#[gpui::test]
fn a_herdr_workspaces_launch_root_does_not_answer_for_a_core_group(cx: &mut TestAppContext) {
    let (view, key) = shown_core_group(cx);
    cx.update(|cx| {
        view.update(cx, |view, cx| {
            // Herdr keeps a workspace `w9` in `ROOT`, and a core group's
            // workspace id could spell it; the group is not that workspace.
            let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
            snapshot.tabs.push(
                serde_json::from_value(serde_json::json!({
                    "tab_id": "t9", "workspace_id": "w9", "number": 1, "label": "tab",
                    "custom_label": false, "zoomed": false, "focused": false,
                    "agent_status": "working"
                }))
                .unwrap(),
            );
            snapshot.panes.push(
                serde_json::from_value(serde_json::json!({
                    "pane_id": "p9", "workspace_id": "w9", "tab_id": "t9", "label": null,
                    "cwd": ROOT, "foreground_cwd": null, "focused": false,
                    "right_click_passthrough": false
                }))
                .unwrap(),
            );
            let (scope, _) = key.parts();
            let mut spawn = Spawn::default();
            view.give_core_folder(
                &Purpose::Tab {
                    scope,
                    workspace: "w9".into(),
                },
                &mut spawn,
                cx,
            );
            assert_eq!(spawn.cwd, spaceport_client::local_path::home_dir());
        })
    });
}

#[gpui::test]
fn a_tab_with_no_workspace_folder_anywhere_starts_at_home(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            let purpose = Purpose::Tab {
                scope: Scope::local(Path::new("/unused-layout-test.sock")),
                workspace: "w0".into(),
            };
            let mut spawn = Spawn::default();
            view.give_core_folder(&purpose, &mut spawn, cx);
            assert_eq!(spawn.cwd, spaceport_client::local_path::home_dir());
        })
    });
}

#[gpui::test]
fn a_split_keeps_the_folder_of_the_pane_it_splits(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            let purpose = Purpose::Split {
                tab: 7_u64.into(),
                at: id("t1"),
                axis: Axis::Row,
            };
            let mut spawn = Spawn::default();
            view.give_core_folder(&purpose, &mut spawn, cx);
            // The queue reads a split's folder from the Core's own report.
            assert_eq!(spawn.cwd, None);
        })
    });
}

#[gpui::test]
fn a_spawn_that_names_its_own_folder_keeps_it(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            let purpose = Purpose::Tab {
                scope: Scope::local(Path::new("/unused-layout-test.sock")),
                workspace: "w0".into(),
            };
            let mut spawn = Spawn {
                cwd: Some(Path::new("/chosen").to_path_buf()),
                ..Spawn::default()
            };
            view.give_core_folder(&purpose, &mut spawn, cx);
            assert_eq!(spawn.cwd.as_deref(), Some(Path::new("/chosen")));
        })
    });
}

#[gpui::test]
fn a_spawn_on_another_machine_keeps_no_folder_from_this_computer(cx: &mut TestAppContext) {
    let (view, key) = shown_core_group(cx);
    cx.update(|cx| {
        view.update(cx, |view, cx| {
            let (scope, workspace) = key.parts();
            let purpose = Purpose::Tab { scope, workspace };
            // The pane the group shows is in `/work/repo` on this computer,
            // and that path names nothing on `box`.
            let mut spawn = Spawn {
                machine: Some("box".into()),
                ..Spawn::default()
            };
            view.give_core_folder(&purpose, &mut spawn, cx);
            assert_eq!(spawn.cwd, None);
        })
    });
}
