// ABOUTME: Proves the answer a person reviewed is the one a write carries, once.
// ABOUTME: Checks the exact answer, the frozen session, and each refusal it names.
//!
//! A reviewed answer is the form's own answer, the review of the draft it was
//! read from, and the session facts read in the same moment. These cases drive
//! [`Card`] and [`Forms`] directly, so what is reviewed is what the drawn form
//! holds, and none of them writes a command.

use super::*;
use crate::chat::question_form::reviewed::{Authority, Held, Refusal, Reviewed};
use crate::chat::question_form::{Card, CardError, Edits, Empty, Forms, Outcome};
use spaceport_chat_core::briefing_delivery::ProviderIdentity;
use spaceport_chat_core::briefing_request::BriefingRequest;
use spaceport_client::session_key::{ConnectionGeneration, Location, SessionKey};
use spaceport_settings::{Config, Theme};

/// The provider process the fixture review was recorded in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Incarnation(u64);

/// The provider conversation the fixture transcript names.
const CONVERSATION: &str = "c0ffee";
/// The connection generation the fixture request was read in.
const GENERATION: u64 = 4;

type Key = SessionKey<&'static str, u32, &'static str>;
type Fixture = Reviewed<&'static str, u32, &'static str, Incarnation>;
type Frozen = Held<&'static str, u32, &'static str, Incarnation>;
type Facts = Authority<&'static str, u32, &'static str, Incarnation>;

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

/// The request the fixture review was made of, read in [`GENERATION`].
fn request() -> BriefingRequest {
    BriefingRequest::new(two_fields(), GENERATION, None).expect("the fixture request fits")
}

/// The session facts of the fixture: the pane `host-1`/`boot-1`/`p1` in
/// [`CONVERSATION`], read in [`GENERATION`], held by [`Incarnation(1)`].
fn facts() -> Facts {
    let place = Location::herdr("host-1", "boot-1", "p1").expect("the fixture pane names a place");
    let key: Key =
        SessionKey::new(place, Some(CONVERSATION)).expect("the fixture key names a conversation");
    Facts {
        generation: ConnectionGeneration::new(GENERATION),
        key,
        provider: ProviderIdentity::new(CONVERSATION, epoch(1), Incarnation(1))
            .expect("the fixture conversation names a provider session"),
        request: request(),
    }
}

/// The reviewed action the form's `index`th draft records for `action`, read in
/// the fixture session.
fn record(
    forms: &Forms,
    index: usize,
    action: Outcome,
    cx: &mut TestAppContext,
) -> Result<Fixture, Refusal> {
    cx.update(|cx| Reviewed::record(draft(forms, index), action, facts(), cx))
}

/// The confirmation the review of the form's `index`th draft clears, panicking
/// when the review no longer names that draft.
fn clear(forms: &Forms, index: usize, reviewed: Fixture) -> Frozen {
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
        *cleared.action(),
        Outcome::Submit,
        "the person pressed Submit"
    );
    assert_eq!(
        cleared.payload(),
        &lint_only(),
        "the answer is the form's own, unmodified"
    );
    assert_eq!(
        cleared.request().question(),
        &two_fields(),
        "the request travels whole, in the words the person read"
    );
}

#[gpui::test]
fn a_recorded_review_keeps_the_session_it_was_read_in(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    draft_mut(&mut forms, 0).toggle(0, 0);
    let reviewed = record(&forms, 0, Outcome::Submit, cx)
        .unwrap_or_else(|refusal| panic!("the ticked field answers the request: {refusal:?}"));

    let cleared = clear(&forms, 0, reviewed);
    assert_eq!(
        cleared.generation(),
        ConnectionGeneration::new(GENERATION),
        "the generation the session and the request were read in"
    );
    assert_eq!(
        cleared.key(),
        &facts().key,
        "the session the person was reading"
    );
    assert_eq!(
        cleared.incarnation(),
        &facts().provider,
        "the provider session, stream epoch and process they were reading"
    );
    assert_eq!(
        cleared.request(),
        &request(),
        "the source's request with the deadline it carried"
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
fn session_facts_naming_another_request_record_nothing(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    draft_mut(&mut forms, 0).toggle(0, 0);

    // The caller read another question under the same id, so a review resting
    // on those facts would answer a request this person never saw.
    let mut reworded = facts();
    reworded.request = BriefingRequest::new(
        Question {
            message: "Pick the checks again.".into(),
            ..two_fields()
        },
        GENERATION,
        None,
    )
    .expect("the reworded request fits");
    assert_eq!(
        cx.update(|cx| Reviewed::record(draft(&forms, 0), Outcome::Submit, reworded, cx))
            .err(),
        Some(Refusal::Request),
        "the reviewed request is the draft's own, or there is no review"
    );
}

#[gpui::test]
fn session_facts_from_another_connection_record_nothing(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    sync(&mut forms, &[two_fields()], Some(epoch(1)), cx);
    draft_mut(&mut forms, 0).toggle(0, 0);

    // The request was read before the link started again, so the session and
    // the request are two readings and neither of them is this review's.
    let mut restarted = facts();
    restarted.generation = ConnectionGeneration::new(GENERATION + 1);
    assert_eq!(
        cx.update(|cx| Reviewed::record(draft(&forms, 0), Outcome::Submit, restarted, cx))
            .err(),
        Some(Refusal::Generation),
        "one review stands in one reading of one connection"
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
        assert_eq!(*cleared.action(), action, "the action the person took");
        assert_eq!(
            cleared.payload(),
            &answer,
            "the wire value of the action, and none of the draft"
        );
        assert_eq!(
            cleared.request().question(),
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
