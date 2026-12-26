// ABOUTME: Verifies Settings theme drafts behavior.
// ABOUTME: Exercises UI state and persistence with isolated fixtures.
use super::*;

#[gpui::test]
fn keyboard_close_writes_final_draft_once_and_browsing_never_reloads_config(
    cx: &mut TestAppContext,
) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let weak = cx.update(|cx| source.update(cx, |_, _, cx| cx.weak_entity()).unwrap());
    let writes = Arc::new(Mutex::new(Vec::new()));
    let reloads = Arc::new(AtomicUsize::new(0));
    let (view, cx) = cx.add_window_view(|window, cx| {
        cx.bind_keys(key_bindings());
        let mut view = SettingsWindow::new(weak, cx);
        let mut io = recording_themes(writes.clone(), false);
        let load = io.load.clone();
        let reloads = reloads.clone();
        io.load = Arc::new(move || {
            reloads.fetch_add(1, Ordering::SeqCst);
            load()
        });
        view.theme_io = Some(io);
        window.focus(&view.focus, cx);
        view
    });
    for name in ["Default", "Dracula", "Nord"] {
        view.update(cx, |view, cx| choose(view, name, cx));
        cx.run_until_parked();
        assert!(writes.lock().unwrap().is_empty());
        assert_eq!(reloads.load(Ordering::SeqCst), 0);
        view.read_with(cx, |view, _| assert!(view.theme_dirty()));
    }
    cx.simulate_keystrokes(crate::controls::platform_default("cmd-w"));
    cx.run_until_parked();
    assert_eq!(*writes.lock().unwrap(), ["Nord"]);
    assert_eq!(reloads.load(Ordering::SeqCst), 1);
    assert_eq!(cx.windows(), [source.into()]);
}

#[gpui::test]
fn non_theme_save_preserves_draft_and_reapplies_contrast_once(cx: &mut TestAppContext) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let writes = Arc::new(Mutex::new(Vec::new()));
    cx.update(|cx| {
        let weak = source.update(cx, |_, _, cx| cx.weak_entity()).unwrap();
        open_fixture(weak, cx);
    });
    cx.run_until_parked();
    let settings = cx.update(|cx| {
        let settings = cx.global::<SettingsWindowHandle>().window.unwrap();
        settings
            .update(cx, |view, _, cx| {
                view.theme_io = Some(recording_themes(writes.clone(), false));
                choose(view, "Nord", cx);
                view.save_with(
                    || Ok(()),
                    || {
                        let mut loaded = fixture();
                        loaded.config.ui.size = 22.;
                        loaded.config.contrast = crate::contrast::Contrast::High;
                        Ok(loaded)
                    },
                    false,
                    cx,
                );
            })
            .unwrap();
        settings
    });
    cx.run_until_parked();
    assert!(writes.lock().unwrap().is_empty());
    cx.update(|cx| {
        let view = settings.read(cx).unwrap();
        assert_eq!(view.config.ui.size, 22.);
        assert_eq!(view.config.theme, "Nord");
        let expected = Theme::builtin("Nord")
            .unwrap()
            .with_contrast(crate::contrast::Contrast::High);
        assert_eq!(view.theme, expected);
        assert_eq!(source.read(cx).unwrap().theme, expected);
        assert!(view.theme_dirty());
        assert!(!view.persistence.saving());
    });
}

#[gpui::test]
fn close_while_latest_external_choice_loads_saves_only_that_choice(cx: &mut TestAppContext) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let writes = Arc::new(Mutex::new(Vec::new()));
    let loads = Arc::new(Mutex::new(Vec::new()));
    cx.update(|cx| {
        let weak = source.update(cx, |_, _, cx| cx.weak_entity()).unwrap();
        open_fixture(weak, cx);
    });
    cx.run_until_parked();
    let settings = cx.update(|cx| {
        let settings = cx.global::<SettingsWindowHandle>().window.unwrap();
        settings
            .update(cx, |view, window, cx| {
                let writes = writes.clone();
                let loads = loads.clone();
                view.theme_io = Some(themes::ThemeIo {
                    write: Arc::new(move |name, _| {
                        writes.lock().unwrap().push(name);
                        Ok(())
                    }),
                    shared: None,
                    resolve: Some(Arc::new(move |name| {
                        loads.lock().unwrap().push(name.to_owned());
                        Ok(Theme::builtin("Nord").unwrap())
                    })),
                    load: Arc::new(|| {
                        let mut loaded = fixture();
                        loaded.config.theme = "external-c".into();
                        loaded.theme = Theme::builtin("Nord").unwrap();
                        Ok(loaded)
                    }),
                });
                for name in ["external-a", "external-b", "external-c"] {
                    choose(view, name, cx);
                }
                assert!(!view.should_close(window, cx));
                assert!(!view.persistence.saving());
                assert!(view.theme_loading);
            })
            .unwrap();
        settings
    });
    cx.run_until_parked();
    assert_eq!(*loads.lock().unwrap(), ["external-a", "external-c"]);
    assert_eq!(*writes.lock().unwrap(), ["external-c"]);
    cx.update(|cx| {
        assert!(settings.read(cx).is_err());
        assert_eq!(
            source.read(cx).unwrap().theme,
            Theme::builtin("Nord").unwrap()
        );
        assert!(!theme_pending(cx));
    });
}

#[gpui::test]
fn theme_draft_paints_all_windows_and_allows_non_theme_reload(cx: &mut TestAppContext) {
    let first = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let second = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let writes = Arc::new(Mutex::new(Vec::new()));
    cx.update(|cx| {
        cx.set_global(crate::app::InitialAppearance::default());
        let source = first
            .update(cx, |view, _, cx| {
                view.load_gui_config_with(
                    || {
                        let mut config = Config::default();
                        config.ui.size = 21.;
                        Ok((
                            config,
                            spaceport_keymap::Keymap::default(),
                            Theme::default(),
                        ))
                    },
                    cx,
                );
                cx.weak_entity()
            })
            .unwrap();
        second
            .update(cx, |view, _, _| view.config.ui.size = 23.)
            .unwrap();
        open_fixture(source, cx);
    });
    cx.run_until_parked();
    // Settings paints the appearance it loads on open into every window, so a
    // window's own font size is set after that.
    cx.update(|cx| {
        first
            .update(cx, |view, _, _| view.config.terminal.size = 29.)
            .unwrap()
    });
    cx.update(|cx| {
        cx.global::<SettingsWindowHandle>()
            .window
            .unwrap()
            .update(cx, |view, _, cx| {
                view.theme_io = Some(recording_themes(writes.clone(), false));
                choose(view, "Nord", cx);
                assert!(!view.persistence.saving());
                assert!(view.theme_dirty());
                assert_eq!(view.theme, Theme::builtin("Nord").unwrap());
                assert!(writes.lock().unwrap().is_empty());
            })
            .unwrap();
        for main in [first, second] {
            assert_eq!(
                main.read(cx).unwrap().theme,
                Theme::builtin("Nord").unwrap()
            );
            assert_eq!(main.read(cx).unwrap().config.theme, "Nord");
        }
        assert_eq!(first.read(cx).unwrap().config.terminal.size, 29.);
        assert_eq!(second.read(cx).unwrap().config.ui.size, 23.);
        assert_eq!(
            cx.global::<crate::app::InitialAppearance>().shown.theme,
            Theme::builtin("Nord").unwrap()
        );
    });
    cx.run_until_parked();
    assert!(writes.lock().unwrap().is_empty());
    cx.update(|cx| {
        assert!(theme_pending(cx));
        assert_eq!(first.read(cx).unwrap().config.ui.size, 21.);
        assert_eq!(second.read(cx).unwrap().config.ui.size, 23.);
        assert_eq!(
            first.read(cx).unwrap().theme,
            Theme::builtin("Nord").unwrap()
        );
    });
}

#[gpui::test]
fn native_close_saves_only_final_theme_after_current_root_save(cx: &mut TestAppContext) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let writes = Arc::new(Mutex::new(Vec::new()));
    cx.update(|cx| {
        let weak = source.update(cx, |_, _, cx| cx.weak_entity()).unwrap();
        open_fixture(weak, cx);
    });
    cx.run_until_parked();
    cx.update(|cx| {
        cx.global::<SettingsWindowHandle>()
            .window
            .unwrap()
            .update(cx, |view, window, cx| {
                view.theme_io = Some(recording_themes(writes.clone(), false));
                view.save_with(|| Ok(()), fixture_load, false, cx);
                choose(view, "Nord", cx);
                choose(view, "Dracula", cx);
                choose(view, "Default", cx);
                assert_eq!(view.theme, Theme::default());
                assert!(writes.lock().unwrap().is_empty());
                assert!(!view.should_close(window, cx));
                assert!(!view.should_close(window, cx));
            })
            .unwrap();
    });
    cx.run_until_parked();
    assert_eq!(*writes.lock().unwrap(), ["Default"]);
    cx.update(|cx| {
        assert!(!theme_pending(cx));
        assert_eq!(source.read(cx).unwrap().theme, Theme::default());
        assert!(
            cx.global::<SettingsWindowHandle>()
                .model
                .as_ref()
                .unwrap()
                .upgrade()
                .is_none()
        );
    });
}

#[gpui::test]
fn theme_close_failure_keeps_window_and_draft_without_retrying(cx: &mut TestAppContext) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let writes = Arc::new(Mutex::new(Vec::new()));
    cx.update(|cx| {
        let weak = source.update(cx, |_, _, cx| cx.weak_entity()).unwrap();
        open_fixture(weak, cx);
    });
    cx.run_until_parked();
    let settings = cx.update(|cx| {
        let settings = cx.global::<SettingsWindowHandle>().window.unwrap();
        settings
            .update(cx, |view, window, cx| {
                view.theme_io = Some(recording_themes(writes.clone(), true));
                choose(view, "Nord", cx);
                assert_eq!(view.theme, Theme::builtin("Nord").unwrap());
                view.close(window, cx);
            })
            .unwrap();
        settings
    });
    cx.run_until_parked();
    assert_eq!(*writes.lock().unwrap(), ["Nord"]);
    cx.update(|cx| {
        let view = settings.read(cx).unwrap();
        assert_eq!(view.theme, Theme::builtin("Nord").unwrap());
        assert!(view.error.as_ref().unwrap().contains("Save settings"));
        assert!(!view.persistence.saving());
        assert!(theme_pending(cx));
        assert!(view.theme_dirty());
        assert!(!view.persistence.closing());
        assert_eq!(
            source.read(cx).unwrap().theme,
            Theme::builtin("Nord").unwrap()
        );
        assert_eq!(
            cx.global::<crate::app::InitialAppearance>().shown.theme,
            Theme::builtin("Nord").unwrap()
        );
    });
    cx.run_until_parked();
    assert_eq!(*writes.lock().unwrap(), ["Nord"]);
    cx.update(|cx| {
        settings
            .update(cx, |view, window, cx| {
                view.theme_io = Some(recording_themes(writes.clone(), false));
                view.close(window, cx);
            })
            .unwrap()
    });
    cx.run_until_parked();
    cx.update(|cx| assert!(settings.read(cx).is_err()));
    assert_eq!(*writes.lock().unwrap(), ["Nord", "Nord"]);
}

#[gpui::test]
fn accepted_close_survives_source_close_and_reactivation_and_fences_late_theme_reads(
    cx: &mut TestAppContext,
) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let writes = Arc::new(Mutex::new(Vec::new()));
    let weak = cx.update(|cx| source.update(cx, |_, _, cx| cx.weak_entity()).unwrap());
    cx.update(|cx| open_fixture(weak.clone(), cx));
    cx.run_until_parked();
    let (settings, revision) = cx.update(|cx| {
        let settings = cx.global::<SettingsWindowHandle>().window.unwrap();
        source
            .update(cx, |_, window, _| window.remove_window())
            .unwrap();
        let revision = theme_load_revision(cx);
        settings
            .update(cx, |view, window, cx| {
                view.theme_io = Some(recording_themes(writes.clone(), false));
                choose(view, "Nord", cx);
                view.close(window, cx);
                assert!(view.persistence.saving());
            })
            .unwrap();
        open_fixture(weak, cx);
        (settings, revision)
    });
    cx.run_until_parked();
    cx.update(|cx| {
        assert_eq!(cx.global::<SettingsWindowHandle>().window, Some(settings));
    });
    cx.run_until_parked();
    assert_eq!(*writes.lock().unwrap(), ["Nord"]);
    cx.update(|cx| {
        assert!(settings.read(cx).is_err());
        assert!(!theme_pending(cx));
        let mut config = Config::default();
        config.ui.size = 25.;
        let mut theme = Theme::default();
        apply_loaded_theme(&mut config, &mut theme, revision, cx);
        assert_eq!(config.ui.size, 25.);
        assert_eq!(config.theme, "Nord");
        assert_eq!(theme, Theme::builtin("Nord").unwrap());
    });
}

#[gpui::test]
fn theme_selection_reaches_the_main_window_and_keeps_its_menu(cx: &mut TestAppContext) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let writes = Arc::new(Mutex::new(Vec::new()));
    cx.update(|cx| {
        let weak = source
            .update(cx, |view, window, cx| {
                view.open_menu(window, cx);
                cx.weak_entity()
            })
            .unwrap();
        open_fixture(weak, cx);
    });
    cx.run_until_parked();
    cx.update(|cx| {
        cx.global::<SettingsWindowHandle>()
            .window
            .unwrap()
            .update(cx, |view, _, cx| {
                view.theme_io = Some(recording_themes(writes, false));
                choose(view, "Nord", cx);
            })
            .unwrap();
        source
            .update(cx, |view, window, cx| {
                assert_eq!(view.menu.page, Some(crate::menu::Page::Menu));
                assert_eq!(view.theme, Theme::builtin("Nord").unwrap());
                view.dismiss_menu(window, cx);
                assert_eq!(view.theme, Theme::builtin("Nord").unwrap());
            })
            .unwrap();
    });
    cx.run_until_parked();
}

/// A main window's theme reload waits while a Settings theme draft is pending,
/// and a system appearance change reports its new side at once instead.
#[gpui::test]
fn reload_theme_waits_while_a_settings_theme_draft_is_pending(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let drafts = drafts::drafts_mut(cx);
        drafts.begin_theme();
        drafts.preview_theme("Nord".into(), Theme::builtin("Nord").unwrap());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    view.update(cx, |view, cx| {
        assert!(theme_pending(cx));
        assert!(!view.reload_theme(cx));
        view.theme_light = false;
        view.apply_system_theme(cx);
        assert!(view.theme_light);
    });
}

/// The theme command's entry opens Settings on its Theme page with the theme
/// search holding the keyboard — on a window that is already open on another
/// section it switches the section and refocuses the search instead of
/// opening a second window.
#[gpui::test]
fn the_theme_entry_opens_the_theme_page_with_its_search_focused(cx: &mut TestAppContext) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let weak = cx.update(|cx| source.update(cx, |_, _, cx| cx.weak_entity()).unwrap());
    cx.update(|cx| open_theme(weak.clone(), cx));
    cx.run_until_parked();
    let settings = cx.update(|cx| cx.global::<SettingsWindowHandle>().window.unwrap());
    settings
        .update(cx, |view, window, cx| {
            assert_eq!(view.section, Section::Theme, "a fresh open lands on Theme");
            let search = view.themes.search.read(cx).focus.clone();
            assert!(
                search.is_focused(window),
                "the theme search holds the keyboard the command opened with"
            );
        })
        .unwrap();

    // Move the window to another section, then run the entry again: the same
    // window comes back to Theme and the search takes the keyboard again.
    settings
        .update(cx, |view, window, cx| {
            view.select_section(Section::General, window, cx);
        })
        .unwrap();
    cx.update(|cx| open_theme(weak, cx));
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 2, "no second Settings window");
    settings
        .update(cx, |view, window, cx| {
            assert_eq!(view.section, Section::Theme, "the open section came back");
            let search = view.themes.search.read(cx).focus.clone();
            assert!(search.is_focused(window), "the search took the keys again");
        })
        .unwrap();
}

#[gpui::test]
fn themes_during_an_ordinary_open_focuses_the_grid_in_the_same_window(cx: &mut TestAppContext) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let weak = source.update(cx, |_, _, cx| cx.weak_entity()).unwrap();
    cx.update(|cx| {
        open_fixture(weak.clone(), cx);
        assert!(cx.global::<SettingsWindowHandle>().opening);
        open_theme(weak, cx);
    });
    cx.run_until_parked();
    let settings = cx.update(|cx| {
        assert_eq!(cx.windows().len(), 2);
        cx.global::<SettingsWindowHandle>().window.unwrap()
    });
    settings
        .update(cx, |view, window, cx| {
            assert_eq!(view.section, Section::Theme);
            assert!(view.themes.search.read(cx).focus.is_focused(window));
        })
        .unwrap();
}

/// A navigation search over the Theme page hides the grid under its results;
/// the theme entry clears it, and the command run inside Settings takes the
/// same page and the search's keys.
#[gpui::test]
fn the_theme_entry_clears_a_navigation_search_and_answers_inside_settings(cx: &mut TestAppContext) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let weak = cx.update(|cx| source.update(cx, |_, _, cx| cx.weak_entity()).unwrap());
    cx.update(|cx| open_theme(weak.clone(), cx));
    cx.run_until_parked();
    let settings = cx.update(|cx| cx.global::<SettingsWindowHandle>().window.unwrap());
    settings
        .update(cx, |view, _window, cx| {
            view.set_search_query("colour", cx);
            assert!(
                view.search_results.is_some(),
                "the navigation search shows results over the page"
            );
            assert_eq!(view.section, Section::Theme, "the section stays Theme");
        })
        .unwrap();
    cx.update(|cx| open_theme(weak, cx));
    cx.run_until_parked();
    settings
        .update(cx, |view, window, cx| {
            assert!(
                view.search_results.is_none(),
                "the theme entry clears the navigation search"
            );
            let search = view.themes.search.read(cx).focus.clone();
            assert!(
                search.is_focused(window),
                "the grid search shows and takes the keys"
            );
        })
        .unwrap();

    // The Themes command run inside the Settings window is the same entry.
    settings
        .update(cx, |view, window, cx| {
            view.select_section(Section::General, window, cx);
            view.run_command(crate::controls::Command::Themes, window, cx);
            assert_eq!(
                view.section,
                Section::Theme,
                "the command switched to Theme"
            );
            let search = view.themes.search.read(cx).focus.clone();
            assert!(
                search.is_focused(window),
                "the command focused the grid search"
            );
        })
        .unwrap();
}

/// The saved shared settings do not put the previous palette back over a
/// theme draft Settings has not written yet; once the draft is gone the shared
/// theme applies again.
#[gpui::test]
fn shared_theme_waits_while_a_settings_theme_draft_is_pending(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    let shared = herdr_settings::Settings::parse_text("[theme]\nname = 'nord'").unwrap();
    let expected = shared.theme(false).unwrap();
    view.update(cx, |view, cx| {
        view.config.theme = "Follow Herdr".into();
        view.settings.shared = Some(shared);
        view.theme = Theme::builtin("Dracula").unwrap();
        let drafts = drafts::drafts_mut(cx);
        drafts.begin_theme();
        drafts.preview_theme("Dracula".into(), Theme::builtin("Dracula").unwrap());
        assert!(theme_pending(cx));
        view.apply_shared_theme(cx);
        assert_eq!(
            view.theme,
            Theme::builtin("Dracula").unwrap(),
            "the draft preview stays while the draft is pending"
        );
        drafts::drafts_mut(cx).clear_theme();
        view.apply_shared_theme(cx);
        assert_eq!(view.theme, expected, "the shared theme applies once clear");
    });
}
