//! Grist's glass: grain is neither made nor lost, the thrown glass is the one
//! the loop began with, the cups keep clear of each other, and a frame keeps to
//! its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;
use crate::ambient::space::sub;

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(7, 4_800, 24_000);
}

/// What a stretch of a bulb holds, in bulbs.
fn between((near, far): (f32, f32)) -> f32 {
    held(far) - held(near)
}

#[test]
fn no_grain_is_made_or_lost() {
    for step in 0..240 {
        let mill = Mill::at(step as f32 / 240., 0.5, 400.);
        let above = held(level(FILL * (1. - mill.run())));
        let all = above + between(mill.lower());
        assert!((all - FILL).abs() < 0.01, "{all} at {step}");
    }
}

/// Thrown over, the grain lies where the loop finds it: against the neck of what
/// is now the upper bulb.
#[test]
fn the_glass_ends_the_loop_as_it_began() {
    let (first, last) = (Mill::at(0., 0.5, 400.), Mill::at(0.9999, 0.5, 400.));
    let (near, far) = last.lower();
    assert!(near < 0.03, "{near} from the neck");
    assert!((far - level(FILL)).abs() < 0.01);
    for angle in [PI / 3., PI, 5. * PI / 3.] {
        let gap = sub(
            first.within(1., 1., 48., angle),
            last.within(-1., 1., 48., -angle),
        );
        assert!(dot(gap, gap).sqrt() < 0.5, "a rod moved by {gap:?}");
    }
}

#[test]
fn the_stream_stops_before_the_glass_is_thrown() {
    let ending = Mill::at(THROW.0 - 0.001, 0.5, 400.);
    assert!(ending.thrown <= 0. && ending.run() >= 1.);
}

#[test]
fn the_cups_keep_clear_of_each_other() {
    let mill = Mill::at(0., 0.5, 290.);
    for n in [2, 12, 24, 40] {
        for a in 0..n {
            for b in 0..a {
                let ((at, size), (other, _)) = (mill.hook(a, n), mill.hook(b, n));
                let gap = sub(at, other);
                let gap = dot(gap, gap).sqrt();
                assert!(gap > 2. * size, "cups {a} and {b} of {n}: {gap} for {size}");
            }
        }
    }
}
