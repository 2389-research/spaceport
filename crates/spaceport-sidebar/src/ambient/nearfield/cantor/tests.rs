//! Cantor's figure: it closes on itself, the pen is always where the two bars
//! cross and inside the case, a busy fleet opens the ribbon, and the studs keep
//! apart and in the room.

use super::super::tests::solid::keeps_to_budget;
use super::*;
use crate::ambient::{bench::solid::seen, space::sub};

fn at(share: f32, load: f32, high: f32) -> Case {
    Case::at(share, load, 0., (0, high))
}

/// How far `a` is from `b`.
fn apart(a: V3, b: V3) -> f32 {
    sub(a, b).iter().map(|v| v * v).sum::<f32>().sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(2, 3_800, 16_000);
}

#[test]
fn the_figure_closes_and_never_jumps() {
    let case = at(0.3, 0.5, 236.);
    assert!(apart(case.trace(0.2, 0.), case.trace(1.2, 0.)) < 0.05);
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let pen = |step: usize| {
            let case = at(step as f32 / FRAMES as f32, 0.5, 236.);
            case.trace(case.along(), 0.)
        };
        let moved = apart(pen(step), pen((step + 1) % FRAMES));
        assert!(moved < 7., "the pen jumped {moved} at {step}");
    }
}

#[test]
fn the_ribbon_stays_in_the_case() {
    for high in [120., 236., 460.] {
        for step in 0..24 {
            let case = Case::at(step as f32 / 24., 1., 1., (0, high));
            for n in 0..=60 {
                for lag in [0., case.width()] {
                    let [x, y, z] = case.trace(n as f32 / 60., lag);
                    assert!(x.abs() < WIDE && y.abs() < case.tall && z.abs() < THICK);
                }
            }
        }
    }
}

#[test]
fn a_busy_fleet_opens_the_ribbon() {
    let wide = |load| {
        let case = at(0.3, load, 236.);
        (0..60)
            .map(|n| {
                apart(
                    case.trace(n as f32 / 60., 0.),
                    case.trace(n as f32 / 60., case.width()),
                )
            })
            .sum::<f32>()
    };
    assert!(wide(1.) > 1.4 * wide(0.));
}

#[test]
fn the_studs_keep_apart_and_in_the_room() {
    for (n, high) in [(6, 236.), (13, 460.), (40, 236.), (40, 460.)] {
        for step in 0..24 {
            let case = at(step as f32 / 24., 0.5, high);
            let studs: Vec<_> = (0..n).map(|j| seen(case.stud(j, n)).0).collect();
            for (j, a) in studs.iter().enumerate() {
                let inside = a.0.abs() < 114. && (a.1.abs() as f32) < 0.5 * high - 3.;
                assert!(inside, "stud {j} of {n} is at {a:?} in {high}");
                for b in &studs[j + 1..] {
                    assert!(
                        (a.0 - b.0).hypot(a.1 - b.1) > 6.,
                        "stud {j} of {n} is crowded"
                    );
                }
            }
        }
    }
}
