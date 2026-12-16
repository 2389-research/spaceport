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
    let drain = shutdown::install(Store::at(Some(path.clone()), NOW), cx);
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
    drain.finish();

    assert_eq!(
        saved_draft(&path, &local_target).as_deref(),
        Some("Half a thought")
    );
    assert_eq!(
        saved_draft(&path, &other_target).as_deref(),
        Some("Another window's words")
    );
}

#[gpui::test]
fn a_full_store_keeps_inactive_drafts_when_quit_visits_the_edit_first(cx: &mut TestAppContext) {
    full_store_quit(cx, ["new", ""]);
}

#[gpui::test]
fn a_full_store_keeps_inactive_drafts_when_quit_visits_the_clear_first(cx: &mut TestAppContext) {
    full_store_quit(cx, ["", "new"]);
}

fn full_store_quit(cx: &mut TestAppContext, edits: [&str; 2]) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let now = now_ms();
    let chat = target("p1", A);
    let mut store = Store::at(Some(path.clone()), now);
    let mut inactive = Vec::new();
    for index in 1..MAX_RETAINED {
        let other = target(&format!("inactive-{index}"), A);
        let mut closed = chats_showing(&other);
        poll_drafts(
            &mut closed,
            &mut store,
            &[drafted(&other, "saved")],
            now - 1,
        );
        inactive.push((other, "saved".to_owned()));
    }
    let drain = shutdown::install(store, cx);
    for _ in 0..2 {
        cx.add_window(|window, cx| {
            let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
            view.chats = chats_showing(&chat);
            assert!(!view.chats.restore_drafts(Store::of(cx).unwrap(), now));
            view
        });
    }
    // Assign the previous draft to the clearing window in quit traversal order.
    // Neither window polls again after the edit and clear.
    let fits = cx.update(|cx| {
        for (window, text) in cx.windows().into_iter().zip(edits) {
            window
                .update(cx, |root, _, cx| {
                    let view = root.downcast::<SpaceportWindow>().unwrap();
                    view.update(cx, |view, cx| {
                        if text.is_empty() {
                            view.chats
                                .save_drafts(
                                    Store::of_mut(cx).unwrap(),
                                    &[drafted(&chat, "old")],
                                    now,
                                )
                                .unwrap();
                        }
                        let composer = cx.new(MultilineInput::new);
                        composer.update(cx, |input, cx| input.set_text_at(text, text.len(), cx));
                        view.chats.pane_mut("p1").unwrap().composer = Some(composer);
                    });
                })
                .unwrap();
        }
        let fits = Store::of(cx).unwrap().fit_count;
        cx.shutdown();
        fits
    });
    drain.finish();
    let mut expected = vec![(chat, "new".to_owned())];
    expected.extend(inactive);
    assert_eq!(saved(&path), expected);
    assert_eq!(cx.read(|cx| Store::of(cx).unwrap().fit_count), fits + 1);
}

#[gpui::test]
fn same_target_quit_keeps_an_edit_before_a_blank_window(cx: &mut TestAppContext) {
    same_target_quit(cx, ["last edit", ""]);
}

#[gpui::test]
fn same_target_quit_keeps_an_edit_after_a_blank_window(cx: &mut TestAppContext) {
    same_target_quit(cx, ["", "last edit"]);
}

#[gpui::test]
fn same_target_quit_keeps_both_edits_in_forward_order(cx: &mut TestAppContext) {
    same_target_quit(cx, ["first", "second"]);
}

#[gpui::test]
fn same_target_quit_keeps_both_edits_in_reverse_order(cx: &mut TestAppContext) {
    same_target_quit(cx, ["second", "first"]);
}

fn same_target_quit(cx: &mut TestAppContext, edits: [&str; 2]) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let chat = target("p1", A);
    let drain = shutdown::install(Store::at(Some(path.clone()), NOW), cx);
    for _ in 0..2 {
        cx.add_window(|window, cx| {
            let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
            view.chats = chats_showing(&chat);
            view.chats.restore_drafts(Store::of(cx).unwrap(), NOW);
            view.chats.pane_mut("p1").unwrap().composer = Some(cx.new(MultilineInput::new));
            view
        });
    }
    // Use the quit hook's traversal order, not the order windows were created.
    cx.update(|cx| {
        for (window, text) in cx.windows().into_iter().zip(edits) {
            window
                .update(cx, |root, _, cx| {
                    let view = root.downcast::<SpaceportWindow>().unwrap();
                    let composer = view
                        .read(cx)
                        .chats
                        .pane("p1")
                        .unwrap()
                        .composer
                        .clone()
                        .unwrap();
                    composer.update(cx, |input, cx| input.set_text_at(text, text.len(), cx));
                })
                .unwrap();
        }
        cx.shutdown();
    });
    drain.finish();
    let mut actual = saved(&path);
    actual.sort_by(|a, b| a.1.cmp(&b.1));
    let mut expected: Vec<_> = edits
        .into_iter()
        .filter(|text| !text.is_empty())
        .map(|text| (chat.clone(), text.to_owned()))
        .collect();
    expected.sort_by(|a, b| a.1.cmp(&b.1));
    assert_eq!(actual, expected);
}
