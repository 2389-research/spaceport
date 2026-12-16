//! The deadline a confirmed request carries, and when it clears nothing.

use super::*;

#[test]
fn a_confirmation_of_a_dead_request_is_ended() {
    let live = Live::holding(request_expiring(1_000));
    let expired = Err(Refusal::Expired {
        expires_at_ms: 1_000,
    });
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 1_000),
        expired
    );
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 9_000),
        expired
    );
}

#[test]
fn a_deadline_still_ahead_clears_the_confirmation() {
    let live = Live::holding(request_expiring(1_000));
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 999),
        Ok(Confirmed {
            action: Step::Steer,
            payload: "go on".to_owned(),
            request: QuestionId(7),
        })
    );
}

#[test]
fn a_request_with_no_deadline_never_expires() {
    assert_eq!(
        check(confirmation(), &Live::agreeing(), u64::MAX),
        Ok(Confirmed {
            action: Step::Steer,
            payload: "go on".to_owned(),
            request: QuestionId(7),
        })
    );
}

#[test]
fn an_expired_request_is_named_before_the_payload_changed() {
    let live = Live {
        payload: "go on!".to_owned(),
        ..Live::holding(request_expiring(1_000))
    };
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 9_000),
        Err(Refusal::Expired {
            expires_at_ms: 1_000,
        })
    );
}

#[test]
fn a_request_withdrawn_at_its_deadline_is_expired() {
    let live = Live {
        request: None,
        ..Live::holding(request_expiring(1_000))
    };
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 1_000),
        Err(Refusal::Expired {
            expires_at_ms: 1_000,
        })
    );
}

#[test]
fn a_request_withdrawn_after_its_deadline_is_still_expired() {
    let live = Live {
        request: None,
        ..Live::holding(request_expiring(1_000))
    };
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 9_000),
        Err(Refusal::Expired {
            expires_at_ms: 1_000,
        })
    );
}

#[test]
fn a_request_replaced_at_its_deadline_is_expired() {
    let live = Live {
        request: Some(request_read(QuestionId(8), 4, Some(1_000))),
        ..Live::holding(request_expiring(1_000))
    };
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 1_000),
        Err(Refusal::Expired {
            expires_at_ms: 1_000,
        })
    );
}

/// The request the person read carries the deadline asked, not the one the
/// source rewrote away: an expired review is not revived by a fresh reading.
#[test]
fn a_request_rewritten_at_its_deadline_is_expired() {
    let live = Live {
        request: Some(request_rewritten()),
        ..Live::holding(request_expiring(1_000))
    };
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 1_000),
        Err(Refusal::Expired {
            expires_at_ms: 1_000,
        })
    );
}

#[test]
fn a_withdrawn_request_is_named_while_the_deadline_is_ahead() {
    let live = Live {
        request: None,
        ..Live::holding(request_expiring(1_000))
    };
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 999),
        Err(Refusal::Withdrawn)
    );
}

#[test]
fn a_replaced_request_is_named_while_the_deadline_is_ahead() {
    let live = Live {
        request: Some(request_read(QuestionId(8), 4, Some(1_000))),
        ..Live::holding(request_expiring(1_000))
    };
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 999),
        Err(Refusal::Replaced)
    );
}

#[test]
fn expiry_is_visible_before_the_person_confirms() {
    let held = confirm(request_expiring(1_000));
    assert!(!held.expired(999));
    assert!(held.expired(1_000));
    assert!(!confirmation().expired(u64::MAX));
}
