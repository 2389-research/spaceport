//! What a detail offers while a turn runs, while nothing does, and after the
//! turn the person reviewed has been replaced by another.

use super::*;

#[test]
fn a_running_turn_offers_direction_a_queue_and_a_stop() {
    let actions = offers(&transcript(Some("c0ffee"), running(10)), every_action());
    assert_eq!(
        actions,
        Actions {
            message: Offer::TurnRunning,
            queue: Offer::Open,
            steer: Offer::Open,
            stop: Offer::Open,
        }
    );
}

#[test]
fn an_idle_session_offers_a_message_and_no_turn_to_act_on() {
    let actions = offers(&transcript(Some("c0ffee"), None), every_action());
    assert_eq!(
        actions,
        Actions {
            message: Offer::Open,
            queue: Offer::NoTurn,
            steer: Offer::NoTurn,
            stop: Offer::NoTurn,
        }
    );
}

#[test]
fn another_turn_running_never_carries_the_reviewed_action_to_it() {
    let epoch = Uuid::from_u128(1);
    let then = transcript(Some("c0ffee"), running(10));
    let now = transcript(Some("c0ffee"), running(20));
    let actions = Actions::of(
        &reviewed(epoch, &then),
        current(&now, epoch, every_action()),
    );
    assert_eq!(
        actions,
        Actions {
            message: Offer::TurnRunning,
            queue: Offer::Changed,
            steer: Offer::Changed,
            stop: Offer::Changed,
        }
    );
}

#[test]
fn a_turn_that_ended_leaves_the_reviewed_action_with_nothing_to_act_on() {
    let epoch = Uuid::from_u128(1);
    let then = transcript(Some("c0ffee"), running(10));
    let now = transcript(Some("c0ffee"), None);
    let actions = Actions::of(
        &reviewed(epoch, &then),
        current(&now, epoch, every_action()),
    );
    assert_eq!(
        actions,
        Actions {
            message: Offer::Open,
            queue: Offer::NoTurn,
            steer: Offer::NoTurn,
            stop: Offer::NoTurn,
        }
    );
}

#[test]
fn the_running_turn_decides_rather_than_the_status_beside_it() {
    // A reported status is not a capability and not a turn: a session whose
    // status says idle can still name the turn it runs, and an observed one can
    // say working with no turn this client could act on.
    let settled_but_running = Transcript {
        status: Status::Idle,
        ..transcript(Some("c0ffee"), running(10))
    };
    let working_but_idle = Transcript {
        status: Status::Working,
        ..transcript(Some("c0ffee"), None)
    };
    assert_eq!(
        offers(&settled_but_running, every_action()).steer,
        Offer::Open
    );
    assert_eq!(
        offers(&working_but_idle, every_action()).steer,
        Offer::NoTurn
    );
}
