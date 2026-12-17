// ABOUTME: Check what the app may reopen by itself: a saved device, and only while idle.
// ABOUTME: Refuse before a transport starts, so a retry never races a person's request.
use super::*;
use crate::{rex::restore::tests::host, sidebar::layout_tests::fixture_window};

/// A launch holding one saved device the app could reopen.
fn window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::with_hosts(vec![host("lab", true)]));
    });
    cx.add_window_view(fixture_window)
}

#[gpui::test]
fn a_device_the_catalog_does_not_hold_is_never_opened(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(!view.recover_rex("office", window, cx));
            assert!(cx.global::<Devices>().pending.is_none());
            // Nothing was said to the user: a device nobody saved is not a
            // request they made.
            assert_eq!(cx.global::<Devices>().error, None);
        });
    });
}

#[gpui::test]
fn a_request_already_in_flight_is_not_opened_a_second_time(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let pending = Pending::Reconnect(Arc::new(()));
            cx.global_mut::<Devices>().pending = Some(pending);
            assert!(!view.recover_rex("lab", window, cx));
            assert_eq!(cx.global::<Devices>().error, None);
        });
    });
}
