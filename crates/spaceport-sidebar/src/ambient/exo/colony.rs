//! Colony: a field of moving nuclei repartitions a translucent membrane. Each
//! nucleus keeps the convex cell its weighted distance to every neighbour
//! leaves it, so the selected cell at the middle grows as the control raises
//! its weight and its neighbours give up the shared boundaries.
//!
//! The cells are a weighted Voronoi diagram drawn by clipping one convex
//! polygon: [`clip`] is the half-plane cut each neighbour makes, and the rings
//! and lamps inside a cell are scaled from its own corners.

use super::super::draw::{G, Ink, Part, Sweep};

/// The nuclei scattered round the selected one, and the golden angle they are
/// placed at so no two ever line up.
const SEEDS: i32 = 44;
const GOLDEN: f32 = 2.39996;
/// The field every cell starts as, before its neighbours cut it down.
const FIELD: [(f32, f32); 4] = [(-90., -114.), (90., -114.), (90., 114.), (-90., 114.)];
/// The nested outlines drawn inside each cell, as shares of its own reach.
const RINGS: [f32; 3] = [0.94, 0.82, 0.66];
/// The weight the selected cell adds, and the swing the control and the loop
/// put on it: this is what the neighbouring cells give up.
const WEIGHT: f32 = 530.;
const WEIGHT_SWING: f32 = 490.;
const WEIGHT_PULSE: f32 = 150.;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    let cells = cells(q);
    for index in 0..cells.len() {
        let outline = cell(&cells, index, q, m);
        if outline.is_empty() {
            continue;
        }
        let ink = if index == 0 { Ink::Muted } else { Ink::Primary };
        let beat = 0.5 + 0.5 * (q * 2. + index as f32).cos();
        let middle = centre(&outline);
        for (k, share) in RINGS.into_iter().enumerate() {
            let mut ring: Vec<(f32, f32)> = outline
                .iter()
                .map(|&(x, y)| {
                    (
                        middle.0 + (x - middle.0) * share,
                        middle.1 + (y - middle.1) * share,
                    )
                })
                .collect();
            let first = ring[0];
            ring.push(first);
            let a = if k == 0 { 0.48 } else { 0.17 };
            g.path(&ring, a, 0.87, ink);
        }
        g.path(&outline, 0.03 + 0.1 * beat, 0., ink);
        let lamp = if index == 0 { 14. } else { 2. + beat * 3. };
        g.light(middle, lamp, 0.56, ink);
        if index == 0 {
            g.arc(middle, 11. + 3. * m, Sweep::ring(), 0.54, 1., Ink::Muted);
        }
    }
    g.part(Part::Plate, |g| {
        g.corners((0., 0.), (189., 237.), 12., 0.56, Ink::Muted);
    });
}

/// The nuclei: the selected cell at the middle, then the rest scattered round
/// it on a golden-angle spiral whose radius grows with the square root of the
/// place, so the field is even rather than crowding its middle.
fn cells(q: f32) -> Vec<(f32, f32)> {
    let mut cells = Vec::with_capacity(SEEDS as usize + 1);
    cells.push((0., 0.));
    for j in 0..SEEDS {
        let angle = j as f32 * GOLDEN + 0.16 * (q + j as f32).cos();
        let r = 29. + 7.7 * (j as f32 * 4.).sqrt();
        cells.push((
            r * angle.cos() + 7. * (q * 2. + j as f32).sin(),
            1.27 * r * angle.sin() + 7. * (q + j as f32).cos(),
        ));
    }
    cells
}

/// Cell `index` of the field: the polygon its own weight and every other
/// nucleus's leave it, in local units. Empty when nothing of it survives the
/// cuts.
fn cell(cells: &[(f32, f32)], index: usize, q: f32, m: f32) -> Vec<(f32, f32)> {
    let (x, y) = cells[index];
    let reach = WEIGHT + WEIGHT_SWING * m + WEIGHT_PULSE * (q * 2.).cos();
    let mut poly = FIELD.to_vec();
    for (j, &(u, v)) in cells.iter().enumerate() {
        if j == index || poly.is_empty() {
            continue;
        }
        // Only the selected cell is weighted against its neighbours; every
        // other pair meets on an unweighted bisector, and the selected cell's
        // own claim is the one that pushes the shared boundary out.
        let weight = (if index == 0 { 1. } else { 0. }) - (if j == 0 { 1. } else { 0. });
        let d = (u * u + v * v - x * x - y * y + weight * reach) / 2.;
        poly = clip(&poly, (u - x, v - y), d);
    }
    poly
}

/// One half-plane cut of `poly`: the part of it where a point stands no further
/// from the cell's own nucleus, weighted, than from the other one's. A corner
/// on the boundary is kept once, and a crossing adds the point where the edge
/// meets it.
fn clip(poly: &[(f32, f32)], normal: (f32, f32), offset: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    for k in 0..poly.len() {
        let a = poly[k];
        let c = poly[(k + 1) % poly.len()];
        let here = a.0 * normal.0 + a.1 * normal.1 - offset;
        let next = c.0 * normal.0 + c.1 * normal.1 - offset;
        if here <= 0. {
            out.push(a);
        }
        if (here < 0.) != (next < 0.) && here != next {
            let t = here / (here - next);
            out.push((a.0 + (c.0 - a.0) * t, a.1 + (c.1 - a.1) * t));
        }
    }
    out
}

/// The average of a cell's corners: where its nucleus and its lamps sit.
fn centre(outline: &[(f32, f32)]) -> (f32, f32) {
    let n = outline.len() as f32;
    let sum = outline
        .iter()
        .fold((0., 0.), |(x, y), &(a, b)| (x + a, y + b));
    (sum.0 / n, sum.1 / n)
}

#[cfg(test)]
mod tests;
