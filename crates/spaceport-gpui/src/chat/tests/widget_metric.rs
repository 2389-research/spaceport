//! A card's metric draws through the shared metric: its number larger than a
//! line of the card's prose, no line for an empty detail, and a long detail
//! wrapped rather than clipped.

use super::{
    overlay::{attach_with, open, poll},
    *,
};
use crate::SpaceportWindow;
use gpui::{Entity, Pixels, TestAppContext, VisualTestContext};
use spaceport_client::ConnectTarget;

/// The pane the fixture's chat answers on.
const PANE: &str = "w1:p1";

/// The entry every card here replaces.
const ENTRY: EntryId = EntryId(1);

/// The card's label and number, which every case keeps.
const LABEL: &str = "Build time";
const VALUE: &str = "4m";

/// One `herdr-ui` card holding nothing but a metric.
fn metric(detail: &str) -> String {
    card(serde_json::json!({
        "type": "metric",
        "label": LABEL,
        "value": VALUE,
        "detail": detail,
    }))
}

/// One `herdr-ui` card holding nothing but prose.
fn prose(text: &str) -> String {
    card(serde_json::json!({ "type": "text", "text": text }))
}

/// One `herdr-ui` card holding `component`, as an agent writes it.
fn card(component: serde_json::Value) -> String {
    format!(
        "```herdr-ui\n{}\n```",
        serde_json::json!({ "components": [component] })
    )
}

/// The height the card draws at.
fn height(cx: &mut VisualTestContext) -> Pixels {
    cx.debug_bounds("chat-widget")
        .map(|card| card.size.height)
        .expect("the card draws")
}

/// The text the transcript holds for the card's entry.
fn sent(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<String> {
    view.read_with(cx, |view, _| {
        let entry = view
            .chats
            .pane(PANE)?
            .session
            .transcript()
            .entries
            .iter()
            .find(|entry| entry.id == ENTRY)?;
        match &entry.kind {
            EntryKind::Agent { text } => Some(text.clone()),
            _ => None,
        }
    })
}

/// Replaces the message with `body`, and the card's height once it is drawn.
fn replaced(
    view: &Entity<SpaceportWindow>,
    program: &Program,
    stream: &mut Peer,
    body: &str,
    seq: u64,
    cx: &mut VisualTestContext,
) -> Pixels {
    send(
        stream,
        &change(
            Change::Replace {
                entry: agent(ENTRY.0, body),
            },
            cursor(1, seq),
        ),
    );
    wait_until(|| {
        poll(view, program, cx);
        sent(view, cx).is_some_and(|text| text == body)
    });
    height(cx)
}

#[gpui::test]
fn a_card_metrics_number_draws_taller_than_the_cards_prose(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(
        &view,
        &program,
        snapshot(cursor(1, 0), vec![agent(1, &metric(""))]),
        cx,
    );
    // A metric without a detail is its label and its number, nothing more.
    let bare = height(cx);
    let text = replaced(&view, &program, &mut stream, &prose(LABEL), 1, cx);
    let detail = replaced(
        &view,
        &program,
        &mut stream,
        &metric("A held-out sample"),
        2,
        cx,
    );
    // Over the label's own line and its gap, the number leaves more room than
    // one line of the card's prose: it draws at a larger size than that prose.
    assert!(
        bare - text > detail - bare,
        "the number draws taller than the prose: {:?} over {:?}",
        bare - text,
        detail - bare
    );
    // The detail takes one line; an empty one takes none.
    assert!(detail > bare, "the detail draws under the number");
}

#[gpui::test]
fn a_card_metric_wraps_a_detail_too_long_for_the_card(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(
        &view,
        &program,
        snapshot(cursor(1, 0), vec![agent(1, &metric("A held-out sample"))]),
        cx,
    );
    let short = height(cx);
    let long = replaced(
        &view,
        &program,
        &mut stream,
        &metric(
            "A held-out sample measured against every prompt this card's agent answered \
             in the last week, scored by the same reviewer, and compared with the sample \
             the card reported before the prompt changed. The agent keeps the older \
             sample beside the new one, so a card that grew overnight is visible.",
        ),
        1,
        cx,
    );
    assert!(
        long > short,
        "a detail too long for the card wraps: {long:?} over {short:?}"
    );
}
