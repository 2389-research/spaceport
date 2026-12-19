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
//! A creature's place is its own. It is hashed from the pane it stands for onto
//! a lattice of cells two holds wide, so the same fleet always lies out the same
//! way, an agent keeps its place while other agents come and go, two frames of
//! one fleet are the same frame, and no two creatures merge however full the gap
//! is. Nothing here reads the clock: the caller passes the loop's seconds, the
//! panel's size, the runs its rows occupy, the fleet and the pointer, and the
//! same arguments always give the same frame.
//!
//! The one thing the garden takes is the pointer, and only over the playfield,
//! which is the gap the frame is cut to: a [`Playfield`] remembers where the
//! pointer was and what the last frame drew, so the creature under it is
//! highlighted and a click on it names the agent whose row a click there
//! selects. A click is a press and a release in the same place, so a drag that
//! began somewhere else in the gap is nobody's — and a click that stayed put is
//! the garden's own as well: the frame after it nudges the creature it landed
//! on, or ripples where it landed clear of every creature, and the frames after
//! that settle it. The layer declares no hitbox and stops no event, so the rows
//! win every hit outside the gap exactly as they do with the style off.

use super::{
    Frame,
    draw::{self, Clip, Draw, Ink, Part},
    fleet::{Creature, Fleet},
    stage::{self, Stage, TAU},
};
use gpui::SharedString;
use spaceport_client::protocol::AgentStatus;
use std::rc::Rc;

pub use playfield::Playfield;

mod playfield;

/// The most creatures the garden draws, whatever the fleet's size: a room with
/// more agents than this shows each host's agents in turn, so no host fills the
/// gap alone, rather than crowding it. A gap with fewer cells than this shows
/// as many creatures as it has room for.
pub const MAX_CREATURES: usize = 32;

/// The height the garden is composed for, in panel pixels: the room it draws at
/// full strength, and what its stage scales against.
const SPAN: f32 = 120.;

/// How far clear of the gap's own edges a creature is placed, so none of them
/// sits against a row above or below.
const EDGE: f32 = 12.;

/// Half the side of a creature's body, in panel pixels.
const BODY: f32 = 4.;

/// How near the pointer has to be to a creature's spot to be on it, in panel
/// pixels: a little wider than the body it marks, and no more, so a click lands
/// on the creature it looks like it landed on.
const HIT: f32 = 6.;

/// The side of one cell of the lattice the creatures are placed on, in panel
/// pixels: two holds, so no two creatures' holds overlap however full the gap
/// is and no pair of them merges into one blob.
const PITCH: f32 = HIT * 2.;

/// How far a working creature scurries from its spot, in panel pixels: half of
/// what a cell has to spare about a body, so two neighbours' bodies never
/// overlap even at the instant they pass each other.
const SCURRY: f32 = 2.;

/// How far a blocked creature's paw reaches above its body.
const PAW: f32 = 4.6;

/// How long a click takes to settle, in the loop's seconds: the frames after it
/// draw the nudge or the ripple at a share of its strength, and none of it is
/// drawn past this.
const SETTLE: f32 = 1.;

/// The radius the ring a click leaves in empty gap widens to before it has
/// settled, in panel pixels: wider than a creature's own reach, so a ripple is
/// not mistaken for one.
const RIPPLE: f32 = 11.;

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
/// they were drawn from, so a click can name the agent under the pointer.
#[derive(Clone, Debug, PartialEq)]
pub struct Garden {
    pub frame: Frame,
    pub glyphs: Rc<[Glyph]>,
}

/// What a frame draws from about the pointer: where it is over the playfield,
/// in panel pixels, and the click the playfield is still settling. It is the
/// whole of what the garden reads about the pointer, so the same input at the
/// same second always draws the same frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Input {
    /// Where the pointer is over the playfield, in panel pixels, or `None`
    /// while it is anywhere else.
    pub at: Option<(f32, f32)>,
    /// The click the playfield is settling, or `None` while nothing is.
    pub touch: Option<Touch>,
}

/// What a click in the gap left the garden: the creature it nudged or the place
/// it rippled, and the loop's second it landed at. The frame after the click
/// draws it, and it settles within [`SETTLE`] seconds of the loop, so nothing of
/// it survives past then and a later click replaces the one before it.
#[derive(Clone, Debug, PartialEq)]
pub enum Touch {
    /// A click on a creature: it hops off its spot and comes back down.
    Nudge {
        /// The pane of the creature the click landed on.
        pane: SharedString,
        /// The loop's second the click landed at.
        since: f32,
    },
    /// A click clear of every creature: a ring widens where it landed and fades
    /// as it widens.
    Ripple {
        /// Where the click landed, in panel pixels.
        place: (f32, f32),
        /// The loop's second the click landed at.
        since: f32,
    },
}

impl Touch {
    /// How much of the click is left at `seconds` of the loop: 1 at the instant
    /// it landed, and 0 once it has settled and for every frame past it. The age
    /// is read through the loop, so a click that landed just before the wrap is
    /// still young on the frames just after it.
    pub fn left(&self, seconds: f32) -> f32 {
        let since = match self {
            Touch::Nudge { since, .. } | Touch::Ripple { since, .. } => *since,
        };
        let age = (seconds - since).rem_euclid(crate::ambient::LOOP);
        (1. - age / SETTLE).clamp(0., 1.)
    }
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

/// The creature of `glyphs` that holds `point`, in panel pixels: the nearest
/// one, so two creatures close together answer for the one the pointer is on.
fn nearest(glyphs: &[Glyph], point: (f32, f32)) -> Option<usize> {
    glyphs
        .iter()
        .enumerate()
        .filter(|(_, glyph)| glyph.holds(point))
        .min_by(|left, right| away(left.1.at, point).total_cmp(&away(right.1.at, point)))
        .map(|(index, _)| index)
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
/// `input` the playfield reports about the pointer.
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
    input: Input,
    retained: Option<(f32, f32)>,
) -> Garden {
    played_in(fleet, w, h, seconds, bands, input, retained, None)
}

/// [`played`] in the fixed `lane` gap a locked ambient lane gives, in panel
/// pixels from the panel's top edge, rather than in the roomiest run the rows
/// leave.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-18: a garden frame's six inputs; the retained gap and the locked lane are the seventh and eighth"
)]
pub fn played_in(
    fleet: &Fleet,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    input: Input,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
) -> Garden {
    let stage = stage::stage_span_retaining_in(SPAN, w, h, bands, false, retained, lane);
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
        part: Part::Floor,
    });
    if fleet.agents().is_empty() {
        // A garden with no creature in it is not a garden to animate: nothing
        // in it moves, so it says so rather than ticking a still floor.
        frame.stage.animate = false;
        return Garden {
            frame,
            glyphs: Rc::from(Vec::new()),
        };
    }
    if !stage.animate {
        return Garden {
            frame,
            glyphs: Rc::from(Vec::new()),
        };
    }
    let clip = frame.clip();
    let cast = cast(fleet, clip);
    let glyphs: Rc<[Glyph]> = cast
        .iter()
        .map(|(creature, place)| Glyph {
            endpoint: creature.endpoint.clone(),
            pane: creature.pane.clone(),
            at: *place,
        })
        .collect();
    // The creature under the pointer, if one is.
    let hovered = input.at.and_then(|point| nearest(&glyphs, point));
    // The click the frame is still settling and how much of it is left: one that
    // has settled draws the garden as it stands.
    let settling = input
        .touch
        .as_ref()
        .map(|touch| (touch, touch.left(seconds)))
        .filter(|(_, left)| *left > 0.);
    let t = stage::phase(seconds);
    for (index, (creature, place)) in cast.iter().enumerate() {
        pose(
            &stage,
            nudged(*place, settling, &creature.pane),
            creature,
            hash_of(&creature.pane, SPIN),
            t,
            hovered == Some(index),
            &mut frame.draws,
        );
    }
    // A click clear of every creature draws after them all, so its ring reads
    // over the garden rather than under it.
    if let Some((Touch::Ripple { place, .. }, left)) = settling {
        ripple(&stage, clip, *place, left, &mut frame.draws);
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
    frame_in(
        fleet,
        w,
        h,
        seconds,
        bands,
        Input::default(),
        retained,
        None,
    )
}

/// [`frame`] in the fixed `lane` gap a locked ambient lane gives, in panel
/// pixels from the panel's top edge.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-18: the frame's six inputs; the retained gap and the locked lane are the seventh and eighth"
)]
pub fn frame_in(
    fleet: &Fleet,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    input: Input,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
) -> Frame {
    played_in(fleet, w, h, seconds, bands, input, retained, lane).frame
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
/// is cut to: each host's creatures in turn, and no more of them than
/// [`MAX_CREATURES`] or the gap has cells for.
///
/// A spot is a cell of a lattice laid over the inner gap, a whole [`PITCH`]
/// clear of every other creature's, so no two bodies merge and no two holds
/// overlap however full the gap is. The cell a creature asks for is hashed from
/// the pane alone, so it is the agent's own: an agent keeps it while other
/// agents come and go, and the same fleet always lies out the same way. A
/// creature whose cell another one already holds takes the next free cell past
/// it, which only happens when two panes hash to the same cell.
fn cast(fleet: &Fleet, clip: Clip) -> Vec<(&Creature, (f32, f32))> {
    let inner = ((clip.w - EDGE * 2.).max(0.), (clip.h - EDGE * 2.).max(0.));
    // Whole cells only, so every spot is inside the room the frame is cut to.
    let across = ((inner.0 / PITCH).floor() as usize).max(1);
    let down = ((inner.1 / PITCH).floor() as usize).max(1);
    let cells = across * down;
    let mut taken = vec![false; cells];
    let mut cast = Vec::new();
    for creature in in_turns(fleet.agents())
        .into_iter()
        .take(MAX_CREATURES.min(cells))
    {
        let asked = cell_of(&creature.pane, across, down);
        // The next free cell past the one it asked for: a free cell is always
        // within the turn, because no more creatures than cells are taken.
        let mut cell = asked;
        for step in 1..=cells {
            if !taken[cell] {
                break;
            }
            cell = (asked + step) % cells;
        }
        taken[cell] = true;
        cast.push((creature, at_cell(clip, cell, across)));
    }
    cast
}

/// `agents`, each host's in turn rather than one host's all at once, so a fleet
/// past the cap shows every host's agents instead of the first host's filling
/// the gap. A host is a run of the fleet's own order, which is each host's
/// agents one host after another.
fn in_turns(agents: &[Creature]) -> Vec<&Creature> {
    let mut hosts: Vec<&[Creature]> = Vec::new();
    let mut start = 0;
    for index in 1..=agents.len() {
        let ends = index == agents.len() || agents[index].endpoint != agents[start].endpoint;
        if ends {
            hosts.push(&agents[start..index]);
            start = index;
        }
    }
    let longest = hosts.iter().map(|host| host.len()).max().unwrap_or(0);
    let mut out = Vec::with_capacity(agents.len());
    for turn in 0..longest {
        for host in &hosts {
            if let Some(agent) = host.get(turn) {
                out.push(agent);
            }
        }
    }
    out
}

/// The cell of an `across` by `down` lattice the pane's two hashes land in.
fn cell_of(pane: &str, across: usize, down: usize) -> usize {
    let column = (hash_of(pane, ACROSS) * across as f32) as usize;
    let row = (hash_of(pane, DOWN) * down as f32) as usize;
    row * across + column
}

/// The middle of `cell` of an `across`-wide lattice in `clip`, in panel pixels.
fn at_cell(clip: Clip, cell: usize, across: usize) -> (f32, f32) {
    let (column, row) = (cell % across, cell / across);
    (
        clip.x + EDGE + (column as f32 + 0.5) * PITCH,
        clip.y + EDGE + (row as f32 + 0.5) * PITCH,
    )
}

/// The ring a click leaves where it landed clear of every creature: it widens
/// as the click settles and fades out with it, drawn no further than the gap
/// around the place it landed.
fn ripple(stage: &Stage, clip: Clip, place: (f32, f32), left: f32, out: &mut Vec<Draw>) {
    let room = (place.0 - clip.x)
        .min(clip.x + clip.w - place.0)
        .min(place.1 - clip.y)
        .min(clip.y + clip.h - place.1)
        .max(0.);
    // It starts as wide as a creature's reach and widens as it settles.
    let radius = HIT + (RIPPLE - HIT) * (1. - left);
    ring(
        place,
        radius.min(room),
        shade(stage, 0.45 * left),
        Ink::Primary,
        out,
    );
}

/// The spot a creature is drawn on: its own, stepped up off it by a click that
/// nudged it and back down as the click settles. The step is no wider than the
/// slack a cell leaves a body, so a nudged creature never touches a neighbour
/// even in a gap with no spare room.
fn nudged(place: (f32, f32), settling: Option<(&Touch, f32)>, pane: &SharedString) -> (f32, f32) {
    match settling {
        Some((Touch::Nudge { pane: nudged, .. }, left)) if nudged == pane => {
            (place.0, place.1 - SCURRY * left)
        }
        _ => place,
    }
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
    // Every time term below is a whole number of turns of the loop, so the
    // creature is at the loop's start exactly where the wrap left it: a
    // half-turn term inverts there, which reads as a pop every twelve seconds.
    let light = match creature.status {
        AgentStatus::Working | AgentStatus::Blocked => 0.55,
        AgentStatus::Idle => 0.34 * (0.8 + 0.2 * turn.cos()),
        // A done creature fades through the loop rather than blinking out: it
        // is at its dimmest at the loop's start, which is the frame a
        // reduced-motion hold keeps, so finished work rests below resting work.
        AgentStatus::Done => 0.16 + 0.15 * (0.5 - 0.5 * (TAU * t).cos()),
        AgentStatus::Unknown => 0.3,
    };
    let ink = match creature.status {
        AgentStatus::Working => Ink::Working,
        AgentStatus::Blocked => Ink::Blocked,
        AgentStatus::Idle => Ink::Idle,
        AgentStatus::Done => Ink::Done,
        AgentStatus::Unknown => Ink::Unknown,
    };
    if hovered {
        ring(place, HOVER, shade(stage, 0.4), Ink::Primary, out);
    }
    match creature.status {
        AgentStatus::Working => {
            // Dust behind the scurry, on its way back to the spot it lives on.
            for (back, lift) in [(1.6, 0.9), (2.5, -0.7)] {
                let mote = (place.0 - scurry * back, place.1 + lift);
                quad(mote, DUST, shade(stage, 0.3), Ink::Working, out);
            }
        }
        AgentStatus::Idle => zee(body, shade(stage, 0.5), Ink::Idle, out),
        AgentStatus::Blocked => {
            ring(
                body,
                RING * (1. + 0.12 * turn.sin()),
                shade(stage, 0.25 + 0.12 * (0.5 + 0.5 * turn.sin())),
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
            1.2,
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
        part: Part::Figure,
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
        part: Part::Figure,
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
        part: Part::Figure,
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
