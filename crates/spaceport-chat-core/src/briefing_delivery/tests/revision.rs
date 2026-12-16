//! The draft revision: the edit an undo puts back, and the review that sees it.

use super::*;
use crate::briefing_confirmation::Refusal as ConfirmationRefusal;

/// The fixture revision advanced once, as the caller does when an edit it
/// accepted changed the draft — an edit the person then undid.
fn revised() -> u64 {
    REVISION + 1
}

#[test]
fn the_confirmation_names_the_revision_of_the_draft_it_was_made_at() {
    assert_eq!(held(request(), answered()).edit_revision(), REVISION);
}

#[test]
fn an_edit_undone_before_the_write_ends_the_review() {
    let request = request();
    let answer = answered();
    let key = session_key();
    let mut session = chat(survey());
    let mut live = target(&key, Some(&request), &answer);
    live.edit_revision = revised();
    let refused = Answers::default()
        .answer(
            &mut session,
            held(request.clone(), answer.clone()),
            live,
            10,
        )
        .unwrap_err();
    assert!(
        matches!(refused, Refusal::Confirmation(ConfirmationRefusal::Edited)),
        "the words went somewhere else in between, whatever the payload holds now"
    );
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_review_made_again_after_the_edit_is_cleared() {
    let request = request();
    let answer = answered();
    let key = session_key();
    let mut session = chat(survey());
    let mut live = target(&key, Some(&request), &answer);
    live.edit_revision = revised();
    let message = Answers::default()
        .answer(
            &mut session,
            held_in(
                reviewed_identity(),
                revised(),
                request.clone(),
                answer.clone(),
            ),
            live,
            10,
        )
        .expect("the person reviewed the draft and the request they now hold");
    let ClientMessage::Command { command, .. } = message else {
        panic!("an answer is a command");
    };
    assert_eq!(
        command,
        Command::AnswerQuestion {
            answer,
            question: QuestionId(7),
        }
    );
    assert_eq!(session.resend().len(), 1, "the answer is written once");
}
