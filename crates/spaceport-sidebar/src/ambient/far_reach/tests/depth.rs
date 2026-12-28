//! What every Far Reach study rebuilt in 3D promises of the fleet it draws: one
//! mark for each counted agent, in that agent's ink and shape, in the gap for
//! the whole loop.

use super::*;
use crate::ambient::{
    bench::solid::{seen, tests::every_agent_shows},
    space::V3,
};

/// The studies rebuilt in 3D.
const SOLID: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];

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

/// Holds every place `at` gives to a step of `most` between ticks, the loop's
/// seam included, so no agent's mark is ever seen to jump.
pub(in crate::ambient::far_reach) fn never_jumps(most: f32, at: impl Fn(f32) -> Vec<V3>) {
    const FRAMES: usize = 720;
    let mut before = at((FRAMES - 1) as f32 / FRAMES as f32);
    for step in 0..FRAMES {
        let now = at(step as f32 / FRAMES as f32);
        for (j, (a, b)) in before.iter().zip(&now).enumerate() {
            let ((x, y), (u, v)) = (seen(*a).0, seen(*b).0);
            let moved = (u - x).hypot(v - y) as f32;
            assert!(moved < most, "mark {j} moved {moved} at {step}");
        }
        before = now;
    }
}

/// A berth `half` its size with `n` marks in it, for a test of a figure's own
/// geometry.
pub(in crate::ambient::far_reach) fn in_a_berth(
    half: (f32, f32),
    n: usize,
    test: impl FnOnce(&deck::Berth),
) {
    use crate::ambient::{bench::Bench, census};
    let census = census::census(&shift(n));
    let bench = Bench::new(
        &census,
        Unit::new(1., 1., 250., 472.),
        (f64::from(half.0), f64::from(half.1)),
        1.,
    );
    test(&deck::Berth {
        i: 0,
        bench,
        half,
        marks: bench.marks(),
    });
}
