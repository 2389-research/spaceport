//! What a committed switch places on the scene that takes its place: a batch of
//! residue drawn on the receiving drawing's own geometry.
//!
//! A batch is a square of points of the *last frame's* geometry, and a receiving
//! scene places them by its own §03 paragraph. Deep Packet's tips become Outer
//! Track's orbits, which is the pair §05 of the PRD works through first and
//! `spec/geometry.json` pins. The other receivers each name what an incoming mark
//! becomes: a strand of Chrome Relay's trefoil, a middle filament of Liquid
//! Signal, a roadside reflector on Last Exit, a block of Bad Sector's check banks,
//! a survey stake on Sea of RAM's banks, distant air traffic on Sprite Rider, a
//! floor echo on Bounce Test and a spark origin on Burn Rate. Deep Packet, the scene
//! the worked pair leaves from, has no mapping yet, so a switch onto it carries
//! nothing into the drawing and the box shows exactly the picture it showed before
//! B1 existed.
//!
//! # What a receipt is
//!
//! One point of residue, at the instant the frame is drawn: where on the receiving
//! geometry it has got to ([`orbit::orbit`], [`strand::ride`], [`ribbon::ride`],
//! [`reflector::ride`], [`check::ride`], [`stake::ride`], [`sky::ride`],
//! [`echo::ride`], [`spark::ride`]), how bright its batch is
//! drawn (`residue::fade`), which way the geometry runs there, and whether the
//! scene draws it under a shape of its own. All of them are worked out before the
//! frame is drawn, so the drawing pass only picks the points up and lays them
//! down.
//!
//! The tangent starts where the point was saved — the direction the source's
//! geometry ran — and turns onto the receiving geometry's own tangent by the
//! shortest angle, along the same `u²(3 − 2u)` the point travels with ([`arrive`]),
//! so a point's stroke and its rail turn as one. Each rail's tangent is the
//! direction that rail runs where the point sits, read off the scene's own
//! evaluator rather than off a second expression of it.
//!
//! # The receiving clock
//!
//! Outer Track's rings stand still, so its placement reads only the age of the
//! batch. Every other receiver turns with its own scene — Chrome Relay's trefoil,
//! Liquid Signal's ribbons, Last Exit's receding lane, Bad Sector's swaying banks
//! and Sea of RAM's marching profiles — so those are told the receiving scene's
//! seconds: the strand, filament, reflector, block or profile a point quantizes to
//! is picked at the clock the batch was born at — the scene's clock now, less the
//! batch's age — so a mark keeps one of them for the whole of the batch's life
//! instead of hopping to another as the picture moves, and the place it rides to is
//! read at the scene's clock now, so it travels with the one it picked.

use super::orbit::{self, Orbit};
use super::{
    Batch, Point, Sample, check, echo, reflector, residue, ribbon, sky, spark, stake, strand,
};
use crate::about::catalog::Scene;
use crate::about::render::vector::{self, Pos};
use crate::about::render::{math, outer};

/// The most receipts one frame carries: every point of every batch an open
/// keeps, so the bound is the model's own.
pub(in crate::about) const MOST: usize = residue::POINTS * residue::BATCHES;

/// How long a point takes to travel from where it was saved to its rail.
const ARRIVAL: f32 = 0.8;

/// How far round its rail the two points a rail's tangent is measured between sit:
/// a thousandth of a radian either side, small enough to be the direction the rail
/// runs there and far enough to stay clear of the phase tables' own stepping.
pub(super) const TANGENT_STEP: f32 = 0.001;

/// One point of residue placed on the receiving drawing, at the instant the frame
/// is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Receipt {
    /// Where on the art it is, in Vector's logical units.
    pub(crate) at: Pos,
    /// Whether the receiving scene draws it under a shape of its own: the half of
    /// Outer Track's ring plane the globe erases, which is drawn before the globe
    /// so the disc covers it. Every other receiver draws all of its residue over
    /// its own shapes and under its foreground, so this is false there.
    pub(crate) behind: bool,
    /// The share of its peak its batch is drawn at now.
    pub(crate) opacity: f32,
    /// Which way the geometry runs there, in radians: the direction it was saved
    /// with, turned onto the receiving geometry's own.
    pub(crate) tangent: f32,
}

/// The residue one frame draws, in the order the batches and their points were
/// taken, and bounded at [`MOST`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Receipts {
    points: [Receipt; MOST],
    len: usize,
}

impl Default for Receipts {
    fn default() -> Self {
        Self {
            points: [Receipt::NONE; MOST],
            len: 0,
        }
    }
}

impl Receipt {
    /// The slot a frame's list leaves empty, behind the count that bounds it.
    const NONE: Self = Self {
        at: Pos { x: 0., y: 0. },
        behind: false,
        opacity: 0.,
        tangent: 0.,
    };
}

impl Receipts {
    /// The receipts, in the order their batches were taken.
    pub(in crate::about) fn iter(&self) -> impl Iterator<Item = &Receipt> {
        self.points[..self.len].iter()
    }

    /// Whether the frame draws no residue at all.
    pub(in crate::about) fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Adds `receipt` while the list has room for it.
    pub(super) fn push(&mut self, receipt: Receipt) {
        if self.len < MOST {
            self.points[self.len] = receipt;
            self.len += 1;
        }
    }
}

/// Where one receiving scene's own geometry carries a saved point: the place it
/// rides to once the arrival is over, and the direction that geometry runs there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ride {
    /// Which way the rail runs where the point quantizes to it, in radians.
    pub(super) tangent: f32,
    /// Where the rail is at the scene's current clock, in Vector's logical units.
    pub(super) target: Pos,
}

/// Whether the receiving scene `into` draws the batch `from` a scene saved.
///
/// Outer Track draws Deep Packet's tips and no other scene's: that is the pair §05
/// works through, and the coordinates `spec/geometry.json` pins. The receivers that
/// name incoming marks — the two rails, Last Exit's reflectors, Bad Sector's check
/// banks, Sea of RAM's survey stakes, Sprite Rider's distant air traffic, Bounce
/// Test's floor echoes and Burn Rate's spark origins — draw a batch whatever drew
/// it. Deep Packet, the scene the worked pair leaves from, draws no residue at all:
/// a switch onto it carries nothing.
pub(super) fn draws(into: Scene, from: Scene) -> bool {
    match into {
        Scene::OuterTrack => from == Scene::DeepPacket,
        Scene::ChromeRelay
        | Scene::LiquidSignal
        | Scene::LastExit
        | Scene::BadSector
        | Scene::SeaOfRam
        | Scene::SpriteRider
        | Scene::BounceTest
        | Scene::BurnRate => true,
        _ => false,
    }
}

/// Lays the batch `batch`, drawn at `opacity` and `age` visible seconds old, on
/// the receiving scene's own geometry, `clock` being that scene's own seconds.
/// A scene with no paragraph of its own draws nothing.
pub(super) fn place(
    into: Scene,
    batch: &Batch,
    age: f64,
    opacity: f32,
    clock: f32,
    receipts: &mut Receipts,
) {
    match into {
        Scene::OuterTrack => {
            for point in batch.points() {
                let landed = orbit::orbit(point.point, point.channel, age);
                receipts.push(Receipt {
                    at: landed.position,
                    behind: outer::behind_globe(landed.major, landed.angle),
                    opacity,
                    tangent: turned(point, orbital_tangent(&landed), age),
                });
            }
        }
        Scene::ChromeRelay => riding(batch, age, opacity, clock, receipts, strand::ride),
        Scene::LiquidSignal => riding(batch, age, opacity, clock, receipts, ribbon::ride),
        Scene::LastExit => riding(batch, age, opacity, clock, receipts, reflector::ride),
        Scene::BadSector => riding(batch, age, opacity, clock, receipts, check::ride),
        Scene::SeaOfRam => riding(batch, age, opacity, clock, receipts, stake::ride),
        Scene::SpriteRider => riding(batch, age, opacity, clock, receipts, sky::ride),
        Scene::BounceTest => riding(batch, age, opacity, clock, receipts, echo::ride),
        Scene::BurnRate => riding(batch, age, opacity, clock, receipts, spark::ride),
        _ => {}
    }
}

/// Lays every point of `batch` on the geometry `ride` answers for it: the one
/// place a receiver with a quantised mapping needs, so each of them is a matter of
/// what its own drawing carries and never of how a mark arrives there.
fn riding(
    batch: &Batch,
    age: f64,
    opacity: f32,
    clock: f32,
    receipts: &mut Receipts,
    ride: fn(Point, f32, f32) -> Ride,
) {
    // The geometry a point quantizes to is picked at the second the batch was
    // born. A selection resets both clocks, so the receiving scene's clock is zero
    // at the commit; the clock handed in now can have wrapped (the song's
    // playhead) or jumped (a seek, a pause), and it turns the mark on what it
    // picked rather than picking again.
    let born = 0.;
    for point in batch.points() {
        let landed = ride(point.point, born, clock);
        receipts.push(on_geometry(point, &landed, age, opacity));
    }
}

/// The receipt one point of residue leaves on the geometry it rides: where the
/// arrival has got it, at its batch's opacity, with the tangent it was saved with
/// turned onto the geometry's own.
fn on_geometry(point: &Sample, ride: &Ride, age: f64, opacity: f32) -> Receipt {
    let from = saved(point.point);
    let mix = arrive(age);
    Receipt {
        at: Pos {
            x: math::lerp(from.x, ride.target.x, mix),
            y: math::lerp(from.y, ride.target.y, mix),
        },
        behind: false,
        opacity,
        tangent: turned(point, ride.tangent, age),
    }
}

/// Where a point of the art lies in Vector's logical units, which is the space
/// every receiving scene draws in.
pub(super) fn saved(at: Point) -> Pos {
    Pos {
        x: vector::UNITS_WIDTH * at.x,
        y: vector::UNITS_HEIGHT * at.y,
    }
}

/// The angle a point's own geometry runs at `age` seconds into its arrival: the
/// tangent it was saved with, turned toward the rail's tangent by the shortest
/// angle, by the share of the travel it has made.
fn turned(point: &Sample, onto: f32, age: f64) -> f32 {
    point.tangent + shortest(onto - point.tangent) * arrive(age)
}

/// The angle the ring platform runs where `landed` sits: the direction of the ring
/// through that point, read off [`outer::ring_point`] itself rather than off a
/// second expression of the ellipse.
fn orbital_tangent(landed: &Orbit) -> f32 {
    let behind = outer::ring_point(outer::CENTRE, landed.major, landed.angle - TANGENT_STEP);
    let ahead = outer::ring_point(outer::CENTRE, landed.major, landed.angle + TANGENT_STEP);
    (ahead.y - behind.y).atan2(ahead.x - behind.x)
}

/// `delta` folded into one turn either side of zero: the shortest angle from one
/// tangent to another, so a turn never goes the long way round.
pub(super) fn shortest(delta: f32) -> f32 {
    let turn = math::TAU;
    delta - turn * ((delta + turn / 2.) / turn).floor()
}

/// The share of the way a point has travelled `age` visible seconds into its
/// arrival, eased: `u²(3 − 2u)` at `u = age / [`ARRIVAL`]` held to 0..1, so it
/// leaves where it was saved and arrives on its rail at rest.
pub(super) fn arrive(age: f64) -> f32 {
    let u = math::clamp(age as f32 / ARRIVAL);
    u * u * (3. - 2. * u)
}
