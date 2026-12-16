// ABOUTME: Draws a held review of an answer and reads back what it says.
// ABOUTME: Proves the request, the reviewed choices and words, the one action,
// ABOUTME: the return to editing, and that drawing it writes nothing.
//!
//! These cases drive a real [`Stage`] holding a review of one real draft, so
//! every panel drawn is the review a person took rather than a reconstruction of
//! it. None of them starts an agent, opens a connection or holds a session to
//! write to: the only frames drawn are the panel and the two controls it offers,
//! and the confirmation is a listener of this fixture rather than a send.

use super::receipts::{answered, draft};
use super::*;
use crate::chat::question_form::reviewed::Authority;
use crate::chat::question_form::stage::Stage;
use crate::chat::question_form::{Forms, Outcome, TextControl};
use crate::i18n::fl;
use gpui::{
    AppContext as _, ClickEvent, Context, Entity, IntoElement, Modifiers, ParentElement as _,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div,
};
use spaceport_chat_core::briefing_delivery::ProviderIdentity;
use spaceport_chat_core::briefing_request::BriefingRequest;
use spaceport_client::session_key::{ConnectionGeneration, Location, SessionKey};

/// The provider process the fixture review was made in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Incarnation(u64);

/// The provider conversation the fixture transcript names.
const CONVERSATION: &str = "c0ffee";
/// The connection generation the fixture request was read in.
const GENERATION: u64 = 4;

type Key = SessionKey<&'static str, u32, &'static str>;
type Fixture = Stage<&'static str, u32, &'static str, Incarnation>;
type Facts = Authority<&'static str, u32, &'static str, Incarnation>;

/// The session facts a review is recorded in: the pane `host-1`/`boot-1`/`p1`
/// in [`CONVERSATION`], read in [`GENERATION`], held by
/// [`Incarnation(9)`](Incarnation), waiting on the fixture request with no
/// deadline.
fn authority() -> Facts {
    let place = Location::herdr("host-1", "boot-1", "p1").expect("the fixture pane names a place");
    let key: Key =
        SessionKey::new(place, Some(CONVERSATION)).expect("the fixture key names a conversation");
    Facts {
        generation: ConnectionGeneration::new(GENERATION),
        key,
        provider: ProviderIdentity::new(CONVERSATION, epoch(1), Incarnation(9))
            .expect("the fixture conversation names a provider session"),
        request: BriefingRequest::new(two_fields(), GENERATION, None)
            .expect("the fixture request fits"),
    }
}

/// A stage holding the answer the form's one draft would send for `action`.
fn reviewed(forms: &Forms, action: Outcome, cx: &mut TestAppContext) -> Fixture {
    let mut stage = Stage::editing();
    cx.update(|cx| {
        stage
            .review(draft(forms, 0), action, authority(), cx)
            .unwrap_or_else(|refusal| panic!("the fixture draft reviews: {refusal:?}"))
    });
    stage
}

/// Types `text` into the draft's `field`, as the field's own input reports it.
fn type_text(forms: &mut Forms, field: usize, text: &str, cx: &mut TestAppContext) {
    let input = match draft(forms, 0).text(field) {
        Some(TextControl::Line(input)) => input.clone(),
        Some(TextControl::Area(_)) | None => {
            panic!("the fixture field {field} is a one-line input")
        }
    };
    cx.update(|cx| input.update(cx, |input, cx| input.set_text_selected(text, cx)));
}

/// A window drawing one held review, and what its own controls were asked to do.
struct Panel {
    /// How many times the panel handed a confirmation to this fixture.
    confirmed: usize,
    /// The review the panel draws.
    stage: Fixture,
    /// The window the panel's own look comes from; this fixture draws the panel
    /// alone.
    window: Entity<SpaceportWindow>,
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let confirm = cx.listener(|panel: &mut Self, _: &ClickEvent, _: &mut Window, cx| {
            panel.confirmed += 1;
            cx.notify();
        });
        let back = cx.listener(|panel: &mut Self, _: &ClickEvent, _: &mut Window, cx| {
            panel.stage.edit();
            cx.notify();
        });
        let window = self.window.read(cx);
        let review = window.render_chat_review(&self.stage, 0, confirm, back);
        div().size_full().children(review)
    }
}

/// A window drawing the review `stage` holds, as the chat's panel will.
fn panel(stage: Fixture, cx: &mut TestAppContext) -> (Entity<Panel>, &mut VisualTestContext) {
    cx.add_window_view(|window, cx| {
        let window = cx.new(|cx| crate::sidebar::layout_tests::fixture_window(window, cx));
        Panel {
            confirmed: 0,
            stage,
            window,
        }
    })
}

/// Draws the fixture's frame, so the controls it carries have bounds.
fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

/// Presses the control `selector` names, as a pointer does.
fn press(selector: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(bounds.center(), Modifiers::default());
}

/// The accessibility tree of the frame this fixture draws, with accessibility
/// on.
fn tree(cx: &mut VisualTestContext) -> String {
    cx.simulate_accessibility_activation();
    draw(cx);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"))
}

/// `text` without Fluent's bidi isolation marks, as the tree and a message
/// match without them: `fl!` wraps every placeable in one.
fn plain(text: &str) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

/// One node of `tree`, from its `accesskit_id` to the next node's.
fn nodes(tree: &str) -> impl Iterator<Item = &str> {
    tree.split("\"accesskit_id\": \"").skip(1)
}

/// The one node a screen reader hears as `label`, so a line said twice is a
/// failure as surely as one never said.
fn announced<'a>(tree: &'a str, label: &str) -> &'a str {
    let label = format!("\"label\": \"{label}\"");
    let found = nodes(tree)
        .filter(|node| node.contains(&label))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{label} is announced {} times", found.len());
    found[0]
}

/// Whether `node` says `description` under its name.
fn describes(node: &str, description: &str) -> bool {
    node.contains(&format!("\"description\": \"{description}\""))
}

/// The actions the tree offers on one node.
fn actions(node: &str) -> Vec<&str> {
    let Some(list) = node
        .split("\"on_action\": [")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
    else {
        return Vec::new();
    };
    list.split('"').skip(1).step_by(2).collect()
}

/// How many nodes of `tree` a person can click.
fn clickable(tree: &str) -> usize {
    nodes(tree)
        .filter(|node| actions(node).contains(&"Click"))
        .count()
}

#[gpui::test]
fn a_reviewed_submit_draws_the_request_and_every_value_it_carries(cx: &mut TestAppContext) {
    let mut forms = answered(cx);
    type_text(&mut forms, 1, "Hold the smoke run.", cx);
    let stage = reviewed(&forms, Outcome::Submit, cx);
    let (_panel, cx) = panel(stage, cx);
    let tree = plain(&tree(cx));

    let review = announced(&tree, &plain(&fl!("chat-question-review-title")));
    assert!(review.contains("\"role\": \"Group\""), "{review}");
    assert!(
        describes(review, &plain(&fl!("chat-question-review-action-submit"))),
        "the panel says what confirming writes: {review}"
    );
    announced(&tree, &plain(&fl!("chat-question-review-not-sent")));
    announced(&tree, &plain(&fl!("chat-question-review-request")));
    announced(&tree, "Pick the checks and add notes.");
    announced(
        &tree,
        &plain(&fl!(
            "chat-question-required",
            field = "Which checks should run?"
        )),
    );
    announced(&tree, "Notes for the reviewer");
    // The value the person confirmed, and only the choices the answer carries.
    announced(&tree, "Lint");
    announced(&tree, "Hold the smoke run.");
    assert!(
        !tree.contains("\"label\": \"Test\""),
        "a choice the answer does not carry is not drawn"
    );

    let confirm = announced(&tree, &plain(&fl!("chat-question-review-confirm-submit")));
    assert!(confirm.contains("\"role\": \"Button\""), "{confirm}");
    assert_eq!(actions(confirm), ["Click"], "{confirm}");
    let back = announced(&tree, &plain(&fl!("chat-question-review-back")));
    assert!(back.contains("\"role\": \"Button\""), "{back}");
    assert_eq!(actions(back), ["Click"], "{back}");
    assert_eq!(
        clickable(&tree),
        2,
        "a review offers its confirmation and a way back, and nothing else"
    );
}

#[gpui::test]
fn a_reviewed_submit_draws_a_field_it_leaves_empty(cx: &mut TestAppContext) {
    // The fixture request asks a required field and an optional one, and the
    // draft answers only the required one.
    let forms = answered(cx);
    let stage = reviewed(&forms, Outcome::Submit, cx);
    let (_panel, cx) = panel(stage, cx);
    let tree = plain(&tree(cx));

    announced(
        &tree,
        &plain(&fl!(
            "chat-question-required",
            field = "Which checks should run?"
        )),
    );
    announced(&tree, "Notes for the reviewer");
    // The one field the answer leaves out is drawn as carrying no answer,
    // beside the value the other field does carry.
    announced(&tree, &plain(&fl!("chat-question-review-empty")));
    announced(&tree, "Lint");
}

#[gpui::test]
fn a_reviewed_decline_names_its_own_action_and_carries_no_field(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let stage = reviewed(&forms, Outcome::Decline, cx);
    let (_panel, cx) = panel(stage, cx);
    let tree = plain(&tree(cx));

    let review = announced(&tree, &plain(&fl!("chat-question-review-title")));
    assert!(
        describes(review, &plain(&fl!("chat-question-review-action-decline"))),
        "the panel says what confirming declines: {review}"
    );
    announced(&tree, &plain(&fl!("chat-question-review-confirm-decline")));
    announced(&tree, &plain(&fl!("chat-question-review-no-fields")));
    // The request is still named: a decline answers that request and no other.
    announced(&tree, &plain(&fl!("chat-question-review-request")));
    announced(&tree, "Pick the checks and add notes.");
    assert!(
        !tree.contains("\"label\": \"Lint\""),
        "a decline carries no field of the request"
    );
    assert!(
        !tree.contains(&format!(
            "\"label\": \"{}\"",
            plain(&fl!("chat-question-review-confirm-submit"))
        )),
        "the confirmation names the action the person took"
    );
    assert_eq!(clickable(&tree), 2);
}

#[gpui::test]
fn a_reviewed_cancel_names_its_own_action_and_carries_no_field(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let stage = reviewed(&forms, Outcome::Cancel, cx);
    let (_panel, cx) = panel(stage, cx);
    let tree = plain(&tree(cx));

    let review = announced(&tree, &plain(&fl!("chat-question-review-title")));
    assert!(
        describes(review, &plain(&fl!("chat-question-review-action-cancel"))),
        "the panel says what confirming cancels: {review}"
    );
    announced(&tree, &plain(&fl!("chat-question-review-confirm-cancel")));
    announced(&tree, &plain(&fl!("chat-question-review-no-fields")));
    assert!(
        !tree.contains(&format!(
            "\"label\": \"{}\"",
            plain(&fl!("chat-question-review-confirm-decline"))
        )),
        "a cancel is not a decline"
    );
    assert_eq!(clickable(&tree), 2);
}

#[gpui::test]
fn the_back_control_returns_the_draft_to_editing(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let stage = reviewed(&forms, Outcome::Submit, cx);
    let (view, cx) = panel(stage, cx);
    draw(cx);
    press("chat-review-back-0", cx);

    assert!(
        view.read_with(cx, |view, _| view.stage.held().is_none()),
        "the review is released and the draft is editable again"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.confirmed),
        0,
        "a return to editing confirms nothing"
    );
    assert!(
        cx.debug_bounds("chat-review-0-submit").is_none(),
        "no review is drawn once its person has left"
    );
}

#[gpui::test]
fn the_confirmation_reaches_the_caller_and_spends_no_review(cx: &mut TestAppContext) {
    let forms = answered(cx);
    let stage = reviewed(&forms, Outcome::Submit, cx);
    let (view, cx) = panel(stage, cx);
    draw(cx);
    press("chat-review-confirm-0", cx);

    assert_eq!(
        view.read_with(cx, |view, _| view.confirmed),
        1,
        "the confirmation is the caller's own listener"
    );
    assert!(
        view.read_with(cx, |view, _| view.stage.held().is_some()),
        "the panel writes nothing: the review stands until its caller takes it"
    );
    assert!(
        cx.debug_bounds("chat-review-0-submit").is_some(),
        "the review is still drawn after its confirmation"
    );
}

#[gpui::test]
fn a_stage_with_no_review_draws_no_panel(cx: &mut TestAppContext) {
    let stage = Fixture::editing();
    let (_panel, cx) = panel(stage, cx);
    let tree = plain(&tree(cx));

    assert!(
        !tree.contains(&format!(
            "\"label\": \"{}\"",
            plain(&fl!("chat-question-review-title"))
        )),
        "a form being edited has no review to confirm"
    );
    assert_eq!(clickable(&tree), 0, "and nothing to confirm it with");
}
