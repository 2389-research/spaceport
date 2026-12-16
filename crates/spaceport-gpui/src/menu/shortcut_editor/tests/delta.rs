use super::*;
use gpui::VisualTestContext;
use spaceport_commands::platform_default as default;

/// A settings pair whose daemon `[keys]` sets one command's keystroke, as
/// Herdr's own config.toml would.
fn herdr_keys(folder: &tempfile::TempDir) -> (std::path::PathBuf, std::path::PathBuf) {
    let managed = folder.path().join("config.toml");
    let view = folder.path().join("view.toml");
    std::fs::write(&managed, "").unwrap();
    std::fs::write(&view, "[keys]\nclose_tab = \"ctrl+shift+w\"\n").unwrap();
    (managed, view)
}

fn herdr_close_tab(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let folder = tempfile::tempdir().unwrap();
    let (managed, view_path) = herdr_keys(&folder);
    cx.add_window_view(move |window, cx| {
        let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
        view.config = Config::load_fixture(&managed, &view_path).unwrap();
        view.keymap = crate::config::keymap(&view.config).unwrap();
        view
    })
}

/// The draft is the command's whole resolved list, and saving it unchanged
/// drops the entry instead of freezing Herdr's keys into the config.
#[gpui::test]
fn saving_an_unchanged_draft_writes_no_entry(cx: &mut TestAppContext) {
    let (view, cx) = herdr_close_tab(cx);
    let (tx, rx) = std::sync::mpsc::channel();
    view.update_in(cx, |view, window, cx| {
        view.open_keybinds(window, cx);
        view.edit_shortcut(info(Command::CloseTab), window, cx);
        let seeded = view.keys_inherited(info(Command::CloseTab)).join(" ");
        assert!(seeded.contains("ctrl-shift-w"), "{seeded}");
        view.menu
            .shortcut_editor
            .as_ref()
            .unwrap()
            .input
            .update(cx, |input, cx| input.set_text_selected(&seeded, cx));
        view.save_shortcut_with(
            Edit::Save,
            move |name, binding| {
                let _ = tx.send((name, binding));
                Ok(())
            },
            window,
            cx,
        );
    });
    cx.run_until_parked();
    assert_eq!(
        rx.try_recv().unwrap(),
        ("close_tab", None),
        "an unchanged draft keeps the catalog's and Herdr's keys"
    );
}

/// The change is saved as the keys added and removed, so a later Herdr `[keys]`
/// change still reaches the command; the editor says which keys it inherits.
#[gpui::test]
fn a_change_is_saved_as_the_difference_from_herdrs_keys(cx: &mut TestAppContext) {
    let (view, cx) = herdr_close_tab(cx);
    let (tx, rx) = std::sync::mpsc::channel();
    view.update_in(cx, |view, window, cx| {
        view.open_keybinds(window, cx);
        view.edit_shortcut(info(Command::CloseTab), window, cx);
        let editor = view.menu.shortcut_editor.as_ref().unwrap();
        let inherited = view.editor_words(editor).inherited;
        assert!(inherited.contains("ctrl-shift-w"), "{inherited}");
        assert!(
            !inherited.contains(default("cmd-shift-w")),
            "only Herdr's own key is inherited: {inherited}"
        );
        editor.input.clone().update(cx, |input, cx| {
            input.set_text_selected("ctrl-shift-w alt-w", cx)
        });
        view.save_shortcut_with(
            Edit::Save,
            move |name, binding| {
                let _ = tx.send((name, binding));
                Ok(())
            },
            window,
            cx,
        );
    });
    cx.run_until_parked();
    assert_eq!(
        rx.try_recv().unwrap(),
        (
            "close_tab",
            Some(Binding::Delta {
                add: vec!["alt-w".into()],
                remove: vec![default("cmd-shift-w").into()],
            })
        )
    );
}

/// A draft longer than nine words is not truncated on save: only the keys the
/// user added are written, never a silent removal of the tail (CMD-077).
#[gpui::test]
fn a_draft_with_more_than_nine_words_keeps_every_key(cx: &mut TestAppContext) {
    let (view, cx) = herdr_close_tab(cx);
    let (tx, rx) = std::sync::mpsc::channel();
    let added = [
        "alt-a", "alt-e", "alt-i", "alt-o", "alt-u", "alt-y", "alt-q", "alt-r",
    ];
    view.update_in(cx, |view, window, cx| {
        view.open_keybinds(window, cx);
        view.edit_shortcut(info(Command::CloseTab), window, cx);
        let seeded = view.keys_inherited(info(Command::CloseTab)).join(" ");
        let draft = format!("{seeded} {}", added.join(" "));
        assert!(draft.split_whitespace().count() > 9, "{draft}");
        view.menu
            .shortcut_editor
            .as_ref()
            .unwrap()
            .input
            .update(cx, |input, cx| input.set_text_selected(&draft, cx));
        view.save_shortcut_with(
            Edit::Save,
            move |name, binding| {
                let _ = tx.send((name, binding));
                Ok(())
            },
            window,
            cx,
        );
    });
    cx.run_until_parked();
    assert_eq!(
        rx.try_recv().unwrap(),
        (
            "close_tab",
            Some(Binding::Delta {
                add: added.iter().map(|key| (*key).to_owned()).collect(),
                remove: Vec::new(),
            })
        )
    );
}
