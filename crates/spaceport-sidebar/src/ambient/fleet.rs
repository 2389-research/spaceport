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
//! so a house with sixty-four agents costs no more than one with twenty-four.

use super::{
    Frame,
    census::Unit,
    draw::{Draw, G, Ink, Part},
    stage,
};
use gpui::{App, Bounds, DispatchPhase, MouseButton, MouseDownEvent, Pixels, SharedString, Window};
use spaceport_client::protocol::AgentStatus;
use std::{cell::Cell, rc::Rc};

mod weather;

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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fleet {
    agents: Vec<Creature>,
    surroundings: Surroundings,
}

/// What goes on around the agents, for a scene to react to. All of it is
/// optional: a fleet nothing is reported about draws as if none of this existed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Surroundings {
    /// How hard the busiest connected machine is working, from 0 to 1.
    pub load: f32,
    /// How each agent came to its state, in the fleet's own order. An agent past
    /// the end of the list has nothing reported.
    pub turns: Vec<Option<Turn>>,
}

/// An agent's latest change of state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    /// The state it left, or `None` when it was first seen in this one, which is
    /// no change to mark.
    pub from: Option<AgentStatus>,
    /// The seconds it has been in the state it is in.
    pub age: f32,
}

impl Turn {
    /// The seconds since the change while it is still news, and `None` after.
    pub fn news(self) -> Option<f32> {
        (self.from.is_some() && (0. ..NEWS).contains(&self.age)).then_some(self.age)
    }
}

/// How long a change of state is news, in seconds.
pub(super) const NEWS: f32 = 4.;

/// What a study's own figure may react to: nothing here names an agent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    /// [`Surroundings::load`], held between 0 and 1.
    pub load: f32,
    /// The changes of state that are still news.
    pub news: News,
}

/// The most agents of one state whose changes are marked at once. A whole fleet
/// can change in one snapshot, and each mark takes shapes from the frame.
pub(super) const HEARD: usize = 3;

/// The changes that are still news, kept apart by the state the agents came to so
/// that none hides another: the seconds since each, latest first.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct News([[Option<f32>; HEARD]; 5]);

impl News {
    /// Adds an agent that came to `status` `age` seconds ago.
    fn add(&mut self, status: AgentStatus, age: f32) {
        let mut age = Some(age);
        for kept in &mut self.0[status as usize] {
            if kept.is_none_or(|kept| age.is_some_and(|age| age < kept)) {
                core::mem::swap(kept, &mut age);
            }
        }
    }

    /// The seconds since each change to `status`, latest first.
    pub(super) fn of(self, status: AgentStatus) -> impl Iterator<Item = f32> {
        self.0[status as usize].into_iter().flatten()
    }
}

impl Fleet {
    pub fn new(agents: Vec<Creature>) -> Self {
        Self {
            agents,
            surroundings: Surroundings::default(),
        }
    }

    /// The same fleet with `surroundings` about it.
    pub fn among(self, surroundings: Surroundings) -> Self {
        Self {
            surroundings,
            ..self
        }
    }

    /// The load of [`Surroundings::load`].
    pub fn load(&self) -> f32 {
        self.surroundings.load
    }

    /// The same fleet under another load.
    pub fn under(mut self, load: f32) -> Self {
        self.surroundings.load = load;
        self
    }

    /// The same fleet with no change left to mark, for a scene that holds one
    /// frame: a moment caught half way would stay on screen.
    pub fn at_rest(mut self) -> Self {
        for turn in self.surroundings.turns.iter_mut().flatten() {
            turn.from = None;
        }
        self
    }

    /// Whether a held frame of `other` would still be right for this fleet. Ages
    /// always move on, so they alone ask for no new one.
    pub fn holds(&self, other: &Self) -> bool {
        self.agents == other.agents && self.load() == other.load()
    }

    /// How agent `index` came to its state, if that was reported.
    pub(super) fn turn(&self, index: usize) -> Option<Turn> {
        self.surroundings.turns.get(index).copied().flatten()
    }

    /// [`Fleet::turn`] for one of this fleet's own agents. Two hosts may name a
    /// pane alike, so the agent is told by where it stands in the fleet.
    pub(super) fn turn_of(&self, agent: &Creature) -> Option<Turn> {
        let index = self
            .agents
            .iter()
            .position(|other| std::ptr::eq(other, agent))?;
        self.turn(index)
    }

    /// What a study's figure may react to.
    pub(super) fn mood(&self) -> Mood {
        let mut news = News::default();
        for (index, agent) in self.agents.iter().enumerate() {
            if let Some(age) = self.turn(index).and_then(Turn::news) {
                news.add(agent.status, age);
            }
        }
        let load = self.surroundings.load;
        Mood {
            load: if load.is_finite() {
                load.clamp(0., 1.)
            } else {
                0.
            },
            news,
        }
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

/// How far the light of a state's slots is lifted for a fleet past the lattice,
/// at most: agents the lattice has no slot for brighten the slots their state
/// holds, so a fleet still heavier than its slots reads heavier.
const FOLD: f32 = 0.4;

/// The review control the weather is drawn at. It reads none: the fleet is what
/// moves it.
const CONTROL: f32 = 0.5;

/// The salt a slot's own share of the loop is hashed with, so no two slots
/// move in step.
const SPIN: i32 = 1;

/// How far from a press on the panel, in panel pixels, a node still flares: a
/// quarter of the sidebar's own width, so a press lights the weather around it
/// and nothing across the panel.
const RIPPLE_REACH: f32 = 56.;

/// How much of the ambient ceiling a node at the press itself gains at the
/// instant it lands: enough for a dozing or finished node to read brighter
/// without pushing a blocked one past the ceiling every draw is already under.
/// A state whose slots have saturated that ceiling (a fleet past the lattice
/// folds its extra agents into their light) has nothing left to lift, so those
/// nodes do not brighten.
const RIPPLE_FLARE: f32 = 0.35;

/// How long a press on the panel flares the fleet weather, in loop seconds:
/// the flare is at its strongest where the press landed and gone by this age,
/// so QA > Slow Animations stretches it with the rest of the loop.
const RIPPLE_SETTLE: f32 = 1.2;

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
        AgentStatus::Idle => 0.46,
        AgentStatus::Done => 0.3,
        AgentStatus::Unknown => 0.34,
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

/// Whether `style` is the fleet weather, the one scene that takes a press
/// anywhere on the panel as a ripple through its field.
pub fn draws(style: spaceport_settings::Ambient) -> bool {
    super::study::scene(style) == Some(super::study::Scene::Weather)
}

/// A press on the panel, as the fleet weather draws it: where it landed, in
/// panel pixels, and the loop's second it did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ripple {
    /// Where the press landed, in panel pixels.
    pub place: (f32, f32),
    /// The loop's second the press landed at.
    pub since: f32,
}

impl Ripple {
    /// How much of the ripple is left at `seconds` of the loop: 1 at the press,
    /// 0 once it has settled and for every frame past it. The age is read
    /// through the loop, so a press just before the wrap is still young just
    /// after it, and Slow Animations stretches it with the loop.
    pub fn left(&self, seconds: f32) -> f32 {
        let age = (seconds - self.since).rem_euclid(crate::ambient::LOOP);
        (1. - age / RIPPLE_SETTLE).clamp(0., 1.)
    }
}

/// The fleet weather's pointer: a press anywhere on the panel, in panel pixels,
/// and the loop's second it landed at — one ripple at a time, a later press
/// replacing it. Shared between the ambient layer's pointer watch and the
/// frame, the way the garden's playfield is for that scene.
///
/// The watch is the window's own, in the capture phase: it stops no event, makes
/// no hitbox and adds no accessibility node, so a row under the press keeps its
/// click exactly as it does with the style off.
#[derive(Clone)]
pub struct RippleField {
    ripple: Rc<Cell<Option<Ripple>>>,
    /// The loop's second the last painted frame drew at, which a press is
    /// stamped with: the listener takes no clock of its own.
    now: Rc<Cell<f32>>,
    /// The wall instant the press landed at. The loop's own second cannot tell
    /// a full loop from a pause — it wraps — so a painting gap about a loop
    /// long is read against this clock instead and a spent press stays spent.
    at: Rc<Cell<Option<std::time::Instant>>>,
}

impl RippleField {
    /// A field nothing has pressed yet.
    pub fn new() -> Self {
        Self {
            ripple: Rc::new(Cell::new(None)),
            now: Rc::new(Cell::new(0.)),
            at: Rc::new(Cell::new(None)),
        }
    }

    /// The ripple the frames after the press still draw, or `None` while nothing
    /// has landed: whether any of it is left at a given second is the frame's
    /// own question ([`Ripple::left`]).
    pub fn ripple(&self) -> Option<Ripple> {
        self.ripple.get()
    }

    /// Drops the ripple once it has settled at `seconds`. The frames after a
    /// press draw it and the frame past its decay finds none of it left, so
    /// dropping it here is what keeps the loop — which repeats every twelve
    /// seconds — from drawing the same press a second time.
    pub fn settle(&self, seconds: f32) {
        let spent = self
            .ripple
            .get()
            .is_some_and(|ripple| ripple.left(seconds) <= 0.);
        // A painting gap that lasts about a loop wraps the loop's second back
        // into the young half, so the press would be drawn once more; the wall
        // it landed at has long passed its decay and drops it instead.
        let stale = self.at.get().is_some_and(|at| at.elapsed() >= self.decay());
        if spent || stale {
            self.ripple.set(None);
            self.at.set(None);
        }
    }

    /// How much wall time one ripple's decay takes: [`RIPPLE_SETTLE`] of the
    /// loop, so QA > Slow Animations stretches it with the loop the flare is
    /// read against.
    fn decay(&self) -> std::time::Duration {
        let loop_wall = crate::ambient::animation().duration.as_secs_f32();
        std::time::Duration::from_secs_f32(loop_wall * RIPPLE_SETTLE / crate::ambient::LOOP)
    }

    /// Takes the pointer for one frame: `panel` is the box of the whole sidebar
    /// panel in window pixels, `seconds` the loop's second the frame is drawn
    /// at, which a press is stamped with, and `covered` says whether a surface
    /// over the panel — an open menu or gallery — owns the press, the same
    /// question the gap's own click check asks before it opens anything. A
    /// press outside `panel`, or one a surface owns, is not the weather's and
    /// records nothing.
    ///
    /// Nothing here stops an event or claims a hitbox: a click on a row is the
    /// row's, exactly as it is with the style off.
    pub fn watch(
        &self,
        panel: Bounds<Pixels>,
        seconds: f32,
        covered: Rc<dyn Fn(&mut App) -> bool>,
        window: &mut Window,
    ) {
        self.now.set(seconds);
        let held = self.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            if covered(cx) || !panel.contains(&event.position) {
                return;
            }
            let local = event.position - panel.origin;
            held.ripple.set(Some(Ripple {
                place: (f32::from(local.x), f32::from(local.y)),
                since: held.now.get(),
            }));
            held.at.set(Some(std::time::Instant::now()));
        });
    }
}

impl Default for RippleField {
    fn default() -> Self {
        Self::new()
    }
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
    frame_retaining_in(
        w,
        h,
        seconds,
        bands,
        fleet,
        retained,
        None,
        Mood::default(),
        None,
    )
}

/// The same frame in the fixed `lane` gap a locked ambient lane gives, in panel
/// pixels from the panel's top edge, rather than in the roomiest run the rows
/// leave, with `ripple` — a press on the panel still settling — flaring the
/// nodes near it; one already settled, or placed outside the panel, draws the
/// weather as it stands.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-30: the frame's five inputs, the retained gap, the locked lane, the mood and the press"
)]
pub fn frame_retaining_in(
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    fleet: FleetCounts,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
    mood: Mood,
    ripple: Option<Ripple>,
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
    let placed: Vec<(usize, Node)> = nodes
        .into_iter()
        .enumerate()
        .map(|(index, node)| ((index * STRIDE) % SLOTS, node))
        .collect();
    let unit = Unit::new(stage.scale_x, stage.scale_y, stage.span, stage.room);
    let mut g = G::new(0, w, seconds, CONTROL, stage, &mut frame.draws);
    g.mood = mood;
    let ripple = ripple.and_then(|ripple| {
        let left = ripple.left(seconds);
        let inside = (0. ..=w).contains(&ripple.place.0) && (0. ..=h).contains(&ripple.place.1);
        (left > 0. && inside).then_some((ripple, left))
    });
    weather::plot(&mut g, unit, &placed, ripple);
    frame
}

#[cfg(test)]
mod tests;
