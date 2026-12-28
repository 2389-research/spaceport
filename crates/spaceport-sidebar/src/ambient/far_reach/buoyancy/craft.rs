//! What Buoyancy's craft is built of: its bags of silk, the gondola with its
//! burner and its sandbags, and the sky it climbs through.

use super::{
    Bag, DROPPED, Flight, Ink, PI, Part, Space, TAU, V3, add, fract, hash, mix, ramp, scale, sub,
    unit,
};
use crate::ambient::space::{Finish, Pose, cross, round};

/// The puffs the cloud deck is laid from.
const PUFFS: i32 = 30;
/// The sandbags along the gondola's rail.
const SANDBAGS: usize = 8;

impl Flight {
    /// One bag: its shaded round, the seams of its gores turning with it, its
    /// neck and its line down to the hoop.
    pub(super) fn silk(&self, space: &mut Space, bag: &Bag, fine: bool) {
        let ink = Ink::Primary;
        let way = bag.way;
        // The outline is square to the viewer, along the way the bag leans.
        let up = unit([way[0], way[1], 0.]);
        let across = [-up[1], up[0], 0.];
        let steps = if fine { 18 } else { 13 };
        // Each round is laid over the front of the bag, and drawn that much
        // smaller for standing nearer.
        let outline = |size: f32, off: V3| -> Vec<V3> {
            let off = add(off, [0., 0., 0.95 * bag.r]);
            let size = size * (1. - off[2] / 340.);
            (0..=steps)
                .map(|n| {
                    let (along, out) = bag.silk(TAU * n as f32 / steps as f32);
                    let p = add(scale(up, size * along), scale(across, size * out));
                    add(add(bag.at, p), off)
                })
                .collect()
        };
        let r = bag.r;
        // The burner lights the bags from below, the lowest ones most.
        let near = 1. - ramp(20., 0.5 * self.room, bag.tied[1] - bag.at[1]);
        let heat = self.burn * (0.25 + 0.5 * near);
        let body = 0.26 + 0.1 * self.load + 0.22 * heat;
        space.sheet(&outline(1., [0.; 3]), body, ink);
        space.sheet(&outline(0.74, [-0.16 * r, -0.17 * r, 0.02 * r]), 0.13, ink);
        if fine {
            space.sheet(&outline(0.36, [-0.32 * r, -0.36 * r, 0.04 * r]), 0.22, ink);
        }
        if heat > 0.02 {
            let under = outline(0.62, scale(up, -0.42 * r));
            space.sheet(&under, 0.5 * heat, Ink::Muted);
        }
        let rim = outline(1., [0.; 3]);
        space.line(&rim, 0.6 + 0.2 * heat, 1.4, ink);
        let side = unit(cross(way, [0., 0., 1.]));
        let front = cross(side, way);
        let gores = if fine { 7 } else { 4 };
        for n in 0..gores {
            let (sin, cos) = (bag.spin / gores as f32 + TAU * n as f32 / gores as f32).sin_cos();
            // Only a seam on the near half of the bag is seen.
            if sin < 0.05 {
                continue;
            }
            let out = add(scale(side, cos), scale(front, sin));
            let seam = |f: f32| {
                let (along, wide) = bag.silk(PI * mix(0.04, 1., f));
                add(bag.at, add(scale(way, along), scale(out, wide)))
            };
            space.line(
                &(0..=8).map(|n| seam(n as f32 / 8.)).collect::<Vec<_>>(),
                0.3,
                1.,
                ink,
            );
        }
        let neck = bag.neck();
        let flare = |s: f32| add(neck, add(scale(way, -0.16 * r), scale(across, 0.1 * r * s)));
        space.sheet(&[neck, flare(-1.), flare(1.)], 0.6, ink);
        let sag = (1. - bag.full) * 12.;
        let line = |f: f32| {
            let p = add(scale(neck, 1. - f), scale(bag.tied, f));
            add(p, [0., sag * (PI * f).sin(), 0.])
        };
        space.curve((6, 3), line, 0.34, 1., Ink::Muted);
    }

    /// The iron weight that holds a blocked bag down.
    pub(super) fn weight(&self, space: &mut Space, bag: &Bag) {
        let from = bag.neck();
        let swing = 0.3 * (TAU * (2. * self.t + bag.spin / TAU)).sin();
        let long = 0.5 * bag.r;
        let hung = add(from, [long * swing, long, 6.]);
        space.line(&[from, hung], 0.7, 1.3, Ink::Muted);
        let r = 0.36 * bag.r;
        let pose = Pose::FRONT
            .standing_at(add(hung, [0., r, 0.]))
            .turned([0., 1., 0.], 0.6 + swing)
            .turned([1., 0., 0.], PI / 2.);
        let iron = Finish {
            ink: Ink::Muted,
            face: 0.6,
            edge: 0.6,
            width: 1.1,
        };
        space.lathe(&pose, &[(1.15 * r, -r), (0.6 * r, r)], 6, iron);
    }

    /// The gondola under its hoop: a wicker hull with a rail, the burner over it
    /// and the sandbags round it.
    pub(super) fn gondola(&self, space: &mut Space) {
        let hoop = self.hoop();
        let tip = 0.12 * (TAU * (self.t - 0.1)).sin() + 0.07 * self.surge(0.14);
        let pose = self
            .view
            .moved(hoop)
            .turned([0., 0., 1.], tip)
            .turned([1., 0., 0.], PI / 2.);
        // The gondola's own axis runs up through the hoop.
        let at = |r: f32, angle: f32, down: f32| pose.place(round(r, angle, -down));
        let deep = 0.13 * self.room;
        let k = (self.room / 440.).clamp(0.7, 1.1);
        let ink = Ink::Primary;
        space.arc(&pose, (15. * k, 0.), (0., TAU), 0.7, 1.7, ink);
        for n in 0..6 {
            let angle = TAU * n as f32 / 6.;
            space.line(
                &[at(15. * k, angle, 0.), at(27. * k, angle, deep)],
                0.42,
                1.,
                Ink::Muted,
            );
        }
        let wicker = Finish {
            ink,
            face: 0.75,
            edge: 0.5,
            width: 1.3,
        };
        let hull = [(9., 36.), (19., 30.), (26., 17.), (28., 3.), (30., 0.)];
        let hull = hull.map(|(r, down)| (k * r, -(deep + k * down)));
        space.lathe(&pose, &hull, 10, wicker);
        // Ports along the hull, lit by the burner.
        space.part(Part::Hud, |space| {
            for n in 0..10 {
                let angle = TAU * (n as f32 + 0.5) / 10.;
                let port = at(28. * k, angle, deep + 9. * k);
                if space.sees(port, pose.aim(round(1., angle, 0.))) {
                    space.dot(port, 4.2 * k, 0.55 + 0.35 * self.burn, Ink::Muted);
                }
            }
        });
        // Two of the crew at the rail.
        for (n, angle) in [0.9f32, 2.3].into_iter().enumerate() {
            let bow = 2. * (2. * TAU * self.t + n as f32).sin();
            let foot = at(17. * k, angle, deep);
            let head = at(17. * k + bow, angle, deep - 15. * k);
            space.line(&[foot, head], 0.75, 3.4 * k, ink);
            space.dot(head, 6. * k, 0.85, ink);
        }
        self.burner(space, &pose, deep, k);
        self.sandbags(space, &pose, deep, k);
        // A trail rope that streams as the craft climbs.
        let trail = |f: f32| {
            let wave = 9. * f * (TAU * (2. * self.t - f)).sin();
            let r = k * 7. + wave;
            at(r, 0.5, deep + k * 36. + f * 0.16 * self.room)
        };
        space.curve((12, 3), trail, 0.5, 1.3, Ink::Muted);
    }

    /// The burner on its frame, and its flame up into the cluster.
    fn burner(&self, space: &mut Space, pose: &Pose, deep: f32, k: f32) {
        let at = |x: f32, y: f32, up: f32| pose.place([x, y, up - deep]);
        let mouth = 0.55 * deep;
        for side in [-1., 1.] {
            space.line(
                &[at(24. * k * side, 0., 0.), at(5. * k * side, 0., mouth)],
                0.6,
                1.5,
                Ink::Primary,
            );
        }
        let pot = Finish {
            ink: Ink::Primary,
            face: 0.7,
            edge: 0.6,
            width: 1.2,
        };
        let stand = pose.moved([0., 0., mouth - deep]);
        space.lathe(&stand, &[(4. * k, -4. * k), (6. * k, 4. * k)], 7, pot);
        // A pilot light stays in when the burner is out.
        let lick = 0.8 + 0.2 * (9. * TAU * self.t).sin();
        let fire = (0.14 + 0.1 * self.load + self.burn) * lick;
        let tall = fire * 0.17 * self.room;
        for (wide, high, a) in [(9., 1., 0.4), (5.5, 0.72, 0.6), (2.6, 0.4, 0.9)] {
            let flame: Vec<V3> = (0..=12)
                .map(|n| {
                    let f = n as f32 / 12.;
                    let (side, up) = if f < 0.5 {
                        (-1., 2. * f)
                    } else {
                        (1., 2. - 2. * f)
                    };
                    let bulge = (PI * up.powf(0.6)).sin() + 0.35 * (1. - up);
                    let flick = 2.5 * up * (TAU * (7. * self.t - up)).sin();
                    let p = at(0., 0., mouth + 4. * k + high * tall * up);
                    add(
                        p,
                        [
                            side * k * wide * bulge * (0.5 + 0.5 * self.burn) + flick,
                            0.,
                            0.,
                        ],
                    )
                })
                .collect();
            space.inside(|space| space.sheet(&flame, a, Ink::Muted));
        }
        space.lamp(
            at(0., 0., mouth + 0.4 * tall),
            14. + 28. * self.burn,
            0.3 + 0.35 * self.burn,
            Ink::Muted,
        );
    }

    /// The sandbags on the rail. Half of them are cut loose one after another and
    /// fall away, and are hauled up again before the loop closes.
    fn sandbags(&self, space: &mut Space, pose: &Pose, deep: f32, k: f32) {
        for n in 0..SANDBAGS {
            let angle = TAU * (n as f32 + 0.25) / SANDBAGS as f32;
            let hook = pose.place(round(30. * k, angle, -deep - 2. * k));
            let since = self.t - DROPPED - 0.012 * n as f32;
            let loosed = n.is_multiple_of(2) && since > 0.;
            let back = ramp(0.9, 0.98, self.t);
            let fell = if loosed { 5_200. * since * since } else { 0. };
            if loosed && back <= 0. {
                let drop = add(hook, [0., 9. * k + fell, 0.]);
                self.sack(space, drop, k, 0.7);
                // The sand it spills.
                for grain in 0..4 {
                    let late = (since - 0.008 * (grain + 1) as f32).max(0.);
                    let x = 9. * (hash(grain, n as i32) - 0.5);
                    let p = add(hook, [x, 9. * k + 5_200. * late * late, 0.]);
                    space.dot(p, 1.8, 0.6 * (1. - ramp(0.1, 0.2, since)), Ink::Muted);
                }
                continue;
            }
            let shown = if loosed { back } else { 1. };
            space.line(
                &[hook, add(hook, [0., 5. * k, 0.])],
                0.6 * shown,
                1.,
                Ink::Muted,
            );
            self.sack(space, add(hook, [0., 9. * k, 0.]), k, 0.7 * shown);
        }
    }

    fn sack(&self, space: &mut Space, at: V3, k: f32, a: f32) {
        let shape = [
            (-1.6, -5.),
            (1.6, -5.),
            (4.2, 1.),
            (3.4, 5.),
            (-3.4, 5.),
            (-4.2, 1.),
            (-1.6, -5.),
        ];
        let shape = shape.map(|(x, y)| add(at, [k * x, k * y, 0.]));
        space.sheet(&shape, 0.8 * a, Ink::Muted);
        space.line(&shape, a, 1.1, Ink::Muted);
    }

    /// How far below the craft the cloud deck lies: overhead as the loop opens,
    /// then a floor under it, then left behind.
    pub(super) fn deck(&self) -> f32 {
        let t = self.t;
        const CLEAR: f32 = 760.;
        -CLEAR
            + (CLEAR - 170.) * ramp(0., 0.26, t)
            + 340. * ramp(0.2, 0.54, t)
            + 30. * ramp(0.5, 0.8, t)
            + (CLEAR - 200.) * ramp(0.68, 1., t)
    }

    /// The cloud deck and the other craft far off.
    pub(super) fn sky(&self, space: &mut Space) {
        let q = TAU * self.t;
        let deck = self.deck();
        space.part(Part::Atmosphere, |space| {
            for n in 0..PUFFS {
                let own = |salt| hash(n, salt);
                let z = mix(-520., 90., (n as f32 + own(21)) / PUFFS as f32);
                let away = (340. - z) / 340.;
                let x = 250. * away * (own(22) - 0.5) + 16. * (q + TAU * own(23)).sin();
                let wide = mix(34., 62., own(24));
                let at = self.view.place([x, deck + 14. * (own(25) - 0.5), z]);
                puff(space, at, wide, n);
            }
        });
        for n in 0..3 {
            let own = |salt| hash(n, salt);
            let x = [-150., 170., 60.][n as usize] + 14. * (q + n as f32).sin();
            let rise = fract(self.t + own(31));
            let y = mix(330., -330., rise);
            let a = (PI * rise).sin();
            let at = self.view.place([x, y, -330. - 40. * n as f32]);
            far_craft(space, at, 25., a);
        }
    }
}

/// A heap of cloud, `wide` to either side: billows over a shallow round base.
fn puff(space: &mut Space, at: V3, wide: f32, seed: i32) {
    const STEPS: usize = 20;
    let swell = |f: f32| (PI * f).sin().max(0.).sqrt();
    let mut rim: Vec<V3> = (0..=STEPS)
        .map(|n| {
            let f = n as f32 / STEPS as f32;
            let lobes = ((3.4 * f + 0.4 * hash(seed, 41)) * PI).sin().abs().sqrt();
            let high = wide * swell(f) * (0.16 + 0.26 * lobes);
            add(at, [wide * (2. * f - 1.), -high, 0.])
        })
        .collect();
    for run in [&rim[..=STEPS / 2], &rim[STEPS / 2..]] {
        space.line(run, 0.5, 1.2, Ink::Muted);
    }
    rim.extend((1..8).map(|n| {
        let f = 1. - n as f32 / 8.;
        add(at, [wide * (2. * f - 1.), 0.13 * wide * swell(f), 0.])
    }));
    space.sheet(&rim, 0.26, Ink::Muted);
}

/// Another craft of the same make, too far off to carry a mark.
fn far_craft(space: &mut Space, at: V3, r: f32, a: f32) {
    let bags = [
        (-0.6, -0.1),
        (0.6, -0.15),
        (0., -0.7),
        (0.05, 0.1),
        (-0.5, -1.),
        (0.55, -1.05),
    ];
    let car = add(at, [0., 2.6 * r, 0.]);
    for (x, y) in bags {
        let middle = add(at, [x * r, y * r, 0.]);
        let rim: Vec<V3> = (0..=12)
            .map(|n| add(middle, round(0.5 * r, TAU * n as f32 / 12., 0.)))
            .collect();
        space.sheet(&rim, 0.5 * a, Ink::Primary);
        space.line(&rim, 1.1 * a, 1., Ink::Primary);
        space.line(
            &[add(middle, [0., 0.5 * r, 0.]), car],
            0.7 * a,
            1.,
            Ink::Muted,
        );
    }
    let half = [0.3 * r, 0.2 * r];
    let hull = [
        sub(car, [half[0], 0., 0.]),
        add(car, [half[0], 0., 0.]),
        add(car, [0.6 * half[0], 2. * half[1], 0.]),
        add(car, [-0.6 * half[0], 2. * half[1], 0.]),
    ];
    space.sheet(&hull, 1.2 * a, Ink::Primary);
}
