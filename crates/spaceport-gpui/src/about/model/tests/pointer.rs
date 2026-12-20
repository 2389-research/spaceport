//! The pointer's rule: a disturbance needs twelve logical units and 120 ms since
//! the last, the field keeps eight at once, each lives 1.2 s of visible motion,
//! a pointer that leaves the art starts measuring again, and a still admits
//! nothing at all.

use super::*;
use crate::about::model::pointer;
use crate::about::render::vector;

/// A point of the art `units` logical units right of its middle, so a test says
/// how far the pointer moved in the unit the rule is written in.
fn reach(units: f32) -> Point {
    Point {
        x: 0.5 + units / vector::UNITS_WIDTH,
        y: 0.5,
    }
}

/// A disturbance needs both halves of the rule: a sample that has come far
/// enough but too soon admits nothing, one that arrives in time but has barely
/// moved admits nothing, and one that has done both is admitted.
#[test]
fn a_disturbance_needs_the_distance_and_the_time() {
    let mut model = generative();
    // The first sample of a frame is where the pointer was found, not a move.
    model.advance(1. / 60.);
    model.point_at(Some(reach(0.)));
    assert!(model.impulses().is_empty(), "the first sample was a move");
    // Far enough, but inside the 120 ms.
    model.advance(1. / 60.);
    model.point_at(Some(reach(60.)));
    assert!(model.impulses().is_empty(), "admitted inside 120 ms");
    // In time, but only four units on.
    model.advance(0.2);
    model.point_at(Some(reach(4.)));
    assert!(model.impulses().is_empty(), "admitted inside 12 units");
    // Both halves, so the disturbance is admitted.
    model.advance(0.2);
    model.point_at(Some(reach(124.)));
    assert_eq!(model.impulses().len(), 1, "the rule admitted nothing");
}

/// A drag across the art admits one disturbance every 120 ms of visible motion
/// and no faster, however many samples a frame carried: the samples arrive at
/// sixty a second and the field answers at eight.
#[test]
fn a_drag_admits_one_disturbance_every_hundred_and_twenty_milliseconds() {
    const FRAMES: u32 = 120;
    const STEP: f32 = 5.;
    let frame = 1. / 60.;
    let mut model = generative();
    let mut admitted: Vec<Impulse> = Vec::new();
    for frame_index in 0..=FRAMES {
        model.advance(frame);
        model.point_at(Some(reach(STEP * frame_index as f32 - 300.)));
        let fresh: Vec<Impulse> = model
            .impulses()
            .iter()
            .copied()
            .filter(|impulse| !admitted.contains(impulse))
            .collect();
        admitted.extend(fresh);
        assert!(
            model.impulses().len() <= pointer::MOST,
            "the field grew past eight"
        );
    }
    assert!(admitted.len() > 1, "a drag admitted nothing");
    let separation = admitted
        .windows(2)
        .map(|pair| pair[1].born - pair[0].born)
        .fold(f64::INFINITY, f64::min);
    assert!(
        separation >= pointer::GAP,
        "two impulses were {separation} s apart"
    );
    let elapsed = frame * f64::from(FRAMES);
    assert!(
        admitted.len() as f64 <= elapsed / pointer::GAP + 1.,
        "{} impulses in {elapsed} s",
        admitted.len()
    );
}

/// The field keeps eight at once: the newest is admitted and the oldest is what
/// makes room for it.
#[test]
fn the_field_keeps_eight_impulses() {
    let mut model = generative();
    model.advance(0.2);
    model.point_at(Some(reach(0.)));
    let mut admitted: Vec<Impulse> = Vec::new();
    for step in 1..=12 {
        model.advance(0.15);
        model.point_at(Some(reach(20. * step as f32)));
        let fresh: Vec<Impulse> = model
            .impulses()
            .iter()
            .copied()
            .filter(|impulse| !admitted.contains(impulse))
            .collect();
        admitted.extend(fresh);
        assert!(
            model.impulses().len() <= pointer::MOST,
            "the field grew past eight"
        );
    }
    assert!(
        admitted.len() > pointer::MOST,
        "the run never filled the field"
    );
    assert_eq!(model.impulses().len(), pointer::MOST);
    assert!(
        model.impulses()[0].born > admitted[0].born,
        "the oldest impulse made no room for the newest"
    );
}

/// An impulse lives 1.2 s of visible motion: it is there a second in and gone
/// once its life has run out.
#[test]
fn an_impulse_expires_after_its_life() {
    let mut model = generative();
    model.advance(0.2);
    model.point_at(Some(reach(0.)));
    model.advance(0.2);
    model.point_at(Some(reach(60.)));
    assert_eq!(model.impulses().len(), 1);
    model.advance(1.);
    assert_eq!(model.impulses().len(), 1, "expired inside its life");
    model.advance(0.3);
    assert!(model.impulses().is_empty(), "outlived its 1.2 s");
}

/// A still admits nothing and drops what the pointer had left: a paused or
/// reduced box shows no disturbance at all, however far the pointer travels.
#[test]
fn a_held_frame_admits_nothing_and_drops_the_field() {
    let mut model = generative();
    model.advance(0.2);
    model.point_at(Some(reach(0.)));
    model.advance(0.2);
    model.point_at(Some(reach(60.)));
    assert_eq!(model.impulses().len(), 1);
    model.hold();
    assert!(model.impulses().is_empty(), "the still kept the response");
    for step in 1..=5 {
        model.point_at(Some(reach(40. * step as f32)));
        model.hold();
        assert!(model.impulses().is_empty(), "a held frame admitted one");
    }
}

/// A pointer that leaves the art starts measuring again when it comes back: the
/// distance across the art is never a disturbance of its own, and the field it
/// left runs out its own life.
#[test]
fn leaving_the_art_starts_the_measurement_again() {
    let mut model = generative();
    model.advance(0.2);
    model.point_at(Some(reach(0.)));
    model.point_at(None);
    model.advance(0.2);
    model.point_at(Some(reach(300.)));
    assert!(model.impulses().is_empty(), "the crossing was admitted");
}

/// The baseline runs none of it: the stream a generative model answers with
/// disturbances leaves it empty.
#[test]
fn the_baseline_field_stays_empty() {
    let mut model = Model::new(Mode::Baseline, false);
    for step in 0..20 {
        model.advance(0.2);
        model.point_at(Some(reach(20. * step as f32)));
        assert!(model.impulses().is_empty(), "the baseline admitted one");
    }
}
