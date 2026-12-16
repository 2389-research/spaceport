//! Folded repository groups are remembered with the rest of the chrome.
use super::*;
// Over the glob's GPUI `test`, which `#[gpui::test]` would expand into.
use core::prelude::v1::test;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};

#[core::prelude::v1::test]
fn folded_groups_round_trip_and_older_files_fold_nothing() {
    let directory = TestDirectory::new();
    let path = directory.0.join("preferences.json");
    let chrome = Chrome {
        sidebar_width: Some(250.),
        collapsed_repos: vec!["/fixture/agent-launcher/.git".into()],
        ..Chrome::default()
    };
    write_chrome(&path, chrome.clone()).unwrap();
    assert_eq!(read_chrome(&path).unwrap(), chrome);
    // Files from earlier builds fold nothing.
    fs::write(&path, r#"{"sidebar_width_px": 250}"#).unwrap();
    assert!(read_chrome(&path).unwrap().collapsed_repos.is_empty());
    // Entries that are not repository keys are dropped; the rest are kept.
    let long = "x".repeat(MAX_DEVICE_ID + 1);
    fs::write(
        &path,
        format!(
            r#"{{"collapsed_repos": ["/work/.git", 3, "", "{long}", "/other/.git"], "sidebar_width_px": 250}}"#
        ),
    )
    .unwrap();
    let read = read_chrome(&path).unwrap();
    assert_eq!(read.collapsed_repos, ["/work/.git", "/other/.git"]);
    assert_eq!(read.sidebar_width, Some(250.));
}

/// Folding a group on the window's own host is saved, and the next run folds
/// it again before the first frame.
#[gpui::test]
fn a_folded_group_is_saved_and_restored(cx: &mut TestAppContext) {
    let directory = TestDirectory::new();
    let path = directory.0.join("preferences.json");
    let key = crate::sidebar::layout_tests::REPO_KEY.to_owned();
    let mut preferences = Preferences::start(Ok(path.clone()));
    await_loaded(&mut preferences);
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    view.update(cx, |view, _| view.sidebar_preferences = Some(preferences));

    // The chevron's click is the fold, and the fold is written once the whole
    // chrome is merged, as its own save.
    click_the_chevron(cx);
    drained_worker(&view, cx).finish();
    assert_eq!(
        read_chrome(&path).unwrap().collapsed_repos,
        std::slice::from_ref(&key)
    );

    // A restart reads the fold again, so the group starts folded. The file is
    // opened before the window, as a launch does.
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    let mut preferences = Preferences::start(Ok(path.clone()));
    let chrome = await_loaded(&mut preferences);
    view.update(cx, |view, _| {
        view.sidebar_preferences = Some(preferences);
        view.apply_stored_chrome(chrome);
        assert!(view.endpoints[0].collapsed_repos.contains(&key));
    });
    // Unfolding the group saves the empty set, so the next run shows it open.
    click_the_chevron(cx);
    drained_worker(&view, cx).finish();
    assert!(read_chrome(&path).unwrap().collapsed_repos.is_empty());
}

/// Clicks the repository group's fold chevron in a drawn frame, as a user
/// folds and unfolds it.
fn click_the_chevron(cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let chevron = cx.debug_bounds("collapse-3").unwrap();
    cx.simulate_click(chevron.center(), Modifiers::default());
}

/// The preferences worker after the window's saves have reached it.
fn drained_worker(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Arc<Worker> {
    view.read_with(cx, |view, _| {
        view.sidebar_preferences
            .as_ref()
            .unwrap()
            .worker
            .as_ref()
            .unwrap()
            .clone()
    })
}
