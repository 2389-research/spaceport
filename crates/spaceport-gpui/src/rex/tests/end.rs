// ABOUTME: Check End Workspace asks first, and that cancelling asks Rex nothing.
// ABOUTME: Confirm only on the destructive choice, then record the end's receipt on its device.
use super::*;
use crate::{
    SpaceportWindow,
    i18n::fl,
    menu::{Page, devices::RexDevices},
    rex::tests::spaces::{rex_device, workspace_sample},
};
use spaceport_control_protocol::protocol::rex::{Effect, Outcome};

fn end_window(
    cx: &mut gpui::TestAppContext,
) -> (gpui::Entity<SpaceportWindow>, &mut gpui::VisualTestContext) {
    cx.add_window_view(|window, cx| {
        crate::bind_keys(cx);
        let mut monitor = rex_device();
        monitor.publish(workspace_sample());
        monitor.register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    })
}

#[gpui::test]
fn an_end_asks_for_confirmation_and_a_cancel_asks_nothing(cx: &mut gpui::TestAppContext) {
    let (view, cx) = end_window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(view.open_rex_end_confirmation(Some("-fixture"), "s", window, cx));
            assert_eq!(view.menu.page, Some(Page::ConfirmClose));
            let Some(close) = &view.menu.close else {
                panic!("no Rex end confirmation")
            };
            assert_eq!(close.label(), "FixtureAlpha");
            // Cancel is the default, so Enter asks Rex nothing.
            assert_eq!(close.focused(), crate::close_modal::CloseStop::Cancel);
            assert_eq!(close.note(), fl!("close-modal-rex-session-note"));
            assert!(Monitor::current(cx).operation().ticket().is_none());
            assert_eq!(
                Monitor::current(cx).workspace_receipt().outcome,
                Outcome::None
            );
        });
    });
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |view, cx| {
        assert!(view.menu.page.is_none());
        assert!(Monitor::current(cx).operation().ticket().is_none());
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::None);
        assert_eq!(record.operation, None);
        assert_eq!(record.subject, None);
    });
}

#[gpui::test]
fn confirming_an_end_records_its_operation_and_subject(cx: &mut gpui::TestAppContext) {
    let (view, cx) = end_window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(view.open_rex_end_confirmation(Some("-fixture"), "s", window, cx));
        });
    });
    // Move to the destructive button and confirm it.
    cx.simulate_keystrokes("tab enter");
    // The fixture device cannot be dialled, so the request settles as
    // undispatched and keeps one operation identity and subject.
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(view.menu.page.is_none());
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::Undispatched);
        assert_eq!(record.subject.as_deref(), Some("s"));
        let Some(operation) = record.operation else {
            panic!("an end receipt names its operation")
        };
        assert_eq!(operation.effect, Effect::EndWorkspace);
        assert!(record.next.contains("Nothing was ended"), "{}", record.next);
    });
}

#[gpui::test]
fn a_workspace_that_is_already_gone_opens_no_confirmation(cx: &mut gpui::TestAppContext) {
    let (view, cx) = end_window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(!view.open_rex_end_confirmation(Some("-fixture"), "gone", window, cx));
            assert!(view.menu.page.is_none());
            assert!(view.menu.close.is_none());
        });
    });
}

#[gpui::test]
fn ending_a_gone_workspace_says_it_is_no_longer_listed(cx: &mut gpui::TestAppContext) {
    let (view, cx) = end_window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert_eq!(
                view.send_rex_end(Some("-fixture"), "gone", window, cx),
                Err(workspace::Error::Gone)
            );
            assert_eq!(
                workspace::end_message(&workspace::Error::Gone),
                fl!("sidebar-rex-end-gone")
            );
            assert_ne!(
                workspace::end_message(&workspace::Error::Gone),
                workspace::end_message(&workspace::Error::Unverified)
            );
            let record = Monitor::current(cx).workspace_receipt();
            assert_eq!(record.outcome, Outcome::Refused);
            assert!(record.next.contains("rex list"), "{}", record.next);
            assert!(Monitor::current(cx).operation().ticket().is_none());
        });
    });
}
