//! What the fleet families' solid figures share over the 3D stage: where the
//! camera sees a point, so an agent's mark lands on the solid that carries it,
//! the glow that mark throws about itself, and how large a figure fills its bay.
//!
//! [`space`](crate::ambient::space) draws the figure and the [`bench`](super)
//! draws the marks over it, so a mark is never dimmed or hidden by the solids
//! around it. A mark behind one is only drawn smaller, as anything farther is.

use super::{Bench, mark, path, status_ink};
use crate::ambient::{
    draw::G,
    herald,
    space::{Space, V3, near},
};
use spaceport_client::protocol::AgentStatus;

/// The least and the most a mark's size answers its depth, so the far ones can
/// still be told apart by shape.
const SIZES: (f32, f32) = (0.8, 1.4);

/// The most a figure outgrows the room it was composed in.
const LARGEST: f64 = 1.3;

/// Where the camera sees `p` in the bench's own units, and how much larger than
/// life a thing there is drawn.
pub(in crate::ambient) fn seen(p: V3) -> ((f64, f64), f32) {
    let near = near(p[2]);
    ((f64::from(p[0] * near), f64::from(p[1] * near)), near)
}

/// The mark of one counted agent at the stage's point `p`, `r` out in the plane
/// through the middle of the stage.
pub(in crate::ambient) fn badge(g: &mut G, bench: Bench, p: V3, r: f32, status: AgentStatus) {
    let (at, near) = seen(p);
    let r = r * near.clamp(SIZES.0, SIZES.1);
    let Some(age) = g.heard(status) else {
        mark(g, bench, at, f64::from(r), status, 1.);
        return;
    };
    for stroke in herald::strokes((at.0 as f32, at.1 as f32), r, status, age) {
        let points: Vec<_> = stroke
            .points
            .iter()
            .map(|&(x, y)| (f64::from(x), f64::from(y)))
            .collect();
        let (a, width) = (f64::from(stroke.a), f64::from(stroke.width));
        path(g, bench, &points, a, width, stroke.ink);
    }
    mark(g, bench, at, f64::from(r * herald::swell(age)), status, 1.);
}

/// The glow about one agent's mark. A blocked agent's is wider and beats with
/// `beat`, 0 to 1, so the eye finds it first.
pub(in crate::ambient) fn glow(space: &mut Space, p: V3, r: f32, status: AgentStatus, beat: f32) {
    let (spread, a) = match status {
        AgentStatus::Blocked => (3.4 + 1.2 * beat, 0.42 + 0.16 * beat),
        AgentStatus::Working => (2.6, 0.3),
        _ => (2.1, 0.2),
    };
    space.lamp(p, r * spread, a, status_ink(status));
}

/// How large a figure composed in a room `size` across and down is drawn in a
/// bay `step` long, so it fills the bay and never crowds the next one or the
/// gap's edges.
pub(in crate::ambient) fn fitted(bench: Bench, step: f64, size: (f64, f64)) -> f64 {
    let (mut wide, mut high) = (2. * bench.across(), 2. * bench.down());
    if high >= wide {
        high = step;
    } else {
        wide = step;
    }
    (wide / size.0).min(high / size.1).min(LARGEST)
}

/// `at` carried a share `by` of the way to `to`.
pub(in crate::ambient) fn mix(at: f32, to: f32, by: f32) -> f32 {
    at + (to - at) * by
}

#[cfg(test)]
pub(in crate::ambient) mod tests;
