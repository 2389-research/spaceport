//! The solids a study builds with, beyond the block bent round an axis: boxes,
//! turned shapes, pipes, draped surfaces and curves. Each one draws only what
//! the camera sees of it, lit and in depth, through the calls in
//! [`space`](super).

use super::{Finish, Pose, Space, V3, add, cross, dot, middle, round, scale, sub, unit};
use crate::ambient::{draw::Ink, stage::TAU};

/// The corners of a box's six faces, each looking along the axis beside it.
const FACES: [(V3, [V3; 4]); 6] = {
    const A: f32 = -1.;
    const B: f32 = 1.;
    [
        ([1., 0., 0.], [[B, A, A], [B, B, A], [B, B, B], [B, A, B]]),
        ([A, 0., 0.], [[A, A, A], [A, B, A], [A, B, B], [A, A, B]]),
        ([0., 1., 0.], [[A, B, A], [B, B, A], [B, B, B], [A, B, B]]),
        ([0., A, 0.], [[A, A, A], [B, A, A], [B, A, B], [A, A, B]]),
        ([0., 0., 1.], [[A, A, B], [B, A, B], [B, B, B], [A, B, B]]),
        ([0., 0., A], [[A, A, A], [B, A, A], [B, B, A], [A, B, A]]),
    ]
};

impl Pose {
    /// A pose at `from` whose Z axis runs toward `to`: how a bolt, a leg or a
    /// beam is laid between two points.
    pub(in crate::ambient) fn along(from: V3, to: V3) -> Self {
        let z = unit(sub(to, from));
        // Any direction off the axis settles the roll; take the one least like it.
        let off = if z[1].abs() < 0.9 {
            [0., 1., 0.]
        } else {
            [1., 0., 0.]
        };
        let x = unit(cross(off, z));
        Self {
            axes: [x, cross(z, x), z],
            at: from,
        }
    }
}

impl Space {
    /// A box about `pose`'s middle, `half` its size along each of its axes.
    pub(in crate::ambient) fn block(&mut self, pose: &Pose, half: V3, finish: Finish) {
        for (normal, corners) in FACES {
            let corners =
                corners.map(|c| pose.place([c[0] * half[0], c[1] * half[1], c[2] * half[2]]));
            self.plate(&corners, pose.aim(normal), finish);
        }
    }

    /// A flat face with its outline, seen only from the side `normal` looks to.
    pub(in crate::ambient) fn plate(&mut self, corners: &[V3], normal: V3, finish: Finish) {
        if corners.len() < 3 || !self.sees(middle(corners), normal) {
            return;
        }
        self.face(corners, normal, finish.face, finish.ink);
        if finish.edge > 0. {
            let mut rim = corners.to_vec();
            rim.push(corners[0]);
            self.line(&rim, finish.edge, finish.width, finish.ink);
        }
    }

    /// A shape turned about `pose`'s Z axis: `profile` is its radius and height
    /// from one end to the other, and `sides` how many faces go round it. Each
    /// station is ringed where the camera sees it.
    pub(in crate::ambient) fn lathe(
        &mut self,
        pose: &Pose,
        profile: &[(f32, f32)],
        sides: usize,
        finish: Finish,
    ) {
        let sides = sides.max(3);
        let at = |(r, z): (f32, f32), side: usize| {
            pose.place(round(r, TAU * side as f32 / sides as f32, z))
        };
        for pair in profile.windows(2) {
            let (low, high) = (pair[0], pair[1]);
            // The wall leans by how fast the radius changes up it.
            let (rise, run) = (high.1 - low.1, high.0 - low.0);
            let way = if rise < 0. { -1. } else { 1. };
            for side in 0..sides {
                let angle = TAU * (side as f32 + 0.5) / sides as f32;
                let normal = pose.aim(unit(round(rise * way, angle, -run * way)));
                let wall = [
                    at(low, side),
                    at(low, side + 1),
                    at(high, side + 1),
                    at(high, side),
                ];
                if !self.sees(middle(&wall), normal) {
                    continue;
                }
                self.face(&wall, normal, finish.face, finish.ink);
                if finish.edge > 0. {
                    self.line(&wall[..2], finish.edge, finish.width, finish.ink);
                }
            }
        }
        // The last ring has no wall above it to draw it.
        if let (Some(&end), true) = (profile.last(), finish.edge > 0.) {
            self.arc(pose, end, (0., TAU), finish.edge, finish.width, finish.ink);
        }
    }

    /// A ball `r` across from its middle at `at`, ruled with `sides` meridians.
    pub(in crate::ambient) fn ball(&mut self, pose: &Pose, r: f32, sides: usize, finish: Finish) {
        let rings = (sides / 2).max(3);
        let profile: Vec<(f32, f32)> = (0..=rings)
            .map(|ring| {
                let (sin, cos) = (TAU / 2. * ring as f32 / rings as f32).sin_cos();
                (r * sin, -r * cos)
            })
            .collect();
        self.lathe(pose, &profile, sides, finish);
    }

    /// A pipe through `points`, `r` thick at each share of its length, with
    /// `sides` faces round it and a line down each edge the camera sees.
    pub(in crate::ambient) fn pipe(
        &mut self,
        points: &[V3],
        r: impl Fn(f32) -> f32,
        sides: usize,
        finish: Finish,
    ) {
        let Some(last) = points.len().checked_sub(1).filter(|&last| last > 0) else {
            return;
        };
        let sides = sides.max(3);
        // The first ring's roll is carried along the pipe, so it never twists.
        let mut across = Pose::along(points[0], points[1]).aim([1., 0., 0.]);
        let mut rings: Vec<Vec<V3>> = Vec::with_capacity(points.len());
        for (n, &point) in points.iter().enumerate() {
            let way = unit(sub(points[(n + 1).min(last)], points[n.saturating_sub(1)]));
            across = unit(sub(across, scale(way, dot(across, way))));
            let up = cross(way, across);
            let thick = r(n as f32 / last as f32);
            rings.push(
                (0..sides)
                    .map(|side| {
                        let (sin, cos) = (TAU * side as f32 / sides as f32).sin_cos();
                        add(
                            point,
                            add(scale(across, thick * cos), scale(up, thick * sin)),
                        )
                    })
                    .collect(),
            );
        }
        for (n, pair) in rings.windows(2).enumerate() {
            let core = scale(add(points[n], points[n + 1]), 0.5);
            for side in 0..sides {
                let next = (side + 1) % sides;
                let wall = [pair[0][side], pair[0][next], pair[1][next], pair[1][side]];
                let normal = unit(sub(middle(&wall), core));
                if !self.sees(middle(&wall), normal) {
                    continue;
                }
                self.face(&wall, normal, finish.face, finish.ink);
                if finish.edge > 0. {
                    let edge = [wall[0], wall[3]];
                    self.line(&edge, finish.edge, finish.width, finish.ink);
                }
            }
        }
    }

    /// A thin surface `at` samples over two shares, in `cells` each way: a sail,
    /// a sea or a sheet, showing from both sides. `finish.edge` rules the cells.
    pub(in crate::ambient) fn drape(
        &mut self,
        cells: (usize, usize),
        at: impl Fn(f32, f32) -> V3,
        finish: Finish,
    ) {
        let (wide, high) = (cells.0.max(1), cells.1.max(1));
        let knots: Vec<V3> = (0..=high)
            .flat_map(|j| (0..=wide).map(move |i| (i, j)))
            .map(|(i, j)| at(i as f32 / wide as f32, j as f32 / high as f32))
            .collect();
        let knot = |i: usize, j: usize| knots[j * (wide + 1) + i];
        for j in 0..=high {
            for i in 0..=wide {
                if i < wide && j < high {
                    let cell = [
                        knot(i, j),
                        knot(i + 1, j),
                        knot(i + 1, j + 1),
                        knot(i, j + 1),
                    ];
                    self.sheet(&cell, finish.face, finish.ink);
                }
                if finish.edge <= 0. {
                    continue;
                }
                if i < wide {
                    let rule = [knot(i, j), knot(i + 1, j)];
                    self.line(&rule, finish.edge, finish.width, finish.ink);
                }
                if j < high {
                    let rule = [knot(i, j), knot(i, j + 1)];
                    self.line(&rule, finish.edge, finish.width, finish.ink);
                }
            }
        }
    }

    /// The curve `at` in `steps`, cut every `each` of them so its depth, its
    /// haze and its covers change along it.
    pub(in crate::ambient) fn curve(
        &mut self,
        (steps, each): (usize, usize),
        at: impl Fn(f32) -> V3,
        a: f32,
        width: f32,
        ink: Ink,
    ) {
        let (steps, each) = (steps.max(1), each.max(1));
        let points: Vec<V3> = (0..=steps).map(|n| at(n as f32 / steps as f32)).collect();
        for from in (0..steps).step_by(each) {
            self.line(&points[from..=(from + each).min(steps)], a, width, ink);
        }
    }
}
