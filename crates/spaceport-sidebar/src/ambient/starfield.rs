//! A night sky: a nebula wash over the whole panel with stars of every size
//! drifting through it, a few glints shining among them, and one shooting star
//! a loop crossing the space the rows leave. The stars are scattered once from
//! a fixed hash, so every launch shows the same sky, and every drift is a whole
//! number of turns in the loop, so a frame depends on the time alone.

use super::{FLOOR, Ink, LOOP, MAX_ALPHA, Mark, floor, quad_at, scatter, wash};
use std::f32::consts::TAU;

/// How many stars the sky holds, and how many glints shine among them.
pub(super) const STARS: usize = 96;
const GLINTS: usize = 9;
/// The smallest and largest a star is drawn, in pixels: most are the smallest,
/// and the few that reach the largest are what the eye finds first.
const SPECK: f32 = 1.;
const LARGE: f32 = 3.5;
/// How many times a star twinkles in one loop.
const TWINKLES: f32 = 2.;
/// How dim and how bright a star shows. The bright end is far past the faint
/// ceiling these scenes first shipped with, which is what makes the sky read at
/// a glance.
const FAINT: f32 = 0.18;
const BRIGHT: f32 = 0.55;
/// The two bars a glint is drawn as, in pixels: twice its arm, and the arm.
const GLINT_ARM: f32 = 4.5;
const GLINT_BAR: f32 = 1.;
/// The most a nebula cell shows, summed from every blob over it: a broad wash
/// the rows above it still read through.
const NEBULA: f32 = 0.26;
/// The share of the loop a shooting star is in flight, the pieces of its
/// trail, the length of each step back along it in pixels, and how bright its
/// head is.
const SHOOT_SPAN: f32 = 0.16;
const SHOOT_TRAIL: usize = 7;
const SHOOT_STEP: f32 = 6.;
const SHOOT_HEAD: f32 = 0.55;

/// One nebula blob: its middle in shares of the panel, how far its light
/// reaches as a share of the panel's long side, how strongly its middle shows,
/// and where it starts in the drift.
struct Blob {
    x: f32,
    y: f32,
    reach: f32,
    peak: f32,
    phase: f32,
}

/// The blobs the wash is summed from: bright enough in their middles to read as
/// clouds, and overlapping enough that the sky never opens onto a flat field.
const NEBULA_BLOBS: [Blob; 4] = [
    Blob {
        x: 0.26,
        y: 0.12,
        reach: 0.62,
        peak: 0.24,
        phase: 0.00,
    },
    Blob {
        x: 0.80,
        y: 0.36,
        reach: 0.58,
        peak: 0.20,
        phase: 0.25,
    },
    Blob {
        x: 0.28,
        y: 0.62,
        reach: 0.55,
        peak: 0.18,
        phase: 0.50,
    },
    Blob {
        x: 0.72,
        y: 0.90,
        reach: 0.60,
        peak: 0.22,
        phase: 0.75,
    },
];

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

/// Where a blob's middle is at `t`, in shares of the panel: it swings a little
/// both ways, a whole number of turns a loop, so the wash breathes.
fn blob_at(blob: &Blob, t: f32) -> (f32, f32) {
    let turn = TAU * (t / LOOP + blob.phase);
    (
        blob.x + 0.06 * turn.sin(),
        blob.y + 0.05 * (TAU * (t / LOOP + blob.phase * 1.7)).cos(),
    )
}

/// How strongly the wash shows at `at`, in shares of the panel, at `t`: each
/// blob's light falling off with the square of the distance from its middle.
fn nebula(at: (f32, f32), width: f32, height: f32, t: f32) -> Option<f32> {
    let reach = width.max(height);
    let (x, y) = (at.0 * width, at.1 * height);
    let mut sum = 0.;
    for blob in &NEBULA_BLOBS {
        let (cx, cy) = blob_at(blob, t);
        let distance = ((x - cx * width).powi(2) + (y - cy * height).powi(2)).sqrt();
        let falloff = (1. - distance / (blob.reach * reach)).clamp(0., 1.);
        sum += blob.peak * falloff * falloff;
    }
    (sum > 0.).then(|| sum.min(NEBULA))
}

pub(super) fn marks(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let mut marks = vec![floor(width, height, ink.accent, FLOOR)];
    marks.extend(wash(width, height, ink.accent, |at| {
        nebula(at, width, height, t)
    }));
    marks.extend(stars(width, height, t, ink));
    marks.extend(glints(width, height, t, ink));
    marks.extend(shooting_star(width, height, t, ink));
    marks
}

/// The stars themselves: each drifts down at its own speed and twinkles from
/// its own phase.
fn stars(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    (0..STARS)
        .filter_map(|index| {
            let side = SPECK + (LARGE - SPECK) * scatter(index, 5).powi(3);
            let at = (
                scatter(index, 1) * width,
                drift(scatter(index, 2), 1. + (index % 3) as f32, t) * height,
            );
            quad_at(
                at,
                side,
                side,
                width,
                height,
                ink.star,
                twinkle(scatter(index, 4), t).min(MAX_ALPHA),
            )
        })
        .collect()
}

/// A few four-point glints, each a cross of two bars drifting down with the
/// sky, pulsing out of phase with its neighbours.
fn glints(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let mut marks = Vec::with_capacity(GLINTS * 2);
    for index in 0..GLINTS {
        let at = (
            scatter(index, 6) * width,
            drift(scatter(index, 7), 1., t) * height,
        );
        let pulse = 0.5 + 0.5 * (TAU * (TWINKLES * t / LOOP + scatter(index, 8))).sin();
        let alpha = (0.12 + 0.33 * pulse).min(MAX_ALPHA);
        marks.extend(quad_at(
            at,
            2. * GLINT_ARM,
            GLINT_BAR,
            width,
            height,
            ink.star,
            alpha,
        ));
        marks.extend(quad_at(
            at,
            GLINT_BAR,
            2. * GLINT_ARM,
            width,
            height,
            ink.star,
            alpha,
        ));
    }
    marks
}

/// One shooting star a loop, falling across the empty space under the rows
/// with a fading trail behind it. Out of the panel at the loop's seam both
/// before and after, so it draws nothing there and the seam holds.
fn shooting_star(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let flown = (t / LOOP).fract() / SHOOT_SPAN;
    if flown >= 1. {
        return Vec::new();
    }
    let head = (
        -0.2 * width + flown * 1.4 * width,
        0.12 * height + flown * 0.62 * height,
    );
    (0..SHOOT_TRAIL)
        .filter_map(|step| {
            let behind = step as f32;
            let at = (
                head.0 - behind * SHOOT_STEP,
                head.1 - behind * SHOOT_STEP * 0.45,
            );
            let side = 2.6 - 0.28 * behind;
            let alpha = SHOOT_HEAD * (1. - behind / SHOOT_TRAIL as f32);
            quad_at(
                at,
                side,
                side,
                width,
                height,
                ink.star,
                alpha.min(MAX_ALPHA),
            )
        })
        .collect()
}
