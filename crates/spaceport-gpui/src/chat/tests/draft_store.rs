// ABOUTME: Exercises the drafts and unanswered prompts a restart saves.
// ABOUTME: Covers exact targets, expiry, damaged files, write failures, and cleanup.
use super::{
    overlay::{attach_with, open, poll},
    *,
};
use crate::SpaceportWindow;
use crate::chat::{
    chats::MAX_RETAINED,
    draft_store::{
        self, Drafted, MAX_FILE_BYTES, MAX_FILES, MAX_TEXT_BYTES, RETENTION_MS, Recovery, Store,
    },
    outgoing::{MAX_UNANSWERED, Submission},
    session::Delivery,
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use spaceport_chat_protocol::{Attachment, CommandId};
use spaceport_client::ConnectTarget;
use std::{fs, path::Path};

/// A passed millisecond, so every stamp in these tests is chosen, not read.
const NOW: u64 = 1_700_000_000_000;
/// The endpoints two chats of one pane are told apart by.
const A: &str = "0123456789abcdef0123456789abcdef";
const B: &str = "fedcba9876543210fedcba9876543210";

/// The greeting and snapshot a program answers a connection with.
fn idle() -> ServerMessage {
    snapshot(cursor(1, 0), vec![agent(1, "Ready.")])
}

fn target(pane: &str, endpoint: &str) -> Target {
    Target {
        pane_id: pane.into(),
        route: Route::Local,
        source: Source::Program(endpoint.parse().unwrap()),
        surface: Surface::Herdr,
    }
}

fn epoch(n: u128) -> uuid::Uuid {
    uuid::Uuid::from_u128(n)
}

fn drafted(target: &Target, text: &str) -> Drafted {
    Drafted {
        target: target.clone(),
        text: text.into(),
    }
}

/// The record one rescued prompt leaves, with the stamp it was sent at.
fn sent(text: &str, files: &[&str], created_ms: u64) -> Recovery {
    Recovery {
        attachments: files.iter().map(PathBuf::from).collect(),
        created_ms,
        text: text.into(),
    }
}

/// A connector that answers every attempt with a closed program, so a pane
/// exists for a target without a program behind it.
fn closed() -> impl FnMut(&Target, Option<Cursor>) -> Result<spaceport_chat_core::link::Link> {
    |_: &Target, _: Option<Cursor>| Err(Error::Attach(spaceport_chat_core::Error::Closed))
}

/// The prompt one saved record hands back, as the launch that reads it holds it.
fn held(record: &Recovery, target: &Target) -> Submission {
    record.submission(target, Some(epoch(1)))
}

/// One poll's two passes: a chat takes back what an earlier launch saved for
/// it, then the window hands the store what its chats hold. Says whether a
/// draft came back.
fn poll_drafts(chats: &mut Chats, store: &mut Store, drafted: &[Drafted], now_ms: u64) -> bool {
    let recalled = chats.restore_drafts(store);
    chats.save_drafts(store, drafted, now_ms).unwrap();
    recalled
}

/// A window whose chats hold `target` and nothing else.
fn chats_showing(target: &Target) -> Chats {
    let mut chats = Chats::default();
    let mut connect = closed();
    chats.reconcile(vec![target.clone()], Instant::now(), &mut connect);
    chats
}

/// What the first chat's composer holds, as a person reads it.
fn composer_text(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| {
        view.chats
            .panes()
            .next()
            .and_then(|pane| pane.composer.clone())
            .map(|input| input.read(cx).text().to_owned())
            .unwrap_or_default()
    })
}

/// The files the first chat's composer would send.
fn composer_files(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Vec<PathBuf> {
    view.read_with(cx, |view, _| {
        view.chats
            .panes()
            .next()
            .map(|pane| pane.attachments.clone())
            .unwrap_or_default()
    })
}

/// The target of the one chat `open` made.
fn shown_target(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Target {
    view.read_with(cx, |view, _| {
        view.chats.panes().next().expect("a chat").target.clone()
    })
}

/// Installs a store that answers only now, holding `record` for its target.
fn install_record(record: draft_store::Record, cx: &mut TestAppContext) {
    let target = record.target.clone();
    cx.update(|cx| {
        let mut store = Store::at(None, NOW);
        store
            .write(std::slice::from_ref(&target), vec![record], NOW)
            .unwrap();
        store.install(cx);
    });
}

/// The records the file at `path` holds now, as a fresh launch reads them.
fn restored(path: &Path, now_ms: u64) -> Vec<(Target, String, Vec<Recovery>)> {
    let store = Store::at(Some(path.to_owned()), now_ms);
    [target("p1", A), target("p1", B)]
        .iter()
        .filter_map(|target| store.record(target))
        .map(|record| {
            (
                record.target.clone(),
                record.draft.clone(),
                record.unanswered.clone(),
            )
        })
        .collect()
}

#[test]
fn two_failed_sends_and_a_newer_draft_come_back_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let first = target("p1", A);
    let mut chats = chats_showing(&first);
    let pane = chats.pane_mut("p1").unwrap();
    pane.outbox
        .restore(held(&sent("first", &["/work/one.md"], NOW - 2_000), &first));
    pane.outbox.restore(held(
        &sent("second", &["/work/two.png"], NOW - 1_000),
        &first,
    ));
    pane.attachments.push(PathBuf::from("/work/draft.md"));
    let mut store = Store::at(Some(path.clone()), NOW);
    poll_drafts(
        &mut chats,
        &mut store,
        &[drafted(&first, "A newer draft")],
        NOW,
    );
    store.finish();

    // The next launch opens the same pane and takes back what it left.
    let mut chats = chats_showing(&first);
    let mut store = Store::at(Some(path.clone()), NOW + 1_000);
    assert!(poll_drafts(&mut chats, &mut store, &[], NOW + 1_000));
    let pane = chats.pane_mut("p1").unwrap();
    assert_eq!(pane.draft.take().as_deref(), Some("A newer draft"));
    assert_eq!(pane.attachments, [PathBuf::from("/work/draft.md")]);
    // Both failed sends wait for a person, and the chat never connected: a
    // restored prompt is only ever taken back, never sent again.
    let waiting: Vec<_> = pane
        .outbox
        .unanswered()
        .map(|submission| (submission.text.clone(), submission.delivery))
        .collect();
    assert_eq!(
        waiting,
        [
            ("first".to_owned(), Delivery::Uncertain),
            ("second".to_owned(), Delivery::Uncertain),
        ]
    );
    assert!(!pane.has_link());
    // The draft the file keeps is the one the person wrote last.
    assert_eq!(
        restored(&path, NOW + 1_000)
            .first()
            .map(|(_, draft, _)| draft.as_str()),
        Some("A newer draft")
    );
}

#[test]
fn a_saved_draft_is_never_offered_to_another_target() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let first = target("p1", A);
    let mut chats = chats_showing(&first);
    let pane = chats.pane_mut("p1").unwrap();
    pane.outbox
        .restore(held(&sent("Keep me", &[], NOW - 1_000), &first));
    pane.attachments.push(PathBuf::from("/work/draft.md"));
    let mut store = Store::at(Some(path.clone()), NOW);
    poll_drafts(
        &mut chats,
        &mut store,
        &[drafted(&first, "Keep me too")],
        NOW,
    );
    store.finish();

    // Another program in the same pane is a replacement, not a return.
    let mut store = Store::at(Some(path.clone()), NOW);
    let mut chats = chats_showing(&target("p1", B));
    assert!(!poll_drafts(&mut chats, &mut store, &[], NOW));
    let pane = chats.pane_mut("p1").unwrap();
    assert_eq!(pane.draft, None);
    assert!(pane.attachments.is_empty());
    assert!(pane.outbox.submissions.is_empty());
    // So is the same program reached on another host.
    let elsewhere = Target {
        route: Route::Ssh("box".into()),
        ..first.clone()
    };
    let mut chats = chats_showing(&elsewhere);
    assert!(!poll_drafts(&mut chats, &mut store, &[], NOW));
    assert!(chats.pane("p1").unwrap().outbox.submissions.is_empty());
    // The record still belongs to the target it was made for.
    let mut chats = chats_showing(&first);
    assert!(poll_drafts(&mut chats, &mut store, &[], NOW));
    assert_eq!(
        chats.pane_mut("p1").unwrap().draft.take().as_deref(),
        Some("Keep me too")
    );
}

#[test]
fn an_untouched_record_expires_and_an_open_chat_keeps_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let first = target("p1", A);
    let mut store = Store::at(Some(path.clone()), NOW);
    store
        .write(
            std::slice::from_ref(&first),
            vec![draft_store::Record {
                attachments: Vec::new(),
                draft: "Half a thought".into(),
                epoch: None,
                target: first.clone(),
                unanswered: Vec::new(),
                updated_ms: NOW,
            }],
            NOW,
        )
        .unwrap();
    store.finish();

    // A launch inside the week reads it back.
    assert_eq!(restored(&path, NOW + RETENTION_MS).len(), 1);
    // A launch after it does not: nobody touched the record for that long.
    assert!(restored(&path, NOW + RETENTION_MS + 1).is_empty());

    // An open chat keeps its draft whatever the file's age: the file is a
    // copy of what the chat holds, not its only one.
    let mut chats = chats_showing(&first);
    let mut store = Store::at(Some(path.clone()), NOW + RETENTION_MS + 1);
    poll_drafts(
        &mut chats,
        &mut store,
        &[drafted(&first, "Still here")],
        NOW + RETENTION_MS + 1,
    );
    store.finish();
    assert_eq!(
        restored(&path, NOW + RETENTION_MS + 1)
            .first()
            .map(|(_, draft, _)| draft.as_str()),
        Some("Still here")
    );
}

#[test]
fn damaged_or_foreign_files_start_empty_and_are_kept_aside() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    fs::write(&path, b"{\"records\": [").unwrap();
    assert!(
        Store::at(Some(path.clone()), NOW)
            .record(&target("p1", A))
            .is_none()
    );
    assert_eq!(kept_beside(dir.path(), "chat-drafts.json.rejected-"), 1);

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    fs::write(&path, br#"{"records":[],"version":99}"#).unwrap();
    let bytes = fs::read(&path).unwrap();
    assert!(matches!(
        draft_store::parse(&bytes, NOW),
        Err(draft_store::Error::Version {
            current: 1,
            found: 99
        })
    ));
    assert!(
        Store::at(Some(path.clone()), NOW)
            .record(&target("p1", A))
            .is_none()
    );
    assert_eq!(kept_beside(dir.path(), "chat-drafts.json.rejected-"), 1);
}

/// How many files in `dir` start with `prefix`.
fn kept_beside(dir: &Path, prefix: &str) -> usize {
    fs::read_dir(dir)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix))
        .count()
}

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

#[test]
fn a_write_that_cannot_finish_says_so_without_the_words() {
    // A file where the folder would be: the worker cannot make the folder.
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("state");
    fs::write(&folder, b"not a folder").unwrap();
    let mut store = Store::at(Some(folder.join("chat-drafts.json")), NOW);
    let first = target("p1", A);
    let record = draft_store::Record {
        attachments: vec![PathBuf::from("/work/secret-plan.md")],
        draft: "Meet me at the pier at noon".into(),
        epoch: None,
        target: first.clone(),
        unanswered: Vec::new(),
        updated_ms: NOW,
    };
    // The save is handed to the worker, so the chat is never asked to wait;
    // the launch keeps the record it could not write, and the failure names
    // no draft word and no file.
    store
        .write(std::slice::from_ref(&first), vec![record], NOW)
        .unwrap();
    assert_eq!(
        store.record(&first).map(|record| record.draft.as_str()),
        Some("Meet me at the pier at noon")
    );
    // Its worker met the same folder and ends without writing anything.
    store.finish();
    assert!(!folder.join("chat-drafts.json").exists());
}

#[test]
fn a_record_too_large_for_the_file_is_refused_and_says_sizes_only() {
    // Control characters escape to six bytes each, so nine long texts make one
    // record larger than the whole file may hold.
    let escaped = "\u{1}".repeat(MAX_TEXT_BYTES);
    let record = draft_store::Record {
        attachments: Vec::new(),
        draft: escaped.clone(),
        epoch: None,
        target: target("p1", A),
        unanswered: (0..MAX_UNANSWERED)
            .map(|_| Recovery {
                attachments: Vec::new(),
                created_ms: NOW,
                text: escaped.clone(),
            })
            .collect(),
        updated_ms: NOW,
    };
    let owned = [record.target.clone()];
    let mut store = Store::at(None, NOW);
    let error = store.write(&owned, vec![record], NOW).unwrap_err();
    assert!(
        matches!(error, draft_store::Error::Size { limit, .. } if limit == MAX_FILE_BYTES),
        "{error:?}"
    );
}

#[test]
fn a_set_too_large_for_the_file_keeps_its_newest_records() {
    let long = "y".repeat(MAX_TEXT_BYTES);
    let records: Vec<_> = (0..MAX_RETAINED)
        .map(|index| draft_store::Record {
            attachments: vec![PathBuf::from("/w/long-file-name.md"); MAX_FILES],
            draft: long.clone(),
            epoch: None,
            target: target(&format!("p{index}"), A),
            unanswered: (0..4)
                .map(|_| Recovery {
                    attachments: Vec::new(),
                    created_ms: NOW,
                    text: long.clone(),
                })
                .collect(),
            updated_ms: NOW + index as u64,
        })
        .collect();
    let owned: Vec<Target> = records.iter().map(|record| record.target.clone()).collect();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let mut store = Store::at(Some(path.clone()), NOW);
    store.write(&owned, records, NOW).unwrap();
    store.finish();
    // The file holds what it has room for, and the newest record is one of
    // them: the oldest go first.
    let bytes = fs::read(&path).unwrap();
    assert!(bytes.len() as u64 <= MAX_FILE_BYTES);
    let kept = draft_store::parse(&bytes, NOW).unwrap();
    assert!(
        !kept.is_empty() && kept.len() < MAX_RETAINED,
        "{}",
        kept.len()
    );
    assert_eq!(
        kept.iter()
            .map(|record| record.updated_ms)
            .max()
            .map(|newest| newest - NOW),
        Some(MAX_RETAINED as u64 - 1)
    );
}

#[test]
fn no_failure_repeats_a_draft_word_or_a_file_name() {
    let first = target("p1", A);
    let record = draft_store::Record {
        attachments: vec![PathBuf::from("/work/secret-plan.md")],
        draft: "Meet me at the pier at noon".into(),
        epoch: None,
        target: first.clone(),
        unanswered: vec![Recovery {
            attachments: vec![PathBuf::from("/work/private-notes.md")],
            created_ms: NOW,
            text: "The private words".into(),
        }],
        updated_ms: NOW,
    };
    let mut errors = Vec::new();
    if let Err(error) = draft_store::parse(b"{", NOW) {
        errors.push(error);
    }
    if let Err(error) = draft_store::parse(br#"{"version":2}"#, NOW) {
        errors.push(error);
    }
    // A value of the wrong type: `serde_json` names it in its own words, so
    // the error this store reports must not pass those words on.
    let mistyped = br#"{"records":[],"version":"Meet me at the pier at noon"}"#;
    if let Err(error) = draft_store::parse(mistyped, NOW) {
        errors.push(error);
    }
    // A save leaves a record past the limit out rather than failing, so an
    // over-long draft is refused where a launch reads the file it left.
    let mut too_long = record.clone();
    too_long.draft = format!("{}{}", record.draft, "x".repeat(MAX_TEXT_BYTES));
    let file = serde_json::json!({ "records": [too_long], "version": 1 });
    if let Err(error) = draft_store::parse(file.to_string().as_bytes(), NOW) {
        errors.push(error);
    }
    assert_eq!(errors.len(), 4);
    assert!(
        matches!(errors.first(), Some(draft_store::Error::Decode(_))),
        "{:?}",
        errors.first()
    );
    for error in &errors {
        // What a log or a message shows. A decode's own words hold the value
        // it rejected, so this one speaks of its position alone.
        let shown = error.to_string();
        for kept in ["pier", "secret-plan", "private-notes", "private words"] {
            assert!(!shown.contains(kept), "{kept} in {shown}");
        }
        // Every failure this store words itself names counts and sizes only.
        // A decode keeps serde's words as its source, for a printer that asks
        // for them, exactly as `processes::Error::Answer` does.
        if !matches!(error, draft_store::Error::Decode(_)) {
            let debugged = format!("{error:?}");
            for kept in ["pier", "secret-plan", "private-notes", "private words"] {
                assert!(!debugged.contains(kept), "{kept} in {debugged}");
            }
        }
    }
    // The source is kept, so an inspector can still see what serde refused.
    assert!(
        std::error::Error::source(&errors[0]).is_some(),
        "a decode names its source"
    );
}

#[test]
fn a_discarded_prompt_and_a_cleared_draft_leave_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let first = target("p1", A);
    let mut chats = chats_showing(&first);
    let pane = chats.pane_mut("p1").unwrap();
    pane.outbox
        .restore(held(&sent("Let this go", &["/work/notes.md"], NOW), &first));
    pane.attachments.push(PathBuf::from("/work/draft.md"));
    let mut store = Store::at(Some(path.clone()), NOW);
    poll_drafts(
        &mut chats,
        &mut store,
        &[drafted(&first, "Half a thought")],
        NOW,
    );
    store.finish();
    assert_eq!(restored(&path, NOW).len(), 1);

    // A person takes the prompt back and clears the composer and the files.
    let mut store = Store::at(Some(path.clone()), NOW);
    let pane = chats.pane_mut("p1").unwrap();
    let id = pane.outbox.submissions.front().unwrap().id;
    assert!(pane.outbox.discard(id));
    pane.attachments.clear();
    poll_drafts(&mut chats, &mut store, &[drafted(&first, "")], NOW);
    store.finish();
    assert!(restored(&path, NOW).is_empty());
}

#[test]
fn a_missing_attachment_is_kept_as_its_path_and_never_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let file = dir.path().join("gone.md");
    fs::write(&file, b"private attachment bytes").unwrap();
    let missing = dir.path().join("never-written.md");
    let first = target("p1", A);
    let mut store = Store::at(Some(path.clone()), NOW);
    store
        .write(
            std::slice::from_ref(&first),
            vec![draft_store::Record {
                attachments: vec![file.clone(), missing.clone()],
                draft: "Attached".into(),
                epoch: None,
                target: first.clone(),
                unanswered: vec![sent("Sent", &[file.to_str().unwrap()], NOW)],
                updated_ms: NOW,
            }],
            NOW,
        )
        .unwrap();
    store.finish();
    // The file's bytes are never copied into the state file, only its path.
    let saved = fs::read(&path).unwrap();
    assert!(!String::from_utf8_lossy(&saved).contains("private attachment bytes"));

    // A path that no longer exists comes back as the path it was.
    fs::remove_file(&file).unwrap();
    let mut chats = chats_showing(&first);
    let mut store = Store::at(Some(path), NOW);
    poll_drafts(&mut chats, &mut store, &[], NOW);
    let pane = chats.pane_mut("p1").unwrap();
    assert_eq!(pane.attachments, [file.clone(), missing]);
    assert_eq!(
        pane.outbox
            .unanswered()
            .next()
            .map(|submission| submission.files()),
        Some(vec![file])
    );
}

#[test]
fn a_restored_prompt_is_held_once_and_dropped_by_the_same_bound() {
    let first = target("p1", A);
    let mut outbox = crate::chat::outgoing::Outbox::default();
    for index in 0..MAX_UNANSWERED + 1 {
        outbox.restore(held(&sent(&index.to_string(), &[], NOW), &first));
    }
    assert_eq!(outbox.unanswered().count(), MAX_UNANSWERED);
    // The oldest went, exactly as it would had this launch sent them.
    assert_eq!(
        outbox
            .unanswered()
            .next()
            .map(|submission| submission.text.as_str()),
        Some("1")
    );
}

#[gpui::test]
fn the_poll_hands_the_drafts_store_the_words_its_composer_holds(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, idle(), cx);
    // A launch that installed a store keeps what its chats would lose.
    cx.update(|_, cx| Store::default().install(cx));
    let pane = view.read_with(cx, |view, _| {
        view.chats.panes().next().unwrap().target.pane_id.clone()
    });
    cx.simulate_input("Half a thought");
    poll(&view, &program, cx);
    let saved = view.read_with(cx, |view, cx| {
        let target = view.chats.pane(&pane)?.target.clone();
        Store::of(cx).and_then(|store| {
            store
                .record(&target)
                .map(|record| (record.target.clone(), record.draft.clone()))
        })
    });
    assert_eq!(
        saved.map(|(_, draft)| draft).as_deref(),
        Some("Half a thought")
    );
}

#[test]
fn a_chat_that_leaves_before_its_composer_exists_keeps_its_words() {
    let first = target("p1", A);
    let mut chats = chats_showing(&first);
    // An earlier pass took these words back before any composer existed for
    // them, so the pane holds words and nothing else.
    chats.pane_mut("p1").unwrap().draft = Some("Half a thought".into());
    let mut connect = closed();
    // The pane leaves the window, and the shelf must still keep it: words are
    // something a person can lose.
    chats.reconcile(Vec::new(), Instant::now(), &mut connect);
    assert!(chats.pane("p1").is_none());
    // The same exact target comes back holding the words it left.
    chats.reconcile(vec![first], Instant::now(), &mut connect);
    assert_eq!(
        chats.pane_mut("p1").unwrap().draft.take().as_deref(),
        Some("Half a thought")
    );
}

#[gpui::test]
fn a_saved_draft_is_in_the_composer_the_poll_it_is_taken_back(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, idle(), cx);
    // This chat's composer already exists and is empty, as it is for a person
    // who has typed nothing yet.
    assert_eq!(composer_text(&view, cx), "");
    // A store that answers only now, with words saved for exactly this chat.
    let first = view.read_with(cx, |view, _| {
        view.chats.panes().next().unwrap().target.clone()
    });
    cx.update(|_, cx| {
        let mut store = Store::at(None, NOW);
        store
            .write(
                std::slice::from_ref(&first),
                vec![draft_store::Record {
                    attachments: Vec::new(),
                    draft: "A previous launch's words".into(),
                    epoch: None,
                    target: first.clone(),
                    unanswered: Vec::new(),
                    updated_ms: NOW,
                }],
                NOW,
            )
            .unwrap();
        store.install(cx);
    });
    // One poll takes the words back and puts them in the composer it already
    // has, before anything reads the field again.
    poll(&view, &program, cx);
    assert_eq!(composer_text(&view, cx), "A previous launch's words");
    // And that poll's save keeps them, rather than an empty field replacing
    // them in the file.
    let saved = view.read_with(cx, |_, cx| {
        Store::of(cx).and_then(|store| store.record(&first).map(|record| record.draft.clone()))
    });
    assert_eq!(saved.as_deref(), Some("A previous launch's words"));
}

#[test]
fn a_prompt_still_awaiting_its_answer_comes_back_uncertain() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let first = target("p1", A);
    let mut chats = chats_showing(&first);
    // Submitting cleared the composer and the files beside it, so the payload
    // the chat holds for this prompt is their only copy.
    let pane = chats.pane_mut("p1").unwrap();
    pane.outbox.hold(
        &first,
        Some(epoch(1)),
        CommandId::random(),
        "Still waiting".into(),
        vec![Attachment {
            path: "/work/one.md".into(),
        }],
        NOW,
    );
    // A prompt the program has not answered may yet run, so this launch never
    // offers it back.
    assert_eq!(pane.outbox.recalled(&first, "Still waiting"), None);
    let mut store = Store::at(Some(path.clone()), NOW);
    poll_drafts(&mut chats, &mut store, &[], NOW);
    store.finish();
    assert_eq!(
        restored(&path, NOW),
        [(
            first.clone(),
            String::new(),
            vec![sent("Still waiting", &["/work/one.md"], NOW)],
        )]
    );

    // The next launch holds it as one a person may take back, and sends
    // nothing: it never could tell an answer from a write nothing answered.
    let mut chats = chats_showing(&first);
    let mut store = Store::at(Some(path.clone()), NOW + 1_000);
    poll_drafts(&mut chats, &mut store, &[], NOW + 1_000);
    let pane = chats.pane_mut("p1").unwrap();
    assert!(!pane.has_link());
    assert_eq!(
        pane.outbox
            .unanswered()
            .map(|submission| (submission.text.clone(), submission.delivery))
            .collect::<Vec<_>>(),
        [("Still waiting".to_owned(), Delivery::Uncertain)]
    );
    // Its files come back with its words, and only the payload it was read
    // from is spent.
    let recalled = pane
        .outbox
        .recalled(&first, "Still waiting")
        .expect("its payload");
    assert_eq!(recalled.files, [PathBuf::from("/work/one.md")]);
    assert!(pane.outbox.discard(recalled.id));
}

#[test]
fn an_oversized_draft_leaves_the_other_chats_saving_and_deleting() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let over = target("p1", A);
    let fine = target("p2", A);
    let record = |target: &Target, draft: String| draft_store::Record {
        attachments: Vec::new(),
        draft,
        epoch: None,
        target: target.clone(),
        unanswered: Vec::new(),
        updated_ms: NOW,
    };
    let owned = [over.clone(), fine.clone()];
    // Ordinary typing can pass what one record may hold.
    let too_long = "x".repeat(MAX_TEXT_BYTES + 1);
    let mut store = Store::at(Some(path.clone()), NOW);
    store
        .write(
            &owned,
            vec![
                record(&over, too_long.clone()),
                record(&fine, "Saved".into()),
            ],
            NOW,
        )
        .unwrap();
    store.finish();
    // The one record this file may not hold is left out on its own, and the
    // chats beside it keep saving.
    assert_eq!(
        draft_store::parse(&fs::read(&path).unwrap(), NOW)
            .unwrap()
            .into_iter()
            .map(|record| (record.target, record.draft))
            .collect::<Vec<_>>(),
        [(fine.clone(), "Saved".to_owned())]
    );

    // The other chat's draft is cleared while the oversized one is still
    // open, so the file must lose it rather than keep it for the next launch.
    let mut store = Store::at(Some(path.clone()), NOW);
    store
        .write(&owned, vec![record(&over, too_long)], NOW)
        .unwrap();
    store.finish();
    assert!(
        draft_store::parse(&fs::read(&path).unwrap(), NOW)
            .unwrap()
            .is_empty()
    );
}

#[gpui::test]
fn every_prompt_a_restart_kept_comes_back_on_up_with_its_files(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, idle(), cx);
    let first = shown_target(&view, cx);
    install_record(
        draft_store::Record {
            attachments: Vec::new(),
            draft: String::new(),
            epoch: None,
            target: first,
            unanswered: vec![
                sent("first", &["/work/one.md"], NOW - 2_000),
                sent("second", &["/work/two.png"], NOW - 1_000),
            ],
            updated_ms: NOW,
        },
        cx,
    );
    poll(&view, &program, cx);
    // Nothing is typed, so nothing stands over the prompts kept for recall.
    assert_eq!(composer_text(&view, cx), "");
    // The newest prompt kept is the first Up reaches, with the files it went
    // out with, though the conversation never showed it.
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "second");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/two.png")]);
    // Stepping on reaches the older one, whole.
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "first");
    assert_eq!(composer_files(&view, cx), [PathBuf::from("/work/one.md")]);
}

#[gpui::test]
fn a_draft_written_after_a_restart_is_kept_while_saved_prompts_wait(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, idle(), cx);
    let first = shown_target(&view, cx);
    install_record(
        draft_store::Record {
            attachments: Vec::new(),
            draft: "A newer draft".into(),
            epoch: None,
            target: first,
            unanswered: vec![
                sent("first", &["/work/one.md"], NOW - 2_000),
                sent("second", &["/work/two.png"], NOW - 1_000),
            ],
            updated_ms: NOW,
        },
        cx,
    );
    poll(&view, &program, cx);
    assert_eq!(composer_text(&view, cx), "A newer draft");
    // The words written last stay, and neither prompt is spent by the attempt.
    cx.simulate_keystrokes("up");
    assert_eq!(composer_text(&view, cx), "A newer draft");
    assert!(composer_files(&view, cx).is_empty());
    assert_eq!(
        view.read_with(cx, |view, _| {
            view.chats
                .panes()
                .next()
                .map(|pane| pane.outbox.unanswered().count())
                .unwrap_or_default()
        }),
        2
    );
}
