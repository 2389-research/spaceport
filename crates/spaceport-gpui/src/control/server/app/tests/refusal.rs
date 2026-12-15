// ABOUTME: Checks control answers never claim a command the window refused.
// ABOUTME: Covers a fenced window, a host with no connection, an older daemon and a disabled host.
use super::*;
use crate::{
    sidebar::layout_tests::{fixture_window, snapshot},
    state::{SurfaceActivation, activation::Fence},
};
use spaceport_client::protocol::ClientShellSnapshot;
use std::sync::Arc;

/// The layout fixture's snapshot with one focused pane, so a pane command is a
/// request the window can make.
fn with_focused_pane() -> ClientShellSnapshot {
    let mut snapshot = snapshot(2);
    snapshot.focused_workspace_id = Some("w0".into());
    snapshot.focused_tab_id = Some("t0".into());
    snapshot.focused_pane_id = Some("p0".into());
    snapshot.panes = serde_json::from_value(serde_json::json!([{
        "pane_id": "p0", "workspace_id": "w0", "tab_id": "t0",
        "label": null, "cwd": null, "foreground_cwd": null, "focused": true,
        "right_click_passthrough": false
    }]))
    .unwrap();
    snapshot
}

fn message(response: &Response) -> &str {
    match response {
        Response::Error { message, .. } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

#[gpui::test]
fn an_older_daemons_command_is_refused_instead_of_claimed(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = cx.add_window_view(fixture_window);
    cx.cx.update(|cx| {
        let refused = command(
            call(CommandOp::Run {
                name: "clear_pane".into(),
            }),
            cx,
        );
        assert_eq!(code(&refused), Some(ErrorCode::Failed));
        let reason = message(&refused);
        assert!(reason.contains("newer Herdr daemon"), "{reason}");
        // A command the window runs itself is still reported as run.
        assert_eq!(
            code(&command(
                call(CommandOp::Run {
                    name: "toggle_sidebar".into()
                }),
                cx
            )),
            None
        );
    });
}

#[gpui::test]
fn a_fenced_window_refuses_the_request_instead_of_claiming_it(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    let snapshot = with_focused_pane();
    view.update(cx, |view, _| {
        view.endpoints[0].request_surface_for_test();
        view.live.snapshot = Some(Arc::new(snapshot.clone()));
        view.live.activation = Fence::for_test(
            SurfaceActivation {
                request: "activate-1".into(),
                boot: snapshot.boot_id.clone(),
                focus: None,
                active: true,
            },
            None,
        );
    });
    assert!(
        view.read_with(cx, |view, _| view.live.activation.fenced()),
        "the fixture is fenced"
    );
    cx.cx.update(|cx| {
        let refused = command(
            call(CommandOp::Run {
                name: "split_right".into(),
            }),
            cx,
        );
        assert_eq!(code(&refused), Some(ErrorCode::Failed));
        let reason = message(&refused);
        assert!(reason.contains("still activating a terminal"), "{reason}");
    });
}

#[gpui::test]
fn a_window_with_no_connection_refuses_the_request_instead_of_claiming_it(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, _| {
        view.live.snapshot = Some(Arc::new(with_focused_pane()));
    });
    assert!(!view.read_with(cx, |view, _| { view.endpoints[0].surface_requested() }));
    cx.cx.update(|cx| {
        let refused = command(
            call(CommandOp::Run {
                name: "split_right".into(),
            }),
            cx,
        );
        assert_eq!(code(&refused), Some(ErrorCode::Failed));
        let reason = message(&refused);
        assert!(reason.contains("no connected host"), "{reason}");
    });
}

#[gpui::test]
fn reconnecting_a_disabled_host_is_refused_with_its_reason(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, _| view.endpoints[0].never_connect());
    cx.cx.update(|cx| {
        assert_eq!(code(&window(call(WindowOp::Reconnect), cx)), None);
    });
    view.update(cx, |view, _| view.endpoints[0].set_enabled_for_test(false));
    cx.cx.update(|cx| {
        let refused = window(call(WindowOp::Reconnect), cx);
        assert_eq!(code(&refused), Some(ErrorCode::Failed));
        assert_eq!(
            message(&refused),
            "The selected host is disabled, so it will not reconnect"
        );
    });
}
