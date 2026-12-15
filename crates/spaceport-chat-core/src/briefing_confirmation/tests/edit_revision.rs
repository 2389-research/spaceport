//! The draft's revision: the edit no comparison of what remains can see, and
//! the fresh review the person makes once they have seen it.

use super::*;

/// The fixture revision advanced once, as the caller does when an edit it
/// accepted changed the draft — an edit the person then undid.
fn revised() -> u64 {
    REVISION + 1
}

#[test]
fn the_confirmation_names_the_revision_of_the_draft_it_was_made_at() {
    assert_eq!(confirmation().edit_revision(), REVISION);
}

/// The draft was edited and put back before the check: the payload, the action
/// and the request all agree with the review again, and only the revision says
/// the words went somewhere else in between.
#[test]
fn an_edit_undone_before_the_check_ends_the_confirmation() {
    let held = confirmation();
    let live = Live {
        edit_revision: revised(),
        ..Live::agreeing()
    };
    assert_eq!(&live.payload, held.payload());
    assert_eq!(check(held, &live, 10), Err(Refusal::Edited));
}

/// The source carried another request and the caller replaced the draft for it;
/// the source carries the reviewed request again, and only the advanced
/// revision says the review was left behind.
#[test]
fn a_request_replaced_and_put_back_ends_the_confirmation() {
    let live = Live {
        edit_revision: revised(),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Edited));
}

#[test]
fn an_edited_request_is_named_as_the_edit_it_is() {
    let live = Live {
        edit_revision: revised(),
        request: Some(request_rewritten()),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Edited));
}

#[test]
fn an_edited_action_is_named_as_the_edit_it_is() {
    let live = Live {
        action: Step::Message,
        edit_revision: revised(),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Edited));
}

#[test]
fn a_review_made_again_after_the_edit_is_cleared() {
    let live = Live {
        edit_revision: revised(),
        ..Live::agreeing()
    };
    assert_eq!(
        check(confirm_at(request(), revised()), &live, 10),
        Ok(Confirmed {
            action: Step::Steer,
            payload: "go on".to_owned(),
            request: QuestionId(7),
        })
    );
}

#[test]
fn a_withdrawn_request_is_named_before_the_draft_moved() {
    let live = Live {
        edit_revision: revised(),
        request: None,
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Withdrawn));
}

#[test]
fn an_expired_request_is_named_before_the_draft_moved() {
    let live = Live {
        edit_revision: revised(),
        ..Live::holding(request_expiring(1_000))
    };
    assert_eq!(
        check(confirm(request_expiring(1_000)), &live, 1_000),
        Err(Refusal::Expired {
            expires_at_ms: 1_000,
        })
    );
}
