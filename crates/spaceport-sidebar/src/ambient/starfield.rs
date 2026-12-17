//! Stars drifting down the panel: a field scattered once from a fixed hash,
//! each star crossing at its own whole number of laps and twinkling, so every
//! launch shows the same sky and a frame depends on the time alone.

use super::{Ink, LOOP, MAX_ALPHA, Mark, scatter};
use std::f32::consts::TAU;

/// How many stars the sky holds.
pub(super) const STARS: usize = 32;
/// The speck a star is drawn as, in pixels; every fifth is a pixel larger.
const SPECK: f32 = 2.;
/// How many times a star twinkles in one loop.
const TWINKLES: f32 = 2.;
/// How dim and how bright a star shows.
const FAINT: f32 = 0.05;
const BRIGHT: f32 = 0.24;

/// A star's screen position from the top of the panel at `t`, as a share of
/// the panel. It crosses `laps` whole times a loop, so every star returns
/// where it started and the sky repeats without a seam.
pub(super) fn drift(row: f32, laps: f32, t: f32) -> f32 {
    (row + laps * t / LOOP).fract()
}

/// How strongly a star shows at `t`, from its `phase`: brightest where its
/// wave crests and faintest in its trough, never dark.
pub(super) fn twinkle(phase: f32, t: f32) -> f32 {
    let wave = 0.5 + 0.5 * (TAU * (TWINKLES * t / LOOP + phase)).sin();
    FAINT + (BRIGHT - FAINT) * wave
}

pub(super) fn marks(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    (0..STARS)
        .map(|index| {
            let size = if index % 5 == 0 { SPECK + 1. } else { SPECK };
            let column = scatter(index, 1);
            let row = scatter(index, 2);
            let laps = 1. + (index % 3) as f32;
            let phase = scatter(index, 4);
            Mark {
                x: column * (width - size).max(0.),
                y: drift(row, laps, t) * (height - size).max(0.),
                w: size.min(width),
                h: size.min(height),
                color: ink.star,
                alpha: twinkle(phase, t).min(MAX_ALPHA),
            }
        })
        .collect()
}
