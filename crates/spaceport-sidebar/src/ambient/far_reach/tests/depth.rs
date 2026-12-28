//! What every Far Reach study rebuilt in 3D promises of the fleet it draws: one
//! mark for each counted agent, in that agent's ink and shape, in the gap for
//! the whole loop.

use super::*;
use crate::ambient::bench::solid::tests::every_agent_shows;

/// The studies rebuilt in 3D.
const SOLID: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 15, 16, 17, 18, 19];

#[test]
fn every_counted_agent_keeps_its_mark_in_the_gap_all_loop() {
    for &i in SOLID {
        every_agent_shows(i, |(w, h), seconds, bands, fleet| {
            frame(i, w, h, seconds, bands, fleet)
        });
    }
}

/// The most shapes and points study `i` draws over the family's panels, held to
/// a budget of its own: a frame is rebuilt every tick, so what it may hold is
/// bounded.
pub(in crate::ambient::far_reach) fn keeps_to_budget(i: usize, draws: usize, points: usize) {
    let peaks = peaks(i, 12);
    assert!(peaks.commands <= draws, "{} draws", peaks.commands);
    assert!(peaks.points <= points, "{} points", peaks.points);
    // The layer's own ceiling in a sidebar under 400 pixels wide.
    let panels = SIZES.into_iter().chain(PEAK_SIZES);
    for (w, h) in panels.filter(|(w, _)| *w < 400.) {
        for step in 0..12 {
            let drawn = frame(i, w, h, step as f32, &[], &shift(40)).draws.len();
            assert!(drawn < 3_000, "{drawn} draws in {w}x{h}");
        }
    }
}
