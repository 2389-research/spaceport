//! What a fleet scene reads of the fleet: the census, which counts the agents
//! by the state the rows announce, and the two readings the handoff's scenes
//! take from it — how hard the fleet is working, and how large a figure is
//! drawn in a gap shallower than the span it was composed for.
//!
//! A mark stands for a counted agent and never for a particular one: nothing
//! here reads a name, a title, a pane or terminal text, so a fleet whose agents
//! were renamed draws the same frame. The census is invariant under record
//! permutation for the same reason, and an empty fleet counts nothing at all.
//!
//! Nothing here reads the clock or the window: a scene passes the loop's angle
//! in, and the same arguments always give the same numbers.

use super::{draw::Ink, fleet::Fleet, stage::ramp};
use spaceport_client::protocol::AgentStatus;

/// The statuses a census lays its marks in, and counts in the same order: the
/// handoff's priority, blocked first. Every status the daemon reports has a
/// place here, so no agent goes uncounted.
const PRIORITY: [AgentStatus; 5] = [
    AgentStatus::Blocked,
    AgentStatus::Working,
    AgentStatus::Idle,
    AgentStatus::Done,
    AgentStatus::Unknown,
];

/// The most marks a census lists: the handoff's counted occupancy, 0 to forty.
/// Above it the marks saturate in priority order while the activity fraction
/// still reads the whole fleet, so a room this full does not read as busier
/// than it is.
pub(crate) const SLOTS: usize = 40;

/// The working count that makes a fleet fully busy however many agents it
/// lists: a dozen busy agents is the handoff's own peak.
const BUSY: f32 = 12.;

/// The share of a load read from the fleet's own working ratio, and the share
/// read from its working count against [`BUSY`]. The ratio alone draws ten busy
/// agents in a fleet of ten as bright as a thousand busy ones in a fleet of a
/// thousand, and the count alone cannot tell a busy room from a full one.
const SHARE: f32 = 0.74;
const COUNT: f32 = 0.26;

/// The glow a fleet with nothing working draws its structure at, and what a
/// fully busy one adds: a still panel is dim rather than blank, and a busy one
/// comes up to the opacity its marks were drawn with.
const DIM: f32 = 0.54;
const LIFT: f32 = 0.46;

/// The opacities between which structural ink stops taking the glow: under the
/// first a faint mark's opacity is the glow's, and above the second it keeps
/// the weight it was drawn with.
const FAINT: (f32, f32) = (0.43, 0.53);

/// The most a polygon is drawn at before the painter's gain: 0.2212 × 1.13
/// stays under the 0.25 a broad wash may show, which is what keeps the rows
/// over it readable.
const POLYGON: f32 = 0.2212;

/// The share a sway keeps at no load: a still fleet's figure drifts on the slow
/// harmonic, and a busy one swings on the fast one.
const SWAY: f32 = 0.22;

/// Room at or under which a shallow gap's reclaim has its whole say. No span
/// the handoff's tables compose is this short, so the figure is drawn at its
/// full reclaim there and fades back to the room's own scale as the gap grows.
const SHALLOW: f32 = 110.;

/// The composed span the reclaim is level at: a study composed for this height
/// is drawn at the room's own scale in a shallow gap, and a taller one a little
/// larger, because a study's figure is drawn smaller than the span it is
/// composed for and a shallow gap has that margin to spend. A span between
/// [`SHALLOW`] and this shrinks in a shallow gap (its reclaim is `span/LEVEL <
/// 1`) — the figure never overdraws the room, but a family composed that short
/// is outside what this constant describes.
const LEVEL: f32 = 210.;

/// The fleet counted by status: how many agents stand in each state, the
/// ordered marks a scene lays out for them, and the whole fleet behind both so
/// the activity fraction is the fleet's rather than the marks'.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Census {
    /// The count of each status, in [`PRIORITY`]'s order.
    counts: [usize; PRIORITY.len()],
    /// One mark per counted agent, blocked first, cut at [`SLOTS`].
    slots: Vec<AgentStatus>,
    /// Every agent the fleet lists, however many marks show.
    total: usize,
}

/// `fleet` counted by status: one count per state, and the marks a scene lays
/// out, blocked first and cut at [`SLOTS`].
pub(crate) fn census(fleet: &Fleet) -> Census {
    let mut counts = [0; PRIORITY.len()];
    for agent in fleet.agents() {
        // Every status has a place in the table, so an agent the table missed
        // would be counted nowhere rather than counted twice.
        if let Some(place) = PRIORITY.iter().position(|&status| status == agent.status) {
            counts[place] += 1;
        }
    }
    let total = fleet.agents().len();
    let mut slots = Vec::with_capacity(total.min(SLOTS));
    for (place, &status) in PRIORITY.iter().enumerate() {
        let room = SLOTS.saturating_sub(slots.len()).min(counts[place]);
        slots.resize(slots.len() + room, status);
    }
    Census {
        counts,
        slots,
        total,
    }
}

impl Census {
    /// How many agents the fleet reports in `status`.
    pub(crate) fn count(&self, status: AgentStatus) -> usize {
        PRIORITY
            .iter()
            .position(|&counted| counted == status)
            .map_or(0, |place| self.counts[place])
    }

    /// The marks a scene lays out: one per counted agent, blocked first, and
    /// [`SLOTS`] at most.
    pub(crate) fn slots(&self) -> &[AgentStatus] {
        &self.slots
    }

    /// Every agent the fleet lists, however many of them the marks show: the
    /// denominator a scene's own reveal reads a share of the fleet against.
    pub(crate) fn total(&self) -> usize {
        self.total
    }

    /// The share of the whole fleet that is working, in 0..1: how large the
    /// fleet is weighs its busy agents here, whatever its marks show.
    pub(crate) fn activity(&self) -> f32 {
        match self.total {
            0 => 0.,
            total => self.count(AgentStatus::Working) as f32 / total as f32,
        }
    }

    /// How hard the fleet is working, in 0..1: mostly the share of it that is
    /// working, and the rest its working count against [`BUSY`].
    pub(crate) fn load(&self) -> f32 {
        let working = self.count(AgentStatus::Working) as f32;
        SHARE * self.activity() + COUNT * (working / BUSY).min(1.)
    }

    /// The glow the fleet's load gives the panel's structure, in 0..1: a still
    /// fleet's [`DIM`], and a fully busy one's all of it.
    pub(crate) fn glow(&self) -> f32 {
        DIM + LIFT * self.load().sqrt()
    }

    /// The sway a figure's phases crossfade by at the loop's angle `q`: a slow
    /// harmonic turned by `bias`, which crossfades into one that runs `turns`
    /// times as fast as the fleet takes up the work. `turns` is a whole number
    /// of turns in the loop, as every time term in a scene is, so the sway
    /// closes with it.
    #[allow(
        dead_code,
        reason = "2026-12-28: Far Reach's bench test holds its own sway to this one"
    )]
    pub(crate) fn sway(&self, q: f32, bias: f32, turns: u32) -> f32 {
        let load = self.load();
        SWAY * (1. - load) * (q + bias).sin() + load * (turns as f32 * q + bias).sin()
    }

    /// The opacity `a` is drawn at in `ink`: the glow lifts a faint structural
    /// mark as the fleet takes up work, and leaves a bright one at the opacity
    /// it was drawn with. A status mark is exempt: it says what a row's dot
    /// says, so how busy the fleet is does not dim it.
    pub(crate) fn opacity(&self, a: f32, ink: Ink) -> f32 {
        let glow = self.glow();
        match ink {
            Ink::Primary | Ink::Muted => a * (glow + (1. - glow) * ramp(FAINT.0, FAINT.1, a)),
            _ => a,
        }
    }

    /// [`Census::opacity`] for a fill, held under [`POLYGON`] first: a filled
    /// area is broad, and the rows over it have to keep their contrast. The cap
    /// comes before the glow, as it does in the handoff, which holds a polygon
    /// under its ceiling before the gain and leaves that ceiling to do the
    /// keeping rather than the fleet's own brightness.
    pub(crate) fn fill(&self, a: f32, ink: Ink) -> f32 {
        self.opacity(a.min(POLYGON), ink)
    }
}

/// The local unit space a fleet scene lays its figure out in: how many panel
/// pixels one local unit is worth, and the factors that carry a study's own
/// local coordinates and stroke widths into it before [`G::place`] lays them
/// out.
///
/// A stage scales across with the panel's width and down with the room, so a
/// gap shorter than the span a study is composed for would stretch its figure
/// across. The unit space draws both axes at one scale instead: the room's own
/// scale in a roomy gap, and a little more in a shallow one, where the margins
/// round a figure composed for a taller span are spent on the figure itself. A
/// stroke keeps that scale too, so it thickens with the figure rather than out
/// of proportion to it, and the painter's own hairline floors it afterwards.
///
/// [`G::place`]: super::draw::G
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Unit {
    /// Panel pixels per local unit, both axes alike.
    pub(crate) u: f32,
    /// What a local x is pre-multiplied by to keep [`Unit::u`].
    across: f32,
    /// What a local y, and a positive width, are pre-multiplied by.
    down: f32,
}

impl Unit {
    /// The unit space of a figure composed for `span` local pixels, laid out
    /// where the stage scales `scale_x` across and `scale_y` down and the gap is
    /// `room` tall: the room's own scale in a roomy gap, and as much of the
    /// reclaim as a shallow one earns it, never past the panel's width scale.
    ///
    /// A `span` at or under `SHALLOW` divides the reclaim's ramp by zero and
    /// every current handoff composes wider than that; a family composed at or
    /// under 110 local pixels needs its own scale, not this one.
    pub(crate) fn new(scale_x: f32, scale_y: f32, span: f32, room: f32) -> Self {
        debug_assert!(
            span > SHALLOW,
            "the reclaim's ramp divides by zero at span <= {SHALLOW}"
        );
        let reclaim = 1. + (span / LEVEL - 1.) * (1. - ramp(SHALLOW, span, room));
        let u = scale_x.min(scale_y * reclaim);
        Self {
            u,
            across: u / scale_x,
            down: u / scale_y,
        }
    }

    /// A local `x` carried into the unit space.
    pub(crate) fn x(self, x: f32) -> f32 {
        x * self.across
    }

    /// A local `y` carried into the unit space.
    pub(crate) fn y(self, y: f32) -> f32 {
        y * self.down
    }

    /// A positive `width`, in local pixels, carried into the unit space.
    pub(crate) fn width(self, width: f32) -> f32 {
        width * self.down
    }
}

#[cfg(test)]
mod tests;
