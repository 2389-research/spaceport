//! Pinion's grip: a working pin stays on the hull as it rolls, a blocked one is
//! always short of it, every other one draws back and then drives home, and
//! nothing jumps.

use super::super::tests::{shift, solid::keeps_to_budget};
use super::*;
use crate::ambient::{bench::solid::seen, nearfield::frame};
use spaceport_settings::AmbientOrnaments;

/// The gaps a sidebar leaves: tall, shallow and very wide.
const GAPS: [(f32, f32); 3] = [(116., 236.), (116., 100.), (480., 150.)];
const FRAMES: usize = 480;

fn at(share: f32, e: f64, u: f64, gap: (f32, f32)) -> Dock {
    Dock::at(share, 0.6, Story { u, e, luxe: 1. }, gap)
}

fn rolling(gap: (f32, f32)) -> impl Iterator<Item = Dock> {
    (0..FRAMES).map(move |step| at(step as f32 / FRAMES as f32, 0., 0., gap))
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(6, 3_000, 19_000);
}

/// A working pin's tip is on the hull's own surface, on the line it slides along.
#[test]
fn a_working_pin_rides_the_hull() {
    for gap in GAPS {
        for dock in rolling(gap).step_by(20) {
            for pin in 0..2 * dock.pins {
                let stand = dock.stand(pin);
                let (side, f, aft) = stand;
                let tip = dock.tip(stand, Some(AgentStatus::Working));
                let skin = dock.skin(f, aft.atan2(side * tip));
                let off = tip.hypot(aft) - skin;
                // Past the nose the hull is thinner than the pins stand apart.
                if skin > STAGGER + 6. {
                    assert!(off.abs() < 1.2, "pin {pin} is {off} off in {gap:?}");
                }
            }
        }
    }
}

#[test]
fn a_blocked_pin_is_always_short_of_the_hull() {
    for gap in GAPS {
        for (step, dock) in rolling(gap).enumerate() {
            let held = at(step as f32 / FRAMES as f32, 1., 0.5, gap);
            for pin in (0..2 * dock.pins).step_by(7) {
                let stand = dock.stand(pin);
                let gap = held.tip(stand, Some(AgentStatus::Blocked))
                    - held.touch(stand.1, stand.0, stand.2);
                assert!(gap > SHORT - 1e-3, "pin {pin} reached to {gap}");
            }
        }
    }
}

#[test]
fn the_pins_draw_back_and_then_drive_home() {
    let off = |u| {
        let dock = at(0.33, 1., u, GAPS[0]);
        let stand = dock.stand(21);
        dock.tip(stand, None) - dock.touch(stand.1, stand.0, stand.2)
    };
    assert!(off(0.34) > HOVER + 4., "no wind-up: {}", off(0.34));
    assert!(off(0.5).abs() < 1e-3, "not home: {}", off(0.5));
    assert!((off(1.) - HOVER).abs() < 1e-3, "never let go");
}

#[test]
fn no_pin_jumps_as_the_hull_rolls() {
    for gap in GAPS {
        let docks: Vec<_> = rolling(gap).collect();
        for (step, dock) in docks.iter().enumerate() {
            let next = &docks[(step + 1) % FRAMES];
            for pin in 0..2 * dock.pins {
                let stand = dock.stand(pin);
                let moved = (dock.tip(stand, None) - next.tip(stand, None)).abs();
                assert!(moved < 2.5, "pin {pin} jumped {moved} at {step}");
            }
        }
    }
}

#[test]
fn every_agent_has_a_pin_of_its_own() {
    for gap in GAPS {
        let dock = at(0., 0., 0., gap);
        for n in [1, 13, 40] {
            let marks: Vec<_> = (0..n).map(|j| seen(dock.mark(j, n)).0).collect();
            for (j, a) in marks.iter().enumerate() {
                for b in &marks[j + 1..] {
                    let apart = (a.0 - b.0).hypot(a.1 - b.1);
                    assert!(apart > 4., "two marks {apart} apart of {n} in {gap:?}");
                }
            }
        }
    }
}

#[test]
fn ornaments_off_drops_only_the_dust() {
    let drawn = frame(6, 232., 780., 4., &[], &shift(13));
    let mut kept = drawn.clone();
    kept.retain_parts(AmbientOrnaments::None);
    let dropped = drawn.draws.len() - kept.draws.len();
    assert!(dropped > 0 && dropped <= 30, "{dropped}");
}
