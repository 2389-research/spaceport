//! The Duty Cycle: ten ambient scenes for crews on watch, ported from the
//! handoff's `core.js` as pure geometry. A frame is the stage the sidebar's rows
//! leave a study and the ordered draws it makes there; nothing here reads the
//! clock, the theme or the window.
//!
//! Seven studies are ported. The three the handoff gives a fleet to are not: the
//! Night Shift supersedes them, so the table keeps their slots empty and every
//! study keeps the index, the span and the counts the handoff measured it at. The
//! seven here are decorative: each shows no agent, and reads only how hard the
//! machines are working. All are drawn at the review's neutral control.
//!
//! Each study is ported into its own module beside this one and named in
//! [`INSTRUMENTS`], so a study can be read beside its original. What all of them
//! share — the readouts at the poles and the instruments along the wings — is
//! [`margins`]'s, and the unit space they are drawn in is [`bench`]'s.

use super::{
    draw::{G, Part},
    fleet::Mood,
    stage,
};

/// The frame a caller paints, its shapes, and the stage they are laid out in.
/// The helpers the studies draw with stay in [`draw`](super::draw) and
/// [`stage`](super::stage), where the studies read them beside their originals.
pub use super::{
    draw::{Clip, Draw, Frame, Ink},
    stage::{Stage, StageKind},
};

mod assay;
mod bench;
mod branchia;
mod caduceus;
mod detent;
mod margins;
mod selvage;
mod sounding;
mod umbra;

use bench::Bench;

/// The height each study is composed for, in local pixels, in the handoff's own
/// order — Branchia, Detent, Caduceus, Dunnage, Sounding, Muster, Brood, Selvage,
/// Umbra, Assay. A taller reserve draws the study taller, up to the width's own
/// scale.
const SPANS: [f32; 10] = [258., 242., 284., 248., 244., 258., 268., 252., 246., 276.];

/// The study at each index, in the handoff's order. The three the Night Shift
/// supersedes draw nothing here; their slots stay so a ported study keeps the
/// index its counts and fixtures were measured at.
const INSTRUMENTS: [Option<fn(&mut G)>; 10] = [
    Some(branchia::plot), // Branchia
    Some(detent::plot),   // Detent
    Some(caduceus::plot), // Caduceus
    None,                 // Dunnage
    Some(sounding::plot), // Sounding
    None,                 // Muster
    None,                 // Brood
    Some(selvage::plot),  // Selvage
    Some(umbra::plot),    // Umbra
    Some(assay::plot),    // Assay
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
    frame_retaining_in(
        i,
        w,
        h,
        seconds,
        bands,
        control,
        off,
        None,
        None,
        Mood::default(),
    )
}

/// The same frame, keeping `retained` — the gap the ambient layer last drew a
/// figure in, in panel pixels — while it is still in contention with the
/// roomiest run the rows leave.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-28: the frame's seven inputs are the handoff's contract; the retained gap, the locked lane and the mood are the rest"
)]
pub(super) fn frame_retaining_in(
    i: usize,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    control: f32,
    off: bool,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
    mood: Mood,
) -> Frame {
    // An index past the table is not a study: it lays out at the first one's span
    // rather than panicking on a caller's arithmetic.
    let stage = stage::stage_span_retaining_in(
        SPANS.get(i).copied().unwrap_or(SPANS[0]),
        w,
        h,
        bands,
        off,
        retained,
        lane,
    );
    let mut draws = Vec::new();
    if off || w <= 0. || h <= 0. {
        return Frame { stage, draws };
    }
    // Off and empty panels have already returned, so the stage is the animating
    // one.
    draws.push(Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: crate::ambient::FLOOR,
        part: Part::Floor,
    });
    if !stage.animate {
        return Frame { stage, draws };
    }
    let mut g = G::new(i, w, seconds, control, stage, &mut draws);
    g.mood = mood;
    margins::draw(&mut g);
    if let Some(Some(plot)) = INSTRUMENTS.get(i) {
        plot(&mut g);
    }
    Frame { stage, draws }
}

/// The handoff's peak: the raised cosine taken to its fifth power, which lights
/// one narrow lobe per turn and leaves the rest of the loop dark.
fn peak(x: f32) -> f32 {
    (0.5 + 0.5 * x.cos()).powf(5.)
}

#[cfg(test)]
mod tests;
