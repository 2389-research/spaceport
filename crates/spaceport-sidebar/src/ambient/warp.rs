//! A woven sheet of light: threads crossing the whole panel, warped sideways by
//! crossing sine waves so the mesh flows rather than sits, with motes streaming
//! up through it. Every wave term is a whole number of turns in the loop, so
//! the sheet repeats without a seam.

use super::{FLOOR, Ink, LOOP, MAX_ALPHA, Mark, floor, quad_at, scatter};
use std::f32::consts::TAU;

/// The threads the sheet is woven from: rows across the panel and columns down
/// it, so the mesh covers the whole of it.
pub(super) const ROWS: usize = 14;
const COLUMNS: usize = 8;
/// The motes streaming up through the mesh.
const MOTES: usize = 40;
/// How long a piece of thread is, in pixels: the waves are smooth, so a piece
/// this short reads as a curve, and a frame stays a bounded number of quads.
const STEP: f32 = 6.;
/// How far a thread sways across the panel, as a share of it: the long sway,
/// and the finer ripple over it.
const SWAY: f32 = 0.07;
const RIPPLE: f32 = 0.018;
const COLUMN_SWAY: f32 = 0.10;
const COLUMN_RIPPLE: f32 = 0.025;
/// The thickness of a thread, in pixels, and how strongly it shows: every
/// third row is the bright one, so the sheet reads as woven rather than ruled.
const THREAD: f32 = 1.4;
const BRIGHT: f32 = 0.34;
const DIM: f32 = 0.20;
const COLUMN_BRIGHT: f32 = 0.26;
const COLUMN_DIM: f32 = 0.17;
/// How strongly a mote shows, from its faintest to its brightest: the motes
/// are what the eye follows along the mesh.
const MOTE: f32 = 0.35;
const MOTE_BRIGHT: f32 = 0.6;
/// The smallest and largest a mote is drawn, in pixels.
const SPECK: f32 = 1.;
const LARGE: f32 = 2.4;

/// Where row thread `k` crosses the panel at `u` across it, as a share of the
/// height, at `t`.
pub(super) fn row_wave(k: f32, u: f32, t: f32) -> f32 {
    let turn = t / LOOP;
    k + SWAY * (TAU * (u * 0.9 + turn)).sin() + RIPPLE * (TAU * (u * 2.1 - 2. * turn)).sin()
}

/// Where column thread `k` crosses the panel at `v` down it, as a share of the
/// width, at `t`.
pub(super) fn column_wave(k: f32, v: f32, t: f32) -> f32 {
    let turn = t / LOOP;
    k + COLUMN_SWAY * (TAU * (v * 0.9 - turn)).sin()
        + COLUMN_RIPPLE * (TAU * (v * 1.7 + turn)).cos()
}

/// The quad a piece of thread from `from` to `to` paints, `thin` pixels thick
/// across the piece and stretched to cover both ends, cut to the panel; `None`
/// for a piece that runs wholly past one of its edges, so a thread leaving the
/// panel is not piled up along the border.
fn thread(
    from: (f32, f32),
    to: (f32, f32),
    thin: f32,
    width: f32,
    height: f32,
    color: u32,
    alpha: f32,
) -> Option<Mark> {
    let past = (from.0 < 0. && to.0 < 0.)
        || (from.0 > width && to.0 > width)
        || (from.1 < 0. && to.1 < 0.)
        || (from.1 > height && to.1 > height);
    if past {
        return None;
    }
    let left = from.0.min(to.0).clamp(0., (width - thin).max(0.));
    let top = from.1.min(to.1).clamp(0., (height - thin).max(0.));
    let across = (from.0.max(to.0) - left).max(thin).min(width - left);
    let down = (from.1.max(to.1) + thin - top).clamp(thin, (height - top).max(thin));
    Some(Mark {
        x: left,
        y: top,
        w: across,
        h: down,
        color,
        alpha: alpha.clamp(0., MAX_ALPHA),
    })
}

pub(super) fn marks(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let mut marks = vec![floor(width, height, ink.accent, FLOOR)];
    marks.extend(rows(width, height, t, ink));
    marks.extend(columns(width, height, t, ink));
    marks.extend(motes(width, height, t, ink));
    marks
}

/// The row threads, each laid piece by piece across the panel's width.
fn rows(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let steps = (width / STEP).ceil().max(1.) as usize;
    let mut marks = Vec::with_capacity(ROWS * steps);
    for row in 0..ROWS {
        let k = 0.08 + 0.84 * row as f32 / (ROWS - 1) as f32;
        let alpha = if row % 3 == 0 { BRIGHT } else { DIM };
        for step in 0..steps {
            let from = step as f32 * width / steps as f32;
            let to = (step + 1) as f32 * width / steps as f32;
            let (u, ahead) = (from / width, to / width);
            marks.extend(thread(
                (from, row_wave(k, u, t) * height),
                (to, row_wave(k, ahead, t) * height),
                THREAD,
                width,
                height,
                ink.accent,
                alpha,
            ));
        }
    }
    marks
}

/// The column threads, each laid piece by piece down the panel's height, so
/// they weave through the rows.
fn columns(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let steps = (height / STEP).ceil().max(1.) as usize;
    let mut marks = Vec::with_capacity(COLUMNS * steps);
    for column in 0..COLUMNS {
        let k = 0.15 + 0.7 * column as f32 / (COLUMNS - 1) as f32;
        let alpha = if column % 2 == 0 {
            COLUMN_BRIGHT
        } else {
            COLUMN_DIM
        };
        for step in 0..steps {
            let from = step as f32 * height / steps as f32;
            let to = (step + 1) as f32 * height / steps as f32;
            let (v, ahead) = (from / height, to / height);
            marks.extend(thread(
                (column_wave(k, v, t) * width, from),
                (column_wave(k, ahead, t) * width, to),
                THREAD,
                width,
                height,
                ink.accent,
                alpha,
            ));
        }
    }
    marks
}

/// The motes: each streams up the panel at its own pace, swaying with the
/// mesh, and pulses as it goes.
fn motes(width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    let turn = t / LOOP;
    (0..MOTES)
        .filter_map(|index| {
            let laps = 1. + (index % 3) as f32;
            let sway = 0.06 * (TAU * (turn + scatter(index, 12))).sin();
            let at = (
                ((scatter(index, 11) + sway) * width + width) % width,
                (scatter(index, 13) - laps * turn).rem_euclid(1.) * height,
            );
            let pulse = 0.5 + 0.5 * (TAU * (2. * turn + scatter(index, 14))).sin();
            let side = SPECK + (LARGE - SPECK) * scatter(index, 15);
            quad_at(
                at,
                side,
                side,
                width,
                height,
                ink.accent,
                MOTE + (MOTE_BRIGHT - MOTE) * pulse,
            )
        })
        .collect()
}
