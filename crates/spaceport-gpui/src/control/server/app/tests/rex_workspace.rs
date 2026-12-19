// ABOUTME: Check the command socket's answer for New Workspace on a Rex device.
// ABOUTME: Report each refusal as a failure with its reason, and a dispatch as a request.
use super::*;
use crate::{
    menu::devices::RexDevices,
    rex::{Health, tests::spaces::rex_device},
    sidebar::layout_tests::fixture_window,
};

#[gpui::test]
fn a_stale_rex_device_is_reported_with_its_reason(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = rex_device();
        monitor.session.set_health(Health::Stale);
        monitor.register(cx);
        cx.set_global(RexDevices::default());
        fixture_window(window, cx)
    });
    cx.cx.update(|cx| {
        let refused = run("new_workspace", cx);
        assert_eq!(code(&refused), Some(ErrorCode::Failed));
        let reason = message(&refused);
        assert!(reason.starts_with("New Workspace not sent:"), "{reason}");
        assert!(reason.contains("Reconnect the Rex device"), "{reason}");
    });
}

#[gpui::test]
fn a_workspace_in_flight_refuses_a_second_request(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = cx.add_window_view(|window, cx| {
        rex_device().register(cx);
        cx.set_global(RexDevices::default());
        fixture_window(window, cx)
    });
    cx.cx.update(|cx| {
        let accepted = run("new_workspace", cx);
        assert_eq!(code(&accepted), None);
        assert!(message(&accepted).contains("sent to Rex"), "{accepted:?}");
        let refused = run("new_workspace", cx);
        assert_eq!(code(&refused), Some(ErrorCode::Failed));
        let reason = message(&refused);
        assert!(reason.contains("already in flight"), "{reason}");
    });
    cx.run_until_parked();
}

#[gpui::test]
fn without_rex_new_workspace_still_asks_the_daemon(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = cx.add_window_view(fixture_window);
    cx.cx.update(|cx| {
        let refused = run("new_workspace", cx);
        assert_eq!(code(&refused), Some(ErrorCode::Failed));
        let reason = message(&refused);
        assert!(reason.contains("no connected host"), "{reason}");
    });
}
