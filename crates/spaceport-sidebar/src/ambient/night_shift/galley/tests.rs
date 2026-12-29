//! Galley's broth: dumplings float inside the pot and clear of each other, go
//! round it exactly once a loop, and the ladle is out of it only for the taste.

use super::*;
use crate::ambient::night_shift::support::marks;

fn pot(t: f32, high: f32) -> Pot {
    let lot = Lot {
        i: 0,
        at: (0., 0.),
        half: (116., high),
        c: marks(&[AgentStatus::Idle; 6], 0, 1),
    };
    Pot::at((t, 0.), &lot, (0, 1))
}

#[test]
fn dumplings_float_inside_the_pot_and_clear_of_each_other() {
    let still = pot(0., 120.);
    for n in [1, 2, 7, 20, 40] {
        let afloat: Vec<(V3, f32)> = (0..n).map(|j| still.floats(j, n)).collect();
        for (j, (a, r)) in afloat.iter().enumerate() {
            assert!(a[0].hypot(a[1]) + r < WIDE, "{j} of {n} is over the side");
            for (b, _) in &afloat[j + 1..] {
                let apart = (a[0] - b[0]).hypot(a[1] - b[1]);
                assert!(apart > 1.5 * r, "{j} of {n}: {apart} for {r}");
            }
        }
    }
}

#[test]
fn the_broth_goes_round_once_a_loop_and_never_backwards() {
    let turned: Vec<f32> = (0..=240)
        .map(|f| pot(f as f32 / 240.1, 120.).swirl())
        .collect();
    assert!(turned.windows(2).all(|w| w[1] > w[0]));
    assert!((turned[240] - turned[0] - TAU).abs() < 0.02);
}
