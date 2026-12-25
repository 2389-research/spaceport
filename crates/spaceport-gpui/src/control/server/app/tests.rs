// ABOUTME: Shares headless fixtures for application and window control requests.
// ABOUTME: Registers focused regressions for targeting, refusal, catalog state and Core opt-in.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::control::protocol::app::Switch;

mod agent_idle;
mod core_catalog;
mod core_flag;
mod core_window;
mod core_window_new;
mod new_window;
mod refusal;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod rex_actions;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod rex_end;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod rex_move_tab;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod rex_workspace;
mod window_size;
mod workspaces;

fn call<T>(op: T) -> Call<T> {
    Call {
        caller: Caller::default(),
        op,
    }
}

fn run(name: &str, cx: &mut App) -> Response {
    command(call(CommandOp::Run { name: name.into() }), cx)
}

fn code(response: &Response) -> Option<ErrorCode> {
    match response {
        Response::Error { code, .. } => Some(*code),
        _ => None,
    }
}

fn message(response: &Response) -> &str {
    match response {
        Response::Error { message, .. } | Response::Done { message } => message,
        other => panic!("expected an answer with a message, got {other:?}"),
    }
}

#[gpui::test]
fn status_answers_without_a_window(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let Response::Status(status) = status(&Caller::default(), cx) else {
            panic!("status answered something else");
        };
        assert_eq!(status.protocol, PROTOCOL_VERSION);
        assert_eq!(status.pid, std::process::id());
        assert!(status.windows.is_empty());
    });
}

#[gpui::test]
fn window_requests_without_a_window_are_refused_by_code(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let fullscreen = window(
            call(WindowOp::Fullscreen {
                switch: Switch::Toggle,
            }),
            cx,
        );
        assert_eq!(code(&fullscreen), Some(ErrorCode::NoWindow));
        let named = window(
            Call {
                caller: Caller {
                    window: Some(42),
                    ..Caller::default()
                },
                op: WindowOp::Focus,
            },
            cx,
        );
        assert_eq!(code(&named), Some(ErrorCode::NotFound));
        assert!(matches!(
            named,
            Response::Error { message, .. } if message == "Spaceport has no window 42"
        ));
        assert!(matches!(
            window(call(WindowOp::List), cx),
            Response::App {
                reply: Reply::Windows { windows }
            } if windows.is_empty()
        ));
        // Identifiers are echoed in answers, so a control character is refused.
        let invalid = ui(
            Call {
                caller: Caller {
                    workspace_id: Some("w\u{1b}".into()),
                    ..Caller::default()
                },
                op: UiOp::Sidebar { switch: Switch::On },
            },
            cx,
        );
        assert_eq!(code(&invalid), Some(ErrorCode::InvalidRequest));
    });
}

#[gpui::test]
fn commands_are_run_by_their_keybinding_names_only(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let unknown = command(
            call(CommandOp::Run {
                name: "rm -rf".into(),
            }),
            cx,
        );
        assert_eq!(code(&unknown), Some(ErrorCode::NotFound));
        let known = command(
            call(CommandOp::Run {
                name: "toggle_sidebar".into(),
            }),
            cx,
        );
        assert_eq!(code(&known), Some(ErrorCode::NoWindow));
    });
}

#[gpui::test]
fn a_new_window_joins_the_callers_own_session(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let pane = Caller {
            daemon_socket: Some("/tmp/herdr-foo.sock".into()),
            ..Caller::default()
        };
        // No window knows that daemon: it is attached to by its socket, never
        // swapped for the default session.
        assert_eq!(
            new_window_target(&pane, cx).unwrap(),
            WindowLaunch::Legacy(ConnectTarget::Socket("/tmp/herdr-foo.sock".into()))
        );
        // Outside Herdr, with no window, the local default.
        assert_eq!(
            new_window_target(&Caller::default(), cx).unwrap(),
            WindowLaunch::Legacy(ConnectTarget::Local)
        );
        // A named window must exist: never a guess at another session.
        let named = Caller {
            window: Some(42),
            ..pane
        };
        let refused = new_window_target(&named, cx).unwrap_err();
        assert_eq!(code(&refused), Some(ErrorCode::NotFound));
    });
}

mod ui_panel;

mod updates;
