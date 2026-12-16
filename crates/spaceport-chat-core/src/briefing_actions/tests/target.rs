//! What a detail offers when the conversation it shows is no longer the one
//! the person reviewed, and when it still is.

use super::*;

#[test]
fn another_epoch_of_the_stream_leaves_the_review_behind() {
    let then = Uuid::from_u128(1);
    let now = Uuid::from_u128(2);
    let conversation = transcript(Some("c0ffee"), running(10));
    let actions = Actions::of(
        &reviewed(then, &conversation),
        current(&conversation, now, every_action()),
    );
    assert_eq!(
        actions,
        Actions {
            message: Offer::Stale,
            queue: Offer::Stale,
            steer: Offer::Stale,
            stop: Offer::Stale,
        }
    );
}

#[test]
fn reconnecting_to_the_same_stream_requires_fresh_review() {
    let epoch = Uuid::from_u128(1);
    let chat = transcript(Some("same"), running(10));
    let mut live = current(&chat, epoch, every_action());
    live.generation = ConnectionGeneration::new(2);
    let actions = Actions::of(&reviewed(epoch, &chat), live);
    for offer in [actions.message, actions.steer, actions.queue, actions.stop] {
        assert_eq!(offer, Offer::Stale);
    }
}

#[test]
fn another_session_id_leaves_the_review_behind() {
    let epoch = Uuid::from_u128(1);
    let then = transcript(Some("c0ffee"), running(10));
    let now = transcript(Some("decade"), running(10));
    let actions = Actions::of(
        &reviewed(epoch, &then),
        current(&now, epoch, every_action()),
    );
    assert_eq!(
        actions,
        Actions {
            message: Offer::Stale,
            queue: Offer::Stale,
            steer: Offer::Stale,
            stop: Offer::Stale,
        }
    );
}

#[test]
fn a_turn_and_epoch_cannot_replace_a_missing_session_id() {
    let epoch = Uuid::from_u128(1);
    for id in [None, Some(""), Some("   ")] {
        for turn in [None, running(10)] {
            let nameless = transcript(id, turn);
            let actions = Actions::of(
                &reviewed(epoch, &nameless),
                current(&nameless, epoch, every_action()),
            );
            for offer in [actions.message, actions.steer, actions.queue, actions.stop] {
                assert_eq!(offer, Offer::Stale);
            }
        }
    }
}

#[test]
fn a_renamed_session_is_the_same_conversation() {
    // The id is the session; a title the provider reworded while the detail was
    // open is not another conversation and does not invalidate a review.
    let epoch = Uuid::from_u128(1);
    let then = transcript(Some("c0ffee"), running(10));
    let now = Transcript {
        session: then.session.clone().map(|session| SessionInfo {
            title: Some("renamed".to_owned()),
            ..session
        }),
        ..then.clone()
    };
    let actions = Actions::of(
        &reviewed(epoch, &then),
        current(&now, epoch, every_action()),
    );
    assert_eq!(actions.steer, Offer::Open);
    assert_eq!(actions.queue, Offer::Open);
    assert_eq!(actions.stop, Offer::Open);
}

#[test]
fn a_stale_review_hides_an_action_the_provider_does_not_report() {
    // Nothing on screen is the reviewed conversation, so no action describes
    // what this client would reach, not even one it could not reach anyway.
    let conversation = transcript(Some("c0ffee"), running(10));
    let actions = Actions::of(
        &reviewed(Uuid::from_u128(1), &conversation),
        current(&conversation, Uuid::from_u128(2), Capabilities::default()),
    );
    assert_eq!(
        actions,
        Actions {
            message: Offer::Stale,
            queue: Offer::Stale,
            steer: Offer::Stale,
            stop: Offer::Stale,
        }
    );
}
