// ABOUTME: Reject stale tab requests between reads and contain partial exports.
// ABOUTME: Keep a failed screen independent of unrelated panes on the channel.
use super::*;

#[test]
fn cancelled_batches_stop_before_reading_the_next_pane() {
    let request = Arc::new((4, vec![("s".into(), "a".into()), ("s".into(), "b".into())]));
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
    let request = Arc::new((4, vec![("s".into(), "a".into()), ("s".into(), "b".into())]));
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
        monitor.health = Health::Connecting;
        monitor.screens.health = Some(Health::Connecting);
        cx.set_global(monitor);
        assert!(interrupted(Some("fixture"), &Error::Disconnected, cx).is_none());
        assert_eq!(cx.global::<Monitor>().screens.health, Some(Health::Error));

        let monitor = cx.global_mut::<Monitor>();
        let sample = crate::rex::tests::spaces::workspace_sample();
        let Ok(pin) = control::Pin::decode(sample.roster.to_string().as_bytes()) else {
            panic!("bad fixture")
        };
        monitor.accept_input(pin);
        monitor.publish(sample);
        monitor.screens.blank.insert(("s".into(), "a".into()));
        assert!(interrupted(Some("fixture"), &Error::Disconnected, cx).is_some());
        let screens = &cx.global::<Monitor>().screens;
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
        cx.set_global(monitor);
        failed(Some("fixture"), cx);
        let monitor = cx.global_mut::<Monitor>();
        assert!(monitor.screens.health == Some(Health::Error));
        assert!(monitor.select(&("s".into(), "b".into()), crate::rex::tests::surface()));
        assert!(monitor.health == Health::Live);
        monitor.fail(Failure::Unreachable);
        assert!(!monitor.select(&("s".into(), "a".into()), crate::rex::tests::surface()));
    })
}

/// An export that goes unanswered past its budget stops counting as live, and
/// a late answer puts the samples back. Driven a tick at a time, so the
/// budget boundary is exact and nothing waits on the wall clock.
#[gpui::test]
fn an_unanswered_export_goes_stale_and_a_late_answer_is_live_again(cx: &mut gpui::TestAppContext) {
    let (send, requests) = mpsc::sync_channel(1);
    let (results, receive) = mpsc::sync_channel(1);
    let channel = Channel {
        send,
        receive,
        guard: None,
    };
    cx.update(|cx| {
        let mut monitor = Monitor {
            device: Some("fixture".into()),
            ..Monitor::default()
        };
        monitor.publish(crate::rex::tests::spaces::workspace_sample());
        monitor.screens.health = Some(Health::Live);
        monitor.take_surface(crate::rex::tests::surface());
        cx.set_global(monitor);
    });
    let _task = cx.update(|cx| {
        cx.spawn(async move |cx| {
            let mut attempt = 0;
            let _ = channel.pump(Some("fixture"), &mut attempt, cx).await;
        })
    });
    let tick = |cx: &mut gpui::TestAppContext| {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
    };
    // One tick sends the request; each tick after it is unanswered.
    for _ in 0..crate::rex::budget::SCREEN_STALL_TICKS {
        tick(cx);
        assert_eq!(
            cx.update(|cx| cx.global::<Monitor>().screens.health),
            Some(Health::Live),
            "the samples stopped being live before the budget ran out"
        );
    }
    tick(cx);
    assert_eq!(
        cx.update(|cx| cx.global::<Monitor>().screens.health),
        Some(Health::Stale),
        "an export that went unanswered past its budget is not live"
    );
    // The answer arrives late: the samples are live again.
    let requested = requests
        .try_recv()
        .unwrap_or_else(|_| panic!("the pump sent a request"));
    let revision = cx.update(|cx| {
        cx.global::<Monitor>()
            .space()
            .map_or_else(|| panic!("the fixture has a space"), |space| space.revision)
    });
    results
        .send(Ok((
            requested,
            Some(Samples {
                health: Some(Health::Live),
                revision,
                ..Samples::default()
            }),
        )))
        .unwrap_or_else(|_| panic!("the answer did not reach the pump"));
    tick(cx);
    assert_eq!(
        cx.update(|cx| cx.global::<Monitor>().screens.health),
        Some(Health::Live),
        "a late answer is live again"
    );
}
