// ABOUTME: Exercises a window's final draft save when GPUI releases its root view.
// ABOUTME: Covers removal before quit and release after the quit snapshot.
use super::*;
use crate::{multiline_input::MultilineInput, sidebar::layout_tests::fixture_window};
use gpui::{AppContext, WindowHandle};

/// The window's last poll saved only the first word. No poll follows the edit.
pub(super) fn edited_window(cx: &mut TestAppContext) -> WindowHandle<SpaceportWindow> {
    cx.add_window(|window, cx| {
        let mut view = fixture_window(window, cx);
        SpaceportWindow::save_chat_drafts_on_release(cx);
        let first = target("p1", A);
        view.chats = chats_showing(&first);
        view.chats
            .save_drafts(
                Store::of_mut(cx).unwrap(),
                &[drafted(&first, "Half")],
                now_ms(),
            )
            .unwrap();
        let composer = cx.new(MultilineInput::new);
        composer.update(cx, |input, cx| {
            input.set_text_at("Half a thought", "Half a thought".len(), cx);
        });
        view.chats.pane_mut("p1").unwrap().composer = Some(composer);
        view
    })
}

#[gpui::test]
fn removing_one_window_saves_its_last_edit_while_another_stays_open(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    cx.update(|cx| Store::at(Some(path.clone()), NOW).install(cx));
    let _other = cx.add_window(fixture_window);
    let edited = edited_window(cx);
    edited
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    let store = cx.update(|cx| {
        assert_eq!(cx.windows().len(), 1);
        std::mem::take(Store::of_mut(cx).unwrap())
    });
    store.finish();
    assert_eq!(
        restored(&path, now_ms()),
        [(target("p1", A), "Half a thought".into(), vec![])]
    );
}

#[gpui::test]
fn removing_the_last_window_saves_before_the_writer_stops(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat-drafts.json");
    let drain = shutdown::install(Store::at(Some(path.clone()), NOW), cx);
    cx.update(|cx| {
        // The test platform's quit is a no-op. Like a platform quit request,
        // run shutdown after the close callback returns, with no window left.
        cx.on_window_closed(|cx, _| {
            assert!(cx.windows().is_empty());
            cx.defer(|cx| cx.shutdown());
        })
        .detach();
    });
    let edited = edited_window(cx);
    edited
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    assert!(cx.read(|cx| Store::of(cx).unwrap().is_quitting()));
    drain.finish();
    assert_eq!(
        restored(&path, now_ms()),
        [(target("p1", A), "Half a thought".into(), vec![])]
    );
}

#[gpui::test]
fn a_late_release_does_not_overwrite_the_quit_snapshot(cx: &mut TestAppContext) {
    cx.update(|cx| Store::at(None, NOW).install(cx));
    let edited = edited_window(cx);
    let view = edited.root(cx).unwrap();
    cx.update(|cx| cx.shutdown());
    // Keep the root alive past quit, then clear it before GPUI releases it.
    view.update(cx, |view, _| {
        view.chats.pane_mut("p1").unwrap().composer = None
    });
    cx.update(|_| drop(view));
    cx.read(|cx| {
        let record = Store::of(cx).unwrap().record(&target("p1", A)).unwrap();
        assert_eq!(record.draft, "Half a thought");
    });
}

#[gpui::test]
fn releasing_one_window_only_frees_its_own_same_target_draft(cx: &mut TestAppContext) {
    cx.update(|cx| Store::at(None, NOW).install(cx));
    let _live = edited_window(cx);
    let leaving = edited_window(cx);
    leaving
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    let chat = target("p1", A);
    cx.update(|cx| {
        let store = Store::of_mut(cx).unwrap();
        let now = now_ms();
        let mut reopened = chats_showing(&chat);
        assert!(reopened.restore_drafts(store, now));
        assert_eq!(
            reopened.pane("p1").unwrap().draft.as_deref(),
            Some("Half a thought")
        );
        assert!(!chats_showing(&chat).restore_drafts(store, now));
        reopened.pane_mut("p1").unwrap().draft = None;
        reopened.save_drafts(store, &[], now).unwrap();
        assert_eq!(store.record(&chat).unwrap().draft, "Half");
    });
}
