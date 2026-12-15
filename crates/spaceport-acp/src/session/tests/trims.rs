use super::*;

use spaceport_chat_protocol::{EntryId, Tool, ToolStatus};

/// A tool call that never ends, so every entry it makes is a card the bound
/// can cut.
fn call(index: usize) -> Value {
    json!({"sessionUpdate": "tool_call", "toolCallId": format!("c{index}"),
        "title": "Run cargo test", "kind": "execute", "status": "in_progress"})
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
fn a_transcript_at_every_entry_bound_keeps_its_newest_entries() {
    for entries in [0, 1, MAX_ENTRIES - 1, MAX_ENTRIES, MAX_ENTRIES + 1] {
        let mut harness = ready();
        for index in 0..entries {
            harness.update(call(index));
        }
        let transcript = harness.transcript();
        assert_eq!(
            transcript.entries.len(),
            entries.min(MAX_ENTRIES),
            "{entries} entries"
        );
        assert_eq!(transcript.truncated, entries > MAX_ENTRIES, "{entries}");
        assert_eq!(keep_from(&transcript.entries), 0, "{entries}");
        assert!(
            transcript
                .entries
                .windows(2)
                .all(|pair| pair[0].id < pair[1].id),
            "{entries}"
        );
        // The call just made is the one kept, whichever side of the bound.
        assert_eq!(
            shown(transcript, &format!("c{}", entries.saturating_sub(1))).is_some(),
            entries > 0,
            "{entries}"
        );
    }
}

#[test]
fn repeated_trims_keep_the_newest_entries_and_never_reuse_an_id() {
    let mut harness = ready();
    let mut newest = EntryId(0);
    let mut made = 0;
    for round in 0..3 {
        for _ in 0..MAX_ENTRIES / 2 + 1 {
            harness.update(call(made));
            made += 1;
        }
        let transcript = harness.transcript();
        assert!(transcript.entries.len() <= MAX_ENTRIES, "round {round}");
        assert_eq!(keep_from(&transcript.entries), 0, "round {round}");
        assert_eq!(transcript.truncated, round > 0, "round {round}");
        let last = transcript.entries.last().expect("the newest is kept").id;
        assert!(last > newest, "round {round}: {last:?} after {newest:?}");
        newest = last;
        assert!(
            transcript
                .entries
                .windows(2)
                .all(|pair| pair[0].id < pair[1].id),
            "round {round}"
        );
    }
}

#[test]
fn a_clipped_call_that_reports_a_status_later_keeps_its_title() {
    let mut harness = ready();
    harness.update(call(0));
    for index in 1..MAX_ENTRIES + 1 {
        harness.update(call(index));
    }
    assert!(harness.transcript().truncated);
    assert!(
        shown(harness.transcript(), "c0").is_none(),
        "the call is cut"
    );
    harness.update(
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "c0", "status": "completed"}),
    );
    let shown = shown(harness.transcript(), "c0").expect("the update shows the call");
    assert_eq!(shown.title, "Run cargo test", "not the call id");
    assert_eq!(shown.status, ToolStatus::Completed);
}

#[test]
fn a_clipped_call_that_reports_a_title_later_does_not_keep_a_running_status() {
    let mut harness = ready();
    harness.update(call(0));
    for index in 1..MAX_ENTRIES + 1 {
        harness.update(call(index));
    }
    assert!(
        shown(harness.transcript(), "c0").is_none(),
        "the call is cut"
    );
    harness.update(
        json!({"sessionUpdate": "tool_call_update", "toolCallId": "c0", "title": "Run cargo build"}),
    );
    let shown = shown(harness.transcript(), "c0").expect("the update shows the call");
    assert_eq!(shown.title, "Run cargo build");
    assert_eq!(shown.status, ToolStatus::Pending);
}
