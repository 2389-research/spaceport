// ABOUTME: Exercises windows sharing one exact chat target and one saved record.
// ABOUTME: Only a local edit may replace a newer snapshot, and only its holder can clear it.
use super::*;

#[test]
fn blank_polls_leave_a_shelved_record_intact_for_the_next_launch() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let chat = target("p1", A);
    let mut store = Store::at(Some(path.clone()), NOW);
    let mut blank = chats_showing(&chat);
    let mut writer = chats_showing(&chat);
    poll_drafts(&mut blank, &mut store, &[], NOW);
    let pane = writer.pane_mut("p1").unwrap();
    pane.draft = Some("unsent".into());
    pane.attachments.push("visible".into());
    pane.parked.push("parked".into());
    let owed = sent("unanswered", &["carried"], NOW);
    pane.outbox.restore(held(&owed, &chat));
    writer.reconcile(vec![], Instant::now(), &mut closed());
    writer.save_drafts(&mut store, &[], NOW).unwrap();
    let fits = store.fit_count;
    for now in [NOW + 1, NOW + 2] {
        poll_drafts(&mut blank, &mut store, &[drafted(&chat, "")], now);
        assert_eq!(store.fit_count, fits);
    }
    store.finish();
    let store = Store::at(Some(path), NOW + 3);
    let mut reopened = chats_showing(&chat);
    assert!(reopened.restore_drafts(&store));
    assert!(!reopened.restore_drafts(&store));
    let pane = reopened.pane("p1").unwrap();
    assert_eq!(pane.draft.as_deref(), Some("unsent"));
    assert_eq!(pane.attachments, [PathBuf::from("visible")]);
    assert_eq!(pane.parked, [PathBuf::from("parked")]);
    assert_eq!(
        pane.outbox.held().map(Recovery::of).collect::<Vec<_>>(),
        [owed]
    );
    assert_eq!(
        pane.outbox.held().next().unwrap().delivery,
        Delivery::Uncertain
    );
    assert!(!pane.has_link());
}

#[test]
fn an_edit_replaces_the_whole_record_and_idle_windows_cannot_publish_it_again() {
    let chat = target("p1", A);
    let mut store = Store::default();
    let mut first = chats_showing(&chat);
    let mut second = chats_showing(&chat);
    second.restore_drafts(&store);
    let pane = first.pane_mut("p1").unwrap();
    pane.attachments.push("first".into());
    pane.parked.push("parked".into());
    let owed = sent("first prompt", &["carried"], NOW);
    pane.outbox.restore(held(&owed, &chat));
    poll_drafts(&mut first, &mut store, &[drafted(&chat, "one")], NOW);
    let mut stale = chats_showing(&chat);
    assert!(stale.restore_drafts(&store));
    second
        .pane_mut("p1")
        .unwrap()
        .attachments
        .push("second".into());
    poll_drafts(&mut second, &mut store, &[drafted(&chat, "two")], NOW);
    let fits = store.fit_count;
    for now in [NOW + 1, NOW + 2] {
        poll_drafts(&mut first, &mut store, &[drafted(&chat, "one")], now);
        poll_drafts(&mut stale, &mut store, &[], now);
        poll_drafts(&mut second, &mut store, &[drafted(&chat, "two")], now);
    }
    assert_eq!(store.fit_count, fits);
    let saved = store.record(&chat).unwrap();
    assert_eq!(saved.draft, "two");
    assert_eq!(saved.attachments, [PathBuf::from("second")]);
    assert!(saved.parked.is_empty());
    assert!(saved.unanswered.is_empty());

    // An edit to just the files is a change, even with the same draft text.
    first.pane_mut("p1").unwrap().attachments.clear();
    poll_drafts(&mut first, &mut store, &[drafted(&chat, "one")], NOW + 3);
    let saved = store.record(&chat).unwrap();
    assert_eq!(saved.draft, "one");
    assert!(saved.attachments.is_empty());
    assert_eq!(saved.parked, [PathBuf::from("parked")]);
    assert_eq!(saved.unanswered, [owed]);
    let pane = first.pane_mut("p1").unwrap();
    pane.parked.clear();
    pane.outbox = Default::default();
    poll_drafts(&mut first, &mut store, &[], NOW + 4);
    assert!(store.record(&chat).is_none());
    poll_drafts(&mut stale, &mut store, &[], NOW + 5);
    poll_drafts(&mut second, &mut store, &[drafted(&chat, "two")], NOW + 5);
    assert!(store.record(&chat).is_none());
}

#[test]
fn a_stale_clear_cannot_delete_a_new_edition_even_with_identical_words_and_timestamp() {
    let chat = target("p1", A);
    let mut store = Store::default();
    let mut writer = chats_showing(&chat);
    let mut stale = chats_showing(&chat);
    poll_drafts(&mut writer, &mut store, &[drafted(&chat, "same")], NOW);
    stale.restore_drafts(&store);
    for text in ["new", "same"] {
        poll_drafts(&mut writer, &mut store, &[drafted(&chat, text)], NOW);
    }
    stale.pane_mut("p1").unwrap().draft = None;
    poll_drafts(&mut stale, &mut store, &[], NOW + 1);
    assert_eq!(store.record(&chat).unwrap().draft, "same");
    poll_drafts(&mut writer, &mut store, &[], NOW + 2);
    assert!(store.record(&chat).is_none());
}

#[test]
fn a_legacy_restore_survives_shelving_without_reclaiming_a_newer_record() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let chat = target("p1", A);
    let file = serde_json::json!({"version": 1, "records": [{
        "target": chat, "epoch": epoch(2), "draft": "legacy", "attachments": [],
        "unanswered": [{"text": "old", "attachments": [], "created_ms": NOW}],
        "updated_ms": NOW,
    }]});
    fs::write(&path, file.to_string()).unwrap();
    let mut store = Store::at(Some(path), NOW);
    let mut writer = chats_showing(&chat);
    let mut stale = chats_showing(&chat);
    assert!(writer.restore_drafts(&store));
    poll_drafts(&mut stale, &mut store, &[], NOW + 1);
    assert_eq!(store.fit_count, 0, "connecting is not a draft edit");
    writer.pane_mut("p1").unwrap().draft = None;
    poll_drafts(&mut writer, &mut store, &[drafted(&chat, "new")], NOW + 2);
    stale.reconcile(vec![], Instant::now(), &mut closed());
    stale.save_drafts(&mut store, &[], NOW + 3).unwrap();
    stale.reconcile(vec![chat.clone()], Instant::now(), &mut closed());
    poll_drafts(&mut stale, &mut store, &[], NOW + 4);
    assert_eq!(store.record(&chat).unwrap().draft, "new");
    let pane = stale.pane_mut("p1").unwrap();
    pane.outbox = Default::default();
    pane.draft = None;
    poll_drafts(&mut stale, &mut store, &[], NOW + 5);
    assert_eq!(store.record(&chat).unwrap().draft, "new");
}

#[test]
fn a_restored_holder_can_discard_its_last_legacy_prompt_just_before_leaving() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let chat = target("p1", A);
    let file = serde_json::json!({"version": 1, "records": [{
        "target": chat, "draft": "", "attachments": [], "updated_ms": NOW,
        "unanswered": [{"text": "old", "attachments": ["mine"], "created_ms": NOW}],
    }]});
    fs::write(&path, file.to_string()).unwrap();
    let mut store = Store::at(Some(path.clone()), NOW);
    let mut holder = chats_showing(&chat);
    let mut stale = chats_showing(&chat);
    holder.restore_drafts(&store);
    stale.restore_drafts(&store);
    let pane = holder.pane_mut("p1").unwrap();
    let id = pane.outbox.held().next().unwrap().id;
    assert!(pane.outbox.discard(id));
    holder.reconcile(vec![], Instant::now(), &mut closed());
    holder.save_drafts(&mut store, &[], NOW + 1).unwrap();
    assert!(store.record(&chat).is_none());
    poll_drafts(&mut stale, &mut store, &[], NOW + 2);
    store.finish();
    assert!(
        draft_store::parse(&fs::read(path).unwrap(), NOW + 2)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_returning_shelf_cannot_republish_an_expired_snapshot() {
    let chat = target("p1", A);
    let mut store = Store::default();
    let mut chats = chats_showing(&chat);
    chats.pane_mut("p1").unwrap().draft = Some("left behind".into());
    chats.reconcile(vec![], Instant::now(), &mut closed());
    chats.save_drafts(&mut store, &[], NOW).unwrap();
    assert!(store.record(&chat).is_some());
    let later = NOW + RETENTION_MS + 1;
    chats.save_drafts(&mut store, &[], later).unwrap();
    assert!(store.record(&chat).is_none());
    chats.reconcile(vec![chat.clone()], Instant::now(), &mut closed());
    poll_drafts(&mut chats, &mut store, &[], later + 1);
    assert!(store.record(&chat).is_none());
    chats.pane_mut("p1").unwrap().draft = Some("edited".into());
    poll_drafts(&mut chats, &mut store, &[], later + 2);
    assert_eq!(store.record(&chat).unwrap().draft, "edited");
}

#[test]
fn a_late_acceptance_cannot_replace_another_windows_draft_or_files() {
    let chat = target("p1", A);
    let mut store = Store::default();
    let mut first = chats_showing(&chat);
    let mut second = chats_showing(&chat);
    second.restore_drafts(&store);
    let pending = CommandId::random();
    let pane = first.pane_mut("p1").unwrap();
    pane.attachments.push("old visible".into());
    pane.parked.push("old parked".into());
    pane.outbox.hold(
        &chat,
        Some(epoch(1)),
        pending,
        "pending".into(),
        vec![Attachment {
            path: "old sent".into(),
        }],
        NOW,
    );
    poll_drafts(&mut first, &mut store, &[drafted(&chat, "one")], NOW);
    let pane = second.pane_mut("p1").unwrap();
    pane.attachments.push("new visible".into());
    pane.parked.push("new parked".into());
    let owed = sent("new prompt", &["new sent"], NOW);
    pane.outbox.restore(held(&owed, &chat));
    poll_drafts(&mut second, &mut store, &[drafted(&chat, "two")], NOW);
    let fits = store.fit_count;
    first
        .pane_mut("p1")
        .unwrap()
        .outbox
        .apply(vec![(pending, Delivery::Accepted)]);
    for now in [NOW + 1, NOW + 2] {
        poll_drafts(&mut first, &mut store, &[drafted(&chat, "one")], now);
        poll_drafts(&mut second, &mut store, &[drafted(&chat, "two")], now);
    }
    let saved = store.record(&chat).unwrap();
    assert_eq!(saved.draft, "two");
    assert_eq!(saved.attachments, [PathBuf::from("new visible")]);
    assert_eq!(saved.parked, [PathBuf::from("new parked")]);
    assert_eq!(saved.unanswered, [owed]);
    assert_eq!(store.fit_count, fits);

    // Submitting a new prompt from the stale pane is a real local change.
    let pane = first.pane_mut("p1").unwrap();
    let next = CommandId::random();
    pane.outbox
        .hold(&chat, None, next, "next".into(), vec![], NOW + 3);
    poll_drafts(&mut first, &mut store, &[drafted(&chat, "one")], NOW + 3);
    assert_eq!(store.record(&chat).unwrap().unanswered[0].text, "next");
    first
        .pane_mut("p1")
        .unwrap()
        .outbox
        .apply(vec![(next, Delivery::Accepted)]);
    poll_drafts(&mut first, &mut store, &[drafted(&chat, "one")], NOW + 4);
    let saved = store.record(&chat).unwrap();
    assert!(saved.unanswered.is_empty());
    assert_eq!(saved.draft, "one");
}

#[test]
fn blank_polls_cannot_expire_an_open_revision_in_either_poll_order() {
    let chat = target("p1", A);
    let later = NOW + RETENTION_MS + 1;
    for blank_first in [true, false] {
        let mut store = Store::default();
        let mut blank = chats_showing(&chat);
        blank.restore_drafts(&store);
        let mut writer = chats_showing(&chat);
        writer.pane_mut("p1").unwrap().draft = Some("open".into());
        poll_drafts(&mut writer, &mut store, &[], NOW);
        let fits = store.fit_count;
        if blank_first {
            poll_drafts(&mut blank, &mut store, &[], later);
        }
        poll_drafts(&mut writer, &mut store, &[], later);
        poll_drafts(&mut blank, &mut store, &[], later);
        assert_eq!(store.record(&chat).unwrap().updated_ms, NOW);
        assert_eq!(store.fit_count, fits);
        drop(writer);
        poll_drafts(&mut blank, &mut store, &[], later + 1);
        assert!(store.record(&chat).is_none());
    }
}

#[test]
fn restored_and_reopened_panes_hold_a_revision_but_saved_shelves_do_not() {
    let chat = target("p1", A);
    let mut store = Store::default();
    let mut writer = chats_showing(&chat);
    writer.pane_mut("p1").unwrap().draft = Some("open".into());
    poll_drafts(&mut writer, &mut store, &[], NOW);
    let mut reader = chats_showing(&chat);
    assert!(reader.restore_drafts(&store));
    writer.reconcile(vec![], Instant::now(), &mut closed());
    writer.save_drafts(&mut store, &[], NOW + 1).unwrap();
    let later = NOW + RETENTION_MS + 1;
    writer.save_drafts(&mut store, &[], later).unwrap();
    assert!(store.record(&chat).is_some());
    writer.reconcile(vec![chat.clone()], Instant::now(), &mut closed());
    drop(reader);
    let mut blank = Chats::default();
    poll_drafts(&mut blank, &mut store, &[], later + 1);
    assert!(store.record(&chat).is_some());
    writer.reconcile(vec![], Instant::now(), &mut closed());
    writer.save_drafts(&mut store, &[], later + 2).unwrap();
    poll_drafts(&mut blank, &mut store, &[], later + 3);
    assert!(store.record(&chat).is_none());
}

#[test]
fn an_unfitted_live_draft_can_fit_again_after_a_blank_poll() {
    let old = target("old", A);
    let new = target("new", A);
    let mut store = Store::default();
    let mut writer = chats_showing(&old);
    writer.reconcile(
        vec![old.clone(), new.clone()],
        Instant::now(),
        &mut closed(),
    );
    let escaped = "\u{1}".repeat(MAX_TEXT_BYTES);
    let owed = sent(&escaped, &["sent"], NOW);
    for (offset, chat) in [(0, &old), (1, &new)] {
        let pane = writer.pane_mut(&chat.pane_id).unwrap();
        pane.draft = Some(escaped.clone());
        pane.outbox.restore(held(&owed, chat));
        pane.outbox.restore(held(&owed, chat));
        poll_drafts(&mut writer, &mut store, &[], NOW + offset);
    }
    assert!(store.record(&old).is_none());
    assert!(store.record(&new).is_some());
    let fits = store.fit_count;
    poll_drafts(&mut Chats::default(), &mut store, &[], NOW + 2);
    let pane = writer.pane_mut("new").unwrap();
    pane.draft = None;
    pane.outbox = Default::default();
    poll_drafts(&mut writer, &mut store, &[], NOW + 3);
    assert!(store.record(&new).is_none());
    let saved = store.record(&old).unwrap();
    assert_eq!(saved.draft, escaped);
    assert_eq!(saved.updated_ms, NOW);
    assert_eq!(saved.unanswered, [owed.clone(), owed]);
    assert_eq!(store.fit_count, fits + 1);
}
