// ABOUTME: Hold the screen samples to the stall budget when exports stop being answered.
// ABOUTME: A late answer is live again; unanswered work is not lost to a target change.
use super::*;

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
        changed: Arc::new(AtomicBool::new(false)),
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
        monitor.register(cx);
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
            cx.update(|cx| Monitor::current(cx).screens.health),
            Some(Health::Live),
            "the samples stopped being live before the budget ran out"
        );
    }
    tick(cx);
    assert_eq!(
        cx.update(|cx| Monitor::current(cx).screens.health),
        Some(Health::Stale),
        "an export that went unanswered past its budget is not live"
    );
    // The answer arrives late: the samples are live again.
    let requested = requests
        .try_recv()
        .unwrap_or_else(|_| panic!("the pump sent a request"));
    results
        .send(Ok((
            requested,
            Some(Answer {
                screens: Some(Samples {
                    health: Some(Health::Live),
                    ..Samples::default()
                }),
                resume: None,
            }),
        )))
        .unwrap_or_else(|_| panic!("the answer did not reach the pump"));
    tick(cx);
    assert_eq!(
        cx.update(|cx| Monitor::current(cx).screens.health),
        Some(Health::Live),
        "a late answer is live again"
    );
}

/// A target change clears the pending request, and a full request queue keeps
/// the next one from being sent — but the worker still owes the first answer,
/// so the stall budget keeps counting until the channel answers.
#[gpui::test]
fn an_outstanding_export_counts_toward_the_budget_across_a_target_change(
    cx: &mut gpui::TestAppContext,
) {
    let (send, _requests) = mpsc::sync_channel(1);
    let (_results, receive) = mpsc::sync_channel(1);
    let channel = Channel {
        send,
        receive,
        changed: Arc::new(AtomicBool::new(false)),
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
        monitor.register(cx);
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
    // One tick sends the request for the selected pane; nothing receives it,
    // so the request queue stays full.
    tick(cx);
    cx.update(|cx| {
        assert!(
            Monitor::current_mut(cx)
                .select(&("s".into(), "b".into()), crate::rex::tests::surface()),
            "the fixture has another tab to switch to"
        );
    });
    for _ in 1..crate::rex::budget::SCREEN_STALL_TICKS {
        tick(cx);
        assert_eq!(
            cx.update(|cx| Monitor::current(cx).screens.health),
            Some(Health::Live),
            "the samples stopped being live before the budget ran out"
        );
    }
    tick(cx);
    assert_eq!(
        cx.update(|cx| Monitor::current(cx).screens.health),
        Some(Health::Stale),
        "a target change must not stop the stall count while work is outstanding"
    );
}

/// Rex naming a terminal's resume record changing asks for a fresh batch on
/// the next turn, without waiting for a target to move.
#[gpui::test]
fn a_named_resume_change_asks_for_a_fresh_batch(cx: &mut gpui::TestAppContext) {
    let (send, requests) = mpsc::sync_channel(1);
    let (_results, receive) = mpsc::sync_channel(1);
    let changed = Arc::new(AtomicBool::new(false));
    let channel = Channel {
        send,
        receive,
        changed: Arc::clone(&changed),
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
        monitor.register(cx);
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
    tick(cx);
    let first = requests
        .try_recv()
        .unwrap_or_else(|_| panic!("the pump sent a request"));
    assert!(
        first.resume.is_some(),
        "the batch reads the workspace's records"
    );
    // Nothing about the selection moved: only the event says the answer the
    // window holds is stale.
    changed.store(true, Ordering::Release);
    tick(cx);
    assert!(
        requests.try_recv().is_ok(),
        "the batch the window holds was asked for again"
    );
    // The flag is spent: an idle turn asks for nothing more.
    tick(cx);
    assert!(requests.try_recv().is_err());
}

/// A batch that only read resume records holds no frame, so an unanswered one
/// never makes the pane samples stale.
#[gpui::test]
fn an_unanswered_resume_read_never_makes_the_frames_stale(cx: &mut gpui::TestAppContext) {
    let (send, requests) = mpsc::sync_channel(1);
    let (_results, receive) = mpsc::sync_channel(1);
    let channel = Channel {
        send,
        receive,
        changed: Arc::new(AtomicBool::new(false)),
        guard: None,
    };
    cx.update(|cx| {
        let mut monitor = Monitor {
            device: Some("fixture".into()),
            ..Monitor::default()
        };
        let mut observation = crate::rex::tests::spaces::workspace_sample();
        // Nothing the window draws can be sampled, so only the resume read is
        // asked for.
        for space in &mut observation.spaces {
            for tab in &mut space.tabs {
                for pane in &mut tab.panes {
                    pane.supported = false;
                }
            }
        }
        monitor.publish(observation);
        monitor.screens.health = Some(Health::Live);
        monitor.take_surface(crate::rex::tests::surface());
        monitor.register(cx);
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
    tick(cx);
    let asked = requests
        .try_recv()
        .unwrap_or_else(|_| panic!("the pump sent a request"));
    assert!(asked.screens.is_none(), "no frame was asked for");
    assert!(asked.resume.is_some(), "the workspace's records were");
    // It goes unanswered past the stall budget.
    for _ in 0..=crate::rex::budget::SCREEN_STALL_TICKS {
        tick(cx);
    }
    assert_eq!(
        cx.update(|cx| Monitor::current(cx).screens.health),
        Some(Health::Live),
        "a resume read that went unanswered is not a frame gone stale"
    );
}
