//! What Pennon's dragon is made of: its jointed body, its head and its tail, the
//! pearl it hunts and the sky it hunts in.

use super::{
    Dragon, Ink, Joint, LONG, PI, Part, Space, TAU, V3, add, clamp, fract, hash, mix, ramp, round,
    scale, sub, unit,
};
use crate::ambient::space::{Finish, dot};

/// The faces round one collar of the body.
const SIDES: usize = 8;
/// The skull's stations from the nape to the nose: how far on each one is, half
/// its width, and how high its crown and its palate stand.
const SKULL: [(f32, f32, f32, f32); 6] = [
    (-10., 11., 10., -7.),
    (2., 16., 14.5, -6.),
    (13., 13., 11., -2.),
    (25., 8.5, 6.5, -1.),
    (34., 9., 7.5, -1.),
    (41., 4., 3., -1.),
];
/// The lower jaw's stations from its hinge: how far on, half its width, and its
/// depth.
const JAW: [(f32, f32, f32); 4] = [(0., 11., 6.), (12., 9.5, 5.5), (25., 7., 4.), (34., 3., 2.)];

impl Dragon {
    /// How many collars the body is jointed into.
    fn collars(&self) -> usize {
        let mut long = 0.;
        let mut last = self.course(0.);
        for n in 1..=24 {
            let next = self.course(LONG * n as f32 / 24.);
            let step = sub(next, last);
            long += dot(step, step).sqrt();
            last = next;
        }
        ((long / (17. * self.k)) as usize).clamp(22, 48)
    }

    /// The body: overlapping collars of scale, each flared over the one behind it,
    /// with a crest down the back and a fin out of either flank.
    pub(super) fn body(&self, space: &mut Space) {
        let count = self.collars();
        let ink = Ink::Primary;
        for n in 0..count {
            let (f, g) = (n as f32 / count as f32, (n + 1) as f32 / count as f32);
            let (fore, aft) = (self.joint(f), self.joint(g));
            let lit = self.lit(f);
            let (r, flare) = (0.8 * self.thick(f), 1.12 * self.thick(g));
            let ring = |joint: &Joint, r: f32, side: usize| {
                let [x, y, _] = round(r, TAU * side as f32 / SIDES as f32, 0.);
                joint.place(0., x, y)
            };
            let core = scale(add(fore.at, aft.at), 0.5);
            let face = 0.62 + 0.2 * self.load + 0.6 * lit;
            for side in 0..SIDES {
                let wall = [
                    ring(&fore, r, side),
                    ring(&fore, r, side + 1),
                    ring(&aft, flare, side + 1),
                    ring(&aft, flare, side),
                ];
                let middle = scale(add(add(wall[0], wall[1]), add(wall[2], wall[3])), 0.25);
                let normal = unit(sub(middle, core));
                if !space.sees(middle, normal) {
                    continue;
                }
                space.face(&wall, normal, face, ink);
                space.line(&wall[2..], 0.6 + 0.35 * lit, 1.3, ink);
            }
            self.fins(space, (&fore, &aft), f, n);
        }
        // The swallowed light, glowing through the scales as it goes down.
        let front = self.swallowed();
        let shown = ramp(-0.04, 0.04, front) * (1. - ramp(0.95, 1.08, front));
        if shown > 0. {
            let down = clamp(front);
            let glow = self.thick(down) + 9. * self.k;
            space.inside(|space| {
                space.lamp(self.joint(down).at, 1.15 * glow, 0.75 * shown, Ink::Muted);
            });
        }
    }

    /// The crest and the fins of one collar. They lie back as it flies and open as
    /// the light passes under them.
    fn fins(&self, space: &mut Space, (fore, aft): (&Joint, &Joint), down: f32, n: usize) {
        let lit = self.lit(down);
        let r = self.thick(down);
        let beat = 0.12 * (TAU * (4. * self.t - 5. * down)).sin();
        let spine = [
            fore.place(0., 0., 0.85 * r),
            aft.place(-0.25 * r, 0., r * (1.75 + 0.4 * lit)),
            aft.place(0., 0., 1.05 * r),
        ];
        space.sheet(&spine, 0.7 + 0.5 * lit, Ink::Muted);
        space.line(&spine, 0.7, 1.1, Ink::Muted);
        // Every other collar has a pair of fins.
        if !n.is_multiple_of(2) {
            return;
        }
        for side in [-1., 1.] {
            let reach = r * (1.85 + 0.25 * self.load + 0.45 * lit + beat);
            let fin = [
                fore.place(0.2 * r, side * 0.8 * r, 0.1 * r),
                aft.place(-0.5 * r, side * reach, r * (0.1 + 2. * beat)),
                aft.place(-0.15 * r, side * 1.35 * r, 0.),
                aft.place(-0.5 * r, side * 0.95 * r, -0.1 * r),
            ];
            space.sheet(&fin, 0.6 + 0.6 * lit, Ink::Muted);
            space.line(&fin[..3], 0.72 + 0.25 * lit, 1.2, Ink::Muted);
        }
    }

    /// The head: a skull and a jaw that opens for the pearl, with horns, whiskers
    /// and a mane that stream back from it.
    pub(super) fn head(&self, space: &mut Space) {
        let joint = self.joint(0.);
        let k = 1.5 * self.k;
        let at = |on: f32, out: f32, up: f32| joint.place(k * on, k * out, k * up);
        let ink = Ink::Primary;
        let gape = self.gape();
        // The skull tips back as the jaw drops, so the mouth opens both ways.
        let tilt = |on: f32, up: f32, by: f32| {
            let (sin, cos) = by.sin_cos();
            (on * cos - up * sin, on * sin + up * cos)
        };
        let skull = |on: f32, out: f32, up: f32| {
            let (on, up) = tilt(on, up, 0.3 * gape);
            at(on, out, up)
        };
        let rib = |(on, wide, high, low): (f32, f32, f32, f32)| {
            [
                (wide * 0.95, low),
                (wide, 0.45 * high),
                (0.5 * wide, high),
                (-0.5 * wide, high),
                (-wide, 0.45 * high),
                (-wide * 0.95, low),
            ]
            .map(|(out, up)| skull(on, out, up))
        };
        for pair in SKULL.windows(2) {
            let (aft, fore) = (rib(pair[0]), rib(pair[1]));
            let core = scale(add(skull(pair[0].0, 0., 2.), skull(pair[1].0, 0., 2.)), 0.5);
            for n in 0..6 {
                let next = (n + 1) % 6;
                let wall = [aft[n], fore[n], fore[next], aft[next]];
                let middle = scale(add(add(wall[0], wall[1]), add(wall[2], wall[3])), 0.25);
                let normal = unit(sub(middle, core));
                if space.sees(middle, normal) {
                    space.face(&wall, normal, 1.15, ink);
                    space.line(&wall[..2], 0.75, 1.3, ink);
                    space.line(&wall[1..3], 0.6, 1.1, ink);
                }
            }
        }
        let jaw = |on: f32, out: f32, up: f32| {
            let (on, up) = tilt(on, up, -0.62 * gape);
            at(on + 1., out, up - 3.)
        };
        for pair in JAW.windows(2) {
            let (aft, fore) = (pair[0], pair[1]);
            let lip = |(on, wide, _): (f32, f32, f32), side: f32| jaw(on, side * wide, 0.);
            let chin = |(on, _, deep): (f32, f32, f32)| jaw(on, 0., -deep);
            let floor = [lip(aft, -1.), lip(fore, -1.), lip(fore, 1.), lip(aft, 1.)];
            space.sheet(&floor, 0.7, Ink::Muted);
            for side in [-1., 1.] {
                space.sheet(
                    &[lip(aft, side), lip(fore, side), chin(fore), chin(aft)],
                    0.9,
                    ink,
                );
                space.line(&[lip(aft, side), lip(fore, side)], 0.8, 1.4, ink);
            }
        }
        for side in [-1., 1.] {
            for (on, wide, long) in [(36., 6., 6.5), (29., 8., 4.5), (22., 8.4, 4.)] {
                let fang = |on: f32, up: f32| skull(on, side * wide, up);
                space.sheet(
                    &[
                        fang(on - 1.8, -1.),
                        fang(on + 1.8, -1.),
                        fang(on, -1. - long),
                    ],
                    1.3,
                    ink,
                );
                let tooth = |on: f32, up: f32| jaw(on, side * 0.82 * wide, up);
                space.sheet(
                    &[
                        tooth(on - 6., 0.),
                        tooth(on - 3., 0.),
                        tooth(on - 4.5, 0.75 * long),
                    ],
                    1.1,
                    ink,
                );
            }
            // A brow over a burning eye.
            let eye = skull(14., side * 9.8, 8.2);
            space.lamp(eye, 9. * k, 0.8, Ink::Muted);
            space.dot(eye, 4.4 * k, 1., Ink::Muted);
            space.line(
                &[
                    skull(22., side * 8., 7.6),
                    skull(14., side * 11., 12.),
                    skull(3., side * 14., 15.),
                ],
                0.9,
                2.,
                ink,
            );
            space.dot(skull(36., side * 4.4, 6.6), 3. * k, 0.8, ink);
        }
        self.trimmings(space, &joint, k);
    }

    /// What streams back from the head.
    fn trimmings(&self, space: &mut Space, joint: &Joint, k: f32) {
        let q = TAU * self.t;
        let at = |on: f32, out: f32, up: f32| joint.place(k * on, k * out, k * up);
        let bone = Finish {
            ink: Ink::Primary,
            face: 0.9,
            edge: 0.5,
            width: 1.1,
        };
        for side in [-1., 1.] {
            let horn: Vec<V3> = (0..=6)
                .map(|n| {
                    let f = n as f32 / 6.;
                    at(
                        -2. - 34. * f,
                        side * (8. + 13. * (PI * 0.7 * f).sin()),
                        13. + 17. * f * f + 3. * f,
                    )
                })
                .collect();
            space.pipe(&horn, |f| k * mix(3.4, 0.5, f), 5, bone);
            let tine = [horn[2], add(horn[3], scale(joint.back, 9. * k))];
            space.line(&tine, 0.8, 1.8, Ink::Primary);
            // A whisker from the snout, long and slow.
            let whisker = |f: f32| {
                let wave = 9. * f * (2. * q - 5. * f + side).sin();
                at(
                    34. - 78. * f * f + 12. * f,
                    side * (8. + 30. * f.sqrt() + wave),
                    4. + 0.7 * wave,
                )
            };
            space.curve((16, 4), whisker, 0.72, 1.4, Ink::Muted);
        }
        for n in 0..9 {
            let own = |salt| hash(n, salt);
            let turn = mix(-0.9, 1.9, own(31)) * PI / 2. * if n % 2 == 0 { 1. } else { -1. };
            let long = mix(26., 46., own(33));
            let lock = |f: f32, wide: f32| {
                let wave = 5. * f * (3. * q - 4. * f + TAU * own(35)).sin();
                let r = 11. + 9. * (PI * 0.8 * f).sin() + wave;
                let angle = PI / 2. + turn * 0.7 + wide * 0.22 * (1. - f);
                at(-6. - long * f, r * angle.cos(), r * angle.sin())
            };
            for step in 0..3 {
                let (f, g) = (step as f32 / 3., (step + 1) as f32 / 3.);
                space.sheet(
                    &[lock(f, -1.), lock(f, 1.), lock(g, 1.), lock(g, -1.)],
                    0.55,
                    Ink::Muted,
                );
            }
            space.curve((6, 3), |f| lock(f, 0.), 0.5, 1.1, Ink::Muted);
        }
    }

    /// The tail: ribbons that run on along the course behind the body.
    pub(super) fn tail(&self, space: &mut Space) {
        const RIBBONS: usize = 5;
        const STEPS: usize = 8;
        for n in 0..RIBBONS {
            let fan = n as f32 / (RIBBONS - 1) as f32 - 0.5;
            let long = mix(0.09, 0.13, 1. - 2. * fan.abs()) / LONG;
            let at = |f: f32, edge: f32| {
                let joint = self.joint(1. + long * f);
                let wave = 3.5 * f * (TAU * (4. * self.t - 1.2 * f + 0.17 * n as f32)).sin();
                let wide = 2.6 * edge * (PI * mix(0.25, 1., f)).sin();
                joint.place(0., self.k * (44. * fan * f + wave + wide), self.k * wave)
            };
            let lit = self.lit(1.05);
            for step in 0..STEPS {
                let (f, g) = (step as f32 / STEPS as f32, (step + 1) as f32 / STEPS as f32);
                let cell = [at(f, -1.), at(f, 1.), at(g, 1.), at(g, -1.)];
                space.sheet(&cell, 0.7 + 0.5 * lit, Ink::Muted);
            }
            space.curve((STEPS, 2), |f| at(f, 1.), 0.6 + 0.3 * lit, 1.2, Ink::Muted);
        }
    }

    /// Where the pearl is: ahead on the course, or between the jaws.
    pub(super) fn prize(&self) -> V3 {
        let joint = self.on_course(self.t + self.lead(), 0.);
        let mouth = joint.place(40. * self.k, 0., -6. * self.k);
        let free = ramp(0.01, 0.06, self.lead());
        let bob = free * 7. * self.k * (TAU * 5. * self.t).sin();
        add(mouth, scale(joint.flank, bob))
    }

    /// The pearl, burning, and the sparks it sheds along the course.
    pub(super) fn pearl(&self, space: &mut Space) {
        // It is out of sight while the dragon has it.
        let held = ramp(super::CAUGHT, super::CAUGHT + 0.04, self.t)
            * (1. - ramp(super::LOOSED - 0.03, super::LOOSED, self.t));
        let a = 1. - held;
        if a <= 0. {
            return;
        }
        let at = self.prize();
        let (r, q) = (7.5 * self.k, TAU * self.t);
        space.lamp(at, 4.2 * r, 0.75 * a, Ink::Muted);
        for (size, lift, face) in [(1., 0., 0.8), (0.62, 0.3, 0.7), (0.3, 0.6, 1.2)] {
            let disc: Vec<V3> = (0..=14)
                .map(|n| {
                    let [x, y, _] = round(size * r, TAU * n as f32 / 14., 0.);
                    add(at, [x - 0.3 * lift * r, y - 0.35 * lift * r, r + lift])
                })
                .collect();
            space.sheet(&disc, face * a, Ink::Muted);
            if size == 1. {
                space.line(&disc, a, 1.5, Ink::Muted);
            }
        }
        for n in 0..5 {
            let angle = TAU * n as f32 / 5. + 2. * q;
            let lick = r * (1.9 + 0.5 * (7. * q + 2. * n as f32).sin());
            let flame = [
                add(at, round(1.1 * r, angle - 0.32, 0.)),
                add(at, round(lick, angle + 0.45, 0.)),
                add(at, round(1.1 * r, angle + 0.32, 0.)),
            ];
            space.sheet(&flame, 0.9 * a, Ink::Muted);
            space.line(&flame, 0.8 * a, 1.1, Ink::Muted);
        }
        for n in 0..12 {
            let since = fract(3. * self.t + n as f32 / 12.);
            let path = self.on_course(self.t + self.lead() - 0.05 * since, 0.);
            let drift = 12. * since * (hash(n, 41) - 0.5);
            let spark = path.place(40. * self.k, drift, 14. * since * (hash(n, 43) - 0.5));
            let free = clamp(self.lead() / 0.05);
            space.dot(
                spark,
                2.4 * (1. - 0.5 * since),
                a * free * (1. - since),
                Ink::Muted,
            );
        }
    }

    /// The sky: curled clouds at many depths that drift across, and the wind.
    pub(super) fn sky(&self, space: &mut Space) {
        const CLOUDS: i32 = 11;
        let (wide, high) = self.half;
        space.part(Part::Atmosphere, |space| {
            for n in 0..CLOUDS {
                let own = |salt| hash(n, salt);
                let z = mix(-420., -130., own(51));
                let away = (340. - z) / 340.;
                let r = mix(20., 34., own(53)) * away.sqrt();
                let edge = wide * away + 2.6 * r;
                let across = fract(self.t + own(55));
                let y = high * away * (2. * (n as f32 + own(57)) / CLOUDS as f32 - 1.);
                curl(space, [edge * (1. - 2. * across), y, z], r, n);
            }
            for n in 0..14 {
                let own = |salt| hash(n, salt);
                let z = mix(-240., 40., own(61));
                let away = (340. - z) / 340.;
                let since = fract(self.t * (2 + n % 2) as f32 + own(63));
                let x = 1.4 * wide * away * (1. - 2. * since);
                let y = high * away * (2. * own(65) - 1.);
                let long = mix(10., 26., own(67));
                space.line(
                    &[[x, y, z], [x + long, y, z]],
                    0.5 * (PI * since).sin(),
                    1.,
                    Ink::Primary,
                );
            }
        });
    }
}

/// A cloud drawn as a scroll: two curls over a long flat foot.
fn curl(space: &mut Space, at: V3, r: f32, seed: i32) {
    let way = if seed % 2 == 0 { 1. } else { -1. };
    for (x, size, turns) in [(-0.75, 0.62, 1.35), (0.45, 0.9, 1.6)] {
        let scroll: Vec<V3> = (0..=18)
            .map(|n| {
                let f = n as f32 / 18.;
                let out = size * r * (1. - 0.82 * f);
                let angle = PI + TAU * turns * f;
                let [dx, dy, _] = round(out, angle, 0.);
                add(at, [way * (x * r + dx), dy, 0.])
            })
            .collect();
        space.sheet(&scroll[..11], 0.34, Ink::Muted);
        space.line(&scroll[..10], 0.95, 1.3, Ink::Muted);
        space.line(&scroll[9..], 0.95, 1.2, Ink::Muted);
    }
    for (drop, from, to) in [(0.18, -1.9, 1.7), (0.42, -1.1, 2.3)] {
        let line = [from, to].map(|x| add(at, [way * x * r, drop * r, 0.]));
        space.line(&line, 0.8, 1.2, Ink::Muted);
    }
}
