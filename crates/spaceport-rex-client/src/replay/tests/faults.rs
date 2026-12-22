// ABOUTME: Break one committed capture at a named checkpoint, one fault at a time.
// ABOUTME: Assert the epoch ends, the request is never resent and teardown stays bounded.

use super::*;

fn reset(error: &crate::Error) -> bool {
    matches!(
        error,
        crate::Error::Control(crate::control::Error::Socket(_))
    )
}

/// The epoch ended on the pending request's own deadline, on the capture's
/// clock, with no answer to the request it was waiting on.
fn deadline(error: &crate::Error) -> bool {
    matches!(error, crate::Error::Disconnected)
}

#[::std::prelude::v1::test]
fn a_write_lost_before_it_is_sent_is_never_retried() -> crate::Result<()> {
    let fixture = capture("one-session");
    let report = replay(&fixture, &Plan::at("view", Fault::LossBeforeWrite))?;
    assert!(report.refused);
    // The hello and the four requests before the view went out; the view never did.
    assert_eq!(report.writes, 5);
    assert!(report.published.is_empty());
    assert!(reset(ended(&report)), "{:?}", report.outcome);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_write_lost_after_it_is_sent_fences_the_request() -> crate::Result<()> {
    let fixture = capture("one-session");
    let report = replay(&fixture, &Plan::at("view", Fault::LossAfterWrite))?;
    // The view request matched the capture: the reply was lost, not the write.
    assert_eq!(report.writes, 6);
    assert!(!report.refused);
    assert!(report.published.is_empty());
    assert!(deadline(ended(&report)), "{:?}", report.outcome);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_reordered_reply_is_refused_by_request_correlation() -> crate::Result<()> {
    let fixture = capture("one-session");
    let report = replay(&fixture, &Plan::at("status-reply", Fault::Reorder))?;
    assert_eq!(report.writes, 2);
    assert_eq!(report.handshakes, 1);
    assert!(
        matches!(
            ended(&report),
            crate::Error::Control(crate::control::Error::Correlation)
        ),
        "{:?}",
        report.outcome
    );
    Ok(())
}

#[::std::prelude::v1::test]
fn a_truncated_frame_ends_the_stream_mid_message() -> crate::Result<()> {
    let fixture = capture("epoch-empty");
    let report = replay(&fixture, &Plan::at("welcome", Fault::Truncate { bytes: 8 }))?;
    // Only the hello crossed the stream before the frame broke.
    assert_eq!(report.writes, 1);
    assert!(report.published.is_empty());
    assert!(reset(ended(&report)), "{:?}", report.outcome);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_half_open_stream_leaves_the_client_waiting_on_nothing() -> crate::Result<()> {
    let fixture = capture("epoch-empty");
    let report = replay(&fixture, &Plan::at("status-reply", Fault::HalfOpen))?;
    assert_eq!(report.writes, 2);
    assert_eq!(report.receipts, 0);
    // The stream stayed open and silent: the pending request ended on its own
    // deadline, on the capture's clock, and nothing was published.
    assert!(deadline(ended(&report)), "{:?}", report.outcome);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_late_receipt_is_still_unread_when_the_epoch_ends() -> crate::Result<()> {
    let fixture = capture("epoch-empty");
    let report = replay(&fixture, &Plan::at("status-reply", Fault::LateReceipt))?;
    assert_eq!(report.writes, 2);
    // The capture still holds the receipt the client stopped waiting for.
    assert_eq!(report.receipts, 1);
    assert!(report.published.is_empty());
    assert!(deadline(ended(&report)), "{:?}", report.outcome);
    Ok(())
}

#[::std::prelude::v1::test]
fn a_server_restart_ends_the_epoch_without_a_reconnect() -> crate::Result<()> {
    let fixture = capture("one-session");
    let report = replay(&fixture, &Plan::at("whoami-reply", Fault::Restart))?;
    // The hello and the three identity requests went out before the stream ended.
    assert_eq!(report.writes, 4);
    // One handshake and no second one: the client neither reconnects nor replays.
    assert_eq!(report.handshakes, 1);
    assert!(report.published.is_empty());
    assert!(reset(ended(&report)), "{:?}", report.outcome);
    Ok(())
}
