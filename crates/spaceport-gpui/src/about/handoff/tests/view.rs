//! The handoff through a window: the four fixture times, the textures a session
//! of frames retires, a completion that arrives after the close, and a box that
//! is zero-sized, larger than the atlas or scaled by a fraction.

use super::*;

/// The stage's frame opened as the document will open it: a view of its own,
/// with no About box around it.
fn open(cx: &mut TestAppContext) -> (Entity<FrameView>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|_, _| FrameView::new());
    // The test window starts at 2×, where a frame would be drawn at twice the
    // stage's logical box; every test here measures at 1× unless it says so.
    cx.update(|window, _| window.set_scale_factor(1.));
    (view, cx)
}

/// Asks `view` for the frame at `elapsed` in the test stage.
fn ask(view: &Entity<FrameView>, session: &AboutSession, elapsed: f64, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.request(session, elapsed, stage(), window, cx)
        });
    });
}

/// Paints the window once, which is when a retired texture is dropped.
fn paint(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The picture the stage shows, as the bytes the window uploaded.
fn shown_picture(view: &Entity<FrameView>, cx: &mut VisualTestContext) -> Vec<u8> {
    view.read_with(cx, |view, _| {
        view.handoff
            .shown
            .as_ref()
            .expect("the frame arrived")
            .texture
            .as_bytes(0)
            .expect("the picture has bytes")
            .to_vec()
    })
}

#[gpui::test]
fn the_four_fixture_times_render_through_the_handoff(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let session = opened();
    let mut pictures = Vec::new();
    for elapsed in [0., 1.25, 2., 2.25] {
        ask(&view, &session, elapsed, cx);
        cx.run_until_parked();
        paint(cx);
        view.read_with(cx, |view, _| {
            let shown = view.handoff.shown.as_ref().expect("the frame arrived");
            assert_eq!(shown.input.elapsed, elapsed);
            assert_eq!(shown.destination, destination());
        });
        pictures.push(shown_picture(&view, cx));
    }
    assert!(
        pictures
            .iter()
            .all(|picture| picture.len() == 400 * 225 * 4),
        "every frame is the box it was drawn for"
    );
    for pair in pictures.windows(2) {
        assert_ne!(pair[0], pair[1], "the score strips move with the clock");
    }
}

#[gpui::test]
fn a_session_of_frames_leaves_no_texture_behind(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let session = opened();
    let mut painted = 0;
    for elapsed in [0., 0.5, 1., 1.5] {
        ask(&view, &session, elapsed, cx);
        cx.run_until_parked();
        paint(cx);
        painted += 1;
        assert_eq!(
            view.read_with(cx, |view, _| view.handoff.dropped),
            painted - 1,
            "a replaced texture is dropped at the next paint"
        );
    }
    // The picture on the stage belongs to no later paint: the close hands it
    // back, and nothing is left waiting.
    cx.update(|window, cx| view.update(cx, |view, _| view.close(window)));
    view.read_with(cx, |view, _| {
        assert!(view.handoff.shown.is_none());
        assert_eq!(view.handoff.dropped, painted, "the last picture went too");
        assert!(view.handoff.retired.is_empty());
    });
}

#[gpui::test]
fn a_completion_after_the_close_releases_its_memory_only(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let session = opened();
    // The frame is still drawing when the box closes.
    ask(&view, &session, 0., cx);
    cx.update(|window, cx| view.update(cx, |view, _| view.close(window)));
    cx.run_until_parked();
    paint(cx);
    view.read_with(cx, |view, _| {
        assert!(view.handoff.shown.is_none(), "a shut box shows nothing");
        assert!(view.handoff.drawing.is_none(), "and holds no job");
        assert_eq!(view.handoff.dropped, 0, "nothing was ever shown to drop");
    });
    // A request after the close starts nothing.
    ask(&view, &session, 0.5, cx);
    cx.run_until_parked();
    view.read_with(cx, |view, _| assert!(view.handoff.shown.is_none()));
}

#[gpui::test]
fn a_zero_sized_stage_asks_for_nothing(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let session = opened();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            for size in [size(px(0.), px(225.)), size(px(400.), px(0.))] {
                let empty = Bounds::new(point(px(0.), px(0.)), size);
                view.request(&session, 0., empty, window, cx);
            }
        });
    });
    cx.run_until_parked();
    paint(cx);
    view.read_with(cx, |view, _| {
        assert!(
            view.handoff.look.is_none(),
            "a box with no pixels asks for no look"
        );
        assert!(view.handoff.drawing.is_none() && view.handoff.shown.is_none());
    });
}

#[gpui::test]
fn a_box_larger_than_the_atlas_is_bounded(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.update(|window, _| window.set_scale_factor(2.));
    let session = opened();
    let huge = Bounds::new(point(px(0.), px(0.)), size(px(10_000.), px(5_625.)));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.request(&session, 0., huge, window, cx));
    });
    cx.run_until_parked();
    paint(cx);
    view.read_with(cx, |view, _| {
        let shown = view
            .handoff
            .shown
            .as_ref()
            .expect("a bounded frame arrives");
        assert!(shown.destination.width <= MAX_SIDE);
        assert!(shown.destination.height <= MAX_SIDE);
        assert_eq!(
            shown.texture.size(0).width.0,
            shown.destination.width as i32,
            "the picture is the bounded box"
        );
    });
}

#[gpui::test]
fn a_fractional_scale_draws_a_whole_pixel_box(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.update(|window, _| window.set_scale_factor(1.35));
    let session = opened();
    ask(&view, &session, 0., cx);
    cx.run_until_parked();
    paint(cx);
    view.read_with(cx, |view, _| {
        let shown = view.handoff.shown.as_ref().expect("the frame arrives");
        assert_eq!(
            shown.destination,
            Destination {
                height: 304,
                width: 540
            }
        );
    });
}
