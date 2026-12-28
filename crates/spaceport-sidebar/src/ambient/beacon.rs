//! The blocked beacon: one mark in the gap the sidebar's rows leave, lit only
//! while an agent is blocked.
//!
//! The scene answers the one question the rows answer poorly from across the
//! room — is anything blocked, right now, anywhere — and nothing else. Its one
//! input is the count of agents the daemon's snapshot reports as blocked, so it
//! is drawn from a number: no agent's name, title or terminal text ever reaches
//! it. With nothing blocked the frame draws nothing at all, not even the floor
//! every study lays, so the panel reads exactly as it does with the ambient
//! scene off. With anything blocked one small lamp, on a lighthouse where the
//! gap has room for one, breathes in the theme's blocked status ink, and the frame at the loop's
//! start — the one a reduced-motion hold keeps — is the lamp at its brightest.
//!
//! The mark is a lamp a few pixels across, not a figure composed for a study's
//! span, so it is laid out in panel pixels: it is the same handful of pixels in
//! a narrow panel as in a wide one, and a room too short for it draws nothing at
//! all rather than a wash of the panel with no mark to explain it.
//!
//! Nothing here reads the clock, the window or the theme: the caller passes the
//! loop's seconds, the panel's size, the runs its rows occupy and the count, and
//! the same arguments always give the same frame.

use super::{
    Frame,
    draw::{self, Draw, G, Ink, Part},
    stage::{self, Stage, TAU},
};

mod lighthouse;

/// The shortest gap the lighthouse stands in, in panel pixels. A shorter one
/// shows its lamp alone.
const STANDING: f32 = 72.;

/// The panel and the gap the lighthouse is composed for, and the most it grows
/// past them.
const COMPOSED: (f32, f32) = (196., 214.);
const LARGEST: f32 = 1.7;

/// The hairline the lighthouse's strokes are drawn at.
const CONTROL: f32 = 0.5;

/// The mark's glow: four rings, each the radius in panel pixels it is filled
/// out to and the share of the ambient ceiling it shows, so the lamp reads as a
/// glow rather than as a disc.
const GLOW: [(f32, f32); 4] = [(16., 0.045), (8., 0.1), (4.2, 0.21), (1.9, 0.49)];

/// How many steps a ring is sampled in, as the studies' own lamps are.
const RING: usize = 14;

/// The core's radius in panel pixels: a stud between three and four pixels
/// across, which is what the eye finds at a glance from across the room.
const CORE: f32 = 1.8;

/// The share of the glow's light the mark shows at the loop's start, which is
/// the frame a reduced-motion hold keeps.
const LIT: f32 = 1.;

/// The share it falls to at each of its troughs: a quarter dimmer, so the lamp
/// breathes without ever reading as clear.
const DIM: f32 = 0.75;

/// The breaths the mark takes in one turn of the loop: four to the twelve
/// seconds, so a glance lands on the lamp near its light rather than in the
/// trough of one slow swell.
const BREATHS: f32 = 4.;

/// The frame the beacon makes in a `w` by `h` panel, `seconds` into the loop,
/// for the sidebar's occupied `bands` and the `blocked` agents the daemon's
/// snapshot reports.
///
/// With no agent blocked the frame is the one an off layer makes: the off stage
/// and no draws at all, so nothing is painted and nothing animates. A panel with
/// no room for the mark draws nothing either, so a blocked fleet never tints a
/// panel it cannot light.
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
    frame_retaining_in(w, h, seconds, bands, blocked, retained, None)
}

/// The same frame in the fixed `lane` gap a locked ambient lane gives, in panel
/// pixels from the panel's top edge.
pub fn frame_retaining_in(
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    blocked: u32,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
) -> Frame {
    // Nothing blocked is the off layer's own stage, so a frame from a clear
    // fleet reports the style as drawing nothing rather than as a quiet gap.
    let stage = stage::stage_beacon_retaining_in(w, h, bands, blocked == 0, retained, lane);
    let mut draws = Vec::new();
    if blocked == 0 || !stage.animate || w <= 0. || h <= 0. {
        return Frame { stage, draws };
    }
    // The floor comes first, as it does for every study.
    draws.push(Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: crate::ambient::FLOOR,
        part: Part::Floor,
    });
    if stage.room < STANDING {
        mark(stage, seconds, &mut draws);
        return Frame { stage, draws };
    }
    let size = (w / COMPOSED.0).min(stage.room / COMPOSED.1).min(LARGEST);
    let q = TAU * stage::phase(seconds);
    let figure = Stage {
        scale_x: size,
        scale_y: size,
        ..stage
    };
    lighthouse::plot(
        &mut G::new(0, w, seconds, CONTROL, figure, &mut draws),
        q,
        (0.5 * w / size, 0.5 * stage.room / size),
        breathe(q),
        CORE / size,
    );
    Frame { stage, draws }
}

/// The mark itself: the lamp's glow and its core, in the blocked ink, about the
/// middle of the gap the stage found.
///
/// The glow breathes and the core does not: the core is a three-pixel shape, so
/// it carries the ink the theme chose for a blocked agent's contrast at the
/// ambient ceiling throughout, and the rings around it are what rises and falls.
/// A glow ring that would reach past the gap is drawn out to the gap's own edge,
/// which the painter cuts there anyway.
fn mark(stage: Stage, seconds: f32, draws: &mut Vec<Draw>) {
    let at = (stage.x, stage.y);
    let reach = stage.room / 2.;
    let lit = breathe(TAU * stage::phase(seconds)) * stage.strength;
    for (radius, share) in GLOW {
        let alpha = crate::ambient::MAX_ALPHA * share * lit;
        if alpha > 0.001 {
            draws.push(ring(at, radius.min(reach), alpha));
        }
    }
    draws.push(Draw::Quad {
        x: at.0 - CORE,
        y: at.1 - CORE,
        w: CORE * 2.,
        h: CORE * 2.,
        ink: Ink::Blocked,
        alpha: crate::ambient::MAX_ALPHA,
        part: Part::Figure,
    });
}

/// One ring of the lamp: the area `radius` panel pixels about `at` encloses, in
/// the blocked ink at `alpha`.
fn ring(at: (f32, f32), radius: f32, alpha: f32) -> Draw {
    Draw::Path {
        points: draw::arc_points(at.0, at.1, radius, 0., TAU, RING, 1.),
        width: 0.,
        ink: Ink::Blocked,
        alpha,
        part: Part::Figure,
    }
}

/// How much of the glow's light the mark shows `q` radians into the loop: all
/// of it at the loop's start, where a reduced-motion hold keeps the frame, and
/// [`DIM`] of it at each of [`BREATHS`] troughs, so the lamp breathes rather
/// than pulsing out.
fn breathe(q: f32) -> f32 {
    DIM + (LIT - DIM) * (0.5 + 0.5 * (BREATHS * q).cos())
}

#[cfg(test)]
mod tests;
