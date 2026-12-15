//! What a detail offers when its provider reports only some of the actions,
//! and that each answer is read on its own.

use super::*;

#[test]
fn a_provider_that_reports_nothing_is_offered_nothing() {
    let expected = Actions {
        message: Offer::Unsupported,
        queue: Offer::Unsupported,
        steer: Offer::Unsupported,
        stop: Offer::Unsupported,
    };
    for turn in [None, running(10)] {
        assert_eq!(
            offers(&transcript(Some("c0ffee"), turn), Capabilities::default()),
            expected,
            "{turn:?}"
        );
    }
}

#[test]
fn a_read_only_attachment_never_offers_a_provider_action() {
    for turn in [None, running(10)] {
        let mut view = transcript(Some("c0ffee"), turn);
        view.read_only = true;
        assert_eq!(
            offers(&view, every_action()),
            offers(&view, Capabilities::default())
        );
        let stale = Actions::of(
            &reviewed(Uuid::from_u128(1), &view),
            current(&view, Uuid::from_u128(2), every_action()),
        );
        assert_eq!(
            [stale.message, stale.queue, stale.steer, stale.stop],
            [Offer::Stale; 4]
        );
    }
}

#[test]
fn an_unreported_action_is_unsupported_beside_one_the_provider_reports() {
    let reports_a_queue = Capabilities {
        message: true,
        queue: true,
        ..Capabilities::default()
    };
    let actions = offers(&transcript(Some("c0ffee"), running(10)), reports_a_queue);
    assert_eq!(
        actions,
        Actions {
            message: Offer::TurnRunning,
            queue: Offer::Open,
            steer: Offer::Unsupported,
            stop: Offer::Unsupported,
        }
    );
}

#[test]
fn an_action_the_provider_never_reports_is_unsupported_rather_than_unreachable() {
    // The provider's own report is asked before the turn is, so a stop it does
    // not have is never described as a turn this session cannot reach, and the
    // message it does have is still offered.
    let idle = transcript(Some("c0ffee"), None);
    let without_stop = Capabilities {
        message: true,
        ..Capabilities::default()
    };
    assert_eq!(offers(&idle, without_stop).stop, Offer::Unsupported);
    assert_eq!(offers(&idle, without_stop).message, Offer::Open);
}
