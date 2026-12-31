//! The fleet garden: one creature for each agent the daemon's snapshot lists,
//! living in the gap the sidebar's rows leave, drawn in the status inks the rows
//! draw their own marks in.
//!
//! The garden is the fleet as a place rather than as a list: a planted bed under
//! a breeze, where a working agent runs about its spot and kicks up dust, an idle
//! one dozes under a drifting z, a blocked one stands up and waves a paw over a
//! ring that swells, and a done one sits dim beside a sprout it has grown. What each creature says is the state the rows already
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
    draw::{self, Clip, Draw, G, Ink, Part},
    fleet::{Creature, Fleet},
    momentum::Air,
    stage::{self, Stage, TAU},
};
use gpui::SharedString;
use spaceport_client::protocol::AgentStatus;
use std::rc::Rc;

pub use playfield::Playfield;

mod bed;
mod moods;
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

/// How near the pointer has to be to a creature's spot to be on it, in panel
/// pixels: as wide as the creature drawn there, so a click lands on the creature
/// it looks like it landed on.
const HIT: f32 = 11.;

/// The side of one cell of the lattice the creatures are placed on, in panel
/// pixels: two holds, so no two creatures' holds overlap however full the gap
/// is and no pair of them merges into one blob.
const PITCH: f32 = HIT * 2.;

/// How far a click lifts a creature off its spot, in panel pixels: less than a
/// cell has to spare, so a nudged creature keeps clear of its neighbour.
const HOP: f32 = 4.;

/// The review control the garden is drawn at. It reads none: the fleet and the
/// pointer are what move it.
const CONTROL: f32 = 0.5;

/// How long a click takes to settle, in the loop's seconds: the frames after it
/// draw the nudge or the ripple at a share of its strength, and none of it is
/// drawn past this.
const SETTLE: f32 = 1.;

/// The radius the ring a click leaves in empty gap widens to before it has
/// settled, in panel pixels: wider than a creature's own reach, so a ripple is
/// not mistaken for one.
const RIPPLE: f32 = 20.;

/// The radius of a blocked creature's ring, and of the ring a hovered creature
/// carries.
const RING: f32 = 8.;
const HOVER: f32 = 11.;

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
    /// What a hand has done to the air, or `None` where none can: a preview, or a
    /// test that pins the garden as it grows.
    pub air: Option<Rc<Air>>,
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
    /// Its body and its head as the frame drew them. A creature stands taller than
    /// its spot and jumps, so its head can be over the spot of the one behind.
    drawn: Vec<bed::Oval>,
}

impl Glyph {
    /// Whether `point`, in panel pixels, is on this creature's spot.
    pub fn holds(&self, point: (f32, f32)) -> bool {
        near(self.at, point)
    }

    /// Whether `point`, in panel pixels, is on the creature itself.
    fn shows(&self, point: (f32, f32)) -> bool {
        self.drawn.iter().any(|oval| oval.holds(point))
    }

    /// How near the viewer it stands: a creature lower on the panel is drawn over
    /// the ones above it.
    fn front(&self) -> f32 {
        self.at.1
    }
}

/// Whether `point` is on the spot at `place`, in panel pixels.
fn near(place: (f32, f32), point: (f32, f32)) -> bool {
    away(place, point) <= HIT * HIT
}

/// The creature of `glyphs` that `point`, in panel pixels, picks: the one drawn
/// there, the front one where two overlap, and where none is drawn the one whose
/// spot it is.
fn picked(glyphs: &[Glyph], point: (f32, f32)) -> Option<usize> {
    let nearer =
        |left: &Glyph, right: &Glyph| away(right.at, point).total_cmp(&away(left.at, point));
    let drawn = glyphs
        .iter()
        .enumerate()
        .filter(|(_, glyph)| glyph.shows(point));
    let front = drawn.max_by(|(_, left), (_, right)| {
        let front = left.front().total_cmp(&right.front());
        front.then_with(|| nearer(left, right))
    });
    let spots = glyphs
        .iter()
        .enumerate()
        .filter(|(_, glyph)| glyph.holds(point));
    front
        .or_else(|| spots.max_by(|(_, left), (_, right)| nearer(left, right)))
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
    // The click the frame is still settling and how much of it is left: one that
    // has settled draws the garden as it stands.
    let settling = input
        .touch
        .as_ref()
        .map(|touch| (touch, touch.left(seconds)))
        .filter(|(_, left)| *left > 0.);
    let mut residents: Vec<bed::Resident> = cast
        .iter()
        .map(|(creature, place)| bed::Resident {
            creature,
            turn: fleet.turn_of(creature),
            at: nudged(*place, settling, &creature.pane),
            hovered: false,
        })
        .collect();
    let mut g = G::new(0, w, seconds, CONTROL, stage, &mut frame.draws);
    g.mood = fleet.mood();
    let glyphs: Rc<[Glyph]> = cast
        .iter()
        .zip(bed::outlines(clip, g.t, &residents, input.air.as_ref()))
        .map(|((creature, place), drawn)| Glyph {
            endpoint: creature.endpoint.clone(),
            pane: creature.pane.clone(),
            at: *place,
            drawn,
        })
        .collect();
    // The creature under the pointer, if one is.
    if let Some(index) = input.at.and_then(|point| picked(&glyphs, point)) {
        residents[index].hovered = true;
    }
    bed::plot(&mut g, clip, &residents, input.air.clone());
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
    let (across, down) = cells_of(clip);
    let cells = across * down;
    let mut taken = vec![false; cells];
    let mut cast = Vec::new();
    for creature in shown(fleet.agents(), MAX_CREATURES.min(cells)) {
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

/// The `most` agents a gap has room for, each host's in turn. A blocked agent is
/// never passed over for one that is not: it is the one that asks for something.
fn shown(agents: &[Creature], most: usize) -> Vec<&Creature> {
    let mut agents = in_turns(agents);
    if agents.len() > most {
        agents.sort_by_key(|agent| agent.status != AgentStatus::Blocked);
        agents.truncate(most);
    }
    agents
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

/// How many cells the lattice over `clip` has across and down: whole ones only,
/// so every spot is inside the room the frame is cut to.
fn cells_of(clip: Clip) -> (usize, usize) {
    let inner = ((clip.w - EDGE * 2.).max(0.), (clip.h - EDGE * 2.).max(0.));
    (
        ((inner.0 / PITCH).floor() as usize).max(1),
        ((inner.1 / PITCH).floor() as usize).max(1),
    )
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
            (place.0, place.1 - HOP * left)
        }
        _ => place,
    }
}

/// `light`, as a share of the ambient ceiling a scene may show, faded by how
/// strongly the stage draws: a cramped gap shows a fainter garden rather than a
/// crowded one.
fn shade(stage: &Stage, light: f32) -> f32 {
    crate::ambient::MAX_ALPHA * light.clamp(0., 1.) * stage.strength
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
