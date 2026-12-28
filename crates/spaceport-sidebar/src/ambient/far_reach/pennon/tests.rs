//! Pennon's dragon: it closes on the pearl and has it in its jaws at the bite, the
//! light it swallows runs from head to tail, a blocked pennon has come off its
//! staff, nothing jumps between ticks, and a frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;
use crate::ambient::space::dot;

const TALL: (f32, f32) = (116., 236.);

fn apart(a: V3, b: V3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(19, 2_300, 13_000);
}

#[test]
fn the_dragon_gains_on_the_pearl_until_it_bites() {
    let lead = |t: f32| Dragon::at(t, 0.5, TALL).lead();
    assert!(lead(0.05) > 0.12, "{} at the chase", lead(0.05));
    assert!((10..50).all(|n| lead(n as f32 / 100.) >= lead((n + 1) as f32 / 100.)));
    let bite = Dragon::at(CAUGHT, 0.5, TALL);
    assert!(bite.gape() > 0.95, "the jaws are open {}", bite.gape());
    let snout = bite.joint(0.).place(42. * bite.k, 0., 0.);
    let gap = apart(bite.prize(), snout);
    assert!(gap < 12., "{gap} from the jaws");
}

#[test]
fn the_light_runs_from_the_head_to_the_tail() {
    let brightest = |t: f32| {
        let dragon = Dragon::at(t, 0.5, TALL);
        (0..=20).max_by(|&a, &b| {
            let lit = |n: i32| dragon.lit(n as f32 / 20.);
            lit(a).total_cmp(&lit(b))
        })
    };
    let (early, late) = (brightest(0.57), brightest(0.74));
    assert!(early < late, "{early:?} then {late:?}");
    let dark = Dragon::at(0.3, 0.5, TALL);
    assert!((0..=20).all(|n| dark.lit(n as f32 / 20.) == 0.));
}

#[test]
fn a_blocked_pennon_has_come_off_its_staff() {
    let flown = |status| {
        let dragon = Dragon::at(0.2, 0.5, TALL);
        dragon.tag(&mut Space::behind(Vec::new()), (3, 12), status)
    };
    let body = Dragon::at(0.2, 0.5, TALL).joint(0.07 + 0.9 * 3.5 / 12.).at;
    let from = |status| apart(flown(status), body);
    assert!(from(AgentStatus::Blocked) > from(AgentStatus::Idle) + 3.);
}

#[test]
fn nothing_jumps_between_ticks() {
    const FRAMES: usize = 720;
    let states = [
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Done,
        AgentStatus::Idle,
    ];
    for step in 0..FRAMES {
        let at = |step: usize| Dragon::at((step % FRAMES) as f32 / FRAMES as f32, 1., TALL);
        let (now, next) = (at(step), at(step + 1));
        for status in states {
            let flown =
                |dragon: &Dragon| dragon.tag(&mut Space::behind(Vec::new()), (3, 12), status);
            let moved = apart(flown(&now), flown(&next));
            assert!(moved < 3.5, "{status:?} moved {moved} at {step}");
        }
        let pearl = apart(now.prize(), next.prize());
        assert!(pearl < 6., "the pearl moved {pearl} at {step}");
    }
}
