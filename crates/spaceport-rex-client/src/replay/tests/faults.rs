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

/// Every checkpoint a committed capture names, against every fault the draw list
/// holds: the capture carries the pair, or refuses it by the fault's own name.
/// Nothing is skipped in silence, so a capture that loses a capability fails here.
#[::std::prelude::v1::test]
fn every_committed_capture_carries_only_the_checkpoint_pairs_it_holds() -> crate::Result<()> {
    for fixture in corpus() {
        for name in fixture.checkpoints() {
            let Some(frame) = fixture.checkpoint(name) else {
                panic!("{} lists {name} without a frame", fixture.name);
            };
            let direction = fixture.frames[frame].direction;
            for fault in Fault::ALL {
                let plan = Plan::at(name, fault);
                let pair = format!("{} at {name} with {}", fixture.name, fault.name());
                match plan.injection(&fixture) {
                    // The capture carries this pair: it fires on the checkpoint's own
                    // frame, on the fault's own side, and replays with no write the
                    // capture does not hold.
                    Ok(Some(injection)) => {
                        assert_eq!(injection.fault, fault, "{pair}");
                        assert_eq!(injection.frame, frame, "{pair}");
                        assert_eq!(direction, fault.direction(), "{pair}");
                        let report = replay(&fixture, &plan)?;
                        assert_eq!(report.plan, plan, "{pair}");
                        assert_eq!(report.handshakes, 1, "{pair}");
                        assert!(
                            !matches!(report.outcome, Outcome::Write(_)),
                            "{pair}: {:?}",
                            report.outcome
                        );
                    }
                    // The capture cannot carry it, so it says so by fault name.
                    Ok(None) => panic!("{pair}: a named plan injected nothing"),
                    // Refused, and refused by the fault this plan named.
                    Err(error) => {
                        let refused = match &error {
                            Error::Fault(refused) | Error::Inapplicable(refused) => *refused,
                            other => panic!("{pair}: refused for another reason: {other}"),
                        };
                        assert_eq!(refused, fault, "{pair}: {error}");
                        // A fault on the wrong side of the exchange is refused for
                        // that reason; a reorder is refused at the end of one.
                        if matches!(error, Error::Inapplicable(_)) {
                            assert_ne!(direction, fault.direction(), "{pair}");
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
