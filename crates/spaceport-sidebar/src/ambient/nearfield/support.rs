//! What every Nearfield study shares beyond the bench: the reveal envelope the
//! handoff calls `story`, the staggered one it calls `relay`, the bays a roomy
//! gap earns a study that opens more than one module, and the scale a lengthwise
//! machine lays its marks out along.
//!
//! The reveal is the family's one fanfare. A working count or a done count over
//! the fleet opens it once per loop for as long as the population qualifies, and
//! a fully idle, unknown or blocked fleet never opens it at all: the machinery is
//! there to draw, and nothing claims that a job just finished. The simulation is
//! decorative and cannot infer a completion from a snapshot, so it does not try.

// `story` and `register` are Ward's; `relay`, `bays` and `modules` are the
// handoff's helpers for the paired banks and multi-module layouts of Sounder,
// Cantor, Flashover and Transfer, which slice 3 draws.
#![allow(
    dead_code,
    reason = "2026-12-18: the family's shared helpers land once, for the studies that draw them from slice 2 on"
)]

use super::{
    REVEALS,
    bench::{Bench, Slice, Stock, clamp, count, ramp, ticks},
};
use crate::ambient::draw::G;
use spaceport_client::protocol::AgentStatus;

/// How long the action itself runs, in loop seconds: the reveal opens, holds and
/// closes inside it.
const ACTION: f64 = 4.;

/// The part of the action the reveal takes to open, and the part it takes to
/// close: the hold between them is level, and both ends leave at zero velocity.
const OPEN: (f64, f64) = (0., 0.4);
const HOLD: (f64, f64) = (0.6, 1.);

/// How far into a working population the reveal fades in: a fleet with a single
/// job in hand has agency, not a fanfare.
const LIFT: (f64, f64) = (0., 0.15);

/// The most a relay offsets a bay's reveal by, in loop seconds: the middle bay
/// leads, and the far ends are still opening or settling.
const RELAY: f64 = 0.315;

/// The stock width a module of the family's bays is drawn for, in local units.
const MODULE: f64 = 207.;

/// The reveal envelope of one frame: how far through its action the loop stands,
/// how open the fanfare is, and how much of the panel's detail the study draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Story {
    /// How far through the action the loop stands, in 0..1.
    pub(super) u: f64,
    /// How open the reveal is, in 0..1: nothing for a fleet with nothing working
    /// or finished, and the whole of it for a fully busy one.
    pub(super) e: f64,
    /// How much of the study's fine detail shows, in 0..1.
    pub(super) luxe: f64,
}

/// The reveal envelope of the frame `g` draws in the bench's gap: `core.js`'s
/// `story()`, which is the whole of the family's fanfare.
pub(super) fn story(g: &G, bench: Bench) -> Story {
    let seconds = f64::from(g.t) * 12.;
    let at = f64::from(REVEALS.get(g.i).copied().unwrap_or(REVEALS[0]));
    let u = clamp(0.5 + (seconds - at) / ACTION);
    let open = ramp(OPEN.0, OPEN.1, u) * (1. - ramp(HOLD.0, HOLD.1, u));
    // Only workers and completed jobs feed the accent, and the whole fleet is the
    // denominator: a large fleet of blocked agents has the machinery without a
    // false fanfare.
    let live = clamp(2. * bench.load() + 1.6 * finished(bench) / population(bench));
    Story {
        u,
        e: open * (0.76 + 0.24 * live) * ramp(LIFT.0, LIFT.1, live),
        luxe: 0.36 + 0.64 * bench.fine(),
    }
}

/// How far open the reveal is in the `j`th of `n` bays: the same envelope held
/// back or brought forward a little, so a bank of bays opens in sequence and
/// still closes at the loop's own boundary.
pub(super) fn relay(story: Story, j: usize, n: usize) -> f64 {
    let delay = if n > 1 {
        (j as f64 / (n - 1) as f64 - 0.5) * RELAY
    } else {
        0.
    };
    let t = story.u - delay;
    story.e * ramp(0.09, 0.45, t) * (1. - ramp(0.55, 0.91, t))
}

/// One module a study's gap is filled with: where it sits in the bench, how much
/// room it is given, and the marks it carries.
pub(super) struct Bay<'a> {
    /// The module's place in the run, from the first.
    pub(super) i: usize,
    /// How many modules the run holds.
    pub(super) n: usize,
    /// How much of the gap's major axis the module is given.
    pub(super) step: f64,
    /// Whether the run goes down the panel rather than across it.
    pub(super) v: bool,
    /// The module's origin across the bench.
    pub(super) x: f64,
    /// The module's origin down the bench.
    pub(super) y: f64,
    /// The marks the module's own agents are drawn as.
    pub(super) c: Slice<'a>,
}

impl Bay<'_> {
    /// The module's own bench: the gap's, carried to the module's origin at the
    /// scale its own room gives it. A bay narrower than [`MODULE`] draws its
    /// figure smaller rather than letting it spill into its neighbours.
    pub(super) fn bench<'b>(&self, gap: Bench<'b>) -> Bench<'b> {
        gap.inset((self.x, self.y), (self.step - 2.).min(MODULE) / MODULE)
    }
}

/// The bays a study with `pitch`-tall modules fits along the gap's major axis, up
/// to `max`: a taller room or a wider panel buys another module at a whole
/// threshold, so extra space changes the figure's topology in steps rather than
/// stretching it.
pub(super) fn bays(bench: Bench<'_>, pitch: f64, max: usize) -> Vec<Bay<'_>> {
    let vertical = bench.down() >= bench.across();
    let along = if vertical {
        bench.down()
    } else {
        bench.across()
    };
    let n = count(2. * along / pitch + 0.42, 1, max);
    let step = (along * 2. - 14.) / n as f64;
    (0..n)
        .map(|i| {
            let offset = (i as f64 - (n as f64 - 1.) / 2.) * step;
            Bay {
                i,
                n,
                step,
                v: vertical,
                x: if vertical { 0. } else { offset },
                y: if vertical { offset } else { 0. },
                c: bench.partition(i, n),
            }
        })
        .collect()
}

/// Draw `body` in each module of a study that opens several: `core.js`'s
/// `modules()`, which fills the gap's major axis with linked bays and hands each
/// one its own frame and its own share of the fleet.
pub(super) fn modules(
    g: &mut G,
    bench: Bench,
    pitch: f64,
    limit: usize,
    mut body: impl FnMut(&mut G, Bench, &Bay<'_>),
) {
    for bay in bays(bench, pitch, limit) {
        let within = bay.bench(bench);
        body(g, within, &bay);
    }
}

/// The scale a lengthwise machine lays down its own axis: one mark per counted
/// agent, spread down the machine, each a little smaller the more of them the
/// fleet holds. `core.js`'s `register()`.
pub(super) fn register(g: &mut G, bench: Bench) {
    let stock = Stock::of(bench);
    let r = 3.15f64.min(stock.len / bench.mark_count().max(1) as f64 * 0.84);
    ticks(g, bench, bench.marks(), r, |_, _, t, _| {
        stock.at(stock.wide - 2.5, (2. * t - 1.) * stock.len * 0.98)
    });
}

/// How many agents the fleet reports finished, over the whole fleet: the second
/// of the two counts that opens the reveal.
fn finished(bench: Bench) -> f64 {
    bench.count(AgentStatus::Done) as f64
}

/// Every agent the fleet lists, however many of them the census draws a mark for:
/// the reveal's denominator is the fleet's, not its marks'.
fn population(bench: Bench) -> f64 {
    bench.population() as f64
}
