//! What the Far Reach's studies lay out for themselves over the shared bench: the
//! bays a gap's long axis is filled with, and the lattice the marks of a flying
//! scene are scattered over. Both read the bench's census and nothing else, so a
//! fleet is shared out between the frames a study opens and never copied.

use crate::ambient::bench::{Bench, Slice, count};
use spaceport_client::protocol::AgentStatus;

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

/// One place on the lattice the marks of a flying scene are scattered over: as
/// many columns as the gap's shape divides into, and one mark per place.
pub(super) struct Cell {
    pub(super) x: f64,
    pub(super) y: f64,
    /// The cell's own width and height: how far its mark may stray from its
    /// place without reaching a neighbour's.
    pub(super) dx: f64,
    pub(super) dy: f64,
    /// Which mark of the census stands here.
    pub(super) j: usize,
    pub(super) slot: AgentStatus,
}

/// The `n` marks' places on a lattice filling the gap, in columns as square as
/// the gap's shape allows.
pub(super) fn grid(bench: Bench, n: usize) -> Vec<Cell> {
    if n == 0 {
        return Vec::new();
    }
    let marks = bench.marks();
    let cols = count(
        (n as f64 * bench.across() / bench.down()).sqrt() + 0.65,
        1,
        n,
    );
    let rows = n.div_ceil(cols);
    let dx = (2. * bench.across() - 14.) / cols as f64;
    let dy = (2. * bench.down() - 14.) / rows as f64;
    (0..n)
        .map(|j| {
            let row = j / cols;
            let col = j % cols;
            // A last row that is short is centred, so its marks do not crowd to
            // one side of the gap.
            let filled = (n - row * cols).min(cols);
            Cell {
                x: (col as f64 - (filled as f64 - 1.) / 2.) * dx,
                y: (row as f64 - (rows as f64 - 1.) / 2.) * dy,
                dx,
                dy,
                j,
                slot: marks.get(j),
            }
        })
        .collect()
}
