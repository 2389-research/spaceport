//! `worktree`: the mute of the caller's workspace. Mutes stay in this app;
//! nothing reaches the daemon.
use super::find;
use crate::{
    SpaceportWindow,
    control::protocol::{
        Caller, ErrorCode, Response,
        work::{MuteInfo, Reply},
    },
    notification_mutes::{Daemon, MAX_FIELD_BYTES, Mutes, Scope},
};
use gpui::{App, Context};
use std::time::SystemTime;

pub(super) fn status(view: &SpaceportWindow, caller: &Caller, cx: &App) -> Response {
    match find(view, caller) {
        Ok(found) => {
            let endpoint = &view.endpoints[found.index];
            let silenced = Mutes::of(cx)
                .map(|mutes| mutes.silenced(&Daemon::of(endpoint), found.snapshot))
                .unwrap_or_default();
            Response::Work {
                reply: Reply::Mute {
                    mute: MuteInfo {
                        host: endpoint.label.clone(),
                        workspace: found.workspace.label.clone(),
                        muted: silenced.workspace(&found.workspace.workspace_id),
                        host_muted: silenced.host(),
                    },
                },
            }
        }
        Err(response) => response,
    }
}

pub(super) fn set(
    view: &SpaceportWindow,
    caller: &Caller,
    muted: bool,
    cx: &mut Context<SpaceportWindow>,
) -> Response {
    let found = match find(view, caller) {
        Ok(found) => found,
        Err(response) => return response,
    };
    let daemon = Daemon::of(&view.endpoints[found.index]);
    let id = &found.workspace.workspace_id;
    let changed = Mutes::update(cx, |mutes| {
        mutes.set(
            &daemon,
            found.snapshot,
            Scope::Workspace,
            id,
            muted,
            SystemTime::now(),
        )
    });
    if changed {
        cx.notify();
    }
    let response = status(view, caller, cx);
    match &response {
        Response::Work {
            reply: Reply::Mute { mute },
        } if mute.muted != muted => Response::error(
            ErrorCode::InvalidRequest,
            refusal(
                &daemon,
                &found.snapshot.boot_id,
                &view.endpoints[found.index].label,
            ),
        ),
        _ => response,
    }
}

/// The words for a mute the store will not keep: the field past what a saved
/// mute holds, else the workspace's ID, the only other one whose length a
/// snapshot supplies.
fn refusal(daemon: &Daemon, boot: &str, host: &str) -> String {
    let too_long = |field: &str| field.len() > MAX_FIELD_BYTES;
    if too_long(&daemon.endpoint) || too_long(&daemon.session) {
        format!("The daemon key for {host} is too long to keep a mute on")
    } else if too_long(boot) {
        format!("The boot ID of {host}'s daemon is too long to keep a mute on")
    } else {
        "This workspace's ID is too long to keep a mute on".to_owned()
    }
}
