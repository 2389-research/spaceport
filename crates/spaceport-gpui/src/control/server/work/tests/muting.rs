use super::*;
use crate::control::protocol::work::{MuteInfo, Reply};
use crate::notification_mutes::{MAX_FIELD_BYTES, Mutes};
use gpui::TestAppContext;

fn boot_id(view: &mut SpaceportWindow, boot: String) {
    std::sync::Arc::make_mut(view.live.snapshot.as_mut().unwrap()).boot_id = boot;
}

fn error_message(response: &Response) -> &str {
    match response {
        Response::Error { message, .. } => message,
        response => panic!("{response:?}"),
    }
}

fn info(response: Response) -> MuteInfo {
    match response {
        Response::Work {
            reply: Reply::Mute { mute },
        } => mute,
        response => panic!("{response:?}"),
    }
}

#[gpui::test]
fn the_callers_worktree_mutes_and_reports_its_hosts_mute(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        connected(&mut view);
        view
    });
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            let here = caller(Some("w4"));
            assert!(!info(mute::status(view, &here, cx)).muted);

            assert!(info(mute::set(view, &here, true, cx)).muted);
            assert!(info(mute::set(view, &here, true, cx)).muted, "asked twice");
            assert!(!info(mute::status(view, &caller(Some("w5")), cx)).muted);

            let id = view.endpoints[0].id.clone();
            Mutes::update(cx, |mutes| mutes.set_host(&id, true));
            let mute = info(mute::set(view, &here, false, cx));
            assert!(!mute.muted && mute.host_muted);

            let missing = mute::status(view, &caller(Some("gone")), cx);
            assert_eq!(error_code(&missing), Some(ErrorCode::WorkspaceNotFound));
        });
    });
}

#[gpui::test]
fn a_mute_refused_for_a_field_past_its_limit_names_that_field(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        connected(&mut view);
        view
    });
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            let here = caller(Some("w4"));
            let past = MAX_FIELD_BYTES + 1;
            // The daemon process the mute remembers.
            let boot = "b".repeat(past);
            boot_id(view, boot.clone());
            let refused = mute::set(view, &here, true, cx);
            assert_eq!(error_code(&refused), Some(ErrorCode::InvalidRequest));
            let message = error_message(&refused);
            assert!(message.contains("boot ID"), "{message}");
            assert!(!message.contains("workspace's ID"), "{message}");
            assert!(
                !message.contains("bbbb"),
                "the value itself stays out of the answer: {message}"
            );
            boot_id(view, "boot".into());

            // The daemon key the mute is saved under.
            view.endpoints[0].id = "e".repeat(past);
            let refused = mute::set(view, &here, true, cx);
            let message = error_message(&refused);
            assert!(message.contains("daemon key"), "{message}");
            assert!(!message.contains("eeee"), "{message}");
            view.endpoints[0].id = "local".into();

            // The workspace's own ID, which this answer still names.
            let long = "w".repeat(past);
            std::sync::Arc::make_mut(view.live.snapshot.as_mut().unwrap()).workspaces[0]
                .workspace_id = long.clone();
            let refused = mute::set(view, &caller(Some(&long)), true, cx);
            assert!(error_message(&refused).contains("workspace's ID"));
        });
    });
}
