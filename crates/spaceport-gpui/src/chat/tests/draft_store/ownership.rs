// ABOUTME: Exercises independent window drafts for the same exact chat target.
// ABOUTME: Only the holder of a saved revision can replace or clear it.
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
    assert!(reopened.restore_drafts(&store, NOW + 3));
    assert!(!reopened.restore_drafts(&store, NOW + 3));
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
fn each_window_edits_and_clears_only_its_own_record() {
    let chat = target("p1", A);
    let mut store = Store::default();
    let mut first = chats_showing(&chat);
    let mut second = chats_showing(&chat);
    poll_drafts(&mut first, &mut store, &[drafted(&chat, "one")], NOW);
    assert!(!second.restore_drafts(&store, NOW));
    poll_drafts(&mut second, &mut store, &[drafted(&chat, "two")], NOW + 1);
    let other = store.record(&chat).unwrap().clone();
    assert_eq!(other.draft, "two");
    let fits = store.fit_count;
    for now in [NOW + 2, NOW + 3] {
        poll_drafts(&mut first, &mut store, &[drafted(&chat, "one")], now);
        poll_drafts(&mut second, &mut store, &[drafted(&chat, "two")], now);
    }
    assert_eq!(store.fit_count, fits);
    first
        .pane_mut("p1")
        .unwrap()
        .attachments
        .push("file".into());
    poll_drafts(&mut first, &mut store, &[drafted(&chat, "one")], NOW + 4);
    let saved = store.record(&chat).unwrap();
    assert_eq!(saved.draft, "one");
    assert_eq!(saved.attachments, [PathBuf::from("file")]);
    first.pane_mut("p1").unwrap().attachments.clear();
    poll_drafts(&mut first, &mut store, &[], NOW + 5);
    assert_eq!(store.record(&chat), Some(&other));
    poll_drafts(&mut second, &mut store, &[], NOW + 6);
    assert!(store.record(&chat).is_none());
}

#[test]
fn identical_words_and_timestamps_still_have_separate_owners() {
    let chat = target("p1", A);
    let mut store = Store::default();
    let mut first = chats_showing(&chat);
    let mut second = chats_showing(&chat);
    second.restore_drafts(&store, NOW);
    poll_drafts(&mut first, &mut store, &[drafted(&chat, "same")], NOW);
    poll_drafts(&mut second, &mut store, &[drafted(&chat, "same")], NOW);
    poll_drafts(&mut second, &mut store, &[], NOW + 1);
    assert_eq!(store.record(&chat).unwrap().draft, "same");
    assert!(!chats_showing(&chat).restore_drafts(&store, NOW + 1));
    poll_drafts(&mut first, &mut store, &[], NOW + 2);
    assert!(store.record(&chat).is_none());
}

#[test]
fn restart_claims_whole_records_newest_first_before_and_after_an_edit_or_clear() {
    let chat = target("p1", A);
    for clear in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("chat-drafts.json");
        let mut store = Store::at(Some(path.clone()), NOW);
        let mut first = chats_showing(&chat);
        let mut second = chats_showing(&chat);
        for (window, name, stamp) in [(&mut first, "one", NOW), (&mut second, "two", NOW + 1)] {
            assert!(!window.restore_drafts(&store, stamp));
            let pane = window.pane_mut("p1").unwrap();
            pane.attachments.push(format!("{name} visible").into());
            pane.parked.push(format!("{name} parked").into());
            pane.outbox.hold(
                &chat,
                Some(epoch(stamp.into())),
                CommandId::random(),
                format!("{name} pending"),
                vec![Attachment {
                    path: format!("{name} sent"),
                }],
                stamp,
            );
            window
                .save_drafts(&mut store, &[drafted(&chat, name)], stamp)
                .unwrap();
        }
        store.finish();
        let mut store = Store::at(Some(path.clone()), NOW + 2);
        let mut newest = chats_showing(&chat);
        assert!(newest.restore_drafts(&store, NOW + 2));
        assert_recovered(&newest, "two", NOW + 1);
        let pane = newest.pane_mut("p1").unwrap();
        pane.draft = None;
        if clear {
            pane.outbox = Default::default();
            pane.attachments.clear();
            pane.parked.clear();
        }
        let text = if clear { "" } else { "edited" };
        poll_drafts(&mut newest, &mut store, &[drafted(&chat, text)], NOW + 3);
        let mut older = chats_showing(&chat);
        assert!(older.restore_drafts(&store, NOW + 3));
        assert_recovered(&older, "one", NOW);
        assert!(!chats_showing(&chat).restore_drafts(&store, NOW + 3));
        store.finish();
        let records = draft_store::parse(&fs::read(path).unwrap(), NOW + 4).unwrap();
        let words: Vec<_> = records.iter().map(|record| record.draft.as_str()).collect();
        if clear {
            assert_eq!(words, ["one"]);
        } else {
            assert_eq!(words, ["edited", "one"]);
        }
        assert_eq!(records.last().unwrap().updated_ms, NOW);
    }
}

fn assert_recovered(window: &Chats, name: &str, stamp: u64) {
    let pane = window.pane("p1").unwrap();
    assert_eq!(pane.draft.as_deref(), Some(name));
    assert_eq!(pane.attachments, [PathBuf::from(format!("{name} visible"))]);
    assert_eq!(pane.parked, [PathBuf::from(format!("{name} parked"))]);
    let mut owed = sent(
        &format!("{name} pending"),
        &[&format!("{name} sent")],
        stamp,
    );
    owed.epoch = Some(epoch(stamp.into()));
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

#[gpui::test]
fn a_second_composer_restores_its_own_record_after_the_first_edits(cx: &mut TestAppContext) {
    restart_composers(cx, "edited");
}

#[gpui::test]
fn a_second_composer_restores_its_own_record_after_the_first_clears(cx: &mut TestAppContext) {
    restart_composers(cx, "");
}

fn restart_composers(cx: &mut TestAppContext, edit: &str) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let chat = target("w1:p1", A);
    let now = now_ms();
    let [older, newer] = [("one", now - 2), ("two", now - 1)].map(|(name, stamp)| {
        let mut pending = sent(
            &format!("{name} pending"),
            &[&format!("{name} sent")],
            stamp,
        );
        pending.epoch = Some(epoch(stamp.into()));
        draft_store::Record {
            attachments: vec![format!("{name} visible").into()],
            draft: name.into(),
            epoch: pending.epoch,
            parked: vec![format!("{name} parked").into()],
            target: chat.clone(),
            unanswered: vec![pending],
            updated_ms: stamp,
        }
    });
    let mut store = Store::at(Some(path.clone()), now);
    store
        .write(
            &[chat.clone(), chat.clone()],
            vec![older.clone(), newer.clone()],
            now,
        )
        .unwrap();
    store.finish();

    let restarted = Store::at(Some(path.clone()), now);
    let drain = shutdown::install(restarted, cx);
    let (first, _first_peer, first_cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _first_stream = attach_with(&first, &program, idle(), first_cx);
    let first_id = assert_restored_composer(&first, first_cx, &newer);
    first.update(first_cx, |view, cx| {
        let pane = view.chats.pane_mut(&chat.pane_id).unwrap();
        if edit.is_empty() {
            pane.attachments.clear();
            pane.parked.clear();
            assert!(pane.outbox.discard(first_id));
        }
        let composer = pane.composer.as_ref().unwrap();
        composer.update(cx, |input, cx| input.set_text_at(edit, edit.len(), cx));
    });
    poll(&first, &program, first_cx);
    assert_eq!(composer_text(&first, first_cx), edit);
    first.read_with(first_cx, |_, cx| {
        let saved = Store::of(cx).unwrap().record(&chat).unwrap();
        assert_eq!(
            saved.draft,
            if edit.is_empty() { &older.draft } else { edit }
        );
    });

    let (second, _second_peer, second_cx) = open(cx, ConnectTarget::Local);
    let _second_stream = attach_with(&second, &program, idle(), second_cx);
    let second_id = assert_restored_composer(&second, second_cx, &older);
    assert_ne!(first_id, second_id);
    second_cx.cx.update(|cx| cx.shutdown());
    drain.finish();
    let records = draft_store::parse(&fs::read(path).unwrap(), now).unwrap();
    if edit.is_empty() {
        assert_eq!(records, [older]);
    } else {
        let edited = draft_store::Record {
            draft: edit.into(),
            updated_ms: records[0].updated_ms,
            ..newer
        };
        assert_eq!(records, [edited, older]);
    }
}

fn assert_restored_composer(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    expected: &draft_store::Record,
) -> CommandId {
    assert_eq!(composer_text(view, cx), expected.draft);
    view.read_with(cx, |view, _| {
        let pane = view.chats.pane(&expected.target.pane_id).unwrap();
        assert_eq!(pane.target, expected.target);
        assert_eq!(pane.attachments, expected.attachments);
        assert_eq!(pane.parked, expected.parked);
        assert_eq!(
            pane.outbox.held().map(Recovery::of).collect::<Vec<_>>(),
            expected.unanswered
        );
        let pending = pane.outbox.held().next().unwrap();
        assert_eq!(pending.target, expected.target);
        assert_eq!(pending.delivery, Delivery::Uncertain);
        pending.id
    })
}

#[test]
fn equal_time_claims_follow_file_order_and_only_the_unclaimed_copy_expires() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let chat = target("p1", A);
    // The file deliberately disagrees with the size and byte order of fresh quit edits.
    let records =
        [("older", NOW), ("z-first", NOW + 1), ("a-next", NOW + 1)].map(|(draft, updated_ms)| {
            serde_json::json!({"target": chat, "draft": draft, "updated_ms": updated_ms,
            "attachments": [], "unanswered": []})
        });
    fs::write(
        &path,
        serde_json::json!({"version": 1, "records": records}).to_string(),
    )
    .unwrap();
    let mut store = Store::at(Some(path), NOW + 1);
    let mut first = chats_showing(&chat);
    let mut second = chats_showing(&chat);
    assert!(first.restore_drafts(&store, NOW + 1));
    assert!(second.restore_drafts(&store, NOW + 1));
    assert_eq!(first.pane("p1").unwrap().draft.as_deref(), Some("z-first"));
    assert_eq!(second.pane("p1").unwrap().draft.as_deref(), Some("a-next"));
    poll_drafts(&mut first, &mut store, &[], NOW + RETENTION_MS + 1);
    assert!(!chats_showing(&chat).restore_drafts(&store, NOW + RETENTION_MS + 1));
    drop(second);
    let mut reopened = chats_showing(&chat);
    assert!(reopened.restore_drafts(&store, NOW + RETENTION_MS + 1));
    assert_eq!(
        reopened.pane("p1").unwrap().draft.as_deref(),
        Some("a-next")
    );
}

#[test]
fn claim_checks_the_retention_boundary_even_without_an_intervening_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let chat = target("p1", A);
    let mut store = Store::at(Some(path.clone()), NOW);
    let mut writer = chats_showing(&chat);
    poll_drafts(&mut writer, &mut store, &[drafted(&chat, "unsent")], NOW);
    store.finish();

    let boundary = NOW + RETENTION_MS;
    for claimed in [false, true] {
        let store = Store::at(Some(path.clone()), NOW);
        if claimed {
            let mut owner = chats_showing(&chat);
            assert!(owner.restore_drafts(&store, boundary));
            assert_eq!(owner.pane("p1").unwrap().draft.as_deref(), Some("unsent"));
        }
        // The record was either never claimed, or just released by its owner.
        assert!(store.record(&chat).is_some());
        assert!(!chats_showing(&chat).restore_drafts(&store, boundary + 1));
    }
}

#[test]
fn a_legacy_record_is_claimed_once_and_released_with_its_shelf() {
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
    let mut blank = chats_showing(&chat);
    assert!(writer.restore_drafts(&store, NOW));
    assert!(!poll_drafts(&mut blank, &mut store, &[], NOW + 1));
    assert!(blank.pane("p1").unwrap().outbox.held().next().is_none());
    assert_eq!(store.fit_count, 0, "connecting is not a draft edit");
    writer.reconcile(vec![], Instant::now(), &mut closed());
    writer.save_drafts(&mut store, &[], NOW + 2).unwrap();
    assert!(!chats_showing(&chat).restore_drafts(&store, NOW + 2));
    drop(writer);
    let mut reopened = chats_showing(&chat);
    assert!(reopened.restore_drafts(&store, NOW + 2));
    let pane = reopened.pane("p1").unwrap();
    assert_eq!(pane.draft.as_deref(), Some("legacy"));
    let prompt = pane.outbox.held().next().unwrap();
    assert_eq!(prompt.delivery, Delivery::Uncertain);
    assert_eq!(prompt.epoch, None);
    assert_eq!(store.record(&chat).unwrap().epoch, Some(epoch(2)));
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
    let mut blank = chats_showing(&chat);
    holder.restore_drafts(&store, NOW);
    blank.restore_drafts(&store, NOW);
    assert!(blank.pane("p1").unwrap().outbox.held().next().is_none());
    let pane = holder.pane_mut("p1").unwrap();
    let id = pane.outbox.held().next().unwrap().id;
    assert!(pane.outbox.discard(id));
    holder.reconcile(vec![], Instant::now(), &mut closed());
    holder.save_drafts(&mut store, &[], NOW + 1).unwrap();
    assert!(store.record(&chat).is_none());
    poll_drafts(&mut blank, &mut store, &[], NOW + 2);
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
    second.restore_drafts(&store, NOW);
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
    assert_eq!(saved.draft, "one");
    assert_eq!(saved.attachments, [PathBuf::from("old visible")]);
    assert_eq!(saved.parked, [PathBuf::from("old parked")]);
    assert!(saved.unanswered.is_empty());
    assert_eq!(store.fit_count, fits + 1);
    drop(second);
    let mut other = chats_showing(&chat);
    assert!(other.restore_drafts(&store, NOW + 2));
    let saved = other.pane("p1").unwrap();
    assert_eq!(saved.draft.as_deref(), Some("two"));
    assert_eq!(saved.attachments, [PathBuf::from("new visible")]);
    assert_eq!(saved.parked, [PathBuf::from("new parked")]);
    assert_eq!(
        saved.outbox.held().map(Recovery::of).collect::<Vec<_>>(),
        [owed]
    );

    // Submitting a new prompt from the first pane is a real local change.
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
        blank.restore_drafts(&store, NOW);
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
fn a_reopened_shelf_protects_only_its_own_revision_from_expiry() {
    let chat = target("p1", A);
    let mut store = Store::default();
    let mut writer = chats_showing(&chat);
    writer.pane_mut("p1").unwrap().draft = Some("open".into());
    poll_drafts(&mut writer, &mut store, &[], NOW);
    writer.reconcile(vec![], Instant::now(), &mut closed());
    writer.save_drafts(&mut store, &[], NOW + 1).unwrap();
    let mut reader = chats_showing(&chat);
    assert!(!reader.restore_drafts(&store, NOW + 1));
    poll_drafts(&mut reader, &mut store, &[drafted(&chat, "other")], NOW + 2);
    writer.reconcile(vec![chat.clone()], Instant::now(), &mut closed());
    let later = NOW + RETENTION_MS + 3;
    poll_drafts(&mut writer, &mut store, &[], later);
    assert_eq!(writer.pane("p1").unwrap().draft.as_deref(), Some("open"));
    assert_eq!(store.record(&chat).unwrap().draft, "other");
    writer.reconcile(vec![], Instant::now(), &mut closed());
    writer.save_drafts(&mut store, &[], later + 1).unwrap();
    poll_drafts(
        &mut reader,
        &mut store,
        &[drafted(&chat, "other")],
        later + 2,
    );
    drop(writer);
    assert!(
        !chats_showing(&chat).restore_drafts(&store, later + 2),
        "shelf expired"
    );
    assert_eq!(store.record(&chat).unwrap().draft, "other");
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
