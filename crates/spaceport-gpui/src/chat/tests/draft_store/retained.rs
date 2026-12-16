// ABOUTME: Exercises the drafts a chat keeps when its target leaves the window.
// ABOUTME: Saves the shelf's composer words, parked files and owed prompts.

use super::*;
use crate::multiline_input::MultilineInput;
use gpui::AppContext;

/// A composer holding `text`, as a chat that was drawn made one.
fn composed(text: &str, cx: &mut TestAppContext) -> Entity<MultilineInput> {
    cx.update(|cx| {
        let composer = cx.new(MultilineInput::new);
        composer.update(cx, |input, cx| input.set_text_at(text, text.len(), cx));
        composer
    })
}

/// The words the file at `path` keeps for exactly `target`, if it keeps any.
fn kept_words(path: &Path, target: &Target) -> Option<String> {
    restored(path, NOW)
        .into_iter()
        .find(|(held, _, _)| held == target)
        .map(|(_, draft, _)| draft)
}

#[gpui::test]
fn a_chat_that_left_before_the_save_keeps_the_words_its_composer_held(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let first = target("p1", A);
    let mut chats = chats_showing(&first);
    // Words typed after the last save this window made, so only the composer
    // the chat drew still holds them.
    chats.pane_mut("p1").unwrap().composer = Some(composed("Later words", cx));
    // The daemon stops reporting the pane, so its chat leaves the window
    // before any save finds those words.
    let mut connect = closed();
    chats.reconcile(Vec::new(), Instant::now(), &mut connect);
    assert!(chats.pane("p1").is_none());
    // The save reads the shelf, whose composer still holds what a person
    // typed last.
    let mut store = Store::at(Some(path.clone()), NOW);
    let drafted = cx.update(|cx| chats.drafted(cx));
    poll_drafts(&mut chats, &mut store, &drafted, NOW);
    store.finish();
    assert_eq!(
        kept_words(&path, &first).as_deref(),
        Some("Later words"),
        "a quit while the chat is away restores what was typed last"
    );

    // The next launch gives the words back to the exact target that left.
    let mut chats = chats_showing(&first);
    let mut store = Store::at(Some(path.clone()), NOW + 1_000);
    assert!(poll_drafts(&mut chats, &mut store, &[], NOW + 1_000));
    assert_eq!(
        chats.pane_mut("p1").unwrap().draft.take().as_deref(),
        Some("Later words")
    );
}

#[gpui::test]
fn a_saved_shelf_draft_expires_and_later_polls_do_not_restore_it(cx: &mut TestAppContext) {
    let first = target("p1", A);
    let mut chats = chats_showing(&first);
    chats.pane_mut("p1").unwrap().composer = Some(composed("Left behind", cx));
    chats.reconcile(Vec::new(), Instant::now(), &mut closed());
    let mut store = Store::at(None, NOW);
    let drafted = cx.read(|cx| chats.drafted(cx));
    chats.save_drafts(&mut store, &drafted, NOW).unwrap();
    assert_eq!(store.record(&first).unwrap().draft, "Left behind");

    let expiry = NOW + RETENTION_MS;
    for now in [expiry, expiry + 1, expiry + 2] {
        let drafted = cx.read(|cx| chats.drafted(cx));
        assert!(drafted.is_empty(), "no need to reread a saved composer");
        chats.save_drafts(&mut store, &drafted, now).unwrap();
        assert_eq!(store.record(&first).is_some(), now == expiry);
    }
}

#[test]
fn a_shelved_draft_without_prompts_keeps_the_connected_session_epoch() {
    let first = target("p1", A);
    let mut chats = chats_showing(&first);
    let pane = chats.pane_mut("p1").unwrap();
    pane.session.begin();
    pane.session.receive(welcome()).unwrap();
    pane.session
        .receive(snapshot(cursor(7, 0), vec![]))
        .unwrap();
    assert!(pane.session.live());
    pane.draft = Some("Not sent".into());
    chats.reconcile(Vec::new(), Instant::now(), &mut closed());

    let mut store = Store::at(None, NOW);
    chats.save_drafts(&mut store, &[], NOW).unwrap();
    let record = store.record(&first).unwrap();
    assert!(record.unanswered.is_empty());
    assert_eq!(record.epoch, Some(epoch(7)));
}

#[test]
fn a_chat_that_left_keeps_its_parked_files_and_owed_prompts_for_its_exact_target() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let first = target("p1", A);
    let mut chats = chats_showing(&first);
    let pane = chats.pane_mut("p1").unwrap();
    // A launch gave these words back before any composer existed for them, and
    // the files a browse kept out of sight wait under them.
    pane.draft = Some("Half a thought".into());
    pane.parked.push(PathBuf::from("/work/parked.md"));
    // Submitting cleared the words and files it carried, so the prompt the
    // program never answered is their only copy.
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
    let mut connect = closed();
    chats.reconcile(Vec::new(), Instant::now(), &mut connect);
    assert!(chats.pane("p1").is_none());
    // Another program in the same pane is a replacement, not a return, so it
    // takes nothing the chat that left still holds.
    chats.reconcile(vec![target("p1", B)], Instant::now(), &mut connect);
    assert!(chats.pane("p1").unwrap().draft.is_none());

    let mut store = Store::at(Some(path.clone()), NOW);
    poll_drafts(&mut chats, &mut store, &[], NOW);
    store.finish();
    let kept = draft_store::parse(&fs::read(&path).unwrap(), NOW).unwrap();
    assert_eq!(kept.len(), 1, "one record, for the target that left");
    let record = &kept[0];
    assert_eq!(record.target, first);
    assert_eq!(record.draft, "Half a thought");
    assert_eq!(record.parked, [PathBuf::from("/work/parked.md")]);
    assert_eq!(
        record.unanswered,
        [sent("Still waiting", &["/work/one.md"], NOW)]
    );
    // The unanswered prompt supplies its own conversation epoch.
    assert_eq!(record.epoch, Some(epoch(1)));
}

#[gpui::test]
fn a_chat_that_returns_is_saved_once_from_the_window(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let first = target("p1", A);
    let mut chats = chats_showing(&first);
    let composer = composed("Left behind", cx);
    chats.pane_mut("p1").unwrap().composer = Some(composer.clone());
    let mut connect = closed();
    chats.reconcile(Vec::new(), Instant::now(), &mut connect);
    // The same exact target comes back and takes back the chat it left.
    chats.reconcile(vec![first.clone()], Instant::now(), &mut connect);
    assert!(chats.pane("p1").unwrap().composer.is_some());
    cx.update(|cx| {
        composer.update(cx, |input, cx| {
            input.set_text_at("Back again", "Back again".len(), cx)
        });
    });
    let mut store = Store::at(Some(path.clone()), NOW);
    let drafted = cx.update(|cx| chats.drafted(cx));
    assert_eq!(drafted.len(), 1, "the window speaks for the target once");
    poll_drafts(&mut chats, &mut store, &drafted, NOW);
    store.finish();
    assert_eq!(
        draft_store::parse(&fs::read(&path).unwrap(), NOW)
            .unwrap()
            .into_iter()
            .map(|record| (record.target, record.draft))
            .collect::<Vec<_>>(),
        [(first, "Back again".to_owned())]
    );
}
