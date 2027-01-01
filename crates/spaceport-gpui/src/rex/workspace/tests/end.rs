// ABOUTME: Check what the window says after an end answers.
// ABOUTME: Map every settled receipt to its own notice without asking Rex again.
use super::*;
use crate::{i18n::fl, rex::tests::spaces::workspace_pin};

#[gpui::test]
fn an_end_flash_names_what_became_of_it(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        rex_device().register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|_window, cx| {
        view.update(cx, |view, cx| {
            let cases: [(Result<Applied, Receipt>, String); 5] = [
                (
                    Ok(Applied::Ended("s".into())),
                    fl!("sidebar-rex-end-applied"),
                ),
                (Err(Receipt::NeedsReview), fl!("sidebar-rex-end-unknown")),
                (
                    Err(Receipt::Unconfirmed("s".into())),
                    fl!("sidebar-rex-end-unknown"),
                ),
                (Err(Receipt::Rejected), fl!("sidebar-rex-end-refused")),
                (Err(Receipt::Undispatched), fl!("sidebar-rex-end-reconnect")),
            ];
            for (result, expected) in cases {
                let Some(ticket) = Monitor::current_mut(cx).session.begin(Intent::record_end(
                    "-fixture".into(),
                    workspace_pin(),
                    "s".into(),
                    std::iter::empty(),
                )) else {
                    panic!("a live device holds one request")
                };
                view.finish_rex_end(Some("-fixture"), &ticket, &result, cx);
                let Some((flash, _)) = view.flash_shown() else {
                    panic!("the end answer showed no flash")
                };
                assert_eq!(flash.text.as_ref(), expected.as_str(), "{result:?}");
                assert!(Monitor::current(cx).operation().ticket().is_none());
            }
        });
    });
}

#[gpui::test]
fn closing_origin_window_mid_end_still_settles_and_releases_ticket(cx: &mut gpui::TestAppContext) {
    let (_keeper, _) = cx.add_window_view(|window, cx| {
        let mut monitor = rex_device();
        monitor.publish(workspace_sample());
        monitor.register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    let (origin, origin_cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    origin_cx.update(|window, cx| {
        origin.update(cx, |view, cx| {
            assert_eq!(view.send_rex_end(Some("-fixture"), "s", window, cx), Ok(()));
        });
        assert!(
            Monitor::find(Some("-fixture"), cx).is_some_and(|m| m.operation().ticket().is_some())
        );
        window.remove_window();
    });
    cx.run_until_parked();
    cx.update(|cx| {
        let Some(monitor) = Monitor::find(Some("-fixture"), cx) else {
            panic!("the device should stay registered while a second window is open")
        };
        assert!(monitor.operation().ticket().is_none());
        assert_eq!(
            monitor.workspace_receipt().outcome,
            spaceport_control_protocol::protocol::rex::Outcome::Undispatched
        );
    });
}
