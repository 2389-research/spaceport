// ABOUTME: Check a preset launch is one creation, and that no second ask replaces it.
// ABOUTME: Keep a lost reply reading as unknown rather than sending it again.
use super::*;
use crate::rex::tests::spaces::{rex_device, workspace_sample};
use spaceport_control_protocol::protocol::rex::{Effect, Outcome};

fn launch_window(
    cx: &mut gpui::TestAppContext,
) -> (gpui::Entity<SpaceportWindow>, &mut gpui::VisualTestContext) {
    cx.add_window_view(|window, cx| {
        let mut monitor = rex_device();
        monitor.publish(workspace_sample());
        monitor.register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    })
}

#[test]
fn a_launch_records_one_creation_against_its_own_device() {
    let mut monitor = rex_device();
    let Ok(ticket) = monitor.reserve_launch() else {
        panic!("a live fixture device asks")
    };
    let intent = ticket.intent();
    assert_eq!(intent.effect(), Effect::CreateWorkspace);
    assert_eq!(intent.target(), "-fixture");
    // A creation has no subject: Rex names the workspace it makes.
    assert_eq!(intent.subject(), None);
    // One request per device, so a second launch is refused while this is out.
    assert!(matches!(monitor.reserve_launch(), Err(Error::Pending)));
    assert!(monitor.operation().ticket().is_some());
}

#[test]
fn a_device_without_a_verified_fleet_asks_for_nothing() {
    let mut unobserved = rex_device();
    unobserved.observation = None;
    assert!(matches!(
        unobserved.reserve_launch(),
        Err(Error::Unverified)
    ));
    assert!(unobserved.operation().ticket().is_none());

    let mut stale = rex_device();
    stale.session.set_health(Health::Stale);
    assert!(matches!(stale.reserve_launch(), Err(Error::Unverified)));
    assert!(stale.operation().ticket().is_none());
}

#[test]
fn a_refused_launch_says_which_connection_creation_needs() {
    assert_eq!(message(&Error::Busy), Error::Busy.to_string());
    assert_eq!(message(&Error::Pending), Error::Pending.to_string());
    assert_eq!(
        message(&Error::Unverified),
        fl!("sidebar-rex-workspace-reconnect")
    );
}

#[gpui::test]
fn one_launch_asks_once_and_a_second_ask_is_refused(cx: &mut gpui::TestAppContext) {
    let (view, cx) = launch_window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert_eq!(
                view.launch_rex_preset(Some("-fixture"), "spaceport", window, cx),
                Ok(())
            );
            let record = Monitor::current(cx).workspace_receipt();
            assert_eq!(record.outcome, Outcome::InFlight);
            let Some(operation) = record.operation.clone() else {
                panic!("a launch names the operation it recorded")
            };
            assert_eq!(operation.effect, Effect::CreateWorkspace);
            // The request that is out keeps its own receipt: asking again while
            // it is out sends nothing and replaces nothing.
            assert_eq!(
                view.launch_rex_preset(Some("-fixture"), "spaceport", window, cx),
                Err(Error::Pending)
            );
            assert_eq!(
                Monitor::current(cx).workspace_receipt().operation,
                Some(operation)
            );
            assert!(Monitor::current(cx).operation().ticket().is_some());
        });
    });
    // The fixture device cannot be dialled, so the one write it recorded never
    // leaves and says so instead of asking again.
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let record = Monitor::current(cx).workspace_receipt();
        assert_eq!(record.outcome, Outcome::Undispatched);
        assert!(
            record.next.contains("Nothing was created"),
            "{}",
            record.next
        );
        assert!(Monitor::current(cx).operation().ticket().is_none());
        let Some((flash, _)) = view.flash_shown() else {
            panic!("no notice for the launch that never left")
        };
        assert_eq!(flash.text.as_ref(), fl!("sidebar-rex-workspace-reconnect"));
    });
}

#[gpui::test]
fn a_lost_reply_reads_as_unknown_and_is_never_asked_again(cx: &mut gpui::TestAppContext) {
    let (view, cx) = launch_window(cx);
    cx.update(|_window, cx| {
        view.update(cx, |view, cx| {
            let Ok(ticket) = Monitor::current_mut(cx).reserve_launch() else {
                panic!("a live fixture device asks")
            };
            let operation = Monitor::current(cx).workspace_receipt().operation;
            // Nothing proves the request's effect, so it stays the same
            // request: the receipt names it and asks for a look, not a retry.
            view.finish_rex_preset_launch(
                Some("-fixture"),
                "spaceport",
                &ticket,
                &Err(Receipt::NeedsReview),
                cx,
            );
            let record = Monitor::current(cx).workspace_receipt();
            assert_eq!(record.outcome, Outcome::NeedsReview);
            assert_eq!(record.operation, operation);
            assert_eq!(record.session_id, None);
            assert!(record.next.contains("rex list"), "{}", record.next);
            assert!(Monitor::current(cx).operation().ticket().is_none());
            let Some((flash, _)) = view.flash_shown() else {
                panic!("no notice for the lost reply")
            };
            assert_eq!(flash.text.as_ref(), fl!("sidebar-rex-workspace-unknown"));

            // A workspace that appeared without proof is named, so a person
            // opens that one instead of asking Rex for a second.
            let Ok(ticket) = Monitor::current_mut(cx).reserve_launch() else {
                panic!("the released device asks again")
            };
            view.finish_rex_preset_launch(
                Some("-fixture"),
                "spaceport",
                &ticket,
                &Err(Receipt::Unconfirmed("u".into())),
                cx,
            );
            let record = Monitor::current(cx).workspace_receipt();
            assert_eq!(record.outcome, Outcome::Partial);
            assert_eq!(record.session_id.as_deref(), Some("u"));
            assert!(
                record.next.contains("Open that workspace"),
                "{}",
                record.next
            );
        });
    });
}

#[gpui::test]
fn a_confirmed_launch_names_its_workspace_and_the_preset(cx: &mut gpui::TestAppContext) {
    let (view, cx) = launch_window(cx);
    cx.update(|_window, cx| {
        view.update(cx, |view, cx| {
            let Ok(ticket) = Monitor::current_mut(cx).reserve_launch() else {
                panic!("a live fixture device asks")
            };
            let created = Ok(Applied::Created(("s".into(), "b".into())));
            view.finish_rex_preset_launch(Some("-fixture"), "spaceport", &ticket, &created, cx);
            let record = Monitor::current(cx).workspace_receipt();
            assert_eq!(record.outcome, Outcome::Created);
            assert_eq!(record.session_id.as_deref(), Some("s"));
            assert_eq!(record.block_id.as_deref(), Some("b"));
            let Some((flash, _)) = view.flash_shown() else {
                panic!("no notice for the creation")
            };
            assert_eq!(
                flash.text.as_ref(),
                fl!("sidebar-rex-preset-launched", preset = "spaceport")
            );
        });
    });
}

#[gpui::test]
fn closing_origin_window_mid_launch_still_settles_and_releases_ticket(
    cx: &mut gpui::TestAppContext,
) {
    let (_keeper, _) = launch_window(cx);
    let (origin, origin_cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    origin_cx.update(|window, cx| {
        origin.update(cx, |view, cx| {
            assert_eq!(
                view.launch_rex_preset(Some("-fixture"), "spaceport", window, cx),
                Ok(())
            );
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
        assert_eq!(monitor.workspace_receipt().outcome, Outcome::Undispatched);
    });
}
