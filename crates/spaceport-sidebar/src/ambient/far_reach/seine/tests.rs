//! Seine's net: the purse draws its foot shut and lets it go again, a free fish
//! never leaves the net, a blocked one stays in its near wall, nothing jumps
//! between ticks, and a frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;
use crate::ambient::space::dot;

const ROOM: f32 = 440.;
const FREE: [AgentStatus; 3] = [AgentStatus::Working, AgentStatus::Done, AgentStatus::Idle];

fn apart(a: V3, b: V3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(17, 2_400, 12_000);
}

#[test]
fn the_purse_draws_the_foot_shut_and_lets_it_go() {
    let foot = |t: f32| Haul::at(t, 0.5, ROOM).wall(1.);
    let (open, shut) = (foot(0.05), foot(0.6));
    assert!(open.0 > 0.8 * RING, "{} open", open.0);
    assert!(shut.0 < 5., "{} shut", shut.0);
    // The haul lifts the bag well off the sand.
    assert!(
        shut.1 < open.1 - 0.2 * ROOM,
        "{} against {}",
        shut.1,
        open.1
    );
}

#[test]
fn a_free_fish_never_leaves_the_net() {
    for step in 0..120 {
        let haul = Haul::at(step as f32 / 120., 1., ROOM);
        for status in FREE {
            for j in 0..12 {
                let fish = haul.swimming((j, 12), status, 29., 0.24);
                let axis = haul.inside(0., 0., 0.);
                let out = apart([fish.at[0], 0., fish.at[2]], [axis[0], 0., axis[2]]);
                // The current carries the foot of the net off its axis.
                assert!(out < RING + 11., "{status:?} {j} is {out} out at {step}");
            }
        }
    }
}

#[test]
fn a_blocked_fish_hangs_in_the_near_wall() {
    for step in 0..60 {
        let haul = Haul::at(step as f32 / 60., 1., ROOM);
        let axis = haul.inside(0., 0.4, 0.);
        for j in 0..6 {
            let fish = haul.gilled(j, 6, 29.);
            assert!(fish.at[2] > axis[2] + 20., "fish {j} at {step}");
        }
    }
}

#[test]
fn nothing_jumps_between_ticks() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let at = |step: usize| Haul::at((step % FRAMES) as f32 / FRAMES as f32, 1., ROOM);
        let (now, next) = (at(step), at(step + 1));
        for status in FREE {
            let fish = |haul: &Haul| haul.swimming((2, 12), status, 29., 0.24).side();
            let moved = apart(fish(&now), fish(&next));
            assert!(moved < 3.5, "{status:?} moved {moved} at {step}");
        }
        let foot = apart(now.net(1., 1.), next.net(1., 1.));
        assert!(foot < 4., "the foot moved {foot} at {step}");
    }
}
