//! Where a thumb sits, how far into it a grab reaches, and how far dragging it
//! scrolls: the same numbers along a tab strip and down a Settings pane.

#![allow(clippy::unwrap_used)]

use super::*;
use core::prelude::v1::test;

/// A strip 400 wide whose tabs run 400 past it: a thumb 200 wide with 200 of
/// track to travel.
const VIEWPORT: f32 = 400.;
const MAX: f32 = 400.;

/// Whether `actual` landed on `expected`, as a mouse pointer's pixels do.
fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 0.5
}

#[test]
fn a_strip_whose_tabs_fit_draws_no_thumb() {
    assert_eq!(Thumb::of(400., 0., 0.), None);
    assert_eq!(Thumb::of(0., 100., 0.), None);
}

#[test]
fn the_thumb_spans_the_share_shown_and_travels_with_the_scroll() {
    // Half the tabs show, so the thumb is half the strip.
    let start = Thumb::of(VIEWPORT, MAX, 0.).unwrap();
    assert_eq!(
        start,
        Thumb {
            left: 0.,
            width: 200.
        }
    );
    let end = Thumb::of(VIEWPORT, MAX, MAX).unwrap();
    assert_eq!(
        end,
        Thumb {
            left: 200.,
            width: 200.
        }
    );
    // Scrolled past either end, as a bounce can, it stays in its track.
    let past = Thumb::of(VIEWPORT, MAX, 900.).unwrap();
    assert_eq!(past.left, 200.);
}

#[test]
fn many_tabs_keep_a_thumb_wide_enough_to_grab() {
    let thumb = Thumb::of(200., 100_000., 0.).unwrap();
    assert_eq!(thumb.width, MIN_THUMB);
}

#[test]
fn dragging_the_thumb_scrolls_in_proportion_and_stops_at_the_ends() {
    let thumb = Thumb {
        left: 0.,
        width: 200.,
    };
    assert_eq!(thumb.scrolled_at(VIEWPORT, MAX, 100.), 200.);
    assert_eq!(thumb.scrolled_at(VIEWPORT, MAX, -50.), 0.);
    assert_eq!(thumb.scrolled_at(VIEWPORT, MAX, 900.), MAX);
}

#[test]
fn a_grab_reaches_from_the_edge_the_pointer_took_hold_near() {
    // At the strip's left, a pointer on the thumb's left edge takes hold at
    // none of it, and on its right edge at all of it.
    let start = Thumb::of(VIEWPORT, MAX, 0.).unwrap();
    assert_eq!(start.grabbed_at(0., 0.), 0.);
    assert_eq!(start.grabbed_at(0., 200.), 200.);
    assert_eq!(start.grabbed_at(0., 190.), 190.);

    // Scrolled to the far end, the thumb runs from 200 to 400, so a pointer
    // halfway along it took hold 50 in.
    let end = Thumb::of(VIEWPORT, MAX, MAX).unwrap();
    assert_eq!(end.grabbed_at(0., 250.), 50.);
}

#[test]
fn a_dragged_thumb_scrolls_where_the_pointer_moved_it() {
    // Holding the thumb 100 in and moving the pointer 100 along its track
    // scrolls half of what the strip has left, as the thumb covers half of it.
    let thumb = Thumb::of(VIEWPORT, MAX, 0.).unwrap();
    let grab = thumb.grabbed_at(0., 100.);
    assert_eq!(grab, 100.);
    assert_eq!(thumb.dragged_to(VIEWPORT, MAX, 0., 200., grab), 200.);
}

#[test]
fn a_pointer_past_either_end_scrolls_to_the_end_and_no_further() {
    let thumb = Thumb::of(VIEWPORT, MAX, MAX / 2.).unwrap();
    let grab = thumb.grabbed_at(0., 250.);
    assert_eq!(thumb.dragged_to(VIEWPORT, MAX, 0., -900., grab), 0.);
    assert_eq!(thumb.dragged_to(VIEWPORT, MAX, 0., 900., grab), MAX);
}

#[test]
fn a_thumb_with_nowhere_to_travel_scrolls_nothing() {
    // A thumb as long as its track leaves no room to drag it.
    let whole = Thumb {
        left: 0.,
        width: VIEWPORT,
    };
    assert_eq!(whole.dragged_to(VIEWPORT, MAX, 0., 300., 100.), 0.);
}

#[test]
fn a_drag_that_spans_a_resize_stays_inside_its_track() {
    // A pointer takes hold of a 200-wide thumb 100 in, and the strip is then
    // narrowed to 200, where the thumb is 67 wide in 133 of track.
    let held = Thumb::of(VIEWPORT, MAX, 0.).unwrap().grabbed_at(0., 100.);
    let narrower = Thumb::of(200., MAX, 0.).unwrap();
    assert!(near(narrower.dragged_to(200., MAX, 0., 200., held), 300.));
    assert_eq!(narrower.dragged_to(200., MAX, 0., 900., held), MAX);

    // Widened to 800 instead, the pointer at the same place still scrolls
    // within the strip, and the far end is still the far end.
    let wider = Thumb::of(800., MAX, 0.).unwrap();
    assert!(wider.dragged_to(800., MAX, 0., 200., held) < MAX);
    assert_eq!(wider.dragged_to(800., MAX, 0., 900., held), MAX);
}

#[test]
fn a_pane_down_its_edge_uses_the_same_math() {
    // The Settings panes turn the strip on its side: the same 400-long
    // viewport and 400 of overflow, one starting 120 down the window.
    let thumb = Thumb::of(VIEWPORT, MAX, 200.).unwrap();
    assert_eq!(
        thumb,
        Thumb {
            left: 100.,
            width: 200.
        }
    );
    let grab = thumb.grabbed_at(120., 270.);
    assert_eq!(grab, 50.);
    // Moving the pointer 50 further down scrolls 100, where half the pane
    // shows, and holding on past the pane's foot stops there.
    assert_eq!(thumb.dragged_to(VIEWPORT, MAX, 120., 320., grab), 300.);
    assert_eq!(thumb.dragged_to(VIEWPORT, MAX, 120., 900., grab), MAX);
}
