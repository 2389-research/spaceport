//! Shoal's school: it wheels through depth, keeps its order down the water, and
//! no ray jumps, not even as it rolls.

use super::*;

#[test]
fn the_school_wheels_in_front_of_the_column_and_behind_it() {
    let depth = |t: f32| swimmer(t, 0, 0.5, 100.).place([0.; 3])[2];
    let depths: Vec<f32> = (0..48).map(|n| depth(n as f32 / 48.)).collect();
    assert!(depths.iter().any(|z| *z > 40.) && depths.iter().any(|z| *z < -40.));
}

/// A blocked ray is listed first, so it has to stay above the rest wherever the
/// wheel has carried it.
#[test]
fn a_ray_listed_first_swims_highest() {
    for n in 0..24 {
        let t = n as f32 / 24.;
        let level = |j: usize| swimmer(t, j, (j as f32 + 0.5) / 5., 180.).place([0.; 3])[1];
        assert!((1..5).all(|j| level(j - 1) < level(j)), "at {t}");
    }
}

#[test]
fn no_ray_jumps_while_the_roll_runs_down_the_school() {
    const FRAMES: usize = 720;
    for n in 0..FRAMES {
        let at = |n: usize| swimmer((n % FRAMES) as f32 / FRAMES as f32, 3, 0.4, 180.);
        for p in [[0.; 3], [0., SPAN, 0.]] {
            let (a, b) = (at(n).place(p), at(n + 1).place(p));
            assert!(
                (0..3).all(|k| (a[k] - b[k]).abs() < 4.),
                "frame {n}: {a:?} {b:?}"
            );
        }
    }
}
