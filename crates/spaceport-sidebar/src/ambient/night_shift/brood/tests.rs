//! Brood's comb: every agent has a whole cup to itself with the first ones at the
//! heart of the bowl, and a cup warms as the lamp or the breath goes by it.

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
fn every_agent_has_a_whole_cup_and_the_first_is_in_the_middle() {
    for half in [(116., 242.), (116., 120.), (225., 180.), (116., 75.)] {
        for n in [1, 13, 40] {
            let bowl = Bowl::at(0., 0., &lot(n, half));
            let (cups, whole) = bowl.cups();
            assert!(whole >= n, "{n} in {half:?}: {whole} cups");
            assert_eq!((cups[0].u, cups[0].v), (0., 0.));
            let inside = |c: &Cup| c.u.abs() < half.0 && c.v.abs() < half.1;
            assert!(cups[..whole].iter().all(inside), "{n} in {half:?}");
        }
    }
}

#[test]
fn a_cup_warms_as_the_lamp_passes_over_it_and_when_the_clutch_breathes() {
    let at = |t: f32| Bowl::at(t, 0., &lot(13, (116., 242.)));
    let lamp = at(0.2).lamp(0.);
    let under = Cup {
        u: lamp[0],
        v: lamp[1],
    };
    assert!(at(0.2).warmth(under) > 0.99);
    assert!(at(0.45).warmth(under) < 0.1);
    let heart = Cup { u: 0., v: 0. };
    assert!(at(BREATH).warmth(heart) > 0.85);
    assert!(at(BREATH - 0.15).warmth(heart) < 0.4);
}
