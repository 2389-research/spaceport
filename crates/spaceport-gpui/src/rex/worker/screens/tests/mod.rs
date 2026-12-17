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
