//! What every Nearfield study rebuilt in 3D promises of the fleet it draws, and
//! the budget each is held to in place of the flat figure's own counts.

use super::*;
use crate::ambient::bench::solid::tests::every_agent_shows;

/// The studies rebuilt in 3D.
const SOLID: &[usize] = &[0, 1, 5, 6, 7, 8, 9];

#[test]
fn every_counted_agent_keeps_its_mark_in_the_gap_all_loop() {
    for &i in SOLID {
        every_agent_shows(i, |(w, h), seconds, bands, fleet| {
            frame(i, w, h, seconds, bands, fleet)
        });
    }
}

/// The most shapes and points study `i` draws over the family's panels, held to
/// a budget of its own and to the layer's: a frame is rebuilt every tick, so what
/// it may hold is bounded.
pub(in crate::ambient::nearfield) fn keeps_to_budget(i: usize, draws: usize, points: usize) {
    let peaks = Peaks::of(i, 12);
    assert!(peaks.commands <= draws, "{} draws", peaks.commands);
    assert!(peaks.vertices <= points, "{} points", peaks.vertices);
    assert!(peaks.longest <= 250, "a path of {} points", peaks.longest);
    assert!(peaks.sidebar < support::COMMANDS, "{}", peaks.sidebar);
    assert!(peaks.wide < support::WIDE_COMMANDS, "{}", peaks.wide);
}
