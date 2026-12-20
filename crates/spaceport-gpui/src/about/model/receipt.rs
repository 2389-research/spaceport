//! The one worked transition: what a committed switch carries out of Deep Packet
//! into Outer Track, placed on the receiving drawing's own rings and ready to
//! draw.
//!
//! A batch of residue is a square of points of the *last frame's* geometry, and
//! a receiving scene places them by its own paragraph: Deep Packet's tips become
//! Outer Track's orbits, which is the pair §05 of the PRD works through first and
//! the only pair this module maps. Every other pair — the other eight receivers —
//! is left for the change that extends it, so a switch between any other two
//! scenes carries nothing into the drawing and the box shows exactly the picture
//! it showed before B1 existed.
//!
//! # What a receipt is
//!
//! One point of residue, at the instant the frame is drawn: where on Outer
//! Track's rings it has got to ([`orbit::orbit`]), how bright its batch is drawn
//! (`residue::fade`), which way the geometry runs there, and which half of the
//! ring plane it sits on. All four are worked out before the frame is drawn, so
//! the drawing pass only picks the points up and lays them down.
//!
//! The tangent starts where the point was saved — the direction the Deep Packet
//! wire ran — and turns onto the orbital tangent by the shortest angle, along the
//! same `u²(3 − 2u)` the point travels with, so a point's stroke and its orbit
//! turn as one. The orbital tangent is the ring's own: the derivative of
//! [`outer::ring_point`] in its angle, which is what the point's ring is doing at
//! that instant.

use super::orbit::{self, Orbit};
use super::residue;
use super::{Batch, Sample};
use crate::about::catalog::Scene;
use crate::about::render::vector::Pos;
use crate::about::render::{math, outer};

/// The most receipts one frame carries: every point of every batch an open
/// keeps, so the bound is the model's own.
pub(in crate::about) const MOST: usize = residue::POINTS * residue::BATCHES;

/// One point of residue placed on the receiving drawing, at the instant the frame
/// is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Receipt {
    /// Where on the ring plane it is, in Vector's logical units.
    pub(crate) at: Pos,
    /// Whether the globe hides it: the half of the rings the disc erases, which
    /// is drawn before the globe so the disc covers it.
    pub(crate) behind: bool,
    /// The share of its peak its batch is drawn at now.
    pub(crate) opacity: f32,
    /// Which way the geometry runs there, in radians: the direction it was saved
    /// with, turned onto the ring's own.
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

/// Whether the receiving scene `into` draws the batch `from` a scene saved: the
/// worked pair, Deep Packet's tips onto Outer Track's rings, and nothing else
/// while the other eight receivers are still to come.
pub(super) fn draws(into: Scene, from: Scene) -> bool {
    into == Scene::OuterTrack && from == Scene::DeepPacket
}

/// The receipts the batch `batch`, drawn at `opacity` `age` visible seconds after
/// the switch, lays on the receiving scene: one per point, in the order the batch
/// took them.
pub(super) fn placed(batch: &Batch, age: f64, opacity: f32) -> impl Iterator<Item = Receipt> {
    batch.points().iter().map(move |point| {
        let landed = orbit::orbit(point.point, point.channel, age);
        Receipt {
            at: landed.position,
            behind: outer::behind_globe(landed.major, landed.angle),
            opacity,
            tangent: turned(point, &landed, age),
        }
    })
}

/// The angle the point's own geometry runs at `age` seconds into its arrival: the
/// tangent it was saved with, turned toward the orbital tangent by the shortest
/// angle, by the share of the travel it has made.
fn turned(point: &Sample, landed: &Orbit, age: f64) -> f32 {
    let orbital = orbital_tangent(landed);
    point.tangent + shortest(orbital - point.tangent) * orbit::progress(age)
}

/// How far round its ring the two samples the orbital tangent is measured between
/// sit: a thousandth of a turn either side of the point, small enough to be the
/// direction the ring runs there and far enough to stay clear of the phase
/// table's own stepping.
const TANGENT_STEP: f32 = 0.001;

/// The angle the ring runs at where `landed` sits: the direction of the ring
/// through that point, read off [`outer::ring_point`] itself rather than off a
/// second expression of the ellipse.
fn orbital_tangent(landed: &Orbit) -> f32 {
    let behind = outer::ring_point(outer::CENTRE, landed.major, landed.angle - TANGENT_STEP);
    let ahead = outer::ring_point(outer::CENTRE, landed.major, landed.angle + TANGENT_STEP);
    (ahead.y - behind.y).atan2(ahead.x - behind.x)
}

/// `delta` folded into one turn either side of zero: the shortest angle from one
/// tangent to another, so a turn never goes the long way round.
fn shortest(delta: f32) -> f32 {
    let turn = math::TAU;
    delta - turn * ((delta + turn / 2.) / turn).floor()
}
