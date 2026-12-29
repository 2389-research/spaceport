//! Stillwater's pool: a ring runs outward from its drop and dies before the
//! loop closes, lamps ride the water and keep apart, no mark jumps, and a frame
//! keeps to its budget.

use super::super::tests::depth::{in_a_berth, keeps_to_budget, never_jumps};
use super::*;

const HALF: (f32, f32) = (116., 236.);

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(13, 5_600, 26_000);
}

/// Follows the highest water along a line out from where the drop fell.
#[test]
fn a_ring_runs_outward_from_its_drop() {
    in_a_berth(HALF, 13, |berth| {
        let crest = |since: f32| {
            let pool = Pool::at(DROP + since, 0.3, berth);
            let (x, y) = pool.under();
            (0..200)
                .map(|n| n as f32)
                .max_by(|a, b| pool.height(x, y - a).total_cmp(&pool.height(x, y - b)))
                .unwrap_or(0.)
        };
        let run = [0.05, 0.09, 0.13].map(crest);
        assert!(run[0] + 10. < run[1] && run[1] + 10. < run[2], "{run:?}");
    });
}

#[test]
fn every_ring_has_died_before_its_drop_falls_again() {
    assert_eq!(Pool::left(LIFE), 0.);
    assert_eq!(Pool::left(0.999), 0.);
    assert!(Pool::left(0.05) > 0.5);
}

/// A lamp's mark stands the same height over the water whatever the water does.
#[test]
fn a_lamp_rides_the_water() {
    in_a_berth(HALF, 13, |berth| {
        for step in 0..48 {
            let pool = Pool::at(step as f32 / 48., 0.3, berth);
            for j in 0..13 {
                let (x, y) = pool.place(j);
                let (mark, water) = (pool.mark(j), pool.on(x, y, 0.));
                let over = (0..3).map(|k| (mark[k] - water[k]).powi(2)).sum::<f32>();
                let want = 1.05 * pool.size();
                assert!((over.sqrt() - want).abs() < 0.01, "{j} at {step}");
            }
        }
    });
}

#[test]
fn lamps_are_moored_clear_of_each_other() {
    for n in [2, 13, 40] {
        in_a_berth(HALF, n, |berth| {
            let pool = Pool::at(0., 0.3, berth);
            for a in 0..n {
                for b in 0..a {
                    let ((ax, ay), (bx, by)) = (pool.berth(a), pool.berth(b));
                    let apart = (ax - bx).hypot(ay - by);
                    assert!(apart > 1.5 * pool.size(), "{a} and {b} of {n}: {apart}");
                }
            }
        });
    }
}

#[test]
fn no_mark_jumps_between_ticks() {
    for n in [1, 13, 40] {
        in_a_berth(HALF, n, |berth| {
            never_jumps(3., |t| {
                let pool = Pool::at(t, 1., berth);
                (0..n).map(|j| pool.mark(j)).collect()
            });
        });
    }
}
