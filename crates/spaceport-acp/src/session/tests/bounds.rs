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

/// One tool card, updated in place the way a streaming call replaces it.
fn output(index: u64, size: usize, status: ToolStatus) -> Entry {
    Entry {
        id: EntryId(index),
        kind: EntryKind::Tool(Tool {
            call_id: format!("t{index}"),
            content: vec![ToolContent::Text {
                text: "x".repeat(size),
            }],
            kind: ToolKind::Execute,
            locations: Vec::new(),
            parent: None,
            started_ms: None,
            status,
            title: "Run".into(),
            detail: None,
        }),
    }
}

/// The running totals match a full recount after every change that applies.
#[test]
fn totals_follow_every_change() {
    use crate::session::totals::Totals;
    let mut transcript = Transcript::default();
    let mut totals = Totals::default();
    let entry = |id: u64, kind: EntryKind| Entry {
        id: EntryId(id),
        kind,
    };
    let picture = EntryKind::Image {
        author: spaceport_chat_protocol::Author::Agent,
        image: spaceport_chat_protocol::Image::new("image/png", "aGVsbG8=".to_owned()).unwrap(),
    };
    let said = EntryKind::Agent {
        text: "Hello".to_owned(),
    };
    let changes = [
        Change::Push {
            entry: diff(1, 100),
        },
        Change::Push {
            entry: entry(2, said),
        },
        Change::Append {
            id: EntryId(2),
            text: ", été".to_owned(),
        },
        Change::Push {
            entry: entry(3, picture),
        },
        Change::Push {
            entry: output(4, 100, ToolStatus::InProgress),
        },
        Change::Replace {
            entry: output(4, 40, ToolStatus::Completed),
        },
        Change::Status {
            status: Status::Working,
        },
        Change::Truncate { before: EntryId(3) },
        Change::Truncate { before: EntryId(9) },
    ];
    for change in changes {
        let next = totals.after(&transcript, &change);
        transcript.apply(&change).unwrap();
        assert_eq!(next, Totals::of(&transcript.entries), "{change:?}");
        totals = next;
    }
    assert_eq!(totals, Totals::default());
}

/// A change the transcript refuses leaves the session's totals as they were.
#[test]
fn a_refused_change_leaves_the_totals_alone() {
    use crate::session::totals::Totals;
    let mut harness = ready();
    prompt(&mut harness, 0, "hello");
    harness.agent_says("Yes.");
    let before = harness.session.totals;
    assert_eq!(
        before,
        Totals::of(&harness.session.transcript.entries),
        "the totals count what the session holds"
    );
    // An append to an entry the transcript does not hold cannot apply.
    harness.session.emit(Change::Append {
        id: EntryId(9_999),
        text: "lost".to_owned(),
    });
    assert_eq!(
        harness.session.totals, before,
        "the refused change changed no total"
    );
    assert_eq!(
        harness.session.totals,
        Totals::of(&harness.session.transcript.entries)
    );
}

#[test]
fn tool_detail_counts_toward_the_text_budget_and_fits_in_one_frame() {
    use spaceport_chat_protocol::{ToolDetail, ToolPayload};
    const MAX_PAYLOAD: usize = 8 * 1024;

    let detail_card = |index: u64| Entry {
        id: EntryId(index),
        kind: EntryKind::Tool(Tool {
            call_id: format!("d{index}"),
            content: Vec::new(),
            detail: Some(Box::new(ToolDetail {
                command: Some("cargo test --locked".into()),
                exit_code: Some(0),
                input: Some(ToolPayload {
                    cut: true,
                    text: "i".repeat(MAX_PAYLOAD),
                }),
                name: Some("bash".into()),
                output: Some(ToolPayload {
                    cut: true,
                    text: "o".repeat(MAX_PAYLOAD),
                }),
            })),
            kind: ToolKind::Execute,
            locations: Vec::new(),
            parent: None,
            started_ms: None,
            status: ToolStatus::Completed,
            title: "Run".into(),
        }),
    };

    let entries: Vec<_> = (0..MAX_ENTRIES as u64).map(detail_card).collect();
    assert!(
        entry_size(&entries[0]) >= 2 * MAX_PAYLOAD,
        "detail payloads must be counted in entry_size"
    );
    assert!(
        change_size(&Change::Push {
            entry: entries[0].clone()
        }) >= 2 * MAX_PAYLOAD,
        "detail payloads must be counted in change_size"
    );
    let keep = keep_from(&entries);
    assert!(keep > 0, "2000 full detail cards must be trimmed");
    let kept: usize = entries[keep..].iter().map(entry_size).sum();
    assert!(kept <= MAX_TRANSCRIPT_TEXT, "{kept}");
    assert!(kept + entry_size(&entries[keep - 1]) > MAX_TRANSCRIPT_TEXT);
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
        "the kept detail cards must fit in one MAX_FRAME_SIZE snapshot"
    );
}
