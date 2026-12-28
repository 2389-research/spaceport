//! Carillon's bells: the clapper meets the lip at every stroke, a harder shift
//! rings higher, every small bell keeps to its tower, and a frame keeps to its
//! budget.

use super::super::tests::depth::{in_a_berth, keeps_to_budget, never_jumps};
use super::*;
use crate::ambient::space::{dot, sub};

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(10, 4_600, 19_000);
}

/// The ball lies against the wall when the hoop leaves it, and not before.
#[test]
fn the_clapper_meets_the_lip_as_each_stroke_sounds() {
    in_a_berth((116., 236.), 13, |berth| {
        let gap = |t: f32| {
            let tower = Tower::at(t, 0.6, berth);
            let bell = tower.bell();
            let ball = bell
                .moved([0., 0., 22. * tower.cast])
                .turned([1., 0., 0.], tower.clapper())
                .place([0., 0., 73. * tower.cast]);
            let from = sub(ball, bell.at);
            let along = dot(from, bell.facing());
            let out = (dot(from, from) - along * along).max(0.).sqrt();
            let wall = PROFILE
                .windows(2)
                .find(|pair| along / tower.cast <= pair[1].1)
                .map_or(PROFILE[8].0, |pair| {
                    let f = (along / tower.cast - pair[0].1) / (pair[1].1 - pair[0].1);
                    mix(pair[0].0, pair[1].0, f)
                });
            (0.95 * wall - 8.5) - out / tower.cast
        };
        for stroke in 0..4 {
            let at = STROKE + 0.25 * stroke as f32;
            assert!(gap(at).abs() < 3., "stroke {stroke} left {}", gap(at));
            assert!(gap(at - 0.04) > 8., "stroke {stroke} came early");
        }
    });
}

#[test]
fn a_harder_shift_rings_the_bell_higher() {
    in_a_berth((116., 236.), 13, |berth| {
        assert!(Tower::at(0.125, 1., berth).swing() > 1.5 * Tower::at(0.125, 0., berth).swing());
    });
}

#[test]
fn no_mark_jumps_between_ticks() {
    for n in [1, 13, 40] {
        in_a_berth((116., 236.), n, |berth| {
            never_jumps(3., |t| {
                let tower = Tower::at(t, 0.8, berth);
                (0..n).map(|j| tower.tag(j)).collect()
            });
        });
    }
}
