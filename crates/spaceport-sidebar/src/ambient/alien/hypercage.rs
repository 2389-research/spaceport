//! Hypercage: a four-dimensional cage turns through itself, and its interior
//! cells pass through the outer frame to expose the next projection.
//!
//! Every vertex comes through the one projection below, so the fourth axis the
//! control turns moves the cells, their edges and the frame they hang in
//! together; an edge is drawn brighter and wider as it comes forward, which
//! reads as depth without hiding what is behind it.

use super::super::{
    draw::{G, Ink, Part, Sweep, polar},
    stage::{TAU, clamp},
};
use core::f32::consts::PI;

/// The cage's vertices: two cubes of eight, one in the fourth axis.
const VERTICES: usize = 16;
/// The fourth axis' edges each vertex has, one per turned dimension.
const AXES: usize = 4;
/// The projected cells the cage's faces make, each an inner cube's face.
const CELLS: usize = 4;
/// The ratlines between a cell's paired faces.
const RATLINES: usize = 9;
/// The ticks round the bezel, every sixth of them long and muted.
const BEZEL: usize = 72;
/// The arcs of the outer ring, one per eighth turn, and the crosses between.
const ARCS: usize = 8;
/// The tracers running along the ring inside them.
const TRACERS: usize = 12;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    let nodes: Vec<[f32; 3]> = (0..VERTICES).map(|j| project(j, q, m)).collect();
    cells(g, &nodes);
    g.part(Part::Plate, bezel);
    edges(g, &nodes);
    ring(g, q);
}

/// Vertex `j` of the cage, projected into the panel: where the fourth axis and
/// the two cameras put it, and how near the camera it came out. The cells and
/// the frame turn on two clocks, so the cells keep turning through one another
/// rather than riding the outer frame round.
fn project(j: usize, q: f32, m: f32) -> [f32; 3] {
    let corner = |axis: usize| if j & (1 << axis) != 0 { 1. } else { -1. };
    let (a, b) = (q + 0.42, 2. * q + m * 1.5 + 0.32);
    let x = corner(0) * a.cos() - corner(3) * a.sin();
    let w = corner(0) * a.sin() + corner(3) * a.cos();
    let z = corner(2) * b.cos() - corner(1) * b.sin();
    let y = corner(2) * b.sin() + corner(1) * b.cos();
    let across = x * q.cos() - z * q.sin();
    let depth = x * q.sin() + z * q.cos();
    let near = 46. / (1.28 - 0.24 * w - 0.13 * depth);
    [
        near * (across * 0.9 - y * 0.4),
        near * (y * 0.9 + across * 0.4),
        near,
    ]
}

/// The four cells the cage's faces project to, three vertices apart, each drawn
/// as a translucent pane so the faces crossing the frame show through it.
fn cells(g: &mut G, nodes: &[[f32; 3]]) {
    for k in 0..CELLS {
        let start = k * 3;
        let (flipped, turned, paired) = (start ^ 1, start ^ 3, start ^ 2);
        g.path(
            &[
                point(nodes[start]),
                point(nodes[flipped]),
                point(nodes[turned]),
                point(nodes[paired]),
            ],
            0.085,
            0.,
            if k % 2 == 0 { Ink::Primary } else { Ink::Muted },
        );
    }
}

/// The ticks round the cage's bezel, every sixth of them reaching further and
/// carrying the muted ink.
fn bezel(g: &mut G) {
    for i in 0..BEZEL {
        let a = i as f32 * TAU / BEZEL as f32;
        let long = i % 6 == 0;
        g.path(
            &[
                polar(0., 0., 94., a),
                polar(0., 0., if long { 99. } else { 96. }, a),
            ],
            0.37,
            0.94,
            if long { Ink::Muted } else { Ink::Primary },
        );
    }
}

/// The cage's edges: one per turned axis from each vertex, the ones coming
/// forward brighter and wider. The third axis' edges carry the ratlines that
/// join the paired faces of a cell, and every vertex a lamp and a ring.
fn edges(g: &mut G, nodes: &[[f32; 3]]) {
    for j in 0..VERTICES {
        let [x, y, near] = nodes[j];
        for axis in 0..AXES {
            let other = j ^ (1 << axis);
            // Each edge is drawn once, from its lower-numbered end.
            if other <= j {
                continue;
            }
            let (from, to) = (point(nodes[j]), point(nodes[other]));
            let front = clamp((nodes[other][2] + near - 38.) / 62.);
            g.path(
                &[from, to],
                0.28 + 0.31 * front,
                0.72 + front * 1.2,
                if axis % 2 == 0 {
                    Ink::Primary
                } else {
                    Ink::Muted
                },
            );
            if axis == 2 && j & 1 == 0 {
                ratlines(g, from, to, point(nodes[j ^ 1]), point(nodes[other ^ 1]));
            }
        }
        g.light(
            (x, y),
            near * 0.108,
            0.6,
            if j % 3 == 0 { Ink::Muted } else { Ink::Primary },
        );
        g.arc((x, y), 3.5, Sweep::ring(), 0.51, 0.86, Ink::Primary);
    }
}

/// The ratlines across the third axis' edges: nine struts joining one cell's
/// face to the face it is paired with, so the two read as one cell.
fn ratlines(g: &mut G, from: (f32, f32), to: (f32, f32), back: (f32, f32), far: (f32, f32)) {
    for l in 0..RATLINES {
        let f = (l as f32 + 1.) / 10.;
        g.path(
            &[lerp(from, to, f), lerp(back, far, f)],
            0.14,
            0.78,
            Ink::Primary,
        );
    }
}

/// The outer ring the cage hangs in: eight arcs that overlap as they turn, the
/// crosses between them at each eighth turn, and the tracers along its inside.
fn ring(g: &mut G, q: f32) {
    for j in 0..ARCS {
        let at = j as f32 * PI / 4.;
        g.arc(
            (0., 0.),
            99.,
            Sweep::of(q * 0.25 + at, 0.45),
            0.35,
            0.92,
            Ink::Primary,
        );
        g.part(Part::Plate, |g| {
            g.cross(polar(0., 0., 99., at), 3., 0.35, Ink::Primary);
        });
    }
    g.part(Part::Hud, |g| {
        for i in 0..TRACERS {
            g.dot(
                polar(0., 0., 93., q + i as f32 * 0.042),
                1.8,
                0.55 - i as f32 * 0.03,
                Ink::Muted,
            );
        }
    });
}

/// A projected vertex as a point in the panel's local units.
fn point(node: [f32; 3]) -> (f32, f32) {
    (node[0], node[1])
}

/// The point `f` of the way from `from` to `to`, weighted the way the handoff
/// weights the ratlines' ends.
fn lerp(from: (f32, f32), to: (f32, f32), f: f32) -> (f32, f32) {
    (from.0 * (1. - f) + to.0 * f, from.1 * (1. - f) + to.1 * f)
}

#[cfg(test)]
mod tests;
