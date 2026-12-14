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
