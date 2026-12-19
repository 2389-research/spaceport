//! The Night Shift: ten fleet-reactive scenes of a world working through its
//! night, ported from the handoff's `core.js` as pure geometry. A frame is the
//! stage the sidebar's rows leave a study and the ordered draws it makes there;
//! nothing here reads the clock, the theme or the window.
//!
//! Unlike the two instrument families, a Night Shift study is about the fleet:
//! every one of the ten draws a mark for each agent the daemon reports, in the
//! ink that agent's own row draws its dot in, and its structure comes up as the
//! fleet takes up work. The census is therefore an input of every frame, and a
//! fleet with no agent in it draws the floor alone rather than a city with
//! nobody in it.
//!
//! Each study is ported into its own module beside this one and named in
//! [`PROGRAMS`], so a study can be read beside its original. What all ten share
//! — the unit space their figures are laid out in, the status mark, the star
//! field and the bays a roomy gap earns — is [`bench`]'s and [`support`]'s.
//!
//! The ornament groups the handoff marks are two: scenery the study draws round
//! its figure, which is [`Part::Plate`] here — a horizon, a skyline, a moon, a
//! deck, the ground a tree stands in — and the measure it lays over that figure,
//! which is [`Part::Hud`] — hatching, ticks, rules, a tally, a seal. The star
//! field the family shares is [`Part::Atmosphere`], and the marks that stand for
//! agents stay [`Part::Figure`] whatever the config says.

use super::{
    census,
    draw::{G, Part},
    fleet::Fleet,
    stage,
};

pub use super::{
    draw::{Clip, Draw, Frame, Ink},
    stage::{Stage, StageKind},
};

mod bench;
mod dispatch;
mod galley;
mod landfall;
mod nightline;
mod orchard;
mod rainfall;
mod shoal;
mod support;

#[cfg(test)]
mod tests;

use bench::Bench;

/// The height each study is composed for, in local pixels, in the handoff's
/// order — Rainfall, Nightline, Shoal, Dunnage, Landfall, Muster, Brood,
/// Dispatch, Orchard, Galley. A taller reserve draws the study taller, up to the
/// width's own scale.
const SPANS: [f32; 10] = [246., 244., 254., 238., 244., 258., 268., 250., 266., 252.];

/// One study's figure, drawn on the bench its frame was measured in.
type Plot = fn(&Bench, &mut G);

/// The study at each index, in the handoff's order: the seven this slice ported
/// are drawn, and the three the fleet's own rework still owns draw the floor
/// alone.
const PROGRAMS: [Option<Plot>; 10] = [
    Some(rainfall::plot),  // Rainfall
    Some(nightline::plot), // Nightline
    Some(shoal::plot),     // Shoal
    None,                  // Dunnage, still to port
    Some(landfall::plot),  // Landfall
    None,                  // Muster, still to port
    None,                  // Brood, still to port
    Some(dispatch::plot),  // Dispatch
    Some(orchard::plot),   // Orchard
    Some(galley::plot),    // Galley
];

/// The control the app draws every study at: the handoff's neutral setting. The
/// Night Shift studies take no control — the fleet is what moves them — so the
/// bench is laid out at the setting a study anywhere else is drawn at.
const CONTROL: f32 = 0.5;

/// Every draw study `i` makes in a `w` by `h` panel, `seconds` into the loop,
/// for the sidebar's occupied `bands` and the `fleet` the daemon reported. A
/// panel with no area draws nothing, and the first draw is otherwise always the
/// floor over the whole panel — a panel too short for a figure, or a fleet with
/// no agent in it, keeps only that.
///
/// Nothing here reads the clock: the caller passes the loop's seconds, and the
/// same arguments always give the same frame.
pub fn frame(i: usize, w: f32, h: f32, seconds: f32, bands: &[(f32, f32)], fleet: &Fleet) -> Frame {
    frame_retaining_in(i, w, h, seconds, bands, fleet, None, None)
}

/// The same frame, keeping `retained` — the gap the ambient layer last drew a
/// figure in, in panel pixels — while it is still in contention with the
/// roomiest run the rows leave.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-18: the frame's six inputs are the handoff's contract; the retained gap is the seventh"
)]
pub(super) fn frame_retaining_in(
    i: usize,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    fleet: &Fleet,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
) -> Frame {
    // An index past the table is not a study: it lays out at the first one's
    // span rather than panicking on a caller's arithmetic.
    let stage = stage::stage_span_retaining_in(
        SPANS.get(i).copied().unwrap_or(SPANS[0]),
        w,
        h,
        bands,
        false,
        retained,
        lane,
    );
    let mut draws = Vec::new();
    if w <= 0. || h <= 0. {
        return Frame { stage, draws };
    }
    draws.push(Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: crate::ambient::FLOOR,
        part: Part::Floor,
    });
    // Every study in the family draws the fleet, so a fleet with no agent in it
    // has no figure to draw: the floor alone washes the panel.
    if !stage.animate || fleet.agents().is_empty() {
        return Frame { stage, draws };
    }
    let census = census::census(fleet);
    let mut g = G::new(i, w, seconds, CONTROL, stage, &mut draws);
    let bench = Bench::new(&g, &census);
    if let Some(Some(plot)) = PROGRAMS.get(i) {
        plot(&bench, &mut g);
    }
    Frame { stage, draws }
}
