//! The editor's own save, and the reload it starts, read and rewrite the
//! settings files they resolve. In a test that resolution must be the test
//! binary's own directory: loading maintains the managed `config.toml`, so
//! reaching the developer's would rewrite their settings (#300).
use super::*;
use gpui::VisualTestContext;
use std::path::{Path, PathBuf};

const CHORD: &str = "ctrl-alt-shift-f9";

/// The `spaceport` directory this process's environment names, before a test
/// build resolves its own root.
fn named_app_dir() -> Option<PathBuf> {
    spaceport_client::local_path::named_config_root()
        .ok()
        .map(|root| root.join("spaceport"))
}

/// The settings files a save and the reload behind it touch, beside `app`.
fn settings_files(app: Option<&Path>) -> Vec<PathBuf> {
    app.map(|app| {
        Vec::from([
            app.join("config.toml"),
            app.join("config.local.toml"),
            app.join("view.toml"),
        ])
    })
    .unwrap_or_default()
}

fn contents(files: &[PathBuf]) -> Vec<Option<Vec<u8>>> {
    files.iter().map(|path| std::fs::read(path).ok()).collect()
}

/// The save the editor runs when a chord is confirmed: the real seam, not a
/// path a test injects.
fn save_chord(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update_in(cx, |view, window, cx| {
        view.open_keybinds(window, cx);
        view.edit_shortcut(info(Command::ReloadConfig), window, cx);
        view.menu
            .shortcut_editor
            .as_ref()
            .unwrap()
            .input
            .update(cx, |input, cx| input.set_text_selected(CHORD, cx));
        view.save_shortcut_edit(Edit::Save, window, cx);
    });
    cx.run_until_parked();
}

#[gpui::test]
fn a_shortcut_save_reloads_only_the_test_config_directory(cx: &mut TestAppContext) {
    // The isolation this test asserts is explicit: a test asks for it once
    // per process, and the sandbox does the same for process-based tests.
    spaceport_client::isolate_config_home_for_tests();
    let app = named_app_dir();
    let named = settings_files(app.as_deref());
    let before = contents(&named);

    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    save_chord(&view, cx);

    // The save landed in the directory this process resolves, and that is not
    // the one the environment names.
    let local = Config::local_path().unwrap();
    let written = std::fs::read_to_string(&local).unwrap();
    assert!(
        written.contains(CHORD),
        "the save did not reach {}: {written}",
        local.display()
    );
    if let Some(app) = &app {
        assert!(
            !local.starts_with(app),
            "the save reached the user's own settings: {}",
            local.display()
        );
    }
    // The reload read the same directory, so the window draws the chord it
    // just saved.
    view.read_with(cx, |view, _| {
        assert_eq!(CHORD, view.keymap.primary(Command::ReloadConfig));
    });
    assert_eq!(
        before,
        contents(&named),
        "a headless test rewrote the user's own settings"
    );
}
