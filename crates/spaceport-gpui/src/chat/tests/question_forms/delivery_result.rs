// ABOUTME: Draws each delivery ending of a reviewed answer beside its own draft.
// ABOUTME: Proves one sentence per outcome, a name for a screen reader, and no control that retries.
//!
//! These cases drive a real [`Receipts`] beside a synthetic chat session and one
//! real draft, so every ending drawn comes from the session's own conclusion
//! rather than a guessed one. None of them starts an agent or opens a
//! connection, and the only frame drawn is the result itself.

use super::receipts::{answered, draft, draft_mut, drain, hand, waiting};
use super::*;
use crate::SpaceportWindow;
use crate::chat::question_form::Forms;
use crate::chat::question_form::receipts::Receipts;
use crate::chat::session::{Refusal, Session};
use crate::i18n::{Localize, fl};
use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, VisualTestContext, Window, div,
};
use spaceport_chat_core::briefing_delivery::Answers;
use spaceport_chat_protocol::{CommandId, Rejection};

/// A window drawing one draft's delivery result, as the chat's panel will.
struct Fixture {
    /// The window the chat's own look comes from; this fixture draws the
    /// result alone.
    window: Entity<SpaceportWindow>,
    forms: Forms,
    receipts: Receipts,
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let window = self.window.read(cx);
        let result = match self.forms.card(0) {
            Some(card) => window.render_chat_delivery(&self.receipts, card, 0),
            None => None,
        };
        div().size_full().children(result)
    }
}

/// A window drawing the outcome of the answer the fixture draft carried, as
/// `settle` lets the session conclude it.
fn result_of(
    settle: fn(&mut Session, CommandId),
    cx: &mut TestAppContext,
) -> (Entity<Fixture>, &mut VisualTestContext) {
    let forms = answered(cx);
    let mut receipts = Receipts::default();
    let mut answers = Answers::default();
    let mut session = waiting();
    let command = hand(&forms, &mut receipts, &mut answers, &mut session, cx);
    settle(&mut session, command);
    drain(&mut receipts, &mut answers, &mut session);
    assert!(
        receipts.receipt(draft(&forms, 0)).is_some(),
        "the answer settled as the session concluded it"
    );
    let (fixture, cx) = cx.add_window_view(|window, cx| {
        let window = cx.new(|cx| crate::sidebar::layout_tests::fixture_window(window, cx));
        Fixture {
            window,
            forms,
            receipts,
        }
    });
    (fixture, cx)
}

/// The agent acknowledged the answer.
fn acknowledged(session: &mut Session, command: CommandId) {
    assert!(
        session
            .receive(ServerMessage::Ack {
                id: command,
                rejected: None,
            })
            .is_ok(),
        "an acknowledgement is a protocol message"
    );
}

/// The connection ended before a writer took the answer.
fn no_writer(session: &mut Session, _: CommandId) {
    session.lost(&spaceport_chat_core::Error::Closed);
}

/// A writer took the answer, and the connection ended before an
/// acknowledgement proved the agent received it.
fn no_acknowledgement(session: &mut Session, _: CommandId) {
    assert_eq!(session.resend().len(), 1, "the answer is written once");
    session.lost(&spaceport_chat_core::Error::Closed);
}

/// The agent refused the answer.
fn refused(session: &mut Session, command: CommandId) {
    assert!(
        session
            .receive(ServerMessage::Ack {
                id: command,
                rejected: Some(Rejection::InvalidAnswer),
            })
            .is_ok(),
        "a refusal is a protocol message"
    );
}

/// The accessibility tree of the frame this fixture draws, with accessibility
/// on.
fn tree(cx: &mut VisualTestContext) -> String {
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        crate::sidebar::layout_tests::full_draw(window, cx).clear(cx);
    });
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"))
}

/// One node of `tree`, from its accesskit id to the next node's.
fn nodes(tree: &str) -> impl Iterator<Item = &str> {
    tree.split("\"accesskit_id\": \"").skip(1)
}

/// The one node a screen reader hears as `label`, so a result said twice is a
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

#[gpui::test]
fn an_answer_the_agent_acknowledged_reads_as_accepted(cx: &mut TestAppContext) {
    let (_fixture, cx) = result_of(acknowledged, cx);
    let tree = tree(cx);
    let node = announced(&tree, &fl!("chat-question-delivery-accepted"));
    assert!(node.contains("\"role\": \"Status\""), "{node}");
    assert!(
        describes(node, &fl!("chat-question-delivery-accepted-detail")),
        "{node}"
    );
    assert!(
        !node.contains("\"on_action\""),
        "an accepted answer offers no control: {node}"
    );
}

#[gpui::test]
fn an_answer_no_writer_took_reads_as_not_sent_and_never_as_maybe(cx: &mut TestAppContext) {
    let (_fixture, cx) = result_of(no_writer, cx);
    let tree = tree(cx);
    let node = announced(&tree, &fl!("chat-question-delivery-not-sent"));
    assert!(node.contains("\"role\": \"Status\""), "{node}");
    assert!(
        describes(node, &fl!("chat-question-delivery-not-sent-detail")),
        "{node}"
    );
    assert!(
        !node.contains("\"on_action\""),
        "an unsent answer offers no control: {node}"
    );
    assert!(
        !tree.contains(&format!(
            "\"label\": \"{}\"",
            fl!("chat-question-delivery-uncertain")
        )),
        "an answer no writer took is not one that may have arrived"
    );
}

#[gpui::test]
fn an_answer_a_writer_took_without_acknowledgement_reads_as_uncertain(cx: &mut TestAppContext) {
    let (_fixture, cx) = result_of(no_acknowledgement, cx);
    let tree = tree(cx);
    let node = announced(&tree, &fl!("chat-question-delivery-uncertain"));
    assert!(node.contains("\"role\": \"Status\""), "{node}");
    assert!(
        describes(node, &fl!("chat-question-delivery-uncertain-detail")),
        "{node}"
    );
    assert!(
        !node.contains("\"on_action\""),
        "an uncertain answer offers no control: {node}"
    );
}

#[gpui::test]
fn a_refused_answer_reads_the_sessions_own_refusal(cx: &mut TestAppContext) {
    let (_fixture, cx) = result_of(refused, cx);
    let tree = tree(cx);
    let node = announced(&tree, &fl!("chat-question-delivery-refused"));
    assert!(
        node.contains("\"role\": \"Alert\""),
        "a refusal ends the answer: {node}"
    );
    assert!(
        describes(node, &Refusal::Remote(Rejection::InvalidAnswer).localize()),
        "{node}"
    );
    assert!(
        !node.contains("\"on_action\""),
        "a refused answer offers no control: {node}"
    );
}

#[gpui::test]
fn a_draft_edited_past_its_review_draws_no_result(cx: &mut TestAppContext) {
    let accepted = fl!("chat-question-delivery-accepted");
    let mut forms = answered(cx);
    let mut receipts = Receipts::default();
    let mut answers = Answers::default();
    let mut session = waiting();
    let command = hand(&forms, &mut receipts, &mut answers, &mut session, cx);
    acknowledged(&mut session, command);
    drain(&mut receipts, &mut answers, &mut session);
    // Another tick is an edit the review did not see, so the draft in hand is
    // no longer the one the answer was reviewed from.
    draft_mut(&mut forms, 0).toggle(0, 1);
    let (fixture, cx) = cx.add_window_view(|window, cx| {
        let window = cx.new(|cx| crate::sidebar::layout_tests::fixture_window(window, cx));
        Fixture {
            window,
            forms,
            receipts,
        }
    });
    assert_eq!(
        fixture.read_with(cx, |fixture, _| fixture.receipts.len()),
        1,
        "the outcome is still kept; it reaches no draft"
    );
    let tree = tree(cx);
    assert!(
        !tree.contains(&format!("\"label\": \"{accepted}\"")),
        "a draft edited past its review is told nothing of the older answer"
    );
}
