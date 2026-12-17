// ABOUTME: Exercise New Workspace routing from empty, stale and live Rex devices.
// ABOUTME: Reject late receipts after a selection change, disconnection or device switch.
use super::*;
use crate::{
    controls::Command,
    rex::{
        View,
        tests::spaces::{rex_device, workspace_sample},
    },
};
use spaceport_control_protocol::protocol::rex::Failure;

mod outcome;
mod reconcile;
mod refusals;
mod search_focus;

#[gpui::test]
fn new_workspace_on_empty_rex_requires_a_verified_device(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.view = View::Rex;
        monitor.device = Some("example.test".into());
        monitor.health = Health::Live;
        cx.set_global(monitor);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::Workspace, window, cx);
            assert!(view.menu.page.is_none());
            assert!(view.flash_shown().is_some());
            assert!(cx.global::<Monitor>().pending_workspace.is_none());
        })
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("flash").is_some());
}

#[gpui::test]
fn shortcut_reports_a_failed_connection_without_falling_back_to_herdr(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        crate::bind_keys(cx);
        cx.set_global(rex_device());
        cx.set_global(RexDevices::default());
        let view = crate::sidebar::layout_tests::fixture_window(window, cx);
        window.focus(&view.focus, cx);
        view
    });
    let shortcut = view.read_with(cx, |host, _| {
        host.keymap().primary(Command::Workspace).to_owned()
    });
    cx.simulate_keystrokes(&shortcut);
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some((flash, _)) = view.flash_shown() else {
            panic!("missing connection warning")
        };
        assert_eq!(flash.text.as_ref(), fl!("sidebar-rex-workspace-reconnect"));
        assert!(cx.global::<Monitor>().pending_workspace.is_none());
        assert!(view.menu.page.is_none() && view.pending_navigation.is_none());
    });
}

#[test]
fn only_one_request_can_own_the_active_device() {
    let mut monitor = rex_device();
    let Some(request) = monitor.reserve_workspace(None) else {
        panic!("expected live device")
    };
    assert_eq!(request.intent.target, "-fixture");
    assert!(monitor.reserve_workspace(None).is_none());
    monitor.publish(workspace_sample());
    assert!(monitor.select(&("s".into(), "a".into()), crate::rex::tests::surface()));
    assert!(request.ticket.upgrade().is_none());
    let Some(next) = monitor.reserve_workspace(None) else {
        panic!("expected live device")
    };
    monitor.fail(Failure::Unreachable);
    assert!(next.ticket.upgrade().is_none());
    assert!(monitor.reserve_workspace(None).is_none());
    monitor.publish(workspace_sample());
    monitor.view = View::Herdr;
    assert!(monitor.reserve_workspace(None).is_none());
}

#[gpui::test]
fn receipt_waits_for_its_terminal_and_cannot_steal_focus(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        cx.set_global(rex_device());
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let Some(request) = cx.global_mut::<Monitor>().reserve_workspace(None) else {
                panic!("no request")
            };
            let result = Ok(("t".into(), "d".into()));
            assert!(!view.finish_rex_workspace(
                &request.ticket,
                &request.origin,
                &result,
                false,
                window,
                cx
            ));
            cx.global_mut::<Monitor>().publish(workspace_sample());
            assert!(view.finish_rex_workspace(
                &request.ticket,
                &request.origin,
                &result,
                false,
                window,
                cx
            ));
            assert_eq!(view.rex_space_id(cx), Some("t"));
            assert!(cx.global::<Monitor>().pending_workspace.is_none());
            let Some(next) = cx.global_mut::<Monitor>().reserve_workspace(None) else {
                panic!("no request")
            };
            let surface = window.window_handle().window_id();
            assert!(
                cx.global_mut::<Monitor>()
                    .select(&("s".into(), "a".into()), surface)
            );
            assert!(view.finish_rex_workspace(
                &next.ticket,
                &next.origin,
                &result,
                false,
                window,
                cx
            ));
            assert_eq!(view.rex_space_id(cx), Some("s"));
            let Some(previous) = cx.global_mut::<Monitor>().reserve_workspace(None) else {
                panic!("no request")
            };
            let mut replacement = rex_device();
            replacement.device = Some("-other".into());
            replacement.publish(workspace_sample());
            cx.set_global(replacement);
            assert!(view.finish_rex_workspace(
                &previous.ticket,
                &previous.origin,
                &result,
                false,
                window,
                cx
            ));
            assert!(view.rex_space_id(cx).is_none());
        })
    });
}
