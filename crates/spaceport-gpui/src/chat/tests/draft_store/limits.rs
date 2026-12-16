// ABOUTME: Exercises what the drafts file does at its limits: an oversized
// ABOUTME: draft or record, a name no text can carry, and a full file.

use super::*;

#[test]
fn a_file_over_its_bounds_is_refused_whole() {
    let file = |draft: String, unanswered: Vec<Recovery>, files: Vec<PathBuf>| {
        serde_json::json!({
            "version": 1,
            "records": [{
                "attachments": files,
                "draft": draft,
                "target": target("p1", A),
                "unanswered": unanswered,
                "updated_ms": NOW,
            }],
        })
        .to_string()
    };
    let long = "x".repeat(MAX_TEXT_BYTES + 1);
    assert!(matches!(
        draft_store::parse(file(long, Vec::new(), Vec::new()).as_bytes(), NOW),
        Err(draft_store::Error::Text {
            limit: MAX_TEXT_BYTES,
            ..
        })
    ));
    let many: Vec<PathBuf> = (0..=MAX_FILES)
        .map(|index| PathBuf::from(format!("/w/{index}")))
        .collect();
    assert!(matches!(
        draft_store::parse(file(String::new(), Vec::new(), many).as_bytes(), NOW),
        Err(draft_store::Error::Files {
            limit: MAX_FILES,
            ..
        })
    ));
    let owed: Vec<Recovery> = (0..=MAX_UNANSWERED)
        .map(|index| Recovery {
            attachments: Vec::new(),
            created_ms: NOW,
            epoch: None,
            text: index.to_string(),
        })
        .collect();
    assert!(matches!(
        draft_store::parse(file(String::new(), owed, Vec::new()).as_bytes(), NOW),
        Err(draft_store::Error::Unanswered { .. })
    ));
    // A newer build's extra fields are not a reason to lose a record.
    let spared = serde_json::json!({
        "version": 1,
        "records": [{
            "attachments": [],
            "draft": "Kept",
            "target": target("p1", A),
            "unanswered": [],
            "updated_ms": NOW,
            "unread": true,
        }],
    })
    .to_string();
    assert_eq!(
        draft_store::parse(spared.as_bytes(), NOW)
            .ok()
            .and_then(|records| records.into_iter().next())
            .map(|record| record.draft),
        Some("Kept".to_owned())
    );
}

/// The record `draft` makes for `chat`, owing nothing.
fn record(chat: &Target, draft: impl Into<String>) -> draft_store::Record {
    draft_store::Record {
        attachments: Vec::new(),
        draft: draft.into(),
        epoch: None,
        parked: Vec::new(),
        target: chat.clone(),
        unanswered: Vec::new(),
        updated_ms: NOW,
    }
}

/// Give each unsaved edit its own window, then read the single quit write in file order.
fn quit_records(edits: &[draft_store::Record]) -> Vec<draft_store::Record> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let mut store = Store::at(Some(path.clone()), NOW);
    let mut owners = Vec::new();
    for edit in edits {
        store.begin_quit_batch();
        let mut owner = None;
        store
            .save_edits(vec![(&mut owner, Some(edit.clone()))], NOW)
            .unwrap();
        owners.push(owner);
    }
    store.merge_quit_batch(NOW).unwrap();
    assert_eq!(store.fit_count, 1);
    store.finish();
    let bytes = fs::read(path).unwrap();
    assert!(bytes.len() as u64 <= MAX_FILE_BYTES);
    draft_store::parse(&bytes, NOW).unwrap()
}

#[test]
fn quit_count_limit_keeps_the_same_equal_size_edits_in_both_window_orders() {
    let chat = target("p1", A);
    let mut edits: Vec<_> = (0..=MAX_RETAINED)
        .map(|index| record(&chat, format!("draft-{index:04}")))
        .collect();
    let expected = edits[..MAX_RETAINED].to_vec();
    assert_eq!(quit_records(&edits), expected);
    edits.reverse();
    assert_eq!(quit_records(&edits), expected);
}

#[test]
fn quit_byte_limit_breaks_same_target_ties_even_when_only_the_files_differ() {
    let chat = target("p1", A);
    let escaped = "\u{1}".repeat(MAX_TEXT_BYTES);
    let mut edits = ["a", "b"].map(|name| draft_store::Record {
        attachments: vec![name.into()],
        unanswered: vec![sent(&escaped, &[], NOW); 2],
        ..record(&chat, &escaped)
    });
    assert!(draft_store::file_bytes(&edits).unwrap() > MAX_FILE_BYTES);
    assert!(quit_records(&edits) == edits[..1]);
    edits.reverse();
    assert!(quit_records(&edits) == edits[1..]);
}

#[test]
fn quit_prefers_the_smaller_encoding_even_if_the_larger_edit_sorts_first() {
    let escaped = "\u{1}".repeat(MAX_TEXT_BYTES);
    let mut edits = [A, B].map(|endpoint| draft_store::Record {
        unanswered: vec![sent(&escaped, &[], NOW); 2],
        ..record(&target("p1", endpoint), &escaped)
    });
    edits[0].parked.push("extra".into());
    assert!(quit_records(&edits) == edits[1..]);
    edits.reverse();
    assert!(quit_records(&edits) == edits[..1]);
}

#[test]
fn unchanged_polls_skip_fitting_even_when_the_oldest_draft_did_not_fit() {
    let owned = [target("old", A), target("new", A)];
    let escaped = "\u{1}".repeat(MAX_TEXT_BYTES);
    let mut records: Vec<_> = owned
        .iter()
        .map(|chat| draft_store::Record {
            unanswered: vec![sent(&escaped, &[], NOW); 2],
            ..record(chat, &escaped)
        })
        .collect();
    records[1].updated_ms += 1;
    let mut store = Store::default();
    store.write(&owned, records.clone(), NOW + 1).unwrap();
    assert!(store.record(&owned[0]).is_none());
    assert!(store.record(&owned[1]).is_some());
    let fits = store.fit_count;
    assert!(fits > 0);

    // Each poll stamps the same contents with its own time.
    for record in &mut records {
        record.updated_ms = NOW + 2;
    }
    store.write(&owned, records.clone(), NOW + 2).unwrap();
    assert_eq!(store.fit_count, fits);
    assert_eq!(store.record(&owned[1]).unwrap().updated_ms, NOW + 1);

    // Editing the evicted draft should bring it back as the newest one.
    records[0].draft = "edited".into();
    store.write(&owned, records, NOW + 2).unwrap();
    assert_eq!(store.record(&owned[0]).unwrap().draft, "edited");
    assert!(store.fit_count > fits);
}

#[test]
fn excess_parked_files_do_not_make_the_next_launch_reject_the_draft() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let chat = target("p1", A);
    let mut draft = record(&chat, "keep me");
    draft.parked = (0..=MAX_FILES)
        .map(|n| format!("file-{n}").into())
        .collect();
    let mut store = Store::at(Some(path.clone()), NOW);
    store
        .write(std::slice::from_ref(&chat), vec![draft], NOW)
        .unwrap();
    store.finish();
    let reopened = Store::at(Some(path), NOW + 1);
    let saved = reopened.record(&chat).unwrap();
    assert_eq!(saved.draft, "keep me");
    assert_eq!(saved.parked.len(), MAX_FILES);
    assert!(saved.attachments.is_empty());
}

#[test]
fn a_draft_past_its_room_keeps_the_prompts_saved_beside_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let chat = target("p1", A);
    let owed = vec![sent("Send this again", &["/work/one.md"], NOW - 1_000)];
    let with_prompt = |draft: String| draft_store::Record {
        unanswered: owed.clone(),
        ..record(&chat, draft)
    };
    let mut store = Store::at(Some(path.clone()), NOW);
    store
        .write(
            std::slice::from_ref(&chat),
            vec![with_prompt("Half a thought".into())],
            NOW,
        )
        .unwrap();
    store.finish();

    // The same chat pasted more than one draft may keep, and the prompt it is
    // still owed an answer for is not the draft's to lose.
    let mut store = Store::at(Some(path.clone()), NOW);
    store
        .write(
            std::slice::from_ref(&chat),
            vec![with_prompt("x".repeat(MAX_TEXT_BYTES + 1))],
            NOW,
        )
        .unwrap();
    store.finish();

    let kept = restored(&path, NOW);
    assert_eq!(kept.first().map(|(_, draft, _)| draft.as_str()), Some(""));
    assert_eq!(
        kept.first().map(|(_, _, unanswered)| unanswered.clone()),
        Some(owed)
    );
}

#[test]
fn a_record_too_large_for_the_file_alone_cannot_evict_a_chat_from_a_full_store() {
    // Control characters escape to six bytes each, so nine long texts make one
    // record larger than the whole file may hold.
    let chat = target("p1", A);
    let escaped = "\u{1}".repeat(MAX_TEXT_BYTES);
    let over = draft_store::Record {
        unanswered: (0..MAX_UNANSWERED)
            .map(|_| Recovery {
                attachments: Vec::new(),
                created_ms: NOW,
                epoch: None,
                text: escaped.clone(),
            })
            .collect(),
        ..record(&chat, escaped)
    };
    let owned: Vec<_> = (0..MAX_RETAINED)
        .map(|index| target(&format!("other-{index}"), A))
        .collect();
    let saved: Vec<_> = owned
        .iter()
        .map(|chat| draft_store::Record {
            updated_ms: NOW - 1_000,
            ..record(chat, "Saved")
        })
        .collect();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let mut store = Store::at(Some(path.clone()), NOW);
    store.write(&owned, saved.clone(), NOW).unwrap();
    // A newer record from another window cannot take a slot it cannot use.
    store.write(&[chat], vec![over], NOW).unwrap();
    store.finish();
    let kept = draft_store::parse(&fs::read(&path).unwrap(), NOW).unwrap();
    // Every record here keeps the one stamp the first save gave it, so the file
    // orders them by their own bytes: the same set is what matters.
    assert_eq!(kept.len(), saved.len());
    for record in &saved {
        assert!(
            kept.contains(record),
            "{} left the file",
            record.target.pane_id
        );
    }
}

#[cfg(unix)]
#[test]
fn a_path_no_text_can_carry_does_not_stop_the_save() {
    use std::os::unix::ffi::OsStringExt;

    // A name a person's disk can hold and JSON cannot: its bytes are not text.
    let unreadable = PathBuf::from(std::ffi::OsString::from_vec(b"/work/caf\xe9.md".to_vec()));
    assert!(unreadable.to_str().is_none());
    let named = PathBuf::from("/work/one.md");
    let chat = target("p1", A);
    let over = draft_store::Record {
        attachments: vec![named.clone(), unreadable],
        ..record(&chat, "Kept")
    };
    let other = target("p2", A);
    let fine = record(&other, "Also kept");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let mut store = Store::at(Some(path.clone()), NOW);
    store
        .write(&[chat.clone(), other.clone()], vec![over, fine], NOW)
        .unwrap();
    store.finish();
    // One save stamps both records now, so the file's own order decides which
    // is written first; what this test asks is that both are kept whole.
    let mut kept: Vec<_> = draft_store::parse(&fs::read(&path).unwrap(), NOW)
        .unwrap()
        .into_iter()
        .map(|record| (record.target, record.draft, record.attachments))
        .collect();
    kept.sort_by(|a, b| a.0.pane_id.cmp(&b.0.pane_id));
    assert_eq!(
        kept,
        [
            (chat, "Kept".to_owned(), vec![named]),
            (other, "Also kept".to_owned(), Vec::new()),
        ]
    );
}

#[test]
fn a_file_filled_to_its_last_byte_is_read_back() {
    let text = "z".repeat(MAX_TEXT_BYTES - 1_024);
    let mut records: Vec<_> = (0..4)
        .map(|index| draft_store::Record {
            unanswered: (0..MAX_UNANSWERED)
                .map(|_| Recovery {
                    attachments: Vec::new(),
                    created_ms: NOW,
                    epoch: None,
                    text: text.clone(),
                })
                .collect(),
            updated_ms: NOW + index as u64,
            ..record(&target(&format!("p{index}"), A), "")
        })
        .collect();
    // The writer ends the file with a newline, and the limit bounds the whole
    // file: this set is one byte past what the next launch would read.
    let pad = MAX_FILE_BYTES + 1 - draft_store::file_bytes(&records).unwrap();
    assert!(pad > 0 && pad <= MAX_TEXT_BYTES as u64, "{pad}");
    records[3].draft = "y".repeat(pad as usize);
    assert_eq!(
        draft_store::file_bytes(&records).unwrap(),
        MAX_FILE_BYTES + 1
    );

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let owned: Vec<Target> = records.iter().map(|record| record.target.clone()).collect();
    let mut store = Store::at(Some(path.clone()), NOW);
    store.write(&owned, records.clone(), NOW).unwrap();
    store.finish();
    // A place in the file belongs to the newest records: the oldest went, and
    // what is left is a file the next launch reads whole.
    let bytes = fs::read(&path).unwrap();
    assert!(bytes.len() as u64 <= MAX_FILE_BYTES, "{}", bytes.len());
    assert_eq!(draft_store::parse(&bytes, NOW).unwrap().len(), 3);

    // A single byte less leaves exactly enough room for the newline.
    records[3].draft.pop();
    let mut store = Store::at(Some(path.clone()), NOW);
    store.write(&owned, records, NOW).unwrap();
    store.finish();
    let bytes = fs::read(path).unwrap();
    assert_eq!(bytes.len() as u64, MAX_FILE_BYTES);
    assert_eq!(draft_store::parse(&bytes, NOW).unwrap().len(), owned.len());
}

#[test]
fn an_oversized_file_is_copied_aside_before_it_is_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let oversized = vec![b'o'; MAX_FILE_BYTES as usize + 1];
    fs::write(&path, &oversized).unwrap();
    // A file too large to read is one this launch never held: it keeps a copy
    // before its own save replaces the bytes it could not read.
    let chat = target("p1", A);
    let mut store = Store::at(Some(path.clone()), NOW);
    assert_eq!(kept_beside(dir.path(), "chat-drafts.json.rejected-"), 1);
    store
        .write(
            std::slice::from_ref(&chat),
            vec![record(&chat, "Saved")],
            NOW,
        )
        .unwrap();
    store.finish();
    let copy = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|entry| entry.ok())
        .find(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("chat-drafts.json.rejected-")
        })
        .map(|entry| entry.path())
        .expect("a copy of the file");
    assert_eq!(fs::read(&copy).unwrap(), oversized);
    assert_eq!(
        restored(&path, NOW)
            .first()
            .map(|(_, draft, _)| draft.as_str()),
        Some("Saved")
    );
}

#[test]
fn a_file_past_the_backup_limit_is_neither_copied_nor_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let oversized = vec![b'o'; (2 * MAX_FILE_BYTES + 1) as usize];
    fs::write(&path, &oversized).unwrap();
    let mut store = Store::at(Some(path.clone()), NOW);
    let chat = target("p1", A);
    store
        .write(std::slice::from_ref(&chat), vec![record(&chat, "New")], NOW)
        .unwrap();
    store.finish();
    assert_eq!(kept_beside(dir.path(), "chat-drafts.json.rejected-"), 0);
    assert!(fs::read(&path).unwrap() == oversized);
}

#[test]
fn a_rejected_file_whose_copy_cannot_be_kept_is_never_replaced() {
    let dir = tempfile::tempdir().unwrap();
    // A name at the disk's limit leaves no room for the backup's own prefix,
    // so the copy cannot be made while the file itself can still be written.
    let path = dir.path().join(format!("{}.json", "d".repeat(250)));
    let damaged = b"{\"records\": [".to_vec();
    fs::write(&path, &damaged).unwrap();
    let chat = target("p1", A);
    let mut store = Store::at(Some(path.clone()), NOW);
    // Those bytes are the only copy of what a person wrote, so this launch
    // reads them and leaves them alone.
    assert!(store.record(&chat).is_none());
    store
        .write(
            std::slice::from_ref(&chat),
            vec![record(&chat, "Saved")],
            NOW,
        )
        .unwrap();
    store.finish();
    assert_eq!(fs::read(&path).unwrap(), damaged);
}

#[test]
fn same_target_records_share_the_global_bound_and_only_fitted_copies_can_be_claimed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let chat = target("p1", A);
    let mut store = Store::at(Some(path.clone()), NOW);
    let mut windows: Vec<_> = (0..=MAX_RETAINED).map(|_| chats_showing(&chat)).collect();
    for (index, window) in windows.iter_mut().enumerate() {
        assert!(!window.restore_drafts(&store, NOW + index as u64));
        window.pane_mut("p1").unwrap().draft = Some(index.to_string());
        window
            .save_drafts(&mut store, &[], NOW + index as u64)
            .unwrap();
    }
    // The oldest draft is still an input, but did not fit. A saved sibling
    // must not make it claimable or carry it once its window is gone.
    windows.remove(0);
    let later = NOW + MAX_RETAINED as u64 + 1;
    assert!(!chats_showing(&chat).restore_drafts(&store, later));
    poll_drafts(&mut Chats::default(), &mut store, &[], later);
    store.finish();
    let bytes = fs::read(&path).unwrap();
    assert!(bytes.len() as u64 <= MAX_FILE_BYTES);
    let saved = draft_store::parse(&bytes, later).unwrap();
    assert_eq!(saved.len(), MAX_RETAINED);
    for (index, record) in (1..=MAX_RETAINED).rev().zip(saved) {
        assert_eq!(record.target, chat);
        assert_eq!(record.draft, index.to_string());
    }
}

#[test]
fn a_sibling_that_fits_does_not_make_an_oversized_revision_available() {
    let chat = target("p1", A);
    let escaped = "\u{1}".repeat(MAX_TEXT_BYTES);
    let oversized = draft_store::Record {
        unanswered: vec![sent(&escaped, &[], NOW); MAX_UNANSWERED],
        updated_ms: NOW + 1,
        ..record(&chat, &escaped)
    };
    let mut store = Store::default();
    store
        .write(
            &[chat.clone(), chat.clone()],
            vec![oversized, record(&chat, "fits")],
            NOW + 1,
        )
        .unwrap();
    let mut window = chats_showing(&chat);
    assert!(window.restore_drafts(&store, NOW + 1));
    let pane = window.pane("p1").unwrap();
    assert_eq!(pane.draft.as_deref(), Some("fits"));
    assert!(pane.outbox.held().next().is_none());
    assert!(!chats_showing(&chat).restore_drafts(&store, NOW + 1));
}
