//! Concentric orbits around the panel's middle, each with a light riding the
//! ring and a fading trail behind it, turning in whichever direction the ring
//! owns.

use super::{Ink, LOOP, MAX_ALPHA, Mark};
use std::f32::consts::TAU;

/// The rings, by radius as a share of the panel's short side.
pub(super) const RINGS: [f32; 3] = [0.20, 0.34, 0.48];
/// How many turns each ring's light makes in one loop: whole turns, so the
/// loop repeats, with the middle ring counter to the others.
const TURNS: [f32; 3] = [1., -2., 1.];
/// The dots a ring is drawn with, so its curve reads at sidebar scale.
const SEGMENTS: usize = 40;
/// How many dots trail behind a riding light, and how far round the ring the
/// trail reaches, in turns.
const TRAIL: usize = 6;
const TRAIL_SPAN: f32 = 0.22;
/// The dot a ring's curve and its light are drawn as, in pixels: the light is
/// one pixel larger so its head stands out from its own trail.
const DOT: f32 = 2.;
/// How strongly the curve shows, and the light leading it.
const RING_ALPHA: f32 = 0.09;
const LIGHT_ALPHA: f32 = 0.24;

/// Where the light on `ring` is, in turns round the ring, at `t`.
pub(super) fn sweep(ring: usize, t: f32) -> f32 {
    TURNS[ring] * t / LOOP
}

/// Where a dot sits `turns` round `radius` from `centre`.
fn orbit(centre: (f32, f32), radius: f32, turns: f32) -> (f32, f32) {
    let angle = TAU * turns;
    (
        centre.0 + radius * angle.cos(),
        centre.1 + radius * angle.sin(),
    )
}

fn speck(at: (f32, f32), side: f32, width: f32, height: f32, color: u32, alpha: f32) -> Mark {
    Mark {
        x: (at.0 - side / 2.).clamp(0., (width - side).max(0.)),
        y: (at.1 - side / 2.).clamp(0., (height - side).max(0.)),
        w: side.min(width),
        h: side.min(height),
        color,
        alpha: alpha.min(MAX_ALPHA),
    }
}

pub(super) fn marks(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let side = width.min(height);
    let centre = (width / 2., height / 2.);
    let mut marks = Vec::with_capacity(RINGS.len() * (SEGMENTS + TRAIL + 1));
    for (ring, share) in RINGS.iter().enumerate() {
        let radius = side * share;
        for segment in 0..SEGMENTS {
            let at = orbit(centre, radius, segment as f32 / SEGMENTS as f32);
            marks.push(speck(
                at,
                DOT.min(side),
                width,
                height,
                ink.accent,
                RING_ALPHA,
            ));
        }
        let direction = TURNS[ring].signum();
        let head = sweep(ring, t);
        for step in 0..=TRAIL {
            let age = step as f32 / TRAIL as f32;
            let at = orbit(centre, radius, head - direction * age * TRAIL_SPAN);
            let alpha = LIGHT_ALPHA * (1. - age * 0.85);
            let dot = if step == 0 { DOT + 1. } else { DOT };
            marks.push(speck(at, dot.min(side), width, height, ink.accent, alpha));
        }
    }
    marks
}
