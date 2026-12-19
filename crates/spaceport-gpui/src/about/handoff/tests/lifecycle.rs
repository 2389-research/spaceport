//! The state machine without a window: what takes a generation, what waits
//! behind a job, the frames it refuses, and the box it bounds.

use super::*;

#[test]
fn a_tick_takes_no_generation_and_a_new_picture_does() {
    let session = opened();
    let mut handoff = Handoff::default();
    let first = handoff
        .want(FrameInput::of(&session, 0.), destination())
        .expect("the first frame draws");
    handoff.accept(finished(first, destination()), Scratch::default());
    let generation = handoff.generation;
    let later = handoff
        .want(FrameInput::of(&session, 1.25), destination())
        .expect("the next instant draws");
    assert_eq!(later.generation, generation, "the clock took a generation");
    handoff.accept(finished(later, destination()), Scratch::default());
    let mut paused = session.clone();
    paused.paused = true;
    assert!(
        handoff
            .want(FrameInput::of(&paused, 1.25), destination())
            .is_none(),
        "a paused clock asks for the instant it holds"
    );
    assert_eq!(generation, handoff.generation, "pausing changes no picture");
    let mut picked = session.clone();
    picked.style = Style::Pixel;
    let redrawn = handoff
        .want(FrameInput::of(&picked, 1.25), destination())
        .expect("the new treatment draws");
    assert_ne!(redrawn.generation, generation, "the picture changed");
}

#[test]
fn a_new_picture_puts_its_ground_on_the_stage() {
    let session = opened();
    let mut handoff = Handoff::default();
    let first = handoff
        .want(FrameInput::of(&session, 0.), destination())
        .expect("the first frame draws");
    handoff.accept(finished(first, destination()), Scratch::default());
    let shown = handoff.ground();
    assert!(handoff.shown.is_some());
    let mut other = session.clone();
    other.palette = Palette::Mono;
    handoff.want(FrameInput::of(&other, 0.), destination());
    assert!(handoff.shown.is_none(), "the picture it replaced is gone");
    assert_eq!(handoff.retired.len(), 1, "and kept for the window to drop");
    assert_ne!(
        handoff.ground(),
        shown,
        "the stage shows the new session's ground"
    );
}

#[test]
fn one_job_in_flight_and_the_newest_request_waits_behind_it() {
    let session = opened();
    let mut handoff = Handoff::default();
    let first = handoff
        .want(FrameInput::of(&session, 0.), destination())
        .expect("the first frame draws");
    assert!(
        handoff
            .want(FrameInput::of(&session, 0.05), destination())
            .is_none(),
        "one job at a time"
    );
    assert!(
        handoff
            .want(FrameInput::of(&session, 0.1), destination())
            .is_none()
    );
    handoff.accept(finished(first, destination()), Scratch::default());
    let (next, at) = handoff.next().expect("the newest request waited");
    assert_eq!(
        next.elapsed, 0.1,
        "the older request was replaced, not queued"
    );
    assert_eq!(at, destination());
    assert!(handoff.next().is_none(), "nothing else was queued");
}

#[test]
fn a_paused_clock_asks_for_nothing_new() {
    let session = opened();
    let mut handoff = Handoff::default();
    let first = handoff
        .want(FrameInput::of(&session, 2.), destination())
        .expect("the frame draws");
    handoff.accept(finished(first, destination()), Scratch::default());
    assert!(
        handoff
            .want(FrameInput::of(&session, 2.), destination())
            .is_none(),
        "the instant on the stage is already drawn"
    );
}

#[test]
fn a_frame_from_an_earlier_picture_is_refused() {
    let session = opened();
    let mut handoff = Handoff::default();
    let stale = handoff
        .want(FrameInput::of(&session, 0.), destination())
        .expect("the old picture draws");
    // The reader picks a treatment while that picture is still drawing.
    let mut other = session.clone();
    other.style = Style::Pixel;
    handoff.want(FrameInput::of(&other, 0.), destination());
    assert_eq!(
        handoff.accept(finished(stale, destination()), Scratch::default()),
        Taken::Stale
    );
    assert!(
        handoff.shown.is_none(),
        "a stale frame never reaches the stage"
    );
    assert!(handoff.drawing.is_none(), "the busy slot is free again");
    let (next, _) = handoff.next().expect("the new picture waited");
    assert_eq!(next.style, Style::Pixel);
}

#[test]
fn a_frame_from_another_open_is_refused() {
    let asked = opened();
    let other = opened();
    let mut handoff = Handoff::default();
    let input = handoff
        .want(FrameInput::of(&asked, 0.), destination())
        .expect("the frame draws");
    let mut frame = finished(input, destination());
    frame.input.session = other.token();
    assert_eq!(handoff.accept(frame, Scratch::default()), Taken::Stale);
    assert!(handoff.shown.is_none());
}

#[test]
fn a_frame_drawn_for_another_box_is_refused() {
    let session = opened();
    let mut handoff = Handoff::default();
    let input = handoff
        .want(FrameInput::of(&session, 0.), destination())
        .expect("the frame draws");
    let resized = Destination::of(stage(), 2.).expect("a doubled box holds pixels");
    assert_eq!(
        handoff.accept(finished(input, resized), Scratch::default()),
        Taken::Stale
    );
    assert!(handoff.shown.is_none());
}

#[test]
fn an_unchanged_frame_keeps_the_texture_it_has() {
    let session = opened();
    let mut handoff = Handoff::default();
    let input = handoff
        .want(FrameInput::of(&session, 1.), destination())
        .expect("the frame draws");
    handoff.accept(finished(input, destination()), Scratch::default());
    let texture = handoff
        .shown
        .as_ref()
        .expect("the frame is on the stage")
        .texture
        .clone();
    assert_eq!(
        handoff.accept(finished(input, destination()), Scratch::default()),
        Taken::Current
    );
    assert!(
        Arc::ptr_eq(
            &texture,
            &handoff.shown.as_ref().expect("it is still shown").texture
        ),
        "the same picture kept its texture"
    );
    assert!(
        handoff.retired.is_empty(),
        "the atlas was not asked for a second picture"
    );
}

#[test]
fn a_shut_handoff_asks_for_and_accepts_nothing() {
    let session = opened();
    let mut handoff = Handoff::default();
    let asked = handoff
        .want(FrameInput::of(&session, 0.), destination())
        .expect("the frame draws");
    handoff.shut();
    assert!(
        handoff
            .want(FrameInput::of(&session, 0.5), destination())
            .is_none()
    );
    assert_eq!(
        handoff.accept(finished(asked, destination()), Scratch::default()),
        Taken::Stale
    );
    assert!(handoff.shown.is_none());
    assert!(handoff.next().is_none());
}

#[test]
fn a_stage_that_holds_no_pixels_asks_for_no_frame() {
    let flat = |width: f32, height: f32| {
        Destination::of(
            Bounds::new(point(px(0.), px(0.)), size(px(width), px(height))),
            1.,
        )
    };
    assert_eq!(flat(0., 225.), None);
    assert_eq!(flat(400., 0.), None);
    assert_eq!(flat(0.2, 225.), None, "a box that rounds to no pixels");
    assert_eq!(flat(f32::NAN, 225.), None);
    assert_eq!(flat(400., 225.), Some(destination()));
}

#[test]
fn a_box_larger_than_the_atlas_is_bounded_before_its_row() {
    let huge = Destination::of(
        Bounds::new(point(px(0.), px(0.)), size(px(10_000.), px(5_625.))),
        2.,
    )
    .expect("a huge box still holds pixels");
    assert!(huge.width <= MAX_SIDE && huge.height <= MAX_SIDE);
    assert!(u64::from(huge.width) * u64::from(huge.height) * 4 <= MAX_BYTES);
    let ratio = f64::from(huge.width) / f64::from(huge.height);
    assert!((ratio - 16. / 9.).abs() < 0.01, "the box kept its aspect");
}

#[test]
fn a_fractional_scale_rounds_to_whole_pixels() {
    let sized = Destination::of(stage(), 1.35).expect("the box holds pixels");
    assert_eq!((sized.width, sized.height), (540, 304));
}
