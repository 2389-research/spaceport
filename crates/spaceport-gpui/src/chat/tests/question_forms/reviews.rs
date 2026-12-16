// ABOUTME: Proves a draft's review names the one draft a person read.
// ABOUTME: Checks the card itself, the request whole, the known epoch and the
// ABOUTME: count, so an edit, a replacement and a new draft leave it stale.
//!
//! A review is the token a write checks before it carries what the person read.
//! These cases drive [`Card`] and [`Forms`] directly, so each one holds the
//! draft it reads instead of guessing from the drawn form, and none of them
//! sends a command.

use super::*;
use crate::chat::question_form::{Card, Edits, Forms, Review};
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

/// The review the form's `index`th draft issues, panicking when that draft
/// cannot be reviewed.
fn review(forms: &Forms, index: usize) -> Review {
    draft(forms, index)
        .review()
        .unwrap_or_else(|| panic!("draft {index} issues no review"))
}

#[gpui::test]
fn a_review_names_the_draft_a_person_read(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let read = review(&forms, 0);
    assert!(
        read.names(draft(&forms, 0)),
        "an untouched draft honours its own review"
    );

    // The same request read again in the same epoch is the draft in hand, so
    // the review a person left still names it.
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    assert!(
        read.names(draft(&forms, 0)),
        "a reconcile keeps the draft and its review"
    );
}

#[gpui::test]
fn a_review_names_one_draft_and_not_another_asking_the_same(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    let mut second = two_fields();
    second.id = QuestionId(2);
    sync(&mut forms, &[two_fields(), second], Some(epoch(1)), cx);

    let first = review(&forms, 0);
    assert!(
        first.names(draft(&forms, 0)),
        "the review names the draft that issued it"
    );
    assert!(
        !first.names(draft(&forms, 1)),
        "a second request asking the same words in the same epoch is another draft"
    );
    assert!(
        !review(&forms, 1).names(draft(&forms, 0)),
        "and neither review names the other's draft"
    );
}

#[gpui::test]
fn an_edit_and_its_undo_leave_the_review_stale(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let read = review(&forms, 0);
    assert_eq!(
        draft(&forms, 0).edit_revision(),
        Some(0),
        "the review read a draft no edit had touched"
    );

    // A tick and the undo of it: the draft holds what the review read, and the
    // count the review would name is not the count the draft has.
    draft_mut(&mut forms, 0).toggle(0, 0);
    draft_mut(&mut forms, 0).toggle(0, 0);
    let card = draft(&forms, 0);
    assert!(!card.checked(0, 0), "the draft is back where it was read");
    assert_eq!(
        card.edit_revision(),
        Some(2),
        "the tick and its undo are two edits, not none"
    );
    assert!(
        !read.names(card),
        "the review cannot honour a draft edited since it was read"
    );
}

#[gpui::test]
fn a_replacement_is_stale_at_the_count_the_review_read(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let read = review(&forms, 0);

    // The source re-asks under the same id with other words: another draft,
    // whose count the review's own count happens to equal.
    let mut reworded = two_fields();
    reworded.message = "Pick the checks only.".into();
    sync(
        &mut forms,
        std::slice::from_ref(&reworded),
        Some(epoch(1)),
        cx,
    );
    let replacement = draft(&forms, 0);
    assert_eq!(
        replacement.question(),
        &reworded,
        "the source replaced the request"
    );
    assert_eq!(
        replacement.edit_revision(),
        Some(0),
        "the replacement counts from zero, as the reviewed draft did"
    );
    assert!(
        !read.names(replacement),
        "the review names the words it read, not these"
    );
}

#[gpui::test]
fn a_draft_started_again_is_not_the_one_the_review_read(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let read = review(&forms, 0);
    assert!(
        forms.resolve(QuestionId(1)),
        "the program resolved the request the review read"
    );

    // The same request whole, in the same epoch, nothing edited and nothing
    // replaced: only the draft itself is another.
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let again = draft(&forms, 0);
    assert_eq!(again.question(), &two_fields(), "the words are the same");
    assert_eq!(
        again.edit_revision(),
        Some(0),
        "and so is the count the review read"
    );
    assert!(
        !read.names(again),
        "a request asked again starts a draft no earlier review names"
    );
}

#[gpui::test]
fn a_draft_in_an_unknown_epoch_issues_no_review(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], None, cx);
    assert!(
        draft(&forms, 0).review().is_none(),
        "with no epoch named, no review could say which request it read"
    );
}

#[gpui::test]
fn a_known_draft_keeps_its_review_when_the_connection_is_lost(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let read = review(&forms, 0);

    // While the connection is lost the epoch is unknown, which cannot replace
    // the draft a person read: its own epoch is the one the review named.
    sync(&mut forms, &[two_fields()], None, cx);
    assert!(
        read.names(draft(&forms, 0)),
        "a lost connection keeps the draft and its review"
    );
}

#[gpui::test]
fn a_spent_count_issues_no_review(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    let card = draft_mut(&mut forms, 0);
    card.count_edits(Edits::Counted(u64::MAX));
    card.toggle(0, 0);

    let card = draft(&forms, 0);
    assert_eq!(
        card.edit_revision(),
        None,
        "an edit past the last count names no revision"
    );
    assert!(
        card.review().is_none(),
        "no revision names the draft, so no review can either"
    );
}
