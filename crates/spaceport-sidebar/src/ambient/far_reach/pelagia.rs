//! Pelagia: lantern jellies drift through a brine tank, and the fleet drives
//! them.
//!
//! A working shift contracts the bells, so each crown draws tight and the oral
//! arms that hang from it follow a beat later; a still fleet leaves them slack
//! and open. The rim carries one small light for each counted agent, and each
//! jelly owns a disjoint set of them, so the tank counts the room rather than
//! one school of it.
//!
//! A shallow gap spreads the school across rather than stacking it: the bays
//! follow the long axis, and every jelly keeps a scale of its own and its own
//! share of the census.

use super::support::{Bay, bays};
use crate::ambient::bench::{
    Arc, Bench, TURN, arc, dot, dust, fill, light, path, sample, seed, ticks, turn,
};
use crate::ambient::draw::{G, Ink};
use core::f64::consts::PI;

/// The oral arms each bell hangs, and the steps each one is sampled in.
const ARMS: usize = 17;
const STEPS: usize = 17;
/// The rings the crown is banded with.
const CROWNS: usize = 4;
/// The ribs inside the dome, either side of the bell's axis.
const RIBS: i32 = 6;

pub(super) fn plot(g: &mut G, bench: Bench) {
    dust(g, bench, 118, 7);
    for bay in bays(bench, 242., 8) {
        jelly(g, bench, bay);
    }
}

/// One jelly: the arms hanging from it, the dome over them, the ribs and rings
/// that make it a body, and the lights at its rim.
fn jelly(g: &mut G, bench: Bench, bay: Bay) {
    let q = turn(g);
    let phase = q + bay.i as f64 * 1.8;
    let shape = 1. - 0.26 * seed(bay.i as i32, 1);
    let body = bench.inset(
        (
            bay.x + 19. * phase.sin() * (0.48 + bench.load() * 0.46),
            bay.y + 8. * bench.sway(q, bay.i as f64, 2),
        ),
        shape * (bay.step / 218.).min(1.),
    );
    let squeeze = bench.sway(q, 2. * bay.i as f64, 3);
    let across = 68. - 8. * squeeze;
    let cap = 58. + 9. * squeeze;
    // The rim the arms hang from: an oval that wobbles along a twelve-fold
    // ripple, so a slack bell reads as a bell and not as a dish.
    let rim = |t: f64| {
        (
            across * t.cos(),
            -23. + 10. * t.sin() + 2. * (12. * t + phase).cos(),
        )
    };
    arms(g, body, phase, across);
    let dome = dome(across, cap);
    let mut bell = dome.clone();
    bell.extend(sample(32, |t, _| rim(t * PI)));
    fill(g, body, &bell, 0.14, Ink::Primary);
    path(g, body, &dome, 0.6, 1.6, Ink::Primary);
    for j in -RIBS..=RIBS {
        let rib = sample(16, |t, _| shoulder(across, cap, j as f64 / 7., t));
        let (a, width) = if j % 3 != 0 { (0.2, 0.87) } else { (0.4, 1.3) };
        path(g, body, &rib, a, width, Ink::Primary);
    }
    for j in 0..CROWNS {
        let y = -27. - 12. * j as f64;
        let r = across * (1. - ((y + 23.) / cap).powi(2)).max(0.).sqrt();
        arc(
            g,
            body,
            Arc::ring((0., y), r).squashed(0.12).steps(28),
            0.26,
            0.84,
            Ink::Primary,
        );
    }
    let ring = sample(72, |t, _| rim(TURN * t));
    path(g, body, &ring, 0.57, 1.53, Ink::Muted);
    let r = if bay.marks.len() > 28 { 2.05 } else { 3.16 };
    ticks(g, body, bay.marks, r, |_, _, t, _| rim(TURN * t));
    light(g, body, (0., -48.), 10., 0.6, Ink::Muted);
}

/// The oral arms: seventeen strands, each pulled out by the bell's own
/// contraction and lagging further the further it hangs, with a bead on every
/// third and a second bead riding a beat up every other one.
fn arms(g: &mut G, body: Bench, phase: f64, across: f64) {
    let (q, load) = (turn(g), body.load());
    for j in 0..ARMS {
        let u = j as f64 / 8. - 1.;
        let x = across * u * 0.88;
        // An arm is longer toward the axis, and every one is cut to its own
        // length by a sixfold ripple.
        let len = 65. + 49. * (1. - u.abs()) + 11. * (j as f64 * 6.).sin();
        let arm = sample(STEPS, |t, _| strand(x, len, phase, j as f64, t, q, load));
        // Every third arm is drawn heavier and in the muted ink; a fourth of
        // them are drawn wider still, so the bell's arms are not one texture.
        let a = if j % 3 != 0 { 0.31 } else { 0.52 };
        let width = if j % 4 != 0 { 0.93 } else { 1.72 };
        let ink = if j % 3 != 0 { Ink::Primary } else { Ink::Muted };
        path(g, body, &arm, a, width, ink);
        if j % 3 == 0 {
            dot(g, body, arm[STEPS], 2.6, 0.58, Ink::Muted);
        }
        if j % 2 == 0 {
            let t = 0.51 + 0.44 * body.sway(q, 0.7 * j as f64, 3);
            let bead = strand(x, len, phase, j as f64, t, q, load);
            dot(g, body, bead, 2.6, 0.32 + 0.27 * load, Ink::Muted);
        }
    }
}

/// One arm at `t` from the bell's foot to its tip: dragged in toward the bell's
/// axis as it falls, and carried by the fluid it hangs in.
fn strand(x: f64, len: f64, phase: f64, j: f64, t: f64, q: f64, load: f64) -> (f64, f64) {
    let lag = 14. * (phase + 4. * t).sin() + 8. * (j + t * 10. - 2. * q).sin() * (0.4 + load);
    (
        x * (1. - 0.42 * t) + t * lag,
        -21. + len * t + 7. * t * (j + phase).sin(),
    )
}

/// The dome over the arms, from one side of the bell to the other.
fn dome(across: f64, cap: f64) -> Vec<(f64, f64)> {
    sample(36, |t, _| shoulder(across, cap, 1., t * 2. - 1.))
}

/// The dome's curve at `t` in -1..1 from the axis out to the rim, `r` of the way
/// out: the bell's own shoulder, and the ribs drawn over it.
fn shoulder(across: f64, cap: f64, r: f64, t: f64) -> (f64, f64) {
    let turn = t * PI / 2.;
    (r * across * turn.sin(), -23. - cap * turn.cos())
}

#[cfg(test)]
mod tests;
