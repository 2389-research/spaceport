// ABOUTME: Exercises the drafts one quit keeps of what every window had typed.
// ABOUTME: Waits on the app's own quit boundary, writing to a private directory.
use super::*;
use crate::multiline_input::MultilineInput;
use gpui::AppContext;

/// The drafts the file at `path` holds, as the next launch reads them. No file
/// yet is no record, which is what a launch with nothing to keep leaves.
fn saved(path: &Path) -> Vec<(Target, String)> {
    let bytes = fs::read(path).unwrap_or_default();
    draft_store::parse(&bytes, now_ms())
        .unwrap_or_default()
        .into_iter()
        .map(|record| (record.target, record.draft))
        .collect()
}

/// The words the file at `path` keeps for exactly `target`.
fn saved_draft(path: &Path, target: &Target) -> Option<String> {
    saved(path)
        .into_iter()
        .find(|(held, _)| held == target)
        .map(|(_, draft)| draft)
}

#[gpui::test]
fn a_quit_keeps_the_words_every_window_typed_since_its_last_poll(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    // The store the app installs before any window opens, writing only here.
    cx.update(|cx| Store::at(Some(path.clone()), NOW).install(cx));
    // A second window whose chat holds words no poll of its own has saved
    // either: quitting must ask every window, not only the one in front.
    let other_target = target("p2", A);
    let _second_window = cx.add_window_view(|window, cx| {
        let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
        let mut chats = chats_showing(&other_target);
        let composer = cx.new(MultilineInput::new);
        composer.update(cx, |input, cx| {
            input.set_text_at("Another window's words", "Another window's words".len(), cx);
        });
        chats.pane_mut("p2").unwrap().composer = Some(composer);
        view.chats = chats;
        view
    });
    let (local, _local_peer, local_cx) = open(cx, ConnectTarget::Local);
    let local_program = Program::new();
    let _local_stream = attach_with(&local, &local_program, idle(), local_cx);
    // Typed after the last poll this window ran, so the file cannot have it.
    local_cx.simulate_input("Half a thought");
    let local_target = shown_target(&local, local_cx);
    assert!(saved(&path).is_empty());

    // The app quits as the menu or the last window asks it to.
    local_cx.cx.update(|cx| cx.shutdown());

    assert_eq!(
        saved_draft(&path, &local_target).as_deref(),
        Some("Half a thought")
    );
    assert_eq!(
        saved_draft(&path, &other_target).as_deref(),
        Some("Another window's words")
    );
}
