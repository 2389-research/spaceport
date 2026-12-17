//! `workspace` requests: the row moves the keyboard and the palette ask for,
//! which Herdr's own CLI has no command for. The daemon owns the order, so an
//! answer says what was asked and the sidebar follows the snapshot that
//! answers.
use super::app::refused;
use super::in_free_window;
use crate::control::protocol::{Call, Response, workspace::WorkspaceOp};
use crate::controls::Command;
use gpui::App;

pub(super) fn serve(call: Call<WorkspaceOp>, cx: &mut App) -> Response {
    let (command, name) = match call.op {
        WorkspaceOp::MoveUp => (Command::MoveWorkspaceUp, "Move Workspace Up"),
        WorkspaceOp::MoveDown => (Command::MoveWorkspaceDown, "Move Workspace Down"),
    };
    in_free_window(&call.caller, cx, |view, _window, cx| {
        // A Rex device lists its own workspaces, which the daemon cannot reorder.
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        if view.rex_visible(cx)
            && let crate::rex::Route::Refused(reason) = crate::rex::route(command)
        {
            return Response::error(
                crate::control::protocol::ErrorCode::Unsupported,
                reason.message(name.to_owned()),
            );
        }
        let queued = view.move_selected_workspace(command);
        match queued {
            Ok(true) => Response::done(format!("{name}: asked the host for the new order")),
            Ok(false) => Response::done(format!(
                "{name}: the row is already at that end of the list"
            )),
            Err(refusal) => {
                // The window showed why the move was not sent.
                cx.notify();
                refused(name, refusal)
            }
        }
    })
}
