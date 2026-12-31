//! Flashover's towers and arcs: an arc is always on the metal at both ends, it
//! climbs and the loop closes, blocked agents bring the towers closer, and the
//! terminals keep apart and in the room.

use super::super::tests::solid::keeps_to_budget;
use super::*;
use crate::ambient::bench::solid::seen;

fn at(share: f32, near: f32, high: f32) -> Pair {
    Pair::at(share, (0.5, 0., near), (0, high), Whirl::default())
}

/// How far `a` is from `b`.
fn apart(a: V3, b: V3) -> f32 {
    sub(a, b).iter().map(|v| v * v).sum::<f32>().sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(3, 5_400, 24_000);
}

#[test]
fn both_ends_of_an_arc_stay_on_the_metal() {
    for step in 0..96 {
        let pair = at(step as f32 / 96., 1., 236.);
        for n in 0..ALOFT {
            let (u, a) = pair.heights()[n];
            if a < 0.05 {
                continue;
            }
            for strand in 0..5 {
                for (f, side) in [(0., -1.), (1., 1.)] {
                    let end = pair.along(f, u, (n, strand));
                    assert!(end.iter().all(|v| v.is_finite()));
                    let off = apart(end, pair.spine(side, u.min(1.), 0.));
                    assert!(off < 17., "an arc's end is {off} from its tower at {u}");
                }
            }
        }
    }
}

#[test]
fn an_arc_climbs_until_it_goes_out() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let now = at(step as f32 / FRAMES as f32, 1., 236.).heights();
        let then = at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 1., 236.).heights();
        for (now, then) in now.iter().zip(&then) {
            let climbs = then.0 > now.0 - 1e-4;
            assert!(climbs || now.1 < 0.35, "a bright arc fell at {step}");
        }
    }
}

#[test]
fn a_blocked_fleet_brings_the_towers_closer() {
    let gap = |near| {
        let pair = at(0.2, near, 236.);
        apart(pair.spine(-1., 1., 0.), pair.spine(1., 1., 0.))
    };
    assert!(gap(0.8) < 0.85 * gap(1.));
}

#[test]
fn the_terminals_keep_apart_and_in_the_room() {
    for (n, high) in [(6, 236.), (12, 420.), (40, 236.), (40, 420.)] {
        for step in 0..24 {
            let pair = at(step as f32 / 24., 1., high);
            let marks: Vec<_> = (0..n).map(|j| seen(pair.terminal(j, n)).0).collect();
            for (j, a) in marks.iter().enumerate() {
                let inside = a.0.abs() < 114. && (a.1.abs() as f32) < 0.5 * high - 4.;
                assert!(inside, "terminal {j} of {n} is at {a:?} in {high}");
                for b in &marks[j + 1..] {
                    let gap = (a.0 - b.0).hypot(a.1 - b.1);
                    assert!(gap > 5., "terminal {j} of {n} is crowded: {gap}");
                }
            }
        }
    }
}
