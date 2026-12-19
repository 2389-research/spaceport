//! The session one open of the About box keeps: its id, its token, its
//! presentation, its clocks, and the generation that says which drawing a
//! finished frame belongs to — and the one close route every way out takes.

use super::*;
use crate::about::session::{Completion, Palette, Style};
use std::time::{Duration, Instant};

/// A frame's worth of the motion clock these tests read: every time below is
/// arithmetic on one instant, so no test waits for the wall clock.
const FRAME: Duration = Duration::from_millis(16);

/// `frames` frames after `now`.
fn frames_on(now: Instant, frames: u32) -> Instant {
    now + FRAME * frames
}

/// The generation the drawing is at, for a test to compare two readings.
fn generation(about: &AboutSession) -> u64 {
    about.completion().generation
}

/// The session id the window holds a session for, if it holds one.
fn open_id(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<u64> {
    view.read_with(cx, |view, _| view.about.as_ref().map(AboutSession::id))
}

/// The box opens on the design's own defaults: Vector, the scene's colours,
/// the decorative lettering on, the music off at 45%.
#[test]
fn the_box_opens_on_the_designs_defaults() {
    let about = AboutSession::open(Demo::Starfield, Instant::now());
    let presentation = about.presentation();
    assert_eq!(presentation.style, Style::Vector);
    assert_eq!(presentation.palette, Palette::Full);
    assert!(presentation.lettering);
    assert!(!presentation.music);
    assert_eq!(presentation.volume, 0.45);
    assert!(!about.paused(), "the clocks run from the open");
    assert_eq!(about.visual(), 0., "no visual time has passed");
    assert_eq!(about.module(), 0., "and no scene time either");
}

/// Two opens are two sessions, whatever scene they show: the id is the open's
/// own, so a result asked for by one can never be banked by the other.
#[test]
fn a_second_open_takes_a_new_session_id() {
    let now = Instant::now();
    let first = AboutSession::open(Demo::Starfield, now);
    let again = AboutSession::open(Demo::Starfield, now);
    assert_ne!(first.id(), again.id());
    assert_eq!(first.selection(), Demo::Starfield);
    assert_eq!(again.selection(), Demo::Starfield);
    assert_ne!(first.completion(), again.completion());
}

/// A finished frame is banked only by the open that asked for it, at the
/// drawing it asked for: a closed session and an older generation are both
/// discarded, and discarding releases memory and nothing else.
#[test]
fn a_result_from_a_closed_session_is_discarded() {
    let now = Instant::now();
    let mut about = AboutSession::open(Demo::Plasma, now);
    let asked = about.completion();
    assert!(about.accepts(asked), "an open banks its own request");

    // Another open's request, even for the same scene and generation.
    let other = AboutSession::open(Demo::Plasma, now);
    assert!(!about.accepts(other.completion()));
    assert!(!other.accepts(asked));

    // A drawing the box has moved past: the style change took a new one.
    about.set_style(Style::Pixel);
    assert!(!about.accepts(asked), "an older generation is discarded");
    let current = about.completion();
    assert!(about.accepts(current));

    // And the close revokes the token, so even the current one is refused.
    assert!(about.close(now));
    assert!(!about.accepts(current), "a closed session banks nothing");
    assert!(!about.accepts(Completion {
        generation: current.generation,
        session: current.session,
    }));
}

/// The close route is once-only: the first caller tears the session down and
/// every later one — a second route meeting the first — finds nothing to do.
#[test]
fn the_close_route_runs_once_and_a_repeat_is_a_no_op() {
    let now = Instant::now();
    let mut about = AboutSession::open(Demo::CopperBars, now);
    let was = generation(&about);
    assert!(about.close(now));
    assert_eq!(generation(&about), was.wrapping_add(1));
    for _ in 0..3 {
        assert!(
            !about.close(frames_on(now, 1)),
            "a repeat tore it down again"
        );
    }
    // The visual clock stands where the close left it.
    let stopped = about.visual();
    about.advance(frames_on(now, 100));
    assert_eq!(about.visual(), stopped, "a closed session keeps time");
}

/// Every drawing change takes a new generation with it — the scene, the style,
/// the tint, the lettering, the pause and a resize — while reselecting the
/// scene already showing moves nothing at all.
#[test]
fn every_drawing_change_takes_a_new_generation() {
    const TINT: Palette = Palette::Tint(0x00eb_00d3);
    let now = Instant::now();
    let mut about = AboutSession::open(Demo::CopperBars, now);

    // Each change names itself, so a failure says which one moved wrongly.
    let changed = |about: &mut AboutSession, was: u64, what: &str| {
        let is = generation(about);
        assert_eq!(is, was.wrapping_add(1), "{what} moved the generation wrong");
        is
    };
    let mut was = generation(&about);
    about.select(Demo::Plasma, now);
    was = changed(&mut about, was, "a new scene");
    about.set_style(Style::Pixel);
    was = changed(&mut about, was, "a new style");
    about.set_palette(TINT);
    was = changed(&mut about, was, "a new tint");
    about.set_palette(Palette::Mono);
    was = changed(&mut about, was, "the mono palette");
    about.set_lettering(false);
    was = changed(&mut about, was, "the lettering hidden");
    about.set_paused(true, now);
    was = changed(&mut about, was, "a pause");
    about.resize();
    was = changed(&mut about, was, "a resize");

    // The scene already showing, the style already drawn, the tint already
    // set, the pause already on: asking again for what the box already does is
    // a no-op, as a picker's second press on the current scene is.
    about.select(Demo::Plasma, now);
    about.set_style(Style::Pixel);
    about.set_palette(Palette::Mono);
    about.set_lettering(false);
    about.set_paused(true, now);
    assert_eq!(generation(&about), was, "a no-op moved the generation");
}

/// Time passing and sound are not drawing changes: the generation holds still
/// across ticks — or a slower renderer would starve — and turning the music on
/// restarts no frame.
#[test]
fn time_ticks_and_sound_leave_the_generation_alone() {
    let now = Instant::now();
    let mut about = AboutSession::open(Demo::Rotozoom, now);
    let opened = generation(&about);
    for frame in 1..=60 {
        about.advance(frames_on(now, frame));
        assert_eq!(generation(&about), opened, "tick {frame}");
    }
    let ran = about.visual();
    assert!((ran - 0.96).abs() < 0.001, "the clock ran {ran}");

    about.set_music(true);
    about.set_volume(0.8);
    assert_eq!(generation(&about), opened, "sound moved the drawing");
    assert!(about.presentation().music);
    assert_eq!(about.presentation().volume, 0.8);
}

/// A paused box keeps both clocks where they stood and resumes from there; a
/// new scene starts the scene's own time at zero and keeps the visual clock.
#[test]
fn the_clocks_stop_while_paused_and_a_scene_starts_its_own_time() {
    let now = Instant::now();
    let mut about = AboutSession::open(Demo::Starfield, now);
    about.advance(frames_on(now, 30));
    let ran = about.visual();
    assert!(about.module() > 0.);

    about.set_paused(true, now);
    about.advance(frames_on(now, 100));
    assert!(about.paused());
    assert_eq!(about.visual(), ran, "a paused box keeps its visual time");

    about.set_paused(false, frames_on(now, 100));
    about.select(Demo::SineScroller, frames_on(now, 100));
    assert_eq!(about.module(), 0., "a selection starts the scene at zero");
    assert_eq!(about.visual(), ran, "and keeps the visual clock's phase");
}

/// The volume stays inside 0 and 1 whatever it is handed.
#[test]
fn the_volume_is_held_inside_its_range() {
    let mut about = AboutSession::open(Demo::Starfield, Instant::now());
    for (given, held) in [(-1., 0.), (0., 0.), (0.45, 0.45), (1., 1.), (4., 1.)] {
        about.set_volume(given);
        assert_eq!(about.presentation().volume, held, "volume {given}");
    }
}

/// OK, Escape and another page taking the overlay are the same teardown: the
/// window keeps no session afterwards, and the next open is a new session.
#[gpui::test]
fn every_way_out_of_the_box_closes_the_one_session(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(800.), px(600.)));
    let mut opened: Vec<u64> = Vec::new();

    // OK, the footer's own button.
    open_about_with(&view, Demo::Starfield, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    opened.push(open_id(&view, cx).expect("the open made a session"));
    let close = cx.debug_bounds("about-close").expect("the footer is drawn");
    cx.simulate_click(close.center(), Modifiers::default());
    assert_eq!(open_id(&view, cx), None, "OK left a session behind");

    // Escape.
    open_about_with(&view, Demo::Starfield, cx);
    opened.push(open_id(&view, cx).expect("the open made a session"));
    cx.simulate_keystrokes("escape");
    assert_eq!(open_id(&view, cx), None, "Escape left a session behind");

    // Another page taking the overlay, which starts at `open_menu` as every
    // page does.
    open_about_with(&view, Demo::Starfield, cx);
    opened.push(open_id(&view, cx).expect("the open made a session"));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_menu(window, cx);
        })
    });
    assert_eq!(
        open_id(&view, cx),
        None,
        "another page left a session behind"
    );

    // Three ways out, three opens, three sessions — and a close with nothing
    // open is a no-op rather than a second teardown.
    let mut distinct = opened.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), opened.len(), "an id was reused: {opened:?}");
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.close_about();
            view.close_about();
            assert!(view.about.is_none());
            view.open_menu(window, cx);
        })
    });
}

/// A window torn down with the box open takes the same route: the session
/// drops with the window, and the window that follows opens its own.
#[gpui::test]
fn a_window_torn_down_with_the_box_open_takes_the_same_route(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_about_with(&view, Demo::Plasma, cx);
    let first = open_id(&view, cx).expect("the open made a session");
    cx.update(|window, _| window.remove_window());
    drop(view);

    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_about_with(&view, Demo::Plasma, cx);
    let second = open_id(&view, cx).expect("the open made a session");
    assert_ne!(second, first, "the new window reused the old session");
}
