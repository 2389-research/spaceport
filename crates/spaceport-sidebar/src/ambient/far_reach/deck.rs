//! What the Commons and the Exterior studies share when they stand their figures
//! in three dimensions: the berths a gap is divided into, the crew each berth
//! carries and how a beat is held.

use super::{
    depth::{badge, glow},
    support::bays,
};
use crate::ambient::{
    bench::{Bench, Slice, show, solid},
    draw::{G, Ink},
    space::{Finish, Space, V3},
    stage::{TAU, ramp},
};

/// One figure's share of the gap: the bench it draws on, half the room it has in
/// its own units, and the marks it carries.
pub(super) struct Berth<'a> {
    pub(super) i: usize,
    pub(super) bench: Bench<'a>,
    pub(super) half: (f32, f32),
    pub(super) marks: Slice<'a>,
}

/// The berths a gap holds: one for every `pitch.0` of a tall gap or `pitch.1` of a
/// wide one, and `most` of them at most, tall and wide alike in order. `size` is the least room the figure is composed
/// in, and a berth that has more hands the rest on as [`Berth::half`].
pub(super) fn berths<'a>(
    bench: Bench<'a>,
    pitch: (f64, f64),
    most: (usize, usize),
    size: (f64, f64),
) -> Vec<Berth<'a>> {
    let vertical = bench.down() >= bench.across();
    let (pitch, most) = if vertical {
        (pitch.0, most.0)
    } else {
        (pitch.1, most.1)
    };
    bays(bench, pitch, most)
        .into_iter()
        .map(|bay| {
            let scale = solid::fitted(bench, bay.step, size);
            let (wide, high) = if vertical {
                (2. * bench.across(), bay.step)
            } else {
                (bay.step, 2. * bench.down())
            };
            Berth {
                i: bay.i,
                bench: bench.inset((bay.x, bay.y), scale),
                half: ((wide / scale / 2.) as f32, (high / scale / 2.) as f32),
                marks: bay.marks,
            }
        })
        .collect()
}

/// Draws `space` in `bench` with one mark of `marks` at each place `at` gives,
/// `r` out, over a glow of its own. `t` is the loop's own share, which a blocked
/// agent's glow beats with.
pub(super) fn crew(
    g: &mut G,
    bench: Bench,
    mut space: Space,
    marks: Slice,
    r: f32,
    at: impl Fn(usize) -> V3,
) {
    let beat = 0.5 + 0.5 * (4. * TAU * g.t).sin();
    let places: Vec<V3> = (0..marks.len()).map(at).collect();
    for (j, &place) in places.iter().enumerate() {
        glow(&mut space, place, r, marks.get(j), beat);
    }
    show(g, bench, space);
    for (j, &place) in places.iter().enumerate() {
        badge(g, bench, place, r, marks.get(j));
    }
}

/// How far a beat that rises over `up` and falls over `down` has got at `t`, in
/// 0..1.
pub(super) fn hold(t: f32, up: (f32, f32), down: (f32, f32)) -> f32 {
    ramp(up.0, up.1, t) * (1. - ramp(down.0, down.1, t))
}

/// A solid's finish in one of the figure's own inks.
pub(super) fn finish(ink: Ink, face: f32, edge: f32, width: f32) -> Finish {
    Finish {
        ink,
        face,
        edge,
        width,
    }
}
