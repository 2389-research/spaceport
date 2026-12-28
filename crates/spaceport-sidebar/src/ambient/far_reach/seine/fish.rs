//! One fish of Seine's catch: a body bent by its own swimming, lit on whichever
//! flank the viewer sees.

use super::{Ink, PI, Space, V3, mix, unit};
use crate::ambient::space::{add, cross, scale};

/// The stations down a body from the nose to the root of the tail, and how deep
/// it is at each, as shares of its length.
const BODY: [(f32, f32); 6] = [
    (0., 0.01),
    (0.12, 0.1),
    (0.32, 0.17),
    (0.52, 0.15),
    (0.7, 0.085),
    (0.84, 0.035),
];

pub(super) struct Fish {
    pub(super) at: V3,
    /// The way it swims.
    pub(super) way: V3,
    pub(super) long: f32,
    /// Where it is in the beat of its tail, and how far that bends it.
    pub(super) beat: f32,
    pub(super) bend: f32,
}

impl Fish {
    /// The fish's own axes: along it, down it, and out of its flank.
    fn axes(&self) -> (V3, V3, V3) {
        let along = unit(self.way);
        let flank = unit(cross(along, [0., 1., 0.]));
        let down = unit(cross(flank, along));
        let down = if down[1] < 0. { scale(down, -1.) } else { down };
        (along, down, flank)
    }

    /// The point `back` of its length from the nose, `down` from the spine and
    /// `out` of the flank.
    fn point(&self, back: f32, down: f32, out: f32) -> V3 {
        let (along, below, flank) = self.axes();
        // The wave grows toward the tail.
        let wave = self.bend * back * back * (self.beat - 3.2 * back).sin();
        let l = self.long;
        let p = add(self.at, scale(along, l * (0.36 - back)));
        add(
            p,
            add(scale(below, l * down), scale(flank, l * (out + wave))),
        )
    }

    /// The middle of the flank the viewer sees, where a mark is carried.
    pub(super) fn side(&self) -> V3 {
        add(self.point(0.34, 0., 0.), [0., 0., 0.12 * self.long])
    }

    /// Draws the fish, `whole` or as one of a school of small ones.
    pub(super) fn draw(&self, space: &mut Space, whole: bool) {
        let ink = if whole { Ink::Primary } else { Ink::Muted };
        let tail = |down: f32, back: f32| self.point(back, down, 0.);
        let fork = [
            self.point(0.82, 0., 0.),
            tail(-0.16, 1.08),
            tail(0., 0.97),
            tail(0.16, 1.08),
        ];
        let edge = |way: f32| BODY.map(|(back, deep)| self.point(back, way * deep, 0.));
        let (top, belly) = (edge(-1.), edge(1.));
        if !whole {
            let outline: Vec<V3> = top.into_iter().chain(belly.into_iter().rev()).collect();
            space.sheet(&outline, 0.6, ink);
            space.sheet(&fork, 0.55, ink);
            space.line(&top, 0.6, 1., ink);
            return;
        }
        // Only the flank turned to the viewer is drawn.
        let near = if self.axes().2[2] < 0. { -1. } else { 1. };
        for (n, pair) in BODY.windows(2).enumerate() {
            let ridge = |(back, deep): (f32, f32)| self.point(back, 0.1 * deep, near * 0.5 * deep);
            let (front, rear) = (ridge(pair[0]), ridge(pair[1]));
            space.sheet(&[top[n], top[n + 1], rear, front], 1., ink);
            space.sheet(&[front, rear, belly[n + 1], belly[n]], 0.85, ink);
        }
        space.sheet(&fork, 0.6, ink);
        let rim: Vec<V3> = top
            .into_iter()
            .chain([fork[1], fork[2], fork[3]])
            .chain(belly.into_iter().rev())
            .collect();
        space.line(&rim, 0.75, 1.2, ink);
        let sail = [0.24, 0.36, 0.6].map(|back| {
            let high = 0.15 + 0.12 * (PI * (back - 0.2) / 0.5).sin();
            self.point(back, -high, 0.)
        });
        let root = self.point(0.58, -0.12, 0.);
        space.sheet(&[sail[0], sail[1], sail[2], root], 0.5, ink);
        let gill = [-0.1, 0., 0.1]
            .map(|down: f32| self.point(mix(0.2, 0.17, 10. * down.abs()), down, near * 0.07));
        space.line(&gill, 0.5, 1., ink);
        space.dot(
            self.point(0.09, -0.02, near * 0.05),
            0.06 * self.long,
            0.9,
            ink,
        );
    }
}
