// ABOUTME: Reject stale tab requests between reads and contain partial exports.
// ABOUTME: Keep a failed screen independent of unrelated panes on the channel.
use super::*;

#[test]
fn cancelled_batches_stop_before_reading_the_next_pane() {
    let request = Arc::new(Target::of(
        4,
        [("s".into(), "a".into()), ("s".into(), "b".into())],
    ));
    let mut selection = Some(request.clone());
    let mut calls = 0;
    let result = collect(&request, |_, _| {
        calls += 1;
        selection.take();
        Err(Error::Truncated)
    });
    assert!(matches!(result, Ok(None)));
    assert_eq!(calls, 1);
}

#[test]
fn oversize_does_not_mask_a_later_transport_error() {
    let request = Arc::new(Target::of(
        4,
        [("s".into(), "a".into()), ("s".into(), "b".into())],
    ));
    let _selection = request.clone();
    let result = collect(&request, |key, _| {
        if key.1.as_ref() == "a" {
            Err(Error::Truncated)
        } else {
            Err(Error::Disconnected)
        }
    });
    assert!(matches!(result, Err(Error::Disconnected)));
    let result = collect(&request, |_, _| Err(Error::Truncated));
    assert!(matches!(result,Ok(Some(sample)) if sample.unavailable.len()==2));
}

#[gpui::test]
fn a_failed_export_never_leaves_ready_samples_behind(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("fixture".into());
        monitor.session.set_health(Health::Connecting);
        monitor.screens.health = Some(Health::Connecting);
        monitor.register(cx);
        assert!(interrupted(Some("fixture"), &Error::Disconnected, cx).is_none());
        assert_eq!(Monitor::current(cx).screens.health, Some(Health::Error));

        let monitor = Monitor::current_mut(cx);
        let sample = crate::rex::tests::spaces::workspace_sample();
        let Ok(pin) = control::Pin::decode(sample.roster.to_string().as_bytes()) else {
            panic!("bad fixture")
        };
        monitor.accept_input(pin);
        monitor.publish(sample);
        monitor.screens.blank.insert(("s".into(), "a".into()));
        assert!(interrupted(Some("fixture"), &Error::Disconnected, cx).is_some());
        let screens = &Monitor::current(cx).screens;
        assert_eq!(screens.health, Some(Health::Connecting));
        assert!(screens.blank.is_empty());
    });
}

#[gpui::test]
fn losing_sample_stream_does_not_disable_live_workspace_selection(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("fixture".into());
        monitor.publish(crate::rex::tests::sample());
        monitor.register(cx);
        failed(Some("fixture"), cx);
        let monitor = Monitor::current_mut(cx);
        assert!(monitor.screens.health == Some(Health::Error));
        assert!(monitor.select(&("s".into(), "b".into()), crate::rex::tests::surface()));
        assert!(monitor.session.health() == Health::Live);
        monitor.fail(Failure::Unreachable);
        assert!(!monitor.select(&("s".into(), "a".into()), crate::rex::tests::surface()));
    })
}

mod stall;
