// ABOUTME: Report the app's cached Rex roster and current selection without connecting.
// ABOUTME: Focus only a live, already attached pane in the caller's window.
use super::*;
use crate::control::protocol::{Call, RexOp};

pub(super) fn serve(call: Call<RexOp>, cx: &mut App) -> Response {
    match call.op {
        RexOp::List {} => list(cx),
        RexOp::Focus {
            session_id,
            block_id,
        } => {
            let unavailable =
                || Response::error(ErrorCode::Unsupported, "No interactive Rex terminal");
            #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
            if cx.has_global::<crate::rex::desktop::Fixture>() {
                return in_free_window(&call.caller, cx, move |host, window, cx| {
                    let Some(panes) = &mut host.rex_terminal else {
                        return unavailable();
                    };
                    let key = (session_id.into(), block_id.into());
                    if panes.find(&key).is_none() {
                        return not_found("That Rex terminal is not open");
                    }
                    if !panes.focus(&key, window, cx) {
                        return Response::error(ErrorCode::Failed, "That Rex terminal is not live");
                    }
                    Response::Done {
                        message: "Focused Rex terminal".into(),
                    }
                });
            }
            #[cfg(any(target_os = "macos", target_os = "linux", test))]
            if cx
                .try_global::<crate::rex::Monitor>()
                .is_some_and(|m| m.samples_screens())
            {
                return in_free_window(&call.caller, cx, move |host, window, cx| {
                    let key = (session_id.into(), block_id.into());
                    if !host.preview_unique_rex_pane(&key, window, cx) {
                        return not_found("No unique matching live Rex pane");
                    }
                    Response::Done {
                        message: "Selected Rex pane locally".into(),
                    }
                });
            }
            let _ = (session_id, block_id);
            unavailable()
        }
    }
}

fn list(_cx: &mut App) -> Response {
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    if let Some(reply) = crate::rex::report(_cx) {
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        if _cx.has_global::<crate::rex::desktop::Fixture>() {
            let mut reply = reply;
            // The private preview accepts exactly one main window.
            reply["selected"] = main_windows(_cx)
                .into_iter()
                .find_map(|handle| {
                    handle
                        .read_with(_cx, |host, cx| {
                            let pane = &host.rex_terminal.as_ref()?.active;
                            Some(serde_json::json!({
                                "session_id":pane.key.0.as_ref(),
                                "block_id":pane.key.1.as_ref(),
                                "state":pane.state(cx)
                            }))
                        })
                        .ok()
                        .flatten()
                })
                .unwrap_or_default();
            return Response::Rex { reply };
        }
        return Response::Rex { reply };
    }
    Response::error(ErrorCode::Unsupported, "Rex observation is disabled")
}
