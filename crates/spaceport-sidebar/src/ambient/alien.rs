//! The alien instruments: ten invented information displays, ported from the
//! handoff's `core.js` and `instruments.js` as pure geometry. A frame is the
//! stage the sidebar's rows leave a study and the ordered draws it makes there;
//! nothing here reads the clock, the theme or the window.
//!
//! Each study is ported into its own module beside this one and named in
//! [`INSTRUMENTS`], so a study can be read beside its original. What all ten
//! share — the edge cues, the backlight and the readouts that fill the room the
//! figure does not use — is [`readouts`](super::readouts)'s.

use super::{
    draw::{Draw, Frame, G, Ink},
    readouts,
    stage::{self},
};

pub use super::{
    draw::{Clip, Sweep, arc_points, polar},
    stage::{
        FULL_ROOM, QUIET_ROOM, Stage, StageKind, WIDE_RATIO, clamp, fract, hash, phase, pulse,
        ramp, sample,
    },
};

mod flux;
mod fold;
mod intercept;
mod lock;
mod rosetta;
mod sideband;
mod xenotype;

/// The study at each index, in the review app's order: Phase Lock, Xenotype,
/// Fold Engine, Rosetta, Intercept, Flux Stack, Sideband, Hypercage, Mind Map,
/// Strata. A study still to be ported holds `None`, and its frame is then the
/// shared readouts alone.
const INSTRUMENTS: [Option<fn(&mut G)>; 10] = [
    Some(lock::plot),      // Phase Lock
    Some(xenotype::plot),  // Xenotype
    Some(fold::plot),      // Fold Engine
    Some(rosetta::plot),   // Rosetta
    Some(intercept::plot), // Intercept
    Some(flux::plot),      // Flux Stack
    Some(sideband::plot),  // Sideband
    None,                  // Hypercage
    None,                  // Mind Map
    None,                  // Strata
];

/// Every draw study `i` makes in a `w` by `h` panel, `seconds` into the loop,
/// for the sidebar's occupied `bands` and the review `control` in 0..1. Off, or
/// a panel with no area, draws nothing; otherwise the first draw is always the
/// floor over the whole panel, and a panel too short for a figure keeps only
/// that.
///
/// Nothing here reads the clock: the caller passes the loop's seconds, and the
/// same arguments always give the same frame.
pub fn frame(
    i: usize,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    control: f32,
    off: bool,
) -> Frame {
    let stage = stage::stage(i, w, h, bands, off);
    let mut draws = Vec::new();
    if off || w <= 0. || h <= 0. {
        return Frame { stage, draws };
    }
    // Off has already returned, so the stage is the animating one.
    draws.push(Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: crate::ambient::FLOOR,
    });
    if !stage.animate {
        return Frame { stage, draws };
    }
    let mut g = G::new(i, w, seconds, control, stage, &mut draws);
    readouts::draw(&mut g);
    if let Some(Some(plot)) = INSTRUMENTS.get(i) {
        plot(&mut g);
    }
    Frame { stage, draws }
}

#[cfg(test)]
mod tests;
