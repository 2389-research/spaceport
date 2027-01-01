// ABOUTME: Check New Workspace answers a stale device, a request in flight and a full pool.
// ABOUTME: Keep the one accepted request distinct from its receipt, and a lost reply for review.
use super::*;
use crate::{controls::Command, window::Refusal};

/// Fills the Rex setup pool, keeping the senders alive so each worker stays
/// counted until the returned guard is dropped.
fn fill_pool(cx: &mut gpui::App) -> Vec<futures_channel::oneshot::Sender<()>> {
    std::iter::from_fn(|| cx.global_mut::<RexDevices>().track_input()).collect()
}

#[gpui::test]
fn a_stale_device_refuses_before_asking_rex(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = rex_device();
        monitor.session.set_health(Health::Stale);
        monitor.register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert_eq!(
                view.run_command(Command::Workspace, window, cx),
                Err(Refusal::RexWorkspace(Error::Unverified))
            );
            assert!(Monitor::current(cx).operation().ticket().is_none());
            let Some((flash, _)) = view.flash_shown() else {
                panic!("missing reconnect warning")
            };
            assert_eq!(flash.text.as_ref(), fl!("sidebar-rex-workspace-reconnect"));
        })
    });
    // No request was dispatched, so no receipt took the warning's place.
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(Monitor::current(cx).operation().ticket().is_none());
        let Some((flash, _)) = view.flash_shown() else {
            panic!("missing reconnect warning")
        };
        assert_eq!(flash.text.as_ref(), fl!("sidebar-rex-workspace-reconnect"));
    });
}

#[gpui::test]
fn a_request_in_flight_refuses_a_second_one(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        rex_device().register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert_eq!(view.run_command(Command::Workspace, window, cx), Ok(()));
            assert!(Monitor::current(cx).operation().ticket().is_some());
            assert_eq!(
                view.run_command(Command::Workspace, window, cx),
                Err(Refusal::RexWorkspace(Error::Pending))
            );
            assert!(Monitor::current(cx).operation().ticket().is_some());
            let Some((flash, _)) = view.flash_shown() else {
                panic!("missing in-flight hint")
            };
            assert_eq!(flash.text.as_ref(), fl!("sidebar-rex-workspace-pending"));
        })
    });
    // The accepted request is the one receipt the window follows, and it
    // fails here because the fixture host cannot be connected to.
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(Monitor::current(cx).operation().ticket().is_none());
        let Some((flash, _)) = view.flash_shown() else {
            panic!("missing connection warning")
        };
        assert_eq!(flash.text.as_ref(), fl!("sidebar-rex-workspace-reconnect"));
    });
}

#[gpui::test]
fn a_full_worker_pool_refuses_without_reserving(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        rex_device().register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    let setup = cx.cx.update(fill_pool);
    assert!(setup.len() >= crate::rex::budget::INPUT_WORKERS);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert_eq!(
                view.run_command(Command::Workspace, window, cx),
                Err(Refusal::RexWorkspace(Error::Busy))
            );
            assert!(Monitor::current(cx).operation().ticket().is_none());
            let Some((flash, _)) = view.flash_shown() else {
                panic!("missing busy warning")
            };
            assert_eq!(flash.text.as_ref(), Error::Busy.to_string());
        })
    });
    drop(setup);
}

#[gpui::test]
fn a_lost_reply_that_could_not_be_settled_asks_for_review(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        rex_device().register(cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let Some(request) =
                Monitor::current_mut(cx).reserve_workspace(crate::rex::tests::surface(), None)
            else {
                panic!("no request")
            };
            let lost: Result<Applied, Receipt> = Err(Receipt::NeedsReview);
            assert!(view.finish_rex_workspace(
                request.device.as_deref(),
                &request.ticket,
                &request.origin,
                &lost,
                false,
                window,
                cx
            ));
            assert!(Monitor::current(cx).operation().ticket().is_none());
            assert!(view.rex_space_id(cx).is_none());
            let Some((flash, _)) = view.flash_shown() else {
                panic!("missing unknown warning")
            };
            assert_eq!(flash.text.as_ref(), fl!("sidebar-rex-workspace-unknown"));
        })
    });
}
