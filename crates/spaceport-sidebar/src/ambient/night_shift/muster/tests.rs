//! Muster's roll: the census is shared round the arms without losing anyone, and
//! the call reaches each arm once, in order, before the mast answers.

use super::*;
use crate::ambient::night_shift::support::marks;

fn lot(n: usize, high: f32) -> Lot {
    Lot {
        i: 0,
        at: (0., 0.),
        half: (116., high),
        c: marks(&vec![AgentStatus::Idle; n], 0, 1),
    }
}

#[test]
fn every_agent_has_a_berth_and_no_arm_carries_much_more_than_another() {
    for arms in [5, 10] {
        for total in 0..=40 {
            let shares: Vec<_> = (0..arms).map(|n| share(total, arms, n)).collect();
            let aboard: Vec<usize> = shares.iter().cloned().flatten().collect();
            assert_eq!(aboard, (0..total).collect::<Vec<_>>());
            let fair = total / arms..=total.div_ceil(arms);
            assert!(
                shares.iter().all(|s| fair.contains(&s.len())),
                "{total}: {shares:?}"
            );
        }
    }
    assert_eq!(share(1, 10, 0), 0..1, "one agent rides the nearest arm");
}

#[test]
fn the_call_reaches_the_arms_in_order_and_is_over_before_the_mast_answers() {
    for high in [120., 242.] {
        let arms = Carrier::at(0., 0., &lot(6, high)).tiers * ARMS;
        let heard: Vec<Option<usize>> = (0..arms)
            .map(|n| {
                (0..240).position(|f| {
                    Carrier::at(f as f32 / 240., 0., &lot(6, high))
                        .arm(n)
                        .called
                        > 0.9
                })
            })
            .collect();
        assert!(
            heard.iter().all(Option::is_some) && heard.is_sorted(),
            "{heard:?}"
        );
        for t in [0., ANSWERED + 0.03, 0.95] {
            let quiet = Carrier::at(t, 0., &lot(6, high));
            assert!((0..arms).all(|n| quiet.arm(n).called < 0.01), "{t}");
        }
    }
}

/// Pods on one arm would hide each other's marks if they overlapped.
#[test]
fn pods_on_one_arm_stand_clear_of_each_other() {
    for of in 1..=8 {
        for n in 1..of {
            let (a, b) = (Berth::of(n - 1, of), Berth::of(n, of));
            let apart = (a.at.0 - b.at.0).hypot(a.at.1 - b.at.1);
            assert!(apart >= a.r + b.r, "{n} of {of}: {apart}");
        }
    }
}
