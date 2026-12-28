//! Dunnage's hold and its crane: every crate has a square of its own on the
//! deck, and the crane lifts the first one, turns it once and sets it back.

use super::*;
use crate::ambient::night_shift::support::marks;

fn lot(n: usize, half: (f32, f32)) -> Lot {
    Lot {
        i: 0,
        at: (0., 0.),
        half,
        c: marks(&vec![AgentStatus::Idle; n], 0, 1),
    }
}

#[test]
fn every_crate_has_a_square_of_its_own_inside_the_hold() {
    for half in [(116., 242.), (128., 118.), (235., 122.), (116., 40.)] {
        for n in [1, 5, 13, 40] {
            let yard = Yard::at(0., &lot(n, half));
            assert!(yard.grid.0 * yard.grid.1 >= n, "{n} in {half:?}");
            for k in 0..n {
                let (u, v) = yard.square(k);
                let reach = yard.pitch / 2. - 3.;
                assert!(u.abs() + reach <= yard.half.0 + 3., "{k} of {n}: {u}");
                assert!(v.abs() + reach <= yard.half.1 + 3., "{k} of {n}: {v}");
            }
        }
    }
}

#[test]
fn the_crane_lifts_the_first_crate_turns_it_once_and_sets_it_down() {
    let lifted = |t: f32| Yard::at(t, &lot(6, (116., 242.))).lifted();
    assert_eq!(lifted(TAKES).0, 0.);
    assert_eq!(lifted((UP + DOWN) / 2.).0, LIFT);
    assert_eq!(lifted(CLEAR).0, 0.);
    // A crate on the deck is square to it, so it has turned a whole number of times.
    assert_eq!(lifted(0.1).1, 0.);
    assert_eq!(lifted(0.9).1, TAU);
}
