//! What hangs about Seine's net: the boat over it, its floats and its purse
//! line, and the water with the light coming down through it.

use super::{BACK, FOOT, Haul, Ink, PI, Pose, Space, TAU, V3, clamp, fract, hash, mix, ramp};
use crate::ambient::space::{add, round};

/// The floats along the head of the net, and the rings the purse line runs
/// through along its foot.
const FLOATS: usize = 26;
const RINGS: usize = 14;
/// The hull's stations from its stern to its bow: how far along each one is,
/// half its beam and its draught.
const HULL: [(f32, f32, f32); 6] = [
    (-70., 15., 14.),
    (-44., 21., 23.),
    (-8., 24., 27.),
    (28., 20., 25.),
    (58., 10., 17.),
    (78., 0.5, 4.),
];

impl Haul {
    /// Where the boat lies: across the far side of the floats, afloat. The
    /// strain of the haul heels it over.
    pub(super) fn hull(&self) -> Pose {
        let q = TAU * self.t;
        let strain = self.purse.max(self.up) * (1. - 0.4 * self.up);
        self.view
            .moved([-6., self.surface() + 1.5 * (2. * q).sin(), -88.])
            .turned([0., 1., 0.], 0.28)
            .turned([1., 0., 0.], 0.1 * (2. * q).sin() - 0.2 * strain)
            .turned([0., 0., 1.], 0.03 * (2. * q + 1.).sin())
    }

    /// The boat from below: its planked bottom, its keel and its screw.
    pub(super) fn vessel(&self, space: &mut Space) {
        let hull = self.hull();
        let ink = Ink::Primary;
        let at = |x: f32, down: f32, side: f32| hull.place([x, down, side]);
        // Three strakes a side, from the waterline round to the keel.
        let rib = |(x, wide, deep): (f32, f32, f32), n: usize, side: f32| {
            let (sin, cos) = (PI / 2. * n as f32 / 3.).sin_cos();
            at(x, deep * sin, side * wide * cos)
        };
        for pair in HULL.windows(2) {
            for n in 0..3 {
                for side in [-1., 1.] {
                    let plank = [
                        rib(pair[0], n, side),
                        rib(pair[1], n, side),
                        rib(pair[1], n + 1, side),
                        rib(pair[0], n + 1, side),
                    ];
                    let (sin, cos) = (PI / 2. * (n as f32 + 0.5) / 3.).sin_cos();
                    let normal = hull.aim([0., sin, side * cos]);
                    space.face(&plank, normal, 2.4, ink);
                }
            }
        }
        for side in [-1., 1.] {
            let rim: Vec<V3> = HULL.iter().map(|&h| rib(h, 0, side)).collect();
            space.line(&rim, 1.9, 1.7, ink);
            for n in 1..3 {
                let seam: Vec<V3> = HULL.iter().map(|&h| rib(h, n, side)).collect();
                space.line(&seam, 0.8, 1., ink);
            }
        }
        let keel: Vec<V3> = HULL.iter().map(|&(x, _, deep)| at(x, deep, 0.)).collect();
        space.line(&keel, 2., 1.8, ink);
        let fin = [
            at(-68., 14., 0.),
            at(-28., 25., 0.),
            at(-38., 34., 0.),
            at(-60., 34., 0.),
        ];
        space.sheet(&fin, 2.4, ink);
        let spin = TAU * 24. * self.t;
        for blade in 0..3 {
            let angle = spin + TAU * blade as f32 / 3.;
            let (sin, cos) = angle.sin_cos();
            let (tip, turn) = (9., 3.);
            let blade = [
                at(-75., 21., 0.),
                at(-75., 21. + tip * sin - turn * cos, tip * cos + turn * sin),
                at(-75., 21. + tip * sin + turn * cos, tip * cos - turn * sin),
            ];
            space.sheet(&blade, 2.8, ink);
        }
    }

    /// The floats, the rings at the foot, and the purse line that runs through
    /// them and up to the winch.
    pub(super) fn lines(&self, space: &mut Space) {
        for n in 0..FLOATS {
            let bob = 1.4 * (TAU * (2. * self.t + n as f32 * 3. / FLOATS as f32)).sin();
            let at = add(self.net(TAU * n as f32 / FLOATS as f32, 0.), [0., bob, 0.]);
            let cork: Vec<V3> = (0..8)
                .map(|k| {
                    let (sin, cos) = (TAU * k as f32 / 8.).sin_cos();
                    add(at, [4.6 * cos, 3.4 * sin, 0.])
                })
                .collect();
            space.sheet(&cork, 0.9, Ink::Muted);
            space.dot(add(at, [-1.4, -1., 0.6]), 1.8, 0.7, Ink::Muted);
        }
        let ring = |n: usize| self.net(TAU * (n as f32 + 0.5) / RINGS as f32, FOOT);
        for n in 0..RINGS {
            let at = ring(n);
            let (r, turn) = (3.4, TAU * n as f32 / RINGS as f32);
            let link: Vec<V3> = (0..=8)
                .map(|k| {
                    let (sin, cos) = (TAU * k as f32 / 8.).sin_cos();
                    add(
                        at,
                        [r * cos * turn.cos(), 3. + r * sin, r * cos * turn.sin()],
                    )
                })
                .collect();
            space.line(&link, 0.85, 1.3, Ink::Muted);
        }
        // The line's two ends rise through the net to the boat.
        let taut = ramp(0.08, 0.2, self.t) * (1. - ramp(0.68, 0.76, self.t));
        for (side, from) in [(-1., 9), (1., 11)] {
            let foot = ring(from);
            let head = self.hull().place([10. + 14. * side, 6., 8.]);
            let slack = 26. * (1. - taut);
            let shake = 1.6 * taut * self.purse;
            let at = |f: f32| {
                let sag = (PI * f).sin();
                let hum = shake * sag * (TAU * (20. * self.t + 2. * f)).sin();
                [
                    mix(foot[0], head[0], f) + side * slack * sag + hum,
                    mix(foot[1], head[1], f) + 0.5 * slack * sag,
                    mix(foot[2], head[2], f),
                ]
            };
            space.curve((12, 2), at, 0.6 + 0.35 * taut, 1.7, Ink::Muted);
        }
    }

    /// The water: the underside of the surface running away overhead, the light
    /// that falls through it, and the sand the net's foot stands over.
    pub(super) fn water(&self, space: &mut Space) {
        let q = TAU * self.t;
        let wide = |z: f32| 128. * (340. - z) / 340.;
        for n in 0..11 {
            let z = mix(70., -620., (n as f32 / 10.).powf(1.3));
            for k in 0..3 {
                let own = hash(3 * n + k, 41);
                let middle = wide(z) * (0.68 * k as f32 - 0.8 + 0.3 * own);
                let long = wide(z) * mix(0.4, 0.8, hash(3 * n + k, 43));
                let at = |f: f32| {
                    let wave = 4. * (9. * f + 2. * q + TAU * own).sin();
                    [middle + long * (f - 0.5), self.surface() + wave, z - BACK]
                };
                space.curve((16, 8), |f| self.view.place(at(f)), 0.5, 1.2, Ink::Primary);
            }
        }
        for n in 0..5 {
            let own = |salt| hash(n, salt);
            let x = 230. * ((n as f32 + 0.5) / 5. - 0.5) + 10. * (q + TAU * own(51)).sin();
            let (thick, lean) = (mix(9., 20., own(53)), 34.);
            let deep = self.room * mix(0.5, 0.85, own(55));
            let z = mix(-150., -60., own(57));
            let top = self.surface();
            let side = |f: f32, way: f32| {
                let x = x + lean * f + way * thick * (1. + 1.1 * f);
                self.view.place([x, top + deep * f, z])
            };
            // Each shaft dies away as it goes down.
            for cut in 0..4 {
                let (f, g) = (cut as f32 / 4., (cut + 1) as f32 / 4.);
                let a = (0.36 + 0.12 * (2. * q + TAU * own(59)).sin()) * (1. - 0.9 * f);
                let light = [side(f, -1.), side(f, 1.), side(g, 1.), side(g, -1.)];
                space.sheet(&light, a, Ink::Primary);
            }
        }
        let floor = 0.46 * self.room;
        for n in 0..7 {
            let z = mix(60., -420., (n as f32 / 6.).powf(1.2));
            let at = |f: f32| {
                let x = 2. * wide(z) * (f - 0.5);
                let dune = 5. * (0.03 * x + 1.7 * n as f32).sin() + 2. * (0.11 * x).sin();
                self.view.place([x, floor + dune, z - BACK])
            };
            space.curve((18, 6), at, 0.4, 1.1, Ink::Muted);
        }
        // Silt that lifts where the foot drags over the sand.
        let drag = clamp(1.4 * self.purse * (1. - self.up)) * (1. - ramp(0.6, 0.72, self.t));
        for n in 0..16 {
            let own = |salt| hash(n, salt);
            let since = fract(2. * self.t + own(61));
            let [x, _, z] = self.net(TAU * own(63), FOOT);
            let at = [x + 16. * (own(65) - 0.5), floor - 34. * since, z];
            let a = 0.7 * drag * (PI * since).sin();
            space.dot(at, 2.4 + 3. * since, a, Ink::Muted);
        }
    }

    /// Air the hauled bag throws off as the school boils in it.
    pub(super) fn bubbles(&self, space: &mut Space) {
        for n in 0..18 {
            let own = |salt| hash(n, salt);
            let since = fract(2. * self.t + own(71));
            let from = self.inside(TAU * own(73), mix(0.4, 0.95, own(75)), 0.8);
            let top = self.surface();
            let at = [
                from[0] + 5. * (TAU * (2. * since + own(77))).sin(),
                mix(from[1], top, since),
                from[2],
            ];
            let r = mix(1.4, 3.6, own(79)) * (0.7 + 0.6 * since);
            let a = (PI * since).sin() * (0.25 + 0.2 * self.load + 0.55 * self.up);
            let rim: Vec<V3> = (0..=8)
                .map(|k| add(at, round(r, TAU * k as f32 / 8., 0.)))
                .collect();
            space.line(&rim, a, 1., Ink::Primary);
        }
    }
}
