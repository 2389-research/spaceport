//! Fenlight's marsh: the heron takes its fish where the rings start, a blocked
//! firefly stays on its reed while a working one flies, nothing jumps between
//! ticks, and a frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;
use crate::ambient::space::dot;

const TALL: (f32, f32) = (116., 236.);

fn apart(a: V3, b: V3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(4, 2_900, 16_000);
}

#[test]
fn a_working_firefly_ranges_and_a_blocked_one_has_landed() {
    let range = |status| {
        let fen = Fen::at(0.2, 0.5, TALL, 12);
        let home = fen.fly(3, status, 0.);
        (0..60)
            .map(|n| apart(home, fen.fly(3, status, n as f32 / 60.)))
            .fold(0., f32::max)
    };
    let (working, done) = (range(AgentStatus::Working), range(AgentStatus::Done));
    assert!(working > 2. * done, "{working} against {done}");
    assert!(done > range(AgentStatus::Idle));
    let fen = Fen::at(0.2, 0.5, TALL, 12);
    let tip = fen.stem(fen.landed(3), 1.);
    assert_eq!(fen.fly(3, AgentStatus::Blocked, 0.2), tip);
}

#[test]
fn no_firefly_jumps_between_ticks() {
    const FRAMES: usize = 720;
    let states = [
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Done,
        AgentStatus::Idle,
    ];
    for step in 0..FRAMES {
        let at = |step: usize| {
            let t = (step % FRAMES) as f32 / FRAMES as f32;
            (Fen::at(t, 1., TALL, 12), t)
        };
        let ((now, t), (next, later)) = (at(step), at(step + 1));
        for status in states {
            for j in 0..12 {
                let moved = apart(now.fly(j, status, t), next.fly(j, status, later));
                assert!(moved < 3., "firefly {j} moved {moved} at {step}");
            }
        }
    }
}

/// The rings spread from the point the bill enters the water.
#[test]
fn the_rings_start_where_the_bill_goes_in() {
    for half in [TALL, (136., 112.), (116., 444.)] {
        let fen = Fen::at(STRIKE + 0.02, 0.5, half, 12);
        let (k, foot) = fen.stance();
        let heron = Heron {
            fen: &fen,
            k,
            foot,
            upright: true,
            coil: 0.,
            strike: 1.,
            gulp: 0.,
            flare: 0.,
            fish: 0.,
        };
        let head = heron.guides()[3];
        let (sin, cos) = (-1.12f32).sin_cos();
        // As far down the bill as the water's surface.
        let down = head[1] / -sin;
        assert!((20. ..42.).contains(&down), "{down}");
        let bill = heron.at([head[0] + down * cos, 0., 0.]);
        let (x, z) = fen.caught();
        let gap = apart(bill, fen.place(x, 0., z));
        assert!(gap < 4., "{gap} from the bill at {half:?}");
    }
}
