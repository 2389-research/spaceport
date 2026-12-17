use super::*;
use crate::window::MockPeer;
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};
use spaceport_client::protocol::{ClientMessage, ClientShellSnapshot};

/// Three plain workspaces of `boot`, the second one focused.
fn three_workspaces(boot: &ClientShellSnapshot) -> ClientShellSnapshot {
    let mut snapshot = crate::sidebar::layout_tests::snapshot(3);
    // The window addresses its requests to the session the peer welcomed.
    snapshot.boot_id = boot.boot_id.clone();
    snapshot.revision = boot.revision;
    snapshot.focused_workspace_id = Some("w1".into());
    for (index, workspace) in snapshot.workspaces.iter_mut().enumerate() {
        workspace.focused = index == 1;
    }
    snapshot
}

/// The next reorder on the wire. Every request is answered, its own included,
/// so none holds the connection's one request slot.
fn next_move(peer: &mut MockPeer) -> Value {
    loop {
        let ClientMessage::ClientShellEndpointRequest { boot_id, request } = peer.receive() else {
            continue;
        };
        let request: Value = serde_json::from_str(&request).unwrap();
        let id = request["id"].as_str().unwrap();
        peer.respond(&boot_id, id, &json!({"id": id, "result": {"type": "ok"}}));
        if request["method"] == "workspace.move" {
            return request;
        }
    }
}

/// One press moves the selected row one place, sending the single move this
/// daemon offers, and a row already at an end sends nothing at all.
#[gpui::test]
fn the_move_commands_send_the_selected_row_one_place(cx: &mut TestAppContext) {
    let mut peer = MockPeer::advertising(&["workspace.move"]);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
        peer.prepare(&mut view, cx);
        let boot = view.live.snapshot.clone().unwrap();
        view.live.snapshot = Some(std::sync::Arc::new(three_workspaces(&boot)));
        view.live.supports_workspace_move = true;
        view
    });
    let run = |command: Command, cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| view.command(command, window, cx));
        });
    };
    let focus = |workspace: &str, cx: &mut VisualTestContext| {
        view.update(cx, |view, _| {
            let snapshot = std::sync::Arc::make_mut(view.live.snapshot.as_mut().unwrap());
            snapshot.focused_workspace_id = Some(workspace.into());
        });
    };

    run(Command::MoveWorkspaceDown, cx);
    assert_eq!(
        next_move(&mut peer)["params"],
        json!({"workspace_id": "w1", "insert_index": 3})
    );

    // The first row has nowhere to go up, so the next reorder on the wire is
    // the one the third press asks for.
    focus("w0", cx);
    run(Command::MoveWorkspaceUp, cx);
    focus("w1", cx);
    run(Command::MoveWorkspaceUp, cx);
    assert_eq!(
        next_move(&mut peer)["params"],
        json!({"workspace_id": "w1", "insert_index": 0})
    );
}
