// ABOUTME: Proves the answer a person reviewed is the one a write carries, once.
// ABOUTME: Checks the exact answer, the action, and the draft each refusal names.
//!
//! A reviewed answer is the form's own answer and the review of the draft it was
//! read from. These cases drive [`Card`] and [`Forms`] directly, so what is
//! reviewed is what the drawn form holds, and none of them writes a command.

use super::*;
use crate::chat::question_form::reviewed::{Cleared, Refusal, Reviewed};
use crate::chat::question_form::{Card, CardError, Edits, Empty, Forms, Outcome};
use spaceport_settings::{Config, Theme};

/// Syncs `questions` into `forms` in `epoch`, as the chat does for the pending
/// requests a snapshot lists.
fn sync(
    forms: &mut Forms,
    questions: &[Question],
    epoch: Option<uuid::Uuid>,
    cx: &mut TestAppContext,
) {
    let font = Config::default().ui;
    let theme = Theme::default();
    cx.update(|cx| forms.sync(questions, epoch, &font, &theme, cx));
}

/// The form's `index`th draft, panicking when it holds fewer.
fn draft(forms: &Forms, index: usize) -> &Card {
    forms
        .card(index)
        .unwrap_or_else(|| panic!("the form holds no draft {index}"))
}

/// The form's `index`th draft, for an edit.
fn draft_mut(forms: &mut Forms, index: usize) -> &mut Card {
    forms
        .card_mut(index)
        .unwrap_or_else(|| panic!("the form holds no draft {index}"))
}

/// The reviewed action the form's `index`th draft records for `action`.
fn record(
    forms: &Forms,
    index: usize,
    action: Outcome,
    cx: &mut TestAppContext,
) -> Result<Reviewed, Refusal> {
    cx.update(|cx| Reviewed::record(draft(forms, index), action, cx))
}

/// The action, answer and request the review of the form's `index`th draft
/// clears, panicking when the review no longer names that draft.
fn clear(forms: &Forms, index: usize, reviewed: Reviewed) -> Cleared {
    reviewed
        .clear(draft(forms, index))
        .unwrap_or_else(|refusal| panic!("draft {index} clears nothing: {refusal:?}"))
}

/// The answer of the one field `two_fields` requires, ticked with its first
/// choice.
fn lint_only() -> Answer {
    Answer::Submit {
        answers: vec![FieldAnswer {
            field: "checks".into(),
            value: QuestionValue::Choices {
                ids: vec!["lint".into()],
            },
        }],
    }
}

#[gpui::test]
fn a_reviewed_submit_carries_the_answer_the_form_validated(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    draft_mut(&mut forms, 0).toggle(0, 0);
    let reviewed = record(&forms, 0, Outcome::Submit, cx)
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"));

    let cleared = clear(&forms, 0, reviewed);
    assert_eq!(
        cleared.action(),
        Outcome::Submit,
        "the person pressed Submit"
    );
    assert_eq!(
        cleared.answer(),
        &lint_only(),
        "the answer is the form's own, unmodified"
    );
    assert_eq!(
        cleared.question(),
        &two_fields(),
        "the request travels whole, in the words the person read"
    );
}

#[gpui::test]
fn a_submit_the_model_refuses_records_nothing(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);

    // The required field holds no choice, so the shared model refuses the
    // submission: nothing is reviewed, and the form is the one that says why.
    assert_eq!(
        record(&forms, 0, Outcome::Submit, cx).err(),
        Some(Refusal::Answer(CardError::Required {
            empty: Empty::Choices,
            field: "checks".into(),
        })),
        "a refused answer is not a reviewed one"
    );
    assert!(
        draft(&forms, 0).review().is_some(),
        "the draft could still be reviewed, once it is answered"
    );
}

#[gpui::test]
fn a_declined_or_cancelled_form_carries_no_field_of_the_draft(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    // The required field is never answered, and neither action reads it.
    for (action, answer) in [
        (Outcome::Decline, Answer::Decline),
        (Outcome::Cancel, Answer::Cancel),
    ] {
        let reviewed = record(&forms, 0, action, cx)
            .unwrap_or_else(|refusal| panic!("{action:?} carries no field: {refusal:?}"));
        let cleared = clear(&forms, 0, reviewed);
        assert_eq!(cleared.action(), action, "the action the person took");
        assert_eq!(
            cleared.answer(),
            &answer,
            "the wire value of the action, and none of the draft"
        );
        assert_eq!(
            cleared.question(),
            &two_fields(),
            "of the request they read"
        );
    }
}

#[gpui::test]
fn an_edit_after_the_review_clears_nothing(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    draft_mut(&mut forms, 0).toggle(0, 0);
    let reviewed = record(&forms, 0, Outcome::Submit, cx)
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"));

    // Another tick is an edit the review did not see, even though the answer
    // reviewed is still one the request would take.
    draft_mut(&mut forms, 0).toggle(0, 1);
    assert_eq!(
        reviewed.clear(draft(&forms, 0)).err(),
        Some(Refusal::Stale),
        "a draft edited since the review is not the one the person read"
    );
    // The draft in hand is still reviewable, so the person acts again.
    assert!(
        record(&forms, 0, Outcome::Submit, cx).is_ok(),
        "the review ended, not the form"
    );
}

#[gpui::test]
fn a_replaced_request_clears_nothing(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let reviewed = record(&forms, 0, Outcome::Decline, cx)
        .unwrap_or_else(|refusal| panic!("a decline carries no field: {refusal:?}"));

    // The source re-asks under the same id with other words, so the draft in
    // hand asks a request the person never reviewed.
    let mut reworded = two_fields();
    reworded.message = "Pick the checks only.".into();
    sync(
        &mut forms,
        std::slice::from_ref(&reworded),
        Some(epoch(1)),
        cx,
    );
    assert_eq!(
        reviewed.clear(draft(&forms, 0)).err(),
        Some(Refusal::Stale),
        "another question under the same id is not the one reviewed"
    );
}

#[gpui::test]
fn a_draft_started_again_clears_nothing(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let reviewed = record(&forms, 0, Outcome::Cancel, cx)
        .unwrap_or_else(|refusal| panic!("a cancel carries no field: {refusal:?}"));

    // The program resolved the request and asked it again, whole and in the
    // same epoch: the words are the same and the draft is another.
    assert!(
        forms.resolve(QuestionId(1)),
        "the program resolved the request the review read"
    );
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    assert_eq!(
        reviewed.clear(draft(&forms, 0)).err(),
        Some(Refusal::Stale),
        "a draft started again is not the one the person read"
    );
}

#[gpui::test]
fn a_draft_in_an_unknown_epoch_records_nothing(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], None, cx);
    draft_mut(&mut forms, 0).toggle(0, 0);

    // The answer is whole; what is missing is the epoch a review would name, so
    // no review of this draft could say which request it read.
    assert_eq!(
        record(&forms, 0, Outcome::Submit, cx).err(),
        Some(Refusal::Unreviewed),
        "with no epoch named, no reviewed answer is held"
    );
}

#[gpui::test]
fn a_spent_count_records_nothing(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let card = draft_mut(&mut forms, 0);
    card.count_edits(Edits::Counted(u64::MAX));
    card.toggle(0, 0);

    // No revision names the draft any more, so no review can either, and the
    // form a person is still filling in is the only answer left.
    assert_eq!(
        record(&forms, 0, Outcome::Submit, cx).err(),
        Some(Refusal::Unreviewed),
        "a draft past its last revision holds no reviewed answer"
    );
}

#[gpui::test]
fn a_form_left_for_later_keeps_its_draft_and_its_review(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    draft_mut(&mut forms, 0).toggle(0, 0);

    // Later is the fourth answer a person gives and the only one that is not an
    // action: nothing is recorded, so the draft is not marked sending, says no
    // reason, and is still the one its own review names. They may take any of
    // the three actions after the trip to the terminal.
    let card = draft(&forms, 0);
    assert!(!card.sending(), "leaving the form sends nothing");
    assert!(card.error().is_none(), "and refuses nothing");
    assert!(
        card.review().is_some_and(|read| read.names(card)),
        "leaving the form spends no review"
    );
    assert!(
        record(&forms, 0, Outcome::Submit, cx).is_ok(),
        "the person answers the form they left"
    );
}
