//! Resonance's dish: the pool is flat before the coil is near and after the rings
//! die, the crown breaks out from the middle, the drop goes from spike to coil to
//! pool, and a frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;

fn field(t: f32) -> Field {
    Field::at(t, 0.5, 440.)
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(9, 4_800, 24_000);
}

#[test]
fn the_pool_is_flat_before_the_coil_comes_and_after_the_rings_die() {
    for t in [0., 0.05, 0.1, 0.999] {
        let now = field(t);
        for seat in seats() {
            assert!(now.height(seat) <= 0., "a spike at {t}");
        }
        if t < 0.09 || t > 0.99 {
            for r in [0., 30., 79.] {
                assert!(now.heave(r).abs() < 0.05, "{} at {t}", now.heave(r));
            }
        }
    }
}

#[test]
fn the_crown_breaks_out_from_the_middle() {
    let now = field(BREAK + 1.5 * SPREAD);
    assert!(now.stood(0) > 0. && now.stood(1) > 0.);
    assert!(now.stood(2) <= 0. && now.stood(RINGS) <= 0.);
    let full = field(0.48);
    let middle = Seat {
        x: 0.,
        z: 0.,
        ring: 0,
    };
    for seat in seats() {
        assert!(full.stood(seat.ring) > 0.9);
        assert!(full.height(seat) <= full.height(middle));
    }
}

/// The lattice turns a sixth of a turn in a loop, which lands it on itself.
#[test]
fn a_loop_turns_the_lattice_onto_itself() {
    let (sin, cos) = (TAU / 6.).sin_cos();
    for seat in seats() {
        let (x, z) = (seat.x * cos - seat.z * sin, seat.x * sin + seat.z * cos);
        let lands = seats().iter().any(|to| (to.x - x).hypot(to.z - z) < 0.01);
        assert!(lands, "({x}, {z}) is nobody's seat");
    }
}

#[test]
fn the_coil_never_touches_the_crown_and_nothing_jumps() {
    const FRAMES: usize = 1_440;
    let at = |step: usize| field((step % FRAMES) as f32 / FRAMES as f32);
    for step in 0..FRAMES {
        let (now, next) = (at(step), at(step + 1));
        for seat in seats() {
            let (high, then) = (now.height(seat), next.height(seat));
            assert!(high < now.coil - 1., "{high} under {} at {step}", now.coil);
            assert!((high - then).abs() < 6., "{high} to {then} at {step}");
        }
        assert!((now.coil - next.coil).abs() < 1.);
    }
}

#[test]
fn every_pickup_has_a_place_of_its_own() {
    for n in [1, 2, 12, 23, 40] {
        for a in 0..n {
            for b in 0..a {
                let [(r, p), (s, q)] = [a, b].map(|j| Field::stand(j, n));
                let gap = (r * p.sin() - s * q.sin()).hypot(r * p.cos() - s * q.cos());
                assert!(gap > 10., "pickups {a} and {b} of {n} are {gap} apart");
            }
        }
    }
}
