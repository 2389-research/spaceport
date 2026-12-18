//! The fleet garden: one creature for each agent the daemon's snapshot lists,
//! living in the gap the sidebar's rows leave, drawn in the status inks the rows
//! draw their own marks in.
//!
//! The garden is the fleet as a place rather than as a list: a working agent
//! scurries about its spot and kicks up dust, an idle one dozes under a drifting
//! z, a blocked one sits up and raises a paw under a ring that swells, and a done
//! one fades where it sits. What each creature says is the state the rows already
//! announce and nothing else: the frame reads a [`Fleet`], which carries a status
//! and the row an agent stands for, so no name, title or terminal text ever
//! reaches it.
//!
//! A creature's place is its own. It is hashed from the pane it stands for, so
//! the same fleet always lies out the same way, an agent keeps its place while
//! other agents come and go, and two frames of one fleet are the same frame.
//! Nothing here reads the clock: the caller passes the loop's seconds, the
//! panel's size, the runs its rows occupy, the fleet and the pointer, and the
//! same arguments always give the same frame.
//!
//! The one thing the garden takes is the pointer, and only over the playfield,
//! which is the gap the frame is cut to: a [`Playfield`] remembers where the
//! pointer was and what the last frame drew, so the creature under it is
//! highlighted and a release names the agent whose row a click selects. The
//! layer declares no hitbox and stops no event, so the rows win every hit
//! outside the gap exactly as they do with the style off.

use super::{
    Frame,
    draw::{self, Clip, Draw, Ink},
    fleet::{Creature, Fleet},
    stage::{self, Stage, TAU},
};
use gpui::SharedString;
use spaceport_client::protocol::AgentStatus;
use std::rc::Rc;

pub use playfield::Playfield;

mod playfield;

/// The most creatures the garden draws, whatever the fleet's size: a room with
/// more agents than this shows the first of them in the order the rows list
/// them rather than crowding the gap.
pub const MAX_CREATURES: usize = 32;

/// The height the garden is composed for, in panel pixels: the room it draws at
/// full strength, and what its stage scales against.
const SPAN: f32 = 120.;

/// How far clear of the gap's own edges a creature is placed, so none of them
/// sits against a row above or below.
const EDGE: f32 = 12.;

/// Half the side of a creature's body, in panel pixels.
const BODY: f32 = 3.;

/// How near the pointer has to be to a creature's spot to be on it, in panel
/// pixels: a working creature scurries within this of where it lives.
const HIT: f32 = 8.;

/// How far a working creature scurries from its spot, in panel pixels.
const SCURRY: f32 = 3.4;

/// How far a blocked creature's paw reaches above its body.
const PAW: f32 = 4.6;

/// The radius of a blocked creature's ring, and of the ring a hovered creature
/// carries.
const RING: f32 = 7.;
const HOVER: f32 = 9.5;

/// A dust mote's side, in panel pixels.
const DUST: f32 = 1.2;

/// How many steps a ring is sampled in, as the blocked beacon's rings are.
const STEPS: usize = 14;

/// The salts a creature's place and its own share of the loop are hashed with,
/// so each draws a different number from the same pane. They are the format: a
/// creature keeps the place and the pulse a test names.
const ACROSS: u64 = 1;
const DOWN: u64 = 2;
const SPIN: u64 = 3;

/// One frame of the garden: the draws a scene's frame carries, and the creatures
/// they were drawn from, so a release can name the agent under the pointer.
#[derive(Clone, Debug, PartialEq)]
pub struct Garden {
    pub frame: Frame,
    pub glyphs: Rc<[Glyph]>,
}

/// One creature of a frame: the agent it stands for and where it lives.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    pub endpoint: SharedString,
    pub pane: SharedString,
    /// The middle of its spot, in panel pixels.
    pub at: (f32, f32),
}

impl Glyph {
    /// Whether `point`, in panel pixels, is on this creature's spot.
    pub fn holds(&self, point: (f32, f32)) -> bool {
        near(self.at, point)
    }
}

/// Whether `point` is on the spot at `place`, in panel pixels.
fn near(place: (f32, f32), point: (f32, f32)) -> bool {
    away(place, point) <= HIT * HIT
}

/// How far apart two points are, squared: what a hit test compares.
fn away(place: (f32, f32), point: (f32, f32)) -> f32 {
    let (dx, dy) = (point.0 - place.0, point.1 - place.1);
    dx * dx + dy * dy
}

/// Whether `style` asks for the garden: the one style a pointer reaches.
pub fn draws(style: spaceport_settings::Ambient) -> bool {
    super::study::scene(style) == Some(super::study::Scene::Garden)
}

/// The frame the garden makes in a `w` by `h` panel, `seconds` into the loop,
/// for the sidebar's occupied `bands`, the `fleet` the daemon reported and the
/// `pointer` over its playfield, in panel pixels.
///
/// A panel with no area keeps nothing but its stage, and a panel with no room
/// for a figure, or a fleet with no agents, keeps the floor alone and no
/// creatures: the layer boxes a frame with nothing above its floor, so a garden
/// with nothing in it takes no pointer and draws nothing over a row.
pub fn played(
    fleet: &Fleet,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    pointer: Option<(f32, f32)>,
    retained: Option<(f32, f32)>,
) -> Garden {
    let stage = stage::stage_span_retaining(SPAN, w, h, bands, false, retained);
    let mut frame = Frame {
        stage,
        draws: Vec::new(),
    };
    if w <= 0. || h <= 0. {
        return Garden {
            frame,
            glyphs: Rc::from(Vec::new()),
        };
    }
    // The floor comes first, as it does for every scene: a garden with nothing
    // in it washes the panel rather than leaving it flat.
    frame.draws.push(Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: crate::ambient::FLOOR,
    });
    if fleet.agents().is_empty() || !stage.animate {
        return Garden {
            frame,
            glyphs: Rc::from(Vec::new()),
        };
    }
    let clip = frame.clip();
    let cast = cast(fleet, clip);
    // The creature under the pointer, if one is: the nearest that holds it, so
    // two creatures close together answer for the one the pointer is on.
    let hovered = pointer.and_then(|point| {
        cast.iter()
            .enumerate()
            .filter(|(_, (_, place))| near(*place, point))
            .min_by(|left, right| away(left.1.1, point).total_cmp(&away(right.1.1, point)))
            .map(|(index, _)| index)
    });
    let glyphs: Rc<[Glyph]> = cast
        .iter()
        .map(|(creature, place)| Glyph {
            endpoint: creature.endpoint.clone(),
            pane: creature.pane.clone(),
            at: *place,
        })
        .collect();
    let t = stage::phase(seconds);
    for (index, (creature, place)) in cast.iter().enumerate() {
        pose(
            &stage,
            *place,
            creature,
            hash_of(&creature.pane, SPIN),
            t,
            hovered == Some(index),
            &mut frame.draws,
        );
    }
    Garden { frame, glyphs }
}

/// The same frame with no pointer over it: the garden at rest, which is what a
/// preview draws and what a test pins.
pub fn frame(
    fleet: &Fleet,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    retained: Option<(f32, f32)>,
) -> Frame {
    played(fleet, w, h, seconds, bands, None, retained).frame
}

/// The fleet a thumbnail is drawn from: the settings window shows what a style
/// looks like before it is chosen, and a style whose figure is the fleet's needs
/// a cast to show at all. The still is a small mixed one, so every state the
/// garden draws is in it.
pub fn preview_fleet() -> Fleet {
    Fleet::new(
        [
            AgentStatus::Working,
            AgentStatus::Idle,
            AgentStatus::Blocked,
            AgentStatus::Working,
            AgentStatus::Idle,
            AgentStatus::Done,
            AgentStatus::Blocked,
        ]
        .into_iter()
        .enumerate()
        .map(|(index, status)| Creature {
            endpoint: "preview".into(),
            pane: format!("still-{index}").into(),
            status,
        })
        .collect(),
    )
}

/// Each creature of `fleet` and the spot it lives on, in the `clip` the garden
/// is cut to, in the fleet's own order and no more than [`MAX_CREATURES`] of
/// them.
///
/// A spot is hashed from the pane alone, so it is the agent's own: an agent
/// keeps it while other agents come and go, and the same fleet always lies out
/// the same way.
fn cast(fleet: &Fleet, clip: Clip) -> Vec<(&Creature, (f32, f32))> {
    let inner = ((clip.w - EDGE * 2.).max(0.), (clip.h - EDGE * 2.).max(0.));
    fleet
        .agents()
        .iter()
        .take(MAX_CREATURES)
        .map(|creature| {
            let across = hash_of(&creature.pane, ACROSS);
            let down = hash_of(&creature.pane, DOWN);
            (
                creature,
                (
                    clip.x + EDGE + across * inner.0,
                    clip.y + EDGE + down * inner.1,
                ),
            )
        })
        .collect()
}

/// One creature at `place`, drawn for the state it carries: a working one
/// scurries about its spot, an idle one dozes under a drifting z, a blocked one
/// raises a paw beneath a ring that swells, and a done one fades where it sits.
///
/// `spin` is the creature's own share of the loop, so no two of them move in
/// step, and `t` is how far through the loop the frame is. Every state keeps its
/// own shape at every instant — the dust of a working creature, the z of a
/// dozing one, the paw and ring of a blocked one and the dimness of a done one
/// are drawn whether the loop moves or is held — which is what lets a still
/// garden read as the fleet's own display.
fn pose(
    stage: &Stage,
    place: (f32, f32),
    creature: &Creature,
    spin: f32,
    t: f32,
    hovered: bool,
    out: &mut Vec<Draw>,
) {
    let turn = TAU * (t + spin);
    // Where the creature's body is this instant: a working one is part way
    // along its scurry, and every other one is where it lives.
    let scurry = if creature.status == AgentStatus::Working {
        SCURRY * turn.sin()
    } else {
        0.
    };
    let body = (place.0 + scurry, place.1);
    let light = match creature.status {
        AgentStatus::Working | AgentStatus::Blocked => 0.55,
        AgentStatus::Idle => 0.34 * (0.75 + 0.25 * (0.5 * turn).cos()),
        // A done creature fades through the loop rather than blinking out: it
        // is at its clearest at the loop's start, which is the frame a
        // reduced-motion hold keeps.
        AgentStatus::Done => 0.16 + 0.3 * (1. - t),
        AgentStatus::Unknown => 0.3,
    };
    let ink = match creature.status {
        AgentStatus::Working => Ink::Working,
        AgentStatus::Blocked => Ink::Blocked,
        AgentStatus::Idle => Ink::Idle,
        AgentStatus::Done => Ink::Done,
        AgentStatus::Unknown => Ink::Muted,
    };
    if hovered {
        ring(place, HOVER, shade(stage, 0.2), Ink::Primary, out);
    }
    match creature.status {
        AgentStatus::Working => {
            // Dust behind the scurry, on its way back to the spot it lives on.
            for (back, lift) in [(1.6, 0.9), (2.5, -0.7)] {
                let mote = (place.0 - scurry * back, place.1 + lift);
                quad(mote, DUST, shade(stage, 0.18), Ink::Working, out);
            }
        }
        AgentStatus::Idle => zee(body, shade(stage, 0.4), Ink::Idle, out),
        AgentStatus::Blocked => {
            ring(
                body,
                RING * (1. + 0.12 * turn.sin()),
                shade(stage, 0.2 + 0.12 * (0.5 + 0.5 * turn.sin())),
                Ink::Blocked,
                out,
            );
            let paw = (body.0 + 0.5 * BODY, body.1 - 0.5 * BODY);
            stroke(
                &[(paw.0, paw.1), (paw.0, body.1 - PAW)],
                1.2,
                shade(stage, 0.6),
                Ink::Blocked,
                out,
            );
            quad(
                (paw.0, body.1 - PAW),
                DUST,
                shade(stage, 0.6),
                Ink::Blocked,
                out,
            );
        }
        AgentStatus::Done | AgentStatus::Unknown => {}
    }
    quad(
        body,
        BODY * 2.,
        shade(stage, if hovered { 1. } else { light }),
        ink,
        out,
    );
}

/// The z a dozing creature breathes out, above and to one side of its body:
/// three strokes, drawn in the ink of the state it dozes in.
fn zee(body: (f32, f32), alpha: f32, ink: Ink, out: &mut Vec<Draw>) {
    let (x, y) = (body.0 + BODY + 1.4, body.1 - BODY - 5.2);
    let zee = [(0., 0.), (2.6, 0.), (0., 2.6), (2.6, 2.6)];
    for (from, to) in [(0, 1), (1, 2), (2, 3)] {
        let (from, to) = (zee[from], zee[to]);
        stroke(
            &[(x + from.0, y + from.1), (x + to.0, y + to.1)],
            0.8,
            alpha,
            ink,
            out,
        );
    }
}

/// `light`, as a share of the ambient ceiling a scene may show, faded by how
/// strongly the stage draws: a cramped gap shows a fainter garden rather than a
/// crowded one.
fn shade(stage: &Stage, light: f32) -> f32 {
    crate::ambient::MAX_ALPHA * light.clamp(0., 1.) * stage.strength
}

/// A square `side` pixels across centred on `at`.
fn quad(at: (f32, f32), side: f32, alpha: f32, ink: Ink, out: &mut Vec<Draw>) {
    if alpha <= 0.001 {
        return;
    }
    out.push(Draw::Quad {
        x: at.0 - side / 2.,
        y: at.1 - side / 2.,
        w: side,
        h: side,
        ink,
        alpha,
    });
}

/// A line through `points`, `width` pixels wide.
fn stroke(points: &[(f32, f32)], width: f32, alpha: f32, ink: Ink, out: &mut Vec<Draw>) {
    if alpha <= 0.001 {
        return;
    }
    out.push(Draw::Path {
        points: points.to_vec(),
        width,
        ink,
        alpha,
    });
}

/// The area `radius` pixels about `at` encloses, as one filled ring.
fn ring(at: (f32, f32), radius: f32, alpha: f32, ink: Ink, out: &mut Vec<Draw>) {
    if alpha <= 0.001 || radius <= 0. {
        return;
    }
    out.push(Draw::Path {
        points: draw::arc_points(at.0, at.1, radius, 0., TAU, STEPS, 1.),
        width: 0.,
        ink,
        alpha,
    });
}

/// A number in 0..1 for `text` and `salt` alone: a creature's place and its own
/// share of the loop are hashed from the pane it stands for, so the same fleet
/// always lies out the same way and a test can name where a creature lives.
///
/// FNV-1a over the text's bytes, finished with the salt by the two wrapping
/// multiplications below: they are the format, so the values do not change.
fn hash_of(text: &str, salt: u64) -> f32 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash ^= salt.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xff51_afd7_ed55_8ccd);
    hash ^= hash >> 29;
    ((hash >> 40) as f32) / (1u32 << 24) as f32
}

#[cfg(test)]
mod tests;
