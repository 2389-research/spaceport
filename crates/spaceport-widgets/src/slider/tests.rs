//! A pointer's share of a track: both ends, a press past either one, a track
//! too narrow to divide by, and a pointer that is not a number.

use super::*;
use core::prelude::v1::test;
use gpui::{point, px, size};

/// A track 200 wide starting at 100, so a pointer at 200 is halfway along it.
fn track() -> Bounds<Pixels> {
    Bounds::new(point(px(100.), px(0.)), size(px(200.), px(16.)))
}

#[test]
fn a_pointer_on_the_track_reads_its_share_between_the_ends() {
    assert_eq!(pointer_fraction(px(100.), track()), 0.);
    assert_eq!(pointer_fraction(px(200.), track()), 0.5);
    assert_eq!(pointer_fraction(px(300.), track()), 1.);
}

#[test]
fn a_pointer_past_either_end_reads_that_end() {
    assert_eq!(pointer_fraction(px(0.), track()), 0.);
    assert_eq!(pointer_fraction(px(-50.), track()), 0.);
    assert_eq!(pointer_fraction(px(400.), track()), 1.);
}

#[test]
fn a_track_narrower_than_a_pixel_counts_as_one() {
    let collapsed = Bounds::new(point(px(100.), px(0.)), size(px(0.), px(16.)));
    assert_eq!(pointer_fraction(px(100.), collapsed), 0.);
    assert_eq!(pointer_fraction(px(100.5), collapsed), 0.5);
    assert_eq!(pointer_fraction(px(101.), collapsed), 1.);

    let negative = Bounds::new(point(px(100.), px(0.)), size(px(-8.), px(16.)));
    assert_eq!(pointer_fraction(px(100.), negative), 0.);
    assert_eq!(pointer_fraction(px(120.), negative), 1.);
}

#[test]
fn an_unmeasured_track_counts_as_a_pixel_and_an_unreadable_pointer_stays_unreadable() {
    let unmeasured = Bounds::new(point(px(100.), px(0.)), size(px(f32::NAN), px(16.)));
    assert_eq!(pointer_fraction(px(100.25), unmeasured), 0.25);

    assert!(pointer_fraction(px(f32::NAN), track()).is_nan());
    assert_eq!(pointer_fraction(px(f32::INFINITY), track()), 1.);
    assert_eq!(pointer_fraction(px(f32::NEG_INFINITY), track()), 0.);
}
