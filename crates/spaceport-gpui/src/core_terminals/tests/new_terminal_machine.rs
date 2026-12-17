// ABOUTME: Checks a new Core terminal starts on the machine its picker named.
// ABOUTME: Uses a scripted private Core socket, so no installed runtime is dialed.
#![cfg(unix)]
use super::scripted_core::{answer, maybe_request, request};
use crate::{
    SpaceportWindow,
    core_terminals::CONNECTED_STATE,
    i18n::fl,
    sidebar::layout_tests::{fixture_core_window, snapshot},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::json;
use spaceport_core_client::wire::{Machine, MachineView};
use std::sync::Arc;

fn machine(name: &str, state: &str) -> MachineView {
    MachineView {
        machine: Machine {
            host: "fixture.invalid".into(),
            id: format!("id-{name}"),
            name: name.into(),
            session: None,
            target: "fixture.invalid".into(),
            temporary: false,
            version: "0.1.18".into(),
            via: false,
        },
        since_ms: None,
        state: state.into(),
        why: None,
    }
}

/// A Core-enabled window on a workspace the fixture's daemon reports, so a new
/// tab has a place to open in.
fn core_window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.add_window_view(|window, cx| {
        let mut view = fixture_core_window(window, cx);
        let mut shown = snapshot(40);
        shown.focused_workspace_id = Some("w0".into());
        shown.focused_tab_id = Some("t0".into());
        view.live.snapshot = Some(Arc::new(shown));
        view
    })
}

/// The warning the window shows, which a refused start leaves behind.
fn refusal(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| {
        view.read(cx)
            .flash
            .as_ref()
            .map(|(flash, _)| flash.text.to_string())
    })
}

#[gpui::test]
fn a_terminal_on_a_machine_names_it_and_keeps_no_folder_from_here(cx: &mut TestAppContext) {
    let (view, cx) = core_window(cx);
    let (backend, mut peer) = super::scripted_core::connect("hub-a");
    cx.update(|window, cx| {
        crate::core_terminals::set_machine_catalog_for_test(
            cx,
            Some(vec![machine("lab", CONNECTED_STATE)]),
        );
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            view.new_core_terminal_on(Some("lab"), window, cx);
        });
    });
    let called = request(&mut peer);
    assert_eq!(called["method"], "terminal.run");
    assert_eq!(called["params"]["on"], "lab");
    assert!(
        called["params"].get("cwd").is_none(),
        "a path on this computer names nothing on lab"
    );
    answer(
        &mut peer,
        &called,
        json!({"address":"lab/t7", "labels":{}, "argv":["sh"], "state":"live", "created_ms":1, "screen":"", "cols":80, "rows":24}),
    );
    assert_eq!(
        refusal(&view, cx),
        None,
        "a start Core accepted is no refusal"
    );
}

#[gpui::test]
fn a_terminal_this_computer_starts_keeps_the_workspace_folder(cx: &mut TestAppContext) {
    let (view, cx) = core_window(cx);
    let (backend, mut peer) = super::scripted_core::connect("hub-a");
    cx.update(|window, cx| {
        crate::core_terminals::set_machine_catalog_for_test(
            cx,
            Some(vec![machine("lab", CONNECTED_STATE)]),
        );
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            view.new_core_terminal(window, cx);
        });
    });
    let called = request(&mut peer);
    assert_eq!(called["method"], "terminal.run");
    assert!(
        called["params"].get("on").is_none(),
        "no machine means this computer"
    );
    // A terminal here opens somewhere on this computer, as it always has.
    let cwd = called["params"]["cwd"]
        .as_str()
        .expect("a local terminal keeps a folder from this computer");
    assert!(cwd.starts_with('/'), "{cwd}");
}

#[gpui::test]
fn a_machine_core_no_longer_reports_connected_starts_nothing(cx: &mut TestAppContext) {
    let (view, cx) = core_window(cx);
    let (backend, mut peer) = super::scripted_core::connect("hub-a");
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.core_terminals.hub.set_backend_for_test(backend);
        });
    });
    // A machine Core reports disconnected, and a list that never arrived:
    // neither starts a terminal, and neither falls back to this computer.
    for machines in [Some(vec![machine("indigo", "disconnected")]), None] {
        cx.update(|window, cx| {
            crate::core_terminals::set_machine_catalog_for_test(cx, machines);
            view.update(cx, |view, cx| {
                view.new_core_terminal_on(Some("indigo"), window, cx)
            });
        });
        assert_eq!(
            refusal(&view, cx),
            Some(fl!("core-terminals-machine-offline", machine = "indigo").to_string())
        );
    }
    assert!(
        maybe_request(&mut peer).is_none(),
        "a refused machine sends nothing to Core"
    );
}
