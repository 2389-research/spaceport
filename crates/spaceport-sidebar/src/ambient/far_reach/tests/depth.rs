//! What every Far Reach study rebuilt in 3D promises of the fleet it draws: one
//! mark for each counted agent, in that agent's ink and shape, in the gap for
//! the whole loop.

use super::*;
use crate::ambient::bench::solid::tests::marks;

/// The studies rebuilt in 3D.
const SOLID: &[usize] = &[0, 1, 2];

#[test]
fn every_counted_agent_keeps_its_mark_in_the_gap_all_loop() {
    for &i in SOLID {
        for (w, h, bands) in [
            (232., 720., vec![(0., 236.)]),
            (232., 480., vec![(0., 270.)]),
            (380., 720., vec![(0., 236.)]),
            (900., 312., Vec::new()),
        ] {
            for each in [1, 3, 10] {
                let states = [
                    AgentStatus::Blocked,
                    AgentStatus::Working,
                    AgentStatus::Idle,
                    AgentStatus::Done,
                ];
                let agents: Vec<_> = states.iter().flat_map(|&s| vec![s; each]).collect();
                for step in 0..24 {
                    let seconds = step as f32 / 2.;
                    let drawn = frame(i, w, h, seconds, &bands, &fleet(&agents));
                    for status in states {
                        assert_eq!(
                            marks(&drawn, status),
                            each,
                            "{i} in {w}x{h} at {seconds}: {status:?}"
                        );
                    }
                }
            }
        }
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
