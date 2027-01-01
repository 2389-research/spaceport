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

mod end;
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
        monitor.session.set_health(Health::Live);
        monitor.register(cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::Workspace, window, cx);
            assert!(view.menu.page.is_none());
            assert!(view.flash_shown().is_some());
            assert!(Monitor::current(cx).operation().ticket().is_none());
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
        rex_device().register(cx);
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
        assert!(Monitor::current(cx).operation().ticket().is_none());
        assert!(view.menu.page.is_none() && view.pending_navigation.is_none());
    });
}

#[test]
fn only_one_request_can_own_the_active_device() {
    let mut monitor = rex_device();
    let Some(request) = monitor.reserve_workspace(crate::rex::tests::surface(), None) else {
        panic!("expected live device")
    };
    assert_eq!(request.ticket.intent().target(), "-fixture");
    assert!(
        monitor
            .reserve_workspace(crate::rex::tests::surface(), None)
            .is_none()
    );
    monitor.publish(workspace_sample());
    assert!(monitor.select(&("s".into(), "a".into()), crate::rex::tests::surface()));
    // Parking input on selection change must not drop an in-flight operation ticket.
    assert!(!request.ticket.cancelled());
    assert!(
        monitor
            .reserve_workspace(crate::rex::tests::surface(), None)
            .is_none()
    );
    monitor.fail(Failure::Unreachable);
    assert!(request.ticket.cancelled());
    assert!(
        monitor
            .reserve_workspace(crate::rex::tests::surface(), None)
            .is_none()
    );
    monitor.publish(workspace_sample());
    monitor.view = View::Herdr;
    assert!(
        monitor
            .reserve_workspace(crate::rex::tests::surface(), None)
            .is_none()
    );
}

#[gpui::test]
fn receipt_waits_for_its_terminal_and_cannot_steal_focus(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        rex_device().register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let Some(request) =
                Monitor::current_mut(cx).reserve_workspace(crate::rex::tests::surface(), None)
            else {
                panic!("no request")
            };
            let result = Ok(Applied::Created(("t".into(), "d".into())));
            assert!(!view.finish_rex_workspace(
                request.device.as_deref(),
                &request.ticket,
                &request.origin,
                &result,
                false,
                window,
                cx
            ));
            Monitor::current_mut(cx).publish(workspace_sample());
            assert!(view.finish_rex_workspace(
                request.device.as_deref(),
                &request.ticket,
                &request.origin,
                &result,
                false,
                window,
                cx
            ));
            assert_eq!(view.rex_space_id(cx), Some("t"));
            assert!(Monitor::current(cx).operation().ticket().is_none());
            let Some(next) =
                Monitor::current_mut(cx).reserve_workspace(crate::rex::tests::surface(), None)
            else {
                panic!("no request")
            };
            let surface = window.window_handle().window_id();
            assert!(Monitor::current_mut(cx).select(&("s".into(), "a".into()), surface));
            assert!(view.finish_rex_workspace(
                next.device.as_deref(),
                &next.ticket,
                &next.origin,
                &result,
                false,
                window,
                cx
            ));
            assert_eq!(view.rex_space_id(cx), Some("s"));
            let Some(previous) =
                Monitor::current_mut(cx).reserve_workspace(crate::rex::tests::surface(), None)
            else {
                panic!("no request")
            };
            let mut replacement = rex_device();
            replacement.device = Some("-other".into());
            replacement.publish(workspace_sample());
            replacement.register(cx);
            // The window moved to another device: its request can no longer
            // land on the device that asked.
            assert!(Monitor::foreground(Some("-other"), cx));
            assert!(view.finish_rex_workspace(
                previous.device.as_deref(),
                &previous.ticket,
                &previous.origin,
                &result,
                false,
                window,
                cx
            ));
            assert!(view.rex_space_id(cx).is_none());
            let left =
                Monitor::find(Some("-fixture"), cx).map(|m| m.operation().ticket().is_some());
            assert_eq!(left, Some(false));
        })
    });
}

#[gpui::test]
fn closing_origin_window_mid_workspace_request_still_settles_and_releases_ticket(
    cx: &mut gpui::TestAppContext,
) {
    let (_keeper, _) = cx.add_window_view(|window, cx| {
        rex_device().register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    let (origin, origin_cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    origin_cx.update(|window, cx| {
        origin.update(cx, |view, cx| {
            assert_eq!(view.new_rex_workspace(window, cx), Ok(()));
        });
        assert!(
            Monitor::find(Some("-fixture"), cx).is_some_and(|m| m.operation().ticket().is_some())
        );
        // Close the window that started the operation before the background job finishes.
        window.remove_window();
    });
    cx.run_until_parked();
    cx.update(|cx| {
        let Some(monitor) = Monitor::find(Some("-fixture"), cx) else {
            panic!("the device should stay registered while a second window is open")
        };
        assert!(
            monitor.operation().ticket().is_none(),
            "closing the originating window leaked the pending operation ticket"
        );
        assert_eq!(
            monitor.workspace_receipt().outcome,
            spaceport_control_protocol::protocol::rex::Outcome::Undispatched
        );
    });
}
