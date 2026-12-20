//! What the ambient scenes may read about the fleet — one entry per agent the
//! daemon's snapshot lists, its status, and the row it stands for — and the
//! fleet weather, the scene drawn from the fleet counted by state.
//!
//! Status comes from the daemon's snapshot, never from guessing at terminal
//! output, and nothing else about an agent reaches a scene: no name, no title,
//! no workspace label, no terminal text. A scene draws from this and from
//! nothing before it, so a fleet whose agents were renamed draws the same frame
//! as the fleet before the rename.
//!
//! The fleet is every connected host's, whatever the sidebar's own filters
//! show: the search box hides rows, not the state of the rooms behind them, and
//! a host with no live connection keeps the snapshot it last reported, whose
//! agents ask nothing of the scene until it answers again.
//!
//! The weather reads the fleet as [`FleetCounts`]: one node for each agent the
//! lattice has a slot for, on a fixed slot lattice, in the state the agent's
//! row announces. A node stands for a counted agent of its state and never for a
//! particular pane, and the draw count is the lattice's rather than the fleet's,
//! so a house with sixty-four agents costs the same handful of shapes as a house
//! with seven.

use super::{
    Frame,
    draw::{self, Clip, Draw, Ink, Part},
    stage::{self, Stage, TAU},
};
use gpui::SharedString;
use spaceport_client::protocol::AgentStatus;

/// One agent as a scene may read it: the state the rows announce, and the row a
/// creature of the fleet garden stands for. Two fields and a status, so no
/// scene can draw anything a person did not already see in the rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Creature {
    /// The host the agent works on, as the window names it.
    pub endpoint: SharedString,
    /// The pane the agent's row opens.
    pub pane: SharedString,
    /// The daemon's state for the agent.
    pub status: AgentStatus,
}

/// The agents a scene draws from, in the order the daemon reports them: each
/// connected host's, one host after another, each in its own daemon's order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fleet {
    agents: Vec<Creature>,
}

impl Fleet {
    pub fn new(agents: Vec<Creature>) -> Self {
        Self { agents }
    }

    /// Every agent the fleet lists, in the order the scenes draw them.
    pub fn agents(&self) -> &[Creature] {
        &self.agents
    }

    /// How many agents the daemon reports blocked, over every connected host.
    pub fn blocked(&self) -> u32 {
        self.agents
            .iter()
            .filter(|agent| agent.status == AgentStatus::Blocked)
            .count() as u32
    }

    /// `self` counted by the state each agent's row announces: what the fleet
    /// weather draws from, and nothing about any one agent of it.
    pub fn counts(&self) -> FleetCounts {
        FleetCounts::of(self)
    }
}

/// The fleet counted by the state each agent's row announces: how many agents
/// stand in each state, and nothing about any one of them. It is the fleet
/// weather's one input, built by the caller from the daemon's snapshot so the
/// scene reads counts and never an agent's name, title or terminal text.
///
/// Every status the daemon reports has a count here, so no agent goes
/// uncounted, including one whose state the daemon has not named.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FleetCounts {
    /// How many agents the daemon reports blocked.
    pub blocked: u32,
    /// How many agents it reports finished.
    pub done: u32,
    /// How many agents it reports idle.
    pub idle: u32,
    /// How many agents it reports in a state it has not named.
    pub unknown: u32,
    /// How many agents it reports working.
    pub working: u32,
}

impl FleetCounts {
    /// `fleet` counted by the state each agent's row announces.
    pub fn of(fleet: &Fleet) -> Self {
        let mut counts = Self::default();
        for agent in fleet.agents() {
            match agent.status {
                AgentStatus::Blocked => counts.blocked += 1,
                AgentStatus::Done => counts.done += 1,
                AgentStatus::Idle => counts.idle += 1,
                AgentStatus::Unknown => counts.unknown += 1,
                AgentStatus::Working => counts.working += 1,
            }
        }
        counts
    }

    /// How many agents the fleet lists in `status`.
    pub fn count(self, status: AgentStatus) -> u32 {
        match status {
            AgentStatus::Blocked => self.blocked,
            AgentStatus::Done => self.done,
            AgentStatus::Idle => self.idle,
            AgentStatus::Unknown => self.unknown,
            AgentStatus::Working => self.working,
        }
    }

    /// Every agent the fleet lists, over every state.
    pub fn total(self) -> u32 {
        self.blocked + self.done + self.idle + self.unknown + self.working
    }
}

/// The slots the weather's lattice holds: six columns of four, so a fleet of
/// any size draws at most this many nodes, whatever the house is running. A
/// fleet larger than the lattice fills every slot in [`ORDER`] and folds the
/// agents left out into the light of the slots their state holds.
pub const SLOTS: usize = 24;

/// The columns the lattice is laid out in; the rows follow from [`SLOTS`].
const COLUMNS: usize = 6;
const ROWS: usize = SLOTS / COLUMNS;

/// The stride the lattice fills by: coprime with [`SLOTS`], so the first `n`
/// slots of the order spread over the whole gap whatever `n` is — a fleet of
/// four opens across every row rather than stacking at the top of the gap.
const STRIDE: usize = 7;

/// The height the weather is composed for, in panel pixels: the room its stage
/// draws at full strength, and what the stage scales against.
const SPAN: f32 = 120.;

/// How far clear of the gap's own edges a node's slot is placed, in panel
/// pixels: the furthest a stream or a ring reaches, so no node, stream or ring
/// touches a row or the panel's edge.
const EDGE: f32 = 12.;

/// The side of a node's core, in panel pixels.
const CORE: f32 = 4.;

/// A blocked node's ring: the radius in panel pixels at the trough and the peak
/// of its beat, the width it is stroked at, the steps its circle is sampled in,
/// and the beats it takes in one turn of the loop.
const RING: (f32, f32) = (5.2, 8.);
const RING_WIDTH: f32 = 1.3;
const RING_STEPS: usize = 14;
const BEATS: f32 = 2.;

/// A working node's stream: the height it rises above its slot in panel pixels,
/// the motes it carries, the side of a mote, and the rises it makes in one turn
/// of the loop.
const RISE: f32 = 10.;
const MOTES: usize = 2;
const MOTE: f32 = 1.7;
const RISES: f32 = 2.;

/// How far an idle node drifts from its slot, in panel pixels, and the share of
/// that its drift takes down the gap: a slow circle once a loop.
const DRIFT: f32 = 2.;
const DRIFT_DOWN: f32 = 0.7;

/// How far the light of a state's slots is lifted for a fleet past the lattice,
/// at most: agents the lattice has no slot for brighten the slots their state
/// holds, so a fleet still heavier than its slots reads heavier.
const FOLD: f32 = 0.4;

/// The salt a slot's own share of the loop is hashed with, so no two slots
/// move in step.
const SPIN: i32 = 1;

/// The states the lattice fills in, in the census's own priority order: blocked
/// first, so a blocked agent always has a slot however large the fleet is, and
/// the state the daemon has not named last.
const ORDER: [AgentStatus; 5] = [
    AgentStatus::Blocked,
    AgentStatus::Working,
    AgentStatus::Idle,
    AgentStatus::Done,
    AgentStatus::Unknown,
];

/// The light a node of `status` rests at, as a share of the ambient ceiling,
/// before a fleet past the lattice lifts it: a blocked node's core is the
/// brightest, a working one next, a dozing one dim and a finished one dimmer
/// still — below a dozing node at every instant of the loop.
fn resting(status: AgentStatus) -> f32 {
    match status {
        AgentStatus::Blocked => 0.62,
        AgentStatus::Working => 0.60,
        AgentStatus::Idle => 0.34,
        AgentStatus::Done => 0.18,
        AgentStatus::Unknown => 0.28,
    }
}

/// One occupied slot of a frame's lattice: the state the slot holds and the
/// light it is drawn at, with the agents its state counts past the lattice
/// folded into that light.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Node {
    status: AgentStatus,
    /// The share of the ambient ceiling the node rests at.
    light: f32,
}

/// The nodes `fleet` fills the lattice with, in slot-fill order: blocked first
/// and the rest in [`ORDER`], one node for each agent the lattice has a slot
/// for, and the agents past [`SLOTS`] folded into the light of the slots their
/// state holds.
fn lattice(fleet: FleetCounts) -> Vec<Node> {
    let mut nodes: Vec<Node> = Vec::with_capacity(SLOTS);
    for status in ORDER {
        let count = fleet.count(status) as usize;
        let held = count.min(SLOTS - nodes.len());
        if held == 0 {
            continue;
        }
        // Agents the lattice had no slot for, as a share of the slots their
        // state holds: a state past the lattice draws its slots brighter.
        let pressure = (count - held) as f32 / held as f32;
        let light = (resting(status) + FOLD * pressure.min(1.)).min(1.);
        nodes.resize(nodes.len() + held, Node { status, light });
    }
    nodes
}

/// The middle of lattice `cell` in the gap the `frame` is cut to, in panel
/// pixels: the cell inset by [`EDGE`] and spread over the room the rows leave,
/// held inside the gap whatever the panel's size.
fn slot_at(clip: Clip, cell: usize) -> (f32, f32) {
    let (column, row) = (cell % COLUMNS, cell / COLUMNS);
    let inset_x = EDGE.min(clip.w / 2.);
    let inset_y = EDGE.min(clip.h / 2.);
    let cell_w = (clip.w - inset_x * 2.).max(0.) / COLUMNS as f32;
    let cell_h = (clip.h - inset_y * 2.).max(0.) / ROWS as f32;
    (
        clip.x + inset_x + (column as f32 + 0.5) * cell_w,
        clip.y + inset_y + (row as f32 + 0.5) * cell_h,
    )
}

/// The frame the fleet weather makes in a `w` by `h` panel, `seconds` into the
/// loop, for the sidebar's occupied `bands` and the `fleet` counted by the
/// state each agent's row announces.
///
/// A panel with no area keeps nothing but its stage, and a panel with no room
/// for a figure, or a fleet with no agent in it, keeps the floor alone: a
/// weather over an empty house washes the panel and draws no node to cut a gap
/// around. Nothing here reads the clock, the window or the theme: the same
/// arguments always give the same frame, and the loop closes at its end.
pub fn frame(w: f32, h: f32, seconds: f32, bands: &[(f32, f32)], fleet: FleetCounts) -> Frame {
    frame_retaining(w, h, seconds, bands, fleet, None)
}

/// The same frame, keeping `retained` — the gap the ambient layer last drew a
/// figure in, in panel pixels — while it is still in contention with the
/// roomiest run the rows leave.
pub fn frame_retaining(
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    fleet: FleetCounts,
    retained: Option<(f32, f32)>,
) -> Frame {
    frame_retaining_in(w, h, seconds, bands, fleet, retained, None)
}

/// The same frame in the fixed `lane` gap a locked ambient lane gives, in panel
/// pixels from the panel's top edge, rather than in the roomiest run the rows
/// leave.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-20: the frame's five inputs; the retained gap and the locked lane are the sixth and seventh"
)]
pub fn frame_retaining_in(
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    fleet: FleetCounts,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
) -> Frame {
    let stage = stage::stage_span_retaining_in(SPAN, w, h, bands, false, retained, lane);
    let mut frame = Frame {
        stage,
        draws: Vec::new(),
    };
    if w <= 0. || h <= 0. {
        return frame;
    }
    // The floor comes first, as it does for every scene: the panel is lit
    // before anything is drawn over it.
    frame.draws.push(Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: crate::ambient::FLOOR,
        part: Part::Floor,
    });
    if !stage.animate {
        return frame;
    }
    let nodes = lattice(fleet);
    if nodes.is_empty() {
        // A weather with no node in it is not a field to animate: nothing in it
        // moves, so the frame says so rather than ticking a still floor.
        frame.stage.animate = false;
        return frame;
    }
    let clip = frame.clip();
    let t = stage::phase(seconds);
    for (index, node) in nodes.iter().enumerate() {
        let cell = (index * STRIDE) % SLOTS;
        let at = slot_at(clip, cell);
        let spin = stage::hash(cell as i32, SPIN);
        pose(&stage, at, node, spin, t, &mut frame.draws);
    }
    frame
}

/// One node at `at`, in panel pixels: the core every state draws, and the marks
/// its own state adds — a working node's stream, a blocked node's beating ring,
/// an idle node's drift and a done node's fade. `spin` is the slot's own share
/// of the loop, so no two slots move in step, and `t` is how far through the
/// loop the frame is. Every time term below is a whole number of turns of the
/// loop, so the frame closes at its end with no seam.
fn pose(stage: &Stage, at: (f32, f32), node: &Node, spin: f32, t: f32, out: &mut Vec<Draw>) {
    let light = node.light;
    match node.status {
        AgentStatus::Working => stream(stage, at, light, spin, t, out),
        AgentStatus::Blocked => pulse(stage, at, light, spin, t, out),
        AgentStatus::Idle => {
            let q = TAU * (t + spin);
            // A dozing node drifts a couple of pixels on a slow circle and
            // breathes dimmer and brighter as it goes.
            let drifted = (at.0 + DRIFT * q.sin(), at.1 + DRIFT * DRIFT_DOWN * q.cos());
            quad(
                stage,
                drifted,
                CORE,
                light * (0.82 + 0.18 * q.cos()),
                Ink::Idle,
                out,
            );
        }
        AgentStatus::Done => {
            // A finished node fades through the loop rather than blinking out:
            // it rests at its dimmest below a dozing node, and comes no
            // brighter than its own light.
            let fade = 0.5 - 0.5 * (TAU * (t + spin)).cos();
            quad(stage, at, CORE, light * (0.6 + 0.4 * fade), Ink::Done, out);
        }
        AgentStatus::Unknown => quad(stage, at, CORE, light, Ink::Unknown, out),
    }
}

/// A working node's stream: a faint plume rising above the slot and the motes
/// it carries, drawn behind the node's core.
fn stream(stage: &Stage, at: (f32, f32), light: f32, spin: f32, t: f32, out: &mut Vec<Draw>) {
    let top = (at.0, at.1 - RISE);
    line(stage, &[at, top], 1.1, light * 0.3, Ink::Working, out);
    for mote in 0..MOTES {
        let rise = stage::fract(RISES * t + spin + mote as f32 / MOTES as f32);
        let carried = (at.0, at.1 - RISE * rise);
        quad(stage, carried, MOTE, light * (1. - rise), Ink::Working, out);
    }
    quad(stage, at, CORE, light, Ink::Working, out);
}

/// A blocked node's pulse: a ring about the slot that swells and brightens on
/// its beat, drawn behind the node's core. The core stays at the node's own
/// light, so a blocked node is never left as a quiet ring alone.
fn pulse(stage: &Stage, at: (f32, f32), light: f32, spin: f32, t: f32, out: &mut Vec<Draw>) {
    let wave = 0.5 + 0.5 * (TAU * (BEATS * t + spin)).cos();
    let radius = RING.0 + (RING.1 - RING.0) * wave;
    ring(
        stage,
        at,
        radius,
        light * (0.35 + 0.55 * wave),
        Ink::Blocked,
        out,
    );
    quad(stage, at, CORE, light, Ink::Blocked, out);
}

/// A square `side` pixels across centred on `at`, in `ink`, faded by how
/// strongly the stage draws.
fn quad(stage: &Stage, at: (f32, f32), side: f32, light: f32, ink: Ink, out: &mut Vec<Draw>) {
    let alpha = shade(stage, light);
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

/// A line through `points`, `width` pixels wide, in `ink`, faded by how
/// strongly the stage draws.
fn line(
    stage: &Stage,
    points: &[(f32, f32)],
    width: f32,
    light: f32,
    ink: Ink,
    out: &mut Vec<Draw>,
) {
    let alpha = shade(stage, light);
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

/// The ring a blocked node pulses: the outline `radius` pixels about `at`, in
/// `ink`, faded by how strongly the stage draws.
fn ring(stage: &Stage, at: (f32, f32), radius: f32, light: f32, ink: Ink, out: &mut Vec<Draw>) {
    let alpha = shade(stage, light);
    if alpha <= 0.001 || radius <= 0. {
        return;
    }
    out.push(Draw::Path {
        points: draw::arc_points(at.0, at.1, radius, 0., TAU, RING_STEPS, 1.),
        width: RING_WIDTH,
        ink,
        alpha,
        part: Part::Figure,
    });
}

/// `light`, as a share of the ambient ceiling a scene may show, faded by how
/// strongly the stage draws: a cramped gap shows a fainter field rather than a
/// crowded one.
fn shade(stage: &Stage, light: f32) -> f32 {
    crate::ambient::MAX_ALPHA * light.clamp(0., 1.) * stage.strength
}

#[cfg(test)]
mod tests;
