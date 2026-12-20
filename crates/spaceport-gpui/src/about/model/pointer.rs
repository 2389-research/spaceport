//! The disturbances a pointer leaves on the art: the rule that decides when one
//! is admitted, the field of those still in flight, and the life each of them
//! runs out.
//!
//! Only a pointer over the unobstructed art reaches this — the caller normalizes
//! the point through the stage's own box and hands over nothing when the pointer
//! is outside it, over a control or over a surface the page opened — so the rule
//! here is about movement: at least [`UNITS`] logical units and [`GAP`] visible
//! seconds since the last disturbance was admitted, no more than [`MOST`] in
//! flight, and each one gone [`LIFE`] after it arrived.
//!
//! The field is reasoned about in visible seconds, never the wall clock: a
//! paused or reduced box runs none of them, so nothing ages and, because the
//! session tells the model its frame holds, nothing is admitted either.

use super::Point;

/// How far the pointer must have moved, in the kit's logical units, before
/// another disturbance is admitted.
pub(in crate::about) const UNITS: f32 = 12.;

/// How much visible motion must have run since the last disturbance was
/// admitted, in seconds.
pub(in crate::about) const GAP: f64 = 0.120;

/// How long an impulse lives, in visible seconds.
pub(in crate::about) const LIFE: f64 = 1.2;

/// How many disturbances the field keeps at once.
pub(in crate::about) const MOST: usize = 8;

/// One disturbance the pointer left on the art.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Impulse {
    /// Where on the art the pointer was when it was admitted, normalized.
    pub(crate) at: Point,
    /// The visible second it was admitted at: the age it is drawn at is
    /// measured from it.
    pub(crate) born: f64,
}

impl Impulse {
    /// How far through its [`LIFE`] the impulse is at `visual` visible seconds.
    pub(crate) fn age(&self, visual: f64) -> f64 {
        visual - self.born
    }

    /// The slot a frame's list leaves empty: an impulse at the art's own top
    /// left, born at the open's first second, behind the count that bounds it.
    const NONE: Self = Self {
        at: Point { x: 0., y: 0. },
        born: 0.,
    };
}

/// The impulses one frame draws, oldest first and bounded at [`MOST`], so a
/// frame carries the pointer's response into the renderer without an allocation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Pulses {
    impulses: [Impulse; MOST],
    len: usize,
}

impl Default for Pulses {
    fn default() -> Self {
        Self {
            impulses: [Impulse::NONE; MOST],
            len: 0,
        }
    }
}

impl Pulses {
    /// The impulses, oldest first.
    pub(in crate::about) fn iter(&self) -> impl Iterator<Item = &Impulse> {
        self.impulses[..self.len].iter()
    }

    /// Whether the pointer has left nothing in flight.
    pub(in crate::about) fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// The impulses the pointer has left on the art, oldest first, and the point the
/// last of them was admitted at: the two the movement and timing rules measure
/// from.
#[derive(Clone, Debug, Default)]
pub(crate) struct Field {
    /// Where the pointer was when a disturbance was last admitted, and when.
    anchor: Option<(Point, f64)>,
    /// The live impulses, oldest first.
    impulses: Vec<Impulse>,
}

impl Field {
    /// The live impulses, oldest first.
    pub(in crate::about) fn impulses(&self) -> &[Impulse] {
        &self.impulses
    }

    /// The same, as the bounded list one frame carries into the renderer.
    pub(in crate::about) fn pulses(&self) -> Pulses {
        let len = self.impulses.len().min(MOST);
        let mut impulses = [Impulse::NONE; MOST];
        impulses[..len].copy_from_slice(&self.impulses[..len]);
        Pulses { impulses, len }
    }

    /// One presented frame with the pointer `at` a point of the art, or over
    /// nothing. One call is one frame, so the response is sampled once a frame
    /// however many events a frame carried.
    ///
    /// A pointer that has left the art starts measuring again when it comes
    /// back: the field it leaves runs out its own life, and the distance across
    /// the art is never a disturbance of its own.
    pub(in crate::about) fn track(&mut self, at: Option<Point>, visual: f64) {
        let Some(at) = at else {
            self.anchor = None;
            return;
        };
        let Some((last, born)) = self.anchor else {
            self.anchor = Some((at, visual));
            return;
        };
        if at.units(last) < UNITS || visual - born < GAP {
            return;
        }
        self.anchor = Some((at, visual));
        if self.impulses.len() == MOST {
            self.impulses.remove(0);
        }
        self.impulses.push(Impulse { at, born: visual });
    }

    /// Ages the field one frame of visible motion, retiring the impulses that
    /// have lived their [`LIFE`].
    pub(in crate::about) fn advance(&mut self, visual: f64) {
        self.impulses.retain(|impulse| impulse.age(visual) < LIFE);
    }

    /// The frame holds: the response is dropped, and the pointer starts
    /// measuring afresh when the picture moves again.
    pub(in crate::about) fn hold(&mut self) {
        self.impulses.clear();
        self.anchor = None;
    }
}
