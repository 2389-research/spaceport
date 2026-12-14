use super::*;

use crate::session::{MAX_ENTRIES, keep_from};

fn tool_call(id: &str, title: &str, status: &str) -> Value {
    json!({"sessionUpdate": "tool_call", "toolCallId": id, "title": title,
        "kind": "execute", "status": status})
}

/// Fills the transcript past its bound with entries, so the oldest, `id`'s
/// card among them, are cut.
fn clip(projector: &mut Projector, transcript: &mut Transcript, id: &str, status: &str) {
    apply(
        projector,
        transcript,
        tool_call(id, "Run cargo test", status),
    );
    for index in 0..MAX_ENTRIES {
        apply(
            projector,
            transcript,
            chunk("agent_message_chunk", "later", Some(&format!("m{index}"))),
        );
    }
    let drop = keep_from(&transcript.entries);
    assert!(drop > 0, "the bound cut something");
    let before = transcript.entries[drop].id;
    projector.trimmed(&transcript.entries[..drop], before);
    transcript.apply(&Change::Truncate { before }).unwrap();
    assert!(
        shown(transcript, id).is_none(),
        "{id}'s card is cut with the rest"
    );
}

fn shown<'a>(transcript: &'a Transcript, call: &str) -> Option<&'a Tool> {
    transcript
        .entries
        .iter()
        .rev()
        .find_map(|entry| match &entry.kind {
            EntryKind::Tool(tool) if tool.call_id == call => Some(tool),
            _ => None,
        })
}

#[test]
fn a_clipped_call_that_reports_a_status_keeps_the_title_it_was_cut_with() {
    let (mut projector, mut transcript) = (Projector::default(), Transcript::default());
    clip(&mut projector, &mut transcript, "call-1", "in_progress");
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "call-1", "status": "completed"}),
    );
    let shown = shown(&transcript, "call-1").expect("the update shows the call");
    assert_eq!(shown.title, "Run cargo test", "not the call id");
    assert_eq!(shown.status, ToolStatus::Completed);
}

#[test]
fn a_clipped_call_that_reports_a_title_does_not_keep_a_running_status() {
    let (mut projector, mut transcript) = (Projector::default(), Transcript::default());
    clip(&mut projector, &mut transcript, "call-1", "in_progress");
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "call-1", "title": "Run cargo build"}),
    );
    let shown = shown(&transcript, "call-1").expect("the update shows the call");
    assert_eq!(shown.title, "Run cargo build");
    // The trim dropped the card, so nothing still follows the call: a card
    // that comes back does not claim it is running.
    assert_eq!(shown.status, ToolStatus::Pending);
}

#[test]
fn a_clipped_call_that_settled_keeps_how_it_settled() {
    let (mut projector, mut transcript) = (Projector::default(), Transcript::default());
    clip(&mut projector, &mut transcript, "call-1", "completed");
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "call-1", "title": "Run cargo build"}),
    );
    let shown = shown(&transcript, "call-1").expect("the update shows the call");
    assert_eq!(shown.title, "Run cargo build");
    assert_eq!(shown.status, ToolStatus::Completed);
}

#[test]
fn a_call_never_shown_is_still_named_by_its_id() {
    let (mut projector, mut transcript) = (Projector::default(), Transcript::default());
    apply(
        &mut projector,
        &mut transcript,
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "call-1", "status": "completed"}),
    );
    let shown = shown(&transcript, "call-1").expect("the call shows");
    assert_eq!(shown.title, "call-1");
    assert_eq!(shown.status, ToolStatus::Completed);
}
