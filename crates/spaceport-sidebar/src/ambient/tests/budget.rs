//! What every style owes the whole layer, whichever family it belongs to: a
//! frame inside the layer's budget in the shallowest gaps, and a loop whose last
//! frame runs into its first.

use super::*;
use crate::ambient::{
    draw::{Draw, Frame},
    study::Study,
};
use spaceport_client::protocol::AgentStatus;

/// The most shapes a frame may hold in a panel under 400 px wide, and in a wider
/// one.
const NARROW: usize = 3_000;
const WIDE: usize = 6_000;

/// The side of one cell a frame's light is gathered in, in panel pixels.
const CELL: f32 = 16.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    Alien,
    DutyCycle,
    Exo,
    FarReachFirst,
    FarReachSecond,
    NightShift,
    Nearfield,
    Fleet,
}

fn family_of(scene: Scene) -> Family {
    match scene {
        Scene::Study(Study::Alien(_)) => Family::Alien,
        Scene::Study(Study::DutyCycle(_)) => Family::DutyCycle,
        Scene::Study(Study::Exo(_)) => Family::Exo,
        Scene::Study(Study::FarReach(i)) if i < 10 => Family::FarReachFirst,
        Scene::Study(Study::FarReach(_)) => Family::FarReachSecond,
        Scene::Study(Study::NightShift(_)) => Family::NightShift,
        Scene::Study(Study::Nearfield(_)) => Family::Nearfield,
        Scene::Beacon | Scene::Garden | Scene::Weather => Family::Fleet,
    }
}

fn mixed(agents: usize) -> Fleet {
    let states = [
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Done,
    ];
    Fleet::new(
        (0..agents)
            .map(|n| Creature {
                endpoint: "local".into(),
                pane: format!("p{n}").into(),
                status: states[n % states.len()],
            })
            .collect(),
    )
}

fn styles() -> impl Iterator<Item = (Ambient, Scene)> {
    Ambient::ALL
        .iter()
        .copied()
        .filter_map(|style| study::scene(style).map(|scene| (style, scene)))
}

fn shallow_gap_budget(family: Family) {
    let fleets = [(13, mixed(13)), (40, mixed(40))];
    let mut over = Vec::new();
    for (style, scene) in styles().filter(|&(_, scene)| family_of(scene) == family) {
        for (w, most) in [(232., NARROW), (380., NARROW), (900., WIDE)] {
            for h in [57., 80., 120., 170.] {
                for (agents, fleet) in &fleets {
                    let peak = (0..12)
                        .map(|s| study::frame(scene, w, h, s as f32, &[], fleet).draws.len())
                        .max()
                        .unwrap();
                    if peak > most {
                        over.push(format!("{style:?} {w}x{h} with {agents}: {peak}"));
                    }
                }
            }
        }
    }
    assert!(over.is_empty(), "{}", over.join("\n"));
}

#[test]
fn shallow_gap_budget_alien() {
    shallow_gap_budget(Family::Alien);
}

#[test]
fn shallow_gap_budget_duty_cycle() {
    shallow_gap_budget(Family::DutyCycle);
}

#[test]
fn shallow_gap_budget_exo() {
    shallow_gap_budget(Family::Exo);
}

#[test]
fn shallow_gap_budget_far_reach_first() {
    shallow_gap_budget(Family::FarReachFirst);
}

#[test]
fn shallow_gap_budget_far_reach_second() {
    shallow_gap_budget(Family::FarReachSecond);
}

#[test]
fn shallow_gap_budget_night_shift() {
    shallow_gap_budget(Family::NightShift);
}

#[test]
fn shallow_gap_budget_nearfield() {
    shallow_gap_budget(Family::Nearfield);
}

#[test]
fn shallow_gap_budget_fleet() {
    shallow_gap_budget(Family::Fleet);
}

/// A sidebar squeezed to a sliver has no room for a figure, and one that fills its
/// height with copies of itself would draw without end.
#[test]
fn a_sliver_of_a_panel_stays_inside_the_budget() {
    let fleet = mixed(13);
    for (style, scene) in styles() {
        for (w, h) in [(0., 900.), (1., 5_000.), (20., 1_200.)] {
            let drawn = study::frame(scene, w, h, 3., &[], &fleet).draws.len();
            assert!(drawn < NARROW, "{style:?} makes {drawn} draws in {w}x{h}");
        }
    }
}

/// The light a frame puts in each cell of a `w` by `h` panel: every shape's
/// opacity along its outline, wherever it sits in the draw order.
fn light(frame: &Frame, w: f32, h: f32) -> Vec<f32> {
    let (across, down) = ((w / CELL).ceil() as usize, (h / CELL).ceil() as usize);
    let mut cells = vec![0.; across * down];
    let mut add = |(x, y): (f32, f32), amount: f32| {
        if (0. ..w).contains(&x) && (0. ..h).contains(&y) {
            cells[(y / CELL) as usize * across + (x / CELL) as usize] += amount;
        }
    };
    for draw in &frame.draws {
        match draw {
            Draw::Quad {
                x, y, w, h, alpha, ..
            } => {
                add((x + w / 2., y + h / 2.), alpha * (w + h));
            }
            Draw::Path { points, alpha, .. } => {
                for ends in points.windows(2) {
                    let (dx, dy) = (ends[1].0 - ends[0].0, ends[1].1 - ends[0].1);
                    let len = dx.hypot(dy);
                    let steps = (len / 4.).ceil().clamp(1., 400.);
                    let amount = alpha * len / steps;
                    for n in 0..steps as usize {
                        let k = (n as f32 + 0.5) / steps;
                        let at = (ends[0].0 + dx * k, ends[0].1 + dy * k);
                        add(at, amount);
                    }
                }
            }
        }
    }
    cells
}

/// How much light moves between two instants a frame apart.
fn moved(scene: Scene, from: f32, to: f32, fleet: &Fleet) -> f32 {
    let (w, h) = (232., 640.);
    let at = |seconds| light(&study::frame(scene, w, h, seconds, &[], fleet), w, h);
    at(from)
        .iter()
        .zip(at(to))
        .map(|(a, b)| (a - b).abs())
        .sum()
}

/// The step from the loop's last frame to its first is no bigger than the steps
/// inside it: comparing `t` with `t` plus a loop cannot tell, because both wrap to
/// one input.
fn last_frame_runs_into_first(family: Family) {
    const FRAME: f32 = 1. / 60.;
    let fleet = mixed(13);
    let mut jumps = Vec::new();
    for (style, scene) in styles().filter(|&(_, scene)| family_of(scene) == family) {
        let inside = |steps: usize| {
            (1..steps)
                .map(|n| n as f32 * LOOP / steps as f32)
                .map(|t| moved(scene, t, t + FRAME, &fleet))
                .fold(0., f32::max)
        };
        let across = moved(scene, LOOP - FRAME, 0., &fleet);
        // A quick action can fall between the coarse samples, so a style that
        // looks like it jumps is measured at every frame.
        if across > 1.5 * inside(60) + 1. {
            let fine = inside(719);
            if across > 1.2 * fine + 1. {
                jumps.push(format!("{style:?}: {across} across, {fine} inside"));
            }
        }
    }
    assert!(jumps.is_empty(), "{}", jumps.join("\n"));
}

#[test]
fn loop_seam_alien() {
    last_frame_runs_into_first(Family::Alien);
}

#[test]
fn loop_seam_duty_cycle() {
    last_frame_runs_into_first(Family::DutyCycle);
}

#[test]
fn loop_seam_exo() {
    last_frame_runs_into_first(Family::Exo);
}

#[test]
fn loop_seam_far_reach_first() {
    last_frame_runs_into_first(Family::FarReachFirst);
}

#[test]
fn loop_seam_far_reach_second() {
    last_frame_runs_into_first(Family::FarReachSecond);
}

#[test]
fn loop_seam_night_shift() {
    last_frame_runs_into_first(Family::NightShift);
}

#[test]
fn loop_seam_nearfield() {
    last_frame_runs_into_first(Family::Nearfield);
}

#[test]
fn loop_seam_fleet() {
    last_frame_runs_into_first(Family::Fleet);
}
