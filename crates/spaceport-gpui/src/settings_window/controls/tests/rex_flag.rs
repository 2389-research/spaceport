// ABOUTME: Exercises the General page and Settings search with Rex enabled or disabled.
// ABOUTME: Keeps the saved value independent from the running app until restart.
use super::*;
use crate::settings_window::catalog;

#[gpui::test]
fn rex_is_off_without_an_explicit_supported_opt_in(cx: &mut TestAppContext) {
    cx.update(|cx| {
        assert!(!crate::rex_feature::enabled(cx));
        crate::rex_feature::install(true, cx);
        assert_eq!(
            crate::rex_feature::enabled(cx),
            cfg!(any(target_os = "macos", target_os = "linux"))
        );
    });
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn rex_clicks_save_both_directions_and_only_change_the_next_launch(cx: &mut TestAppContext) {
    use crate::settings_window::controls::preferences::PreferenceIo;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.local.toml");
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(680.), px(2400.)));
    for startup in [false, true] {
        view.update(cx, |view, cx| {
            crate::rex_feature::install(startup, cx);
            view.config.rex_enabled = startup;
            let (write, read) = (path.clone(), path.clone());
            view.controls.preference_io = Some(PreferenceIo::with_load(
                move |edit| Config::save_preference_path(edit, &write).unwrap(),
                move || {
                    let mut loaded = skill_load()?;
                    loaded.config =
                        Config::parse_under_defaults(&std::fs::read_to_string(&read).unwrap())?;
                    Ok(loaded)
                },
            ));
            cx.notify();
        });
        for saved in [!startup, startup] {
            cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
            let button = cx.debug_bounds("general-rex-toggle").unwrap();
            cx.simulate_click(button.center(), Default::default());
            cx.run_until_parked();
            view.read_with(cx, |view, cx| {
                assert_eq!(view.config.rex_enabled, saved);
                assert_eq!(crate::rex_feature::enabled(cx), startup);
            });
            cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
            assert_eq!(
                cx.debug_bounds("general-rex-restart").is_some(),
                saved != startup
            );
        }
    }
}

#[gpui::test]
fn rex_switch_and_search_follow_desktop_support(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    view.update(cx, |view, cx| {
        view.set_search_query("rex", cx);
        let found = view
            .visible_results(cx)
            .iter()
            .any(|index| catalog::CATALOG[*index].id == "general-rex");
        assert_eq!(found, cfg!(any(target_os = "macos", target_os = "linux")));
        view.clear_search(cx);
        view.section = Section::General;
        cx.notify();
    });
    cx.simulate_resize(size(px(680.), px(2200.)));
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("general-herdr-core-toggle").is_some());
    assert_eq!(
        cx.debug_bounds("general-rex-toggle").is_some(),
        cfg!(any(target_os = "macos", target_os = "linux"))
    );
}
