// ABOUTME: Check what a New Workspace keeps after its request answers, and what it refuses.
// ABOUTME: Keep a lost reply from reading as a creation, and a refusal from asking Rex.
use super::*;
use crate::controls::Command;
use spaceport_control_protocol::protocol::rex::Outcome;

#[gpui::test]
fn a_refused_new_workspace_keeps_the_reason_it_did_not_ask(cx: &mut gpui::TestAppContext) {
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
                Err(crate::window::Refusal::RexWorkspace(Error::Unverified))
            );
            let record = Monitor::current(cx).workspace_receipt();
            assert_eq!(record.outcome, Outcome::Refused);
            assert!(record.next.contains("Devices"), "{}", record.next);
        })
    });
}

#[gpui::test]
fn a_lost_reply_leaves_the_answer_the_window_showed(cx: &mut gpui::TestAppContext) {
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
            // The operation is recorded before dispatch and quoted while the
            // request is out, then on the answer that settles it.
            let operation = Monitor::current(cx).workspace_receipt().operation;
            assert!(operation.is_some(), "no operation on the in-flight receipt");
            let lost: Result<Applied, Receipt> = Err(Receipt::Unconfirmed("u".into()));
            assert!(view.finish_rex_workspace(
                request.device.as_deref(),
                &request.ticket,
                &request.origin,
                &lost,
                false,
                window,
                cx
            ));
            let record = Monitor::current(cx).workspace_receipt();
            assert_eq!(record.outcome, Outcome::Partial);
            assert_eq!(record.session_id.as_deref(), Some("u"));
            assert_eq!(record.operation, operation);
        })
    });
}
