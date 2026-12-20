//! A box that is not moving paints nothing: OS reduced motion holds the picture
//! on a composed still, a reader's pause freezes it with the song still playing,
//! and either still answers a direct state or size change with one picture.
//!
//! The window's own display loop is posed frame by frame here
//! ([`display_frame`]), so a recurring paint would show as a view notification
//! and the test completes on the executor rather than waiting on a clock.

use super::*;
use std::cell::Cell;
use std::rc::Rc;

/// Counts the window view's rebuilds for the closure of `watch`.
fn watch(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Rc<Cell<usize>> {
    let frames = Rc::new(Cell::new(0));
    let counted = frames.clone();
    cx.update(|_, cx| {
        cx.observe(view, move |_, _| counted.set(counted.get() + 1))
            .detach()
    });
    frames
}

/// Reduced motion opens on a composed still: the picture holds its instant, no
/// display frame asks for or paints another, and a treatment or size change
/// still draws one new picture at the instant the still holds.
#[gpui::test]
fn reduced_motion_holds_the_picture_and_repaints_only_on_a_change(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    display_frame(&view, cx);
    settle(cx);
    let still = view.read_with(cx, |view, _| view.about.scene_time.seconds());
    let held = showing(&view, cx).expect("the still drew");
    assert_eq!(
        held.2, still,
        "the still is not the instant the picture holds"
    );

    let frames = watch(&view, cx);
    for _ in 0..4 {
        display_frame(&view, cx);
        cx.run_until_parked();
    }
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        frames.get(),
        0,
        "a reduced-motion box painted {} times on its own",
        frames.get()
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.about.scene_time.seconds()),
        still,
        "a reduced-motion box moved its clock"
    );
    assert_eq!(showing(&view, cx).map(|shown| shown.2), Some(still));

    // A direct state change still draws: the new treatment keeps the instant.
    cx.simulate_keystrokes("v");
    display_frame(&view, cx);
    settle(cx);
    let changed = showing(&view, cx).expect("the new treatment drew");
    assert_eq!(changed.1, Style::Pixel, "the treatment did not change");
    assert_eq!(changed.2, still, "the treatment moved the still");

    // So does a size change.
    cx.simulate_resize(size(px(800.), px(600.)));
    display_frame(&view, cx);
    settle(cx);
    assert!(
        showing(&view, cx).is_some(),
        "a resize left the stage without its picture"
    );
}

/// A reader's pause freezes the picture while the song plays on: the song's
/// clock keeps running, the stage asks for and paints nothing, and the picture
/// stays at the instant it was paused on.
#[gpui::test]
fn a_paused_box_with_its_song_playing_paints_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);
    display_frame(&view, cx);
    settle(cx);
    let held = view.read_with(cx, |view, _| view.about.scene_time.seconds());
    assert_eq!(showing(&view, cx).map(|shown| shown.2), Some(held));

    cx.simulate_keystrokes("space");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let frames = watch(&view, cx);
    for _ in 0..4 {
        display_frame(&view, cx);
        cx.run_until_parked();
    }
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        frames.get(),
        0,
        "a paused box painted {} times while its song played",
        frames.get()
    );
    view.read_with(cx, |view, _| {
        assert!(view.about.paused);
        assert_eq!(view.about.scene_time.seconds(), held, "a pause moved");
        assert!(view.about_music.heard().is_some(), "the song stopped");
    });
    assert_eq!(showing(&view, cx).map(|shown| shown.2), Some(held));
}

/// Under reduced motion the song the reader asked for still plays, and the
/// picture stays on the still it opened with: the image is frozen, the sound is
/// left at the reader's chosen state, and nothing repaints for the song.
#[gpui::test]
fn reduced_motion_leaves_the_readers_song_playing(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);
    display_frame(&view, cx);
    settle(cx);
    assert_eq!(showing(&view, cx).map(|shown| shown.2), Some(0.));
    // The song presents a second: it plays on its own clock while the picture
    // holds the still it opened with, and no frame is asked for.
    view.update(cx, |view, _| {
        view.about_music
            .present(spaceport_sound::tracker::RATE as u64)
    });
    let frames = watch(&view, cx);
    display_frame(&view, cx);
    cx.run_until_parked();
    assert_eq!(
        frames.get(),
        0,
        "a reduced-motion song repainted the picture"
    );
    view.read_with(cx, |view, _| {
        assert!(view.about_music.heard().is_some(), "the song stopped");
        assert_eq!(
            view.about.scene_time.seconds(),
            0.,
            "the song moved the still"
        );
    });
    assert_eq!(showing(&view, cx).map(|shown| shown.2), Some(0.));
}

/// The display loop the app runs requests the stage's first picture: the first
/// frame after an open starts the box's interval, and the next frame a whole
/// interval later asks for and draws first art. Without that the window's
/// `about_since` stayed unset and the 1.0 stage never drew at all.
#[gpui::test]
fn the_stage_starts_on_the_first_display_frames_after_an_open(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    view.update(cx, |view, _| {
        assert!(view.about_since.is_none(), "the open posed an interval");
    });
    // The first frame: no seconds have run yet, so it only starts the interval.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.advance_about(window, cx));
    });
    view.read_with(cx, |view, _| {
        assert!(
            view.about_since.is_some(),
            "the first display frame did not start the box's interval"
        );
    });
    cx.run_until_parked();
    assert!(showing(&view, cx).is_none(), "the starting frame drew art");
    // The next frame, one interval on: the clock moves, the picture is asked
    // for, and it lands on the stage.
    view.update(cx, |view, _| {
        view.about_since = Some(std::time::Instant::now() - std::time::Duration::from_millis(40));
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.advance_about(window, cx));
    });
    settle(cx);
    assert!(showing(&view, cx).is_some(), "the box never drew first art");
}
