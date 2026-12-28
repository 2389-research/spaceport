//! What the bench promises whatever study draws on it: a bay's share of the
//! marks is disjoint from every other bay's and covers the census, and a derived
//! count lands where the handoff's `count` puts it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::SPANS;
use super::shift;
use crate::ambient::bench::{Bench, count};
use crate::ambient::census::{self, Census, Unit};
use crate::ambient::far_reach::support::bays;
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
fn a_derived_count_lands_between_its_bounds() {
    assert_eq!(count(0.9, 2, 10), 2);
    assert_eq!(count(3.99, 2, 10), 3);
    assert_eq!(count(41.6, 1, 12), 12);
    assert_eq!(count(-4., 0, 9), 0);
}

#[test]
fn every_span_is_long_enough_for_the_reclaims_ramp() {
    // A span at or under 110 local pixels would divide the reclaim's ramp by
    // zero, so the handoff composes every study taller than that.
    for (i, span) in SPANS.iter().enumerate() {
        assert!(*span > 110., "{i}");
    }
}
