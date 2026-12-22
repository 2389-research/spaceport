//! What the bench promises whatever study draws on it: a bay's share of the
//! marks is disjoint from every other bay's and covers the census, the lattice
//! gives each mark one place, and a derived count lands where the handoff's
//! `count` puts it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::{SPANS, frame};
use super::shift;
use crate::ambient::bench::{Bench, TURN, count, peak, under};
use crate::ambient::census::{self, Census, Unit};
use crate::ambient::far_reach::support::{bays, grid};
use crate::ambient::stage::{self, Stage};
use spaceport_client::protocol::AgentStatus;

/// The bench a study composed for `span` local pixels draws in, in a stage the
/// gap's own size and scale give it.
fn laid(census: &Census, stage: Stage, span: f32, half: (f64, f64)) -> Bench<'_> {
    Bench::new(
        census,
        Unit::new(stage.scale_x, stage.scale_y, span, stage.room),
        half,
        1.,
    )
}

/// A census of `agents` mixed agents, and the gap a 232 by 640 panel leaves.
fn census_of(agents: usize) -> Census {
    census::census(&shift(agents))
}

#[test]
fn a_bay_takes_every_nth_mark_and_the_shares_cover_the_census() {
    let census = census_of(23);
    let stage = stage::stage(0, 232., 640., &[], false);
    let bench = laid(&census, stage, 258., (116., 320.));
    let filled = bays(bench, 242., 8);
    assert!(filled.len() > 1, "{}", filled.len());
    // Every counted agent is drawn once, in exactly one bay: a bay keeps its own
    // slice rather than repeating a neighbour's agents to fill its own room.
    for status in [
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Done,
        AgentStatus::Unknown,
    ] {
        let drawn: usize = filled
            .iter()
            .map(|bay| {
                (0..bay.marks.len())
                    .filter(|j| bay.marks.get(*j) == status)
                    .count()
            })
            .sum();
        assert_eq!(drawn, census.count(status), "{status:?}");
    }
}

#[test]
fn the_bays_follow_the_gaps_long_axis() {
    let census = census_of(13);
    let stage = stage::stage(0, 232., 640., &[], false);
    let tall = bays(laid(&census, stage, 258., (116., 320.)), 242., 8);
    // A tall gap stacks its modules down the middle, so every bay shares one
    // column and each has a row of its own.
    assert!(tall.iter().all(|bay| bay.x == 0.));
    assert!(tall.windows(2).all(|pair| pair[1].y > pair[0].y));

    let wide = bays(laid(&census, stage, 258., (450., 116.)), 242., 8);
    assert!(wide.iter().all(|bay| bay.y == 0.));
    assert!(wide.windows(2).all(|pair| pair[1].x > pair[0].x));
}

#[test]
fn the_lattice_gives_each_mark_one_place() {
    let census = census_of(37);
    let stage = stage::stage(0, 232., 640., &[], false);
    let bench = laid(&census, stage, 258., (116., 320.));
    let places = grid(bench, bench.mark_count());
    assert_eq!(places.len(), bench.mark_count());
    for (j, place) in places.iter().enumerate() {
        assert_eq!(place.j, j);
        assert_eq!(Some(place.slot), bench.slot(j));
        // A place sits inside the gap, and its cell is wide and tall enough to
        // hold the mark it carries.
        assert!(place.x.abs() <= bench.across() && place.y.abs() <= bench.down());
        assert!(place.dx > 0. && place.dy > 0.);
    }
    assert!(grid(bench, 0).is_empty());
}

#[test]
fn a_derived_count_lands_between_its_bounds() {
    assert_eq!(count(0.9, 2, 10), 2);
    assert_eq!(count(3.99, 2, 10), 3);
    assert_eq!(count(41.6, 1, 12), 12);
    assert_eq!(count(-4., 0, 9), 0);
}

#[test]
fn a_bound_just_off_a_whole_number_counts_as_that_number() {
    // The stage's scales are `f32`, so a bound the handoff measures as a whole
    // number of shapes can land a millionth above it here.
    assert_eq!(under(281.), 281);
    assert_eq!(under(281.000_000_09), 281);
    assert_eq!(under(281.02), 282);
    assert_eq!(under(0.), 0);
    assert_eq!(under(-3.), 0);
}

#[test]
fn a_peak_is_one_at_its_own_zero() {
    assert!((peak(0.) - 1.).abs() < 1e-12);
    assert!(peak(std::f64::consts::PI) < 1e-12);
    // Symmetric about its own peak, so the kernel a storm band or a glow is
    // drawn with reads the same either side.
    assert_eq!(peak(0.7), peak(-0.7));
}

#[test]
fn the_loop_closes_on_the_angle_and_the_frame_alike() {
    assert!((TURN - std::f64::consts::TAU).abs() < 1e-12);
    let fleet = shift(13);
    let closed = frame(0, 232., 640., 0., &[], &fleet);
    let later = frame(0, 232., 640., 12., &[], &fleet);
    assert_eq!(closed, later);
}

#[test]
fn every_span_is_long_enough_for_the_reclaims_ramp() {
    // A span at or under 110 local pixels would divide the reclaim's ramp by
    // zero, so the handoff composes every study taller than that.
    for (i, span) in SPANS.iter().enumerate() {
        assert!(*span > 110., "{i}");
    }
}

#[test]
fn a_sway_crosses_in_the_doubles_a_figures_geometry_is_measured_in() {
    let census = census_of(13);
    let stage = stage::stage(0, 232., 640., &[], false);
    let bench = laid(&census, stage, 258., (116., 320.));
    // The census's own reading of the fleet, to the precision it is read at.
    for (q, bias, turns) in [(0.7, 1.3, 2), (2.1, 0., 3), (5.5, -4.2, 1)] {
        let reading = f64::from(census.sway(q as f32, bias as f32, turns));
        assert!((bench.sway(q, bias, turns) - reading).abs() < 1e-6);
    }
    // A study reads its own tangent off two phases a thousandth of the loop
    // apart, and `f32` rounds both biases to one number: the bench crosses them
    // in the doubles the rest of a figure is measured in.
    let (q, bias) = (3.3, 13.);
    assert_ne!(bench.sway(q, bias, 3), bench.sway(q, bias + 1e-7, 3));
}
