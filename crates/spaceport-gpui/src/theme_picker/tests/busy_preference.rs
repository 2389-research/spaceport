// ABOUTME: Checks that a preference clicked while a theme save runs is held.
// ABOUTME: The latest click is saved once the theme save is reconciled.
use super::*;
use crate::{
    SpaceportWindow,
    config::Theme,
    sidebar::layout_tests::{fixture_window, run_frames},
};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

/// A window whose picker holds a theme save at the disk-write boundary, and
/// the token that save finishes with.
fn theme_saving(
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext, (u64, u64)) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(800.), px(600.)));
    let token = cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.config.theme = "Default".into();
            view.open_theme_picker(window, cx);
            let picker = view.menu.themes.as_mut().unwrap();
            let token = (picker.session, picker.request);
            picker.accepting = true;
            picker.saving = true;
            picker.in_flight = Some(token);
            token
        })
    });
    (view, cx, token)
}

/// A save that records which click ran, so the latest one is telling.
fn click(written: Arc<AtomicUsize>, value: usize) -> impl FnOnce() -> crate::Result<()> + Send {
    move || {
        written.store(value, Ordering::SeqCst);
        Ok(())
    }
}

fn finish(cx: &mut VisualTestContext, view: &Entity<SpaceportWindow>, token: (u64, u64)) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.finish_picker_load(token, true, Ok(Theme::builtin("Nord").unwrap()), window, cx)
        });
    });
}

#[gpui::test]
fn clicks_during_a_theme_save_are_held_and_the_latest_is_saved_after_it(cx: &mut TestAppContext) {
    let (view, cx, token) = theme_saving(cx);
    let written = Arc::new(AtomicUsize::new(0));
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.save_preference(click(written.clone(), 1), cx);
            view.save_preference(click(written.clone(), 2), cx);
        });
    });
    // Nothing is written while the theme save owns the disk, not even by a
    // frame that still sees it running.
    assert_eq!(written.load(Ordering::SeqCst), 0, "a click wrote early");
    run_frames(cx, 2, std::time::Duration::from_millis(16));
    assert_eq!(written.load(Ordering::SeqCst), 0, "a click wrote early");

    // Once the theme save is reconciled, the latest click is the one saved.
    finish(cx, &view, token);
    assert!(!view.read_with(cx, |view, _| view.theme_save_in_flight()));
    cx.run_until_parked();
    assert_eq!(
        written.load(Ordering::SeqCst),
        2,
        "the latest click was not saved"
    );
    // The held click is spent, so nothing writes it a second time.
    run_frames(cx, 2, std::time::Duration::from_millis(16));
    cx.run_until_parked();
    assert_eq!(written.load(Ordering::SeqCst), 2);
}

/// A click made with no theme save running takes the usual combined write and
/// reload at once, so the window shows what the file says.
#[gpui::test]
fn a_click_after_the_theme_save_is_saved_without_waiting(cx: &mut TestAppContext) {
    let (view, cx, token) = theme_saving(cx);
    let written = Arc::new(AtomicUsize::new(0));
    finish(cx, &view, token);
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            assert!(!view.theme_save_in_flight());
            view.save_preference(click(written.clone(), 7), cx);
        });
    });
    cx.run_until_parked();
    assert_eq!(written.load(Ordering::SeqCst), 7);
}
