//! What the Far Reach's studies lay out for themselves over the shared bench: the
//! bays a gap's long axis is filled with. They read the bench's census and nothing
//! else, so a fleet is shared out between the frames a study opens and never
//! copied.

use crate::ambient::bench::{Bench, Slice, count};

/// One module the gap's long axis is filled with: `core.js`'s `bays`, which
/// gives a gap room for `n` linked modules and hands each its own marks.
#[derive(Clone, Copy)]
pub(super) struct Bay<'a> {
    /// Which module this is, from the first.
    pub(super) i: usize,
    /// Its middle, in the bench's local units.
    pub(super) x: f64,
    pub(super) y: f64,
    /// How long the bay is along the long axis: the room one module is drawn in.
    pub(super) step: f64,
    /// The marks this bay owns.
    pub(super) marks: Slice<'a>,
}

/// Whether agents are drawn plainly, given the `modules` that share them. One
/// module draws sixteen in full; several in a sidebar draw `shared` between them,
/// since each has a figure of its own to pay for.
pub(super) fn crowded(bench: Bench, modules: usize, shared: usize) -> bool {
    let agents = bench.marks().len();
    if modules > 1 && bench.narrow() {
        agents > shared
    } else {
        agents.div_ceil(modules) > 16
    }
}

/// The `2*along/pitch` modules a gap's long axis holds, `max` at most and one at
/// least: each takes its own [`Bay::marks`], so a fleet is shared out between
/// them and never copied.
pub(super) fn bays<'a>(bench: Bench<'a>, pitch: f64, max: usize) -> Vec<Bay<'a>> {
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
                x: if vertical { 0. } else { offset },
                y: if vertical { offset } else { 0. },
                step,
                marks: bench.partition(i, n),
            }
        })
        .collect()
}
