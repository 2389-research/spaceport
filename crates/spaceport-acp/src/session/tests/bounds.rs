use super::*;
use crate::project::bounds::{MAX_LOCATION_TEXT, MAX_LOCATIONS};
use spaceport_chat_protocol::{
    Cursor, Entry, EntryId, ServerMessage, Tool, ToolContent, ToolKind, ToolStatus, encode_frame,
};

fn diff(index: u64, size: usize) -> Entry {
    Entry {
        id: EntryId(index),
        kind: EntryKind::Tool(Tool {
            call_id: format!("t{index}"),
            content: vec![ToolContent::Diff {
                new: "+".repeat(size),
                old: Some("-".repeat(size)),
                path: "/work/file".into(),
            }],
            kind: ToolKind::Edit,
            locations: vec!["/work/file".into()],
            parent: None,
            started_ms: None,
            status: ToolStatus::Completed,
            title: "Edit".into(),
            detail: None,
        }),
    }
}

/// A card that says nothing but the files it touched, each one as long as a
/// location may be.
fn location_card(index: u64, locations: usize) -> Entry {
    Entry {
        id: EntryId(index),
        kind: EntryKind::Tool(Tool {
            call_id: format!("loc{index}"),
            content: Vec::new(),
            kind: ToolKind::Read,
            locations: (0..locations)
                .map(|_| "x".repeat(MAX_LOCATION_TEXT))
                .collect(),
            parent: None,
            started_ms: None,
            status: ToolStatus::Completed,
            title: "Read".into(),
            detail: None,
        }),
    }
}

#[test]
fn a_cards_files_count_toward_the_text_budget() {
    let entries: Vec<_> = (0..MAX_ENTRIES as u64)
        .map(|index| location_card(index, MAX_LOCATIONS))
        .collect();
    // Every card's words hold nothing; only the files it names weigh.
    assert!(
        entries
            .iter()
            .all(|entry| matches!(&entry.kind, EntryKind::Tool(tool) if tool.content.is_empty())),
        "the cards carry no words"
    );
    let keep = keep_from(&entries);
    assert!(keep > 0, "a snapshot of these cards is over the budget");
    let kept: usize = entries[keep..].iter().map(entry_size).sum();
    assert!(kept <= MAX_TRANSCRIPT_TEXT, "{kept}");
    assert!(kept + entry_size(&entries[keep - 1]) > MAX_TRANSCRIPT_TEXT);
    // The files are what the cut measured: the same cards without them keep
    // every entry the transcript may hold.
    let bare: Vec<_> = (0..MAX_ENTRIES as u64)
        .map(|index| location_card(index, 0))
        .collect();
    assert_eq!(keep_from(&bare), 0);
    assert!(
        encode_frame(&ServerMessage::Snapshot {
            cursor: Cursor {
                epoch: Uuid::new_v4(),
                seq: 0,
            },
            transcript: Box::new(Transcript {
                entries: entries[keep..].to_vec(),
                ..Transcript::default()
            }),
        })
        .is_ok(),
        "the kept cards fit in one frame"
    );
}

#[test]
fn diffs_count_toward_the_text_budget() {
    let entries: Vec<_> = (0..20).map(|index| diff(index, 128 * 1024)).collect();
    let keep = keep_from(&entries);
    assert!(keep > 0);
    let kept: usize = entries[keep..].iter().map(entry_size).sum();
    assert!(kept <= MAX_TRANSCRIPT_TEXT, "{kept}");
    assert!(kept + entry_size(&entries[keep - 1]) > MAX_TRANSCRIPT_TEXT);
}

#[test]
fn the_newest_entry_is_kept_even_over_budget() {
    let entries = vec![diff(0, 1), diff(1, MAX_TRANSCRIPT_TEXT)];
    assert_eq!(keep_from(&entries), 1);
    assert_eq!(keep_from(&entries[1..]), 0);
}
