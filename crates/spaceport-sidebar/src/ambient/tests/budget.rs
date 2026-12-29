//! What every style owes the whole layer, whichever family it belongs to: a
//! frame inside the layer's budget in the shallowest gaps, and a loop whose last
//! frame runs into its first.

use super::*;
use crate::ambient::draw::{Draw, Frame};
use spaceport_client::protocol::AgentStatus;

/// The most shapes a frame may hold in a panel under 400 px wide, and in a wider
/// one.
const NARROW: usize = 3_000;
const WIDE: usize = 6_000;

/// The side of one cell a frame's light is gathered in, in panel pixels.
const CELL: f32 = 16.;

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

#[test]
fn a_shallow_gap_stays_inside_the_layers_budget() {
    let mut over = Vec::new();
    for (style, scene) in styles() {
        for (w, most) in [(232., NARROW), (380., NARROW), (900., WIDE)] {
            for h in [57., 80., 120., 170.] {
                for agents in [13, 40] {
                    let fleet = mixed(agents);
                    let peak = (0..12)
                        .map(|s| study::frame(scene, w, h, s as f32, &[], &fleet).draws.len())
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
                    let steps = (dx.hypot(dy) / 4.).ceil().clamp(1., 400.);
                    for n in 0..steps as usize {
                        let k = (n as f32 + 0.5) / steps;
                        let at = (ends[0].0 + dx * k, ends[0].1 + dy * k);
                        add(at, alpha * dx.hypot(dy) / steps);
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
#[test]
fn the_last_frame_runs_into_the_first() {
    const FRAME: f32 = 1. / 60.;
    let fleet = mixed(13);
    let mut jumps = Vec::new();
    for (style, scene) in styles() {
        let inside = |steps: usize| {
            (1..steps)
                .map(|n| n as f32 * LOOP / steps as f32)
                .map(|t| moved(scene, t, t + FRAME, &fleet))
                .fold(0., f32::max)
        };
        let across = moved(scene, LOOP - FRAME, 0., &fleet);
        // A quick action can fall between the coarse samples, so a style that
        // looks like it jumps is measured at every frame.
        if across > 1.5 * inside(60) + 1. && across > 1.2 * inside(719) + 1. {
            let inside = inside(719);
            jumps.push(format!("{style:?}: {across} across, {inside} inside"));
        }
    }
    assert!(jumps.is_empty(), "{}", jumps.join("\n"));
}
