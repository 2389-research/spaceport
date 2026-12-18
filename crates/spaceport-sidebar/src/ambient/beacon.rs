//! The blocked beacon: one mark in the gap the sidebar's rows leave, lit only
//! while an agent is blocked.
//!
//! The scene answers the one question the rows answer poorly from across the
//! room — is anything blocked, right now, anywhere — and nothing else. Its one
//! input is the count of agents the daemon's snapshot reports as blocked, so it
//! is drawn from a number: no agent's name, title or terminal text ever reaches
//! it. With nothing blocked the frame draws nothing at all, not even the floor
//! every study lays, so the panel reads exactly as it does with the ambient
//! scene off. With anything blocked one small mark at the middle of the gap
//! breathes in the theme's blocked status ink, and the frame at the loop's
//! start — the one a reduced-motion hold keeps — is the mark at its brightest.
//!
//! Nothing here reads the clock, the window or the theme: the caller passes the
//! loop's seconds, the panel's size, the runs its rows occupy and the count, and
//! the same arguments always give the same frame.

use super::{
    Frame,
    draw::{Draw, G, Ink},
    stage,
};

/// The height the beacon is composed for, in local pixels. The mark is small
/// whatever the room, so this only keeps the stage's scale in step with the
/// studies': a room too short for a figure still fades the mark to nothing.
const SPAN: f32 = stage::FULL_ROOM;

/// The mark's radius in local units: small enough to stay a beacon in the
/// narrowest gap a figure is drawn in, and to leave the rows above and below
/// it clear.
const MARK: f32 = 8.;

/// The part of the draw stream's alpha the mark reaches at the loop's start,
/// which is the held frame under reduced motion. Taken just under the ambient
/// ceiling once the draw stream lifts it ([`MAX_ALPHA`](crate::ambient::MAX_ALPHA)),
/// so the brightest frame is bright without flattening the breath against the
/// ceiling.
const LIT: f32 = 0.53;

/// The part it falls to half a loop later: still lit, so a blocked agent never
/// reads as clear.
const DIM: f32 = 0.3;

/// The frame the beacon makes in a `w` by `h` panel, `seconds` into the loop,
/// for the sidebar's occupied `bands` and the `blocked` agents the daemon's
/// snapshot reports.
///
/// With no agent blocked the frame is the one an off layer makes: the off stage
/// and no draws at all, so nothing is painted and nothing animates. Otherwise
/// the floor comes first, as it does for every study, and a panel too short for
/// a figure keeps only that.
pub fn frame(w: f32, h: f32, seconds: f32, bands: &[(f32, f32)], blocked: u32) -> Frame {
    frame_retaining(w, h, seconds, bands, blocked, None)
}

/// The same frame, keeping `retained` — the gap the ambient layer last drew a
/// figure in, in panel pixels — while it is still in contention with the
/// roomiest run the rows leave.
pub fn frame_retaining(
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    blocked: u32,
    retained: Option<(f32, f32)>,
) -> Frame {
    // Nothing blocked is the off layer's own stage, so a frame from a clear
    // fleet reports the style as drawing nothing rather than as a quiet gap.
    let stage = stage::stage_span_retaining(SPAN, w, h, bands, blocked == 0, retained);
    let mut draws = Vec::new();
    if blocked == 0 || w <= 0. || h <= 0. {
        return Frame { stage, draws };
    }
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
    // The mark sits at the middle of the gap, which is the helper set's own
    // origin. The study index and the review control reach no study here: the
    // beacon takes neither.
    let mut g = G::new(0, w, seconds, 0.5, stage, &mut draws);
    g.light((0., 0.), MARK, breathe(g.q), Ink::Blocked);
    Frame { stage, draws }
}

/// How brightly the mark shows `q` radians into the loop: brightest at the
/// loop's start, where a reduced-motion hold keeps the frame, and lowest half a
/// loop later, so the mark breathes rather than pulsing out.
fn breathe(q: f32) -> f32 {
    DIM + (LIT - DIM) * (0.5 + 0.5 * q.cos())
}

#[cfg(test)]
mod tests;
