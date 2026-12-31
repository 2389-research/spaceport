//! Xenotype: a living specimen turning in a scanner. Its four wings beat, its
//! heart drives light down a cord, and its tendrils trail. A scan plane rides
//! four rails up and down through it, and where the plane stands the animal is
//! cut: the two halves draw apart, the lips of the cut burn, and the section
//! across the body lies open with the organs in it.
//!
//! The animal is laid out about its own spine, the Y axis, and the plane is
//! level with it, so one test of height says which side of the cut a point is
//! on. Every surface is clipped there before it is placed. The camera and the
//! light are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    momentum::Whirl,
    space::{Cover, Finish, Pose, Sector, Space, V3, add, cross, dot, round, scale, sub, unit},
    stage::{TAU, fract, hash, pulse},
};
use core::f32::consts::PI;

mod strain;

/// How far the scan plane travels either side of the middle.
const TRAVEL: f32 = 112.;
/// How far each half draws back from the cut, and how far along the animal the
/// opening is felt.
const OPENING: f32 = 7.;
const FELT: f32 = 30.;
/// The sections still glowing behind the plane, and the time between them.
const ECHOES: usize = 4;
const ECHO: f32 = 0.012;

/// The body's two ends along the spine, its rings and the sides of each.
const HEAD: f32 = -68.;
const TAIL: f32 = 74.;
const RINGS: usize = 18;
const SIDES: usize = 14;
/// The wings on each side: the fore one, then the hind one.
const WINGS: usize = 2;
/// The cells along a wing and across it.
const ALONG: usize = 10;
const ACROSS: usize = 5;
/// The pairs of legs.
const LEGS: usize = 3;
const TENDRILS: usize = 9;
const TENDRIL_STEPS: usize = 12;
const FEELER_STEPS: usize = 12;

/// The rig: the radius of its rails and rings, and its two ends.
const RIG: f32 = 97.;
const RIG_END: f32 = 140.;
const RAILS: usize = 4;
/// The lines ruled each way across the scan plane.
const RULES: i32 = 4;
const SPORES: usize = 44;

pub(super) fn plot(g: &mut G) {
    let specimen = Specimen::at(g.t, g.m, g.mood.load, g.whirl.clone());
    let mut space = Space::behind(specimen.covers());
    specimen.rig(&mut space);
    specimen.scanner(&mut space);
    specimen.body(&mut space);
    specimen.organs(&mut space);
    specimen.wings(&mut space);
    specimen.legs(&mut space);
    specimen.feelers(&mut space);
    specimen.tendrils(&mut space);
    specimen.spores(&mut space);
    specimen.strain(&mut space);
    // The sparks fly over a floor whose Z axis points up; the rig's Y axis is down.
    let floor = specimen.rig.turned([1., 0., 0.], TAU / 4.);
    space.motes(&floor, 20., &specimen.whirl.motes);
    space.draw(g);
}

/// Which half of the animal a piece belongs to once the plane has cut it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Half {
    Upper,
    Lower,
}

impl Half {
    /// The way this half draws back, and the side of the plane it keeps.
    fn sign(self) -> f32 {
        match self {
            Self::Upper => -1.,
            Self::Lower => 1.,
        }
    }
}

/// The animal and its rig at one instant.
struct Specimen {
    t: f32,
    q: f32,
    /// How hard the machines are working, from 0 to 1.
    load: f32,
    /// How far the wings are spread, which the review control sets.
    spread: f32,
    /// The scan plane's height along the spine.
    scan: f32,
    /// The rig, which stands still, and the animal turning in it.
    rig: Pose,
    body: Pose,
    whirl: Whirl,
}

impl Specimen {
    fn at(t: f32, m: f32, load: f32, whirl: Whirl) -> Self {
        let q = TAU * t;
        // The rig leans toward the viewer, so the plane is seen from above.
        let rig = Pose::FRONT
            .turned([0., 0., 1.], 0.05 * (q + 1.).sin() + whirl.roll)
            .turned([1., 0., 0.], -0.36 - 0.06 * q.cos() + whirl.pitch);
        Self {
            t,
            q,
            load,
            spread: 0.94 + 0.12 * m,
            scan: scan(t),
            rig,
            body: rig.turned([0., 1., 0.], gaze(q) + 0.35 * m + whirl.spin),
            whirl,
        }
    }

    /// The body hides what passes behind it, the thorax and the abdomen each as
    /// a ball.
    fn covers(&self) -> Vec<Cover> {
        [-14., 32.]
            .into_iter()
            .map(|y| Cover::Ball {
                at: self.place([self.sway(y), y, 0.]),
                r: 0.85 * self.girth(y),
            })
            .collect()
    }

    /// The stage's point for the animal's own point `p`, on the half it is on.
    fn place(&self, p: V3) -> V3 {
        let half = if p[1] < self.scan {
            Half::Upper
        } else {
            Half::Lower
        };
        self.part(p, half)
    }

    /// The stage's point for `p` as part of `half`: drawn back from the cut, and
    /// less so the further along the animal it is.
    fn part(&self, p: V3, half: Half) -> V3 {
        let back = half.sign() * OPENING * pulse((p[1] - self.scan) / FELT);
        self.body.place([p[0], p[1] + back, p[2]])
    }

    /// How brightly the scan lights a point `y` along the spine.
    fn glow(&self, y: f32) -> f32 {
        pulse((y - self.scan) / 11.)
    }

    /// How far the spine has swayed to one side at `y`.
    fn sway(&self, y: f32) -> f32 {
        3.2 * (1. + 0.8 * self.load) * (self.q + 0.03 * y).sin()
    }

    /// The body's radius at `y`: a head, a thorax that breathes and an abdomen.
    fn girth(&self, y: f32) -> f32 {
        let breath = 1. + (0.07 + 0.05 * self.load) * (2. * self.q - 0.02 * y).sin();
        3. + breath
            * (8. * pulse((y + 53.) / 10.)
                + 17.5 * pulse((y + 15.) / 19.)
                + 14.5 * pulse((y - 32.) / 23.))
    }

    /// A point of the body's skin at `y`, `angle` round the spine.
    fn skin(&self, y: f32, angle: f32) -> V3 {
        let r = self.girth(y);
        [self.sway(y) + r * angle.cos(), y, 0.86 * r * angle.sin()]
    }

    /// A point `f` along wing `wing` from its root and `l` across it from its
    /// leading edge, on the side `side` names. The wing turns about the spine as
    /// it beats, and its tip follows late.
    fn wing(&self, side: f32, wing: usize, f: f32, l: f32) -> V3 {
        let swell = (f * PI).sin().max(0.).powf(0.7);
        let (reach, chord, root, rise) = if wing == 0 {
            (96., 84., -26., -52.)
        } else {
            (78., 66., 6., 50.)
        };
        let out = 5. + f * (reach - 5.) * self.spread - 0.1 * reach * swell * l;
        let y = root + 13. * l * (1. - f) + rise * f.powf(1.25) + swell * chord * (l - 0.32);
        let beat =
            0.62 * (1. + 0.3 * self.load) * (3. * self.q - 1.5 * f - 0.5 * wing as f32).sin()
                + self.flutter(wing, f);
        // Thrown outward the wings pull flat; behind the turn they bend back.
        let flat = (1. - 0.6 * self.whirl.flare).max(0.1);
        let lift = (0.24 + beat * (0.35 + 0.65 * f)) * flat;
        // The membrane bellies between its edges, against the beat.
        let belly = 7. * swell * (PI * l).sin() * (3. * self.q - 1.2).cos();
        let (sin, cos) = lift.sin_cos();
        let at = [side * (out * cos - belly * sin), y, out * sin + belly * cos];
        self.whirl.trail_y(at, f.powf(1.3))
    }

    /// The scanner's frame: a ring at each end, their ticks, and the rails.
    fn rig(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            for end in [-RIG_END, RIG_END] {
                let ring = level(&self.rig, end);
                space.arc(&ring, (0.62 * RIG, 0.), (0., TAU), 0.42, 1., Ink::Primary);
                space.arc(&ring, (0.55 * RIG, 0.), (0., TAU), 0.18, 0.8, Ink::Primary);
                for tick in 0..36 {
                    let p = TAU * tick as f32 / 36.;
                    let long = tick % 9 == 0;
                    let ends = [
                        ring.place(round(0.62 * RIG, p, 0.)),
                        ring.place(round(RIG * if long { 0.72 } else { 0.66 }, p, 0.)),
                    ];
                    let ink = if long { Ink::Muted } else { Ink::Primary };
                    space.line(&ends, if long { 0.55 } else { 0.28 }, 1., ink);
                }
            }
            for rail in 0..RAILS {
                let p = rail_angle(rail);
                const CUTS: usize = 8;
                for cut in 0..CUTS {
                    let y = |n: usize| -118. + 236. * n as f32 / CUTS as f32;
                    let at = |n| self.rig.place([RIG * p.cos(), y(n), RIG * p.sin()]);
                    space.line(&[at(cut), at(cut + 1)], 0.24, 1.1, Ink::Primary);
                    space.dot(at(cut), 1.8, 0.4, Ink::Primary);
                }
            }
        });
    }

    /// The scan plane: a ruled disc of light in a ring, carried by a block on
    /// each rail, with a spoke sweeping round it.
    fn scanner(&self, space: &mut Space) {
        let plane = level(&self.rig, self.scan);
        let rim: Vec<V3> = (0..28)
            .map(|n| plane.place(round(RIG - 4., TAU * n as f32 / 28., 0.)))
            .collect();
        space.sheet(&rim, 0.06, Ink::Muted);
        space.arc(&plane, (RIG - 4., 0.), (0., TAU), 0.6, 1.5, Ink::Muted);
        space.arc(&plane, (RIG - 9., 0.), (0., TAU), 0.25, 0.8, Ink::Muted);
        for rule in -RULES..=RULES {
            let off = rule as f32 * (RIG - 9.) / (RULES + 1) as f32;
            let half = ((RIG - 9.).powi(2) - off * off).sqrt();
            for along in [-1., 0.] {
                let (from, to) = (along * half, (along + 1.) * half);
                for ends in [
                    [[from, off, 0.], [to, off, 0.]],
                    [[off, from, 0.], [off, to, 0.]],
                ] {
                    space.line(&ends.map(|p| plane.place(p)), 0.13, 0.7, Ink::Primary);
                }
            }
        }
        const TRAIL: usize = 7;
        for n in 0..TRAIL {
            let p = 4. * self.q - 0.075 * n as f32;
            let ends = [
                plane.place(round(20., p, 0.)),
                plane.place(round(RIG - 9., p, 0.)),
            ];
            let a = 0.4 * (1. - n as f32 / TRAIL as f32);
            space.line(&ends, a, 1.1, Ink::Muted);
        }
        for rail in 0..RAILS {
            let p = rail_angle(rail);
            space.sector(
                &plane,
                &Sector {
                    inner: RIG - 7.,
                    outer: RIG + 4.,
                    z: (-5., 5.),
                    start: p - 0.07,
                    span: 0.14,
                },
                Finish {
                    ink: Ink::Muted,
                    face: 0.22,
                    edge: 0.55,
                    width: 1.,
                },
            );
            space.lamp(plane.place(round(RIG - 8., p, 0.)), 6., 0.5, Ink::Muted);
        }
    }

    /// The skin of the body, the cut across it and the sections behind the cut.
    fn body(&self, space: &mut Space) {
        for quad in self.body_cells() {
            let out = {
                let middle = scale(add(add(quad[0], quad[1]), add(quad[2], quad[3])), 0.25);
                [middle[0] - self.sway(middle[1]), 0., middle[2]]
            };
            let normal = unit(cross(sub(quad[2], quad[0]), sub(quad[3], quad[1])));
            let normal = if dot(normal, out) < 0. {
                scale(normal, -1.)
            } else {
                normal
            };
            for (half, piece) in self.cut(&quad) {
                let placed: Vec<V3> = piece.iter().map(|&p| self.part(p, half)).collect();
                space.face(&placed, self.body.aim(normal), 0.22, Ink::Primary);
            }
        }
        for ring in 0..=RINGS {
            let y = HEAD + (TAIL - HEAD) * ring as f32 / RINGS as f32;
            let ink = if ring % 4 == 0 {
                Ink::Muted
            } else {
                Ink::Primary
            };
            self.hoop(space, y, 0.27 + 0.3 * self.glow(y), 0.9, ink);
        }
        for echo in 1..=ECHOES {
            let y = scan(self.t - ECHO * echo as f32);
            let fade = 1. - echo as f32 / (ECHOES + 1) as f32;
            if (HEAD..TAIL).contains(&y) {
                self.hoop(space, y, 0.55 * fade, 1.3, Ink::Muted);
            }
            self.section(space, y, 0.5 * fade, 1.1);
        }
        self.section(space, self.scan, 0.6, 1.7);
        if (HEAD..TAIL).contains(&self.scan) {
            for half in [Half::Upper, Half::Lower] {
                self.stump(space, half);
            }
        }
    }

    /// The open end of `half`: the flesh across the cut, its lip, and the walls
    /// of the chambers in it.
    fn stump(&self, space: &mut Space, half: Half) {
        const CUTS: usize = 20;
        let at = |share: f32, n: usize| {
            let rim = self.skin(self.scan, TAU * n as f32 / CUTS as f32);
            let middle = [self.sway(self.scan), self.scan, 0.];
            self.part(add(middle, scale(sub(rim, middle), share)), half)
        };
        let rim: Vec<V3> = (0..CUTS).map(|n| at(1., n)).collect();
        // Each open end faces back across the gap at the other.
        let normal = self.body.aim([0., -half.sign(), 0.]);
        if !space.sees(rim[0], normal) {
            return;
        }
        space.inside(|space| {
            space.face(&rim, normal, 0.22, Ink::Muted);
            for share in [0.72, 0.4] {
                let wall: Vec<V3> = (0..=CUTS).map(|n| at(share, n)).collect();
                space.line(&wall, 0.5, 0.9, Ink::Muted);
            }
            for n in (0..CUTS).step_by(4) {
                space.line(&[at(0.4, n), at(0.72, n)], 0.45, 0.9, Ink::Muted);
            }
            space.lamp(at(0., 0), 9., 0.5, Ink::Muted);
        });
    }

    /// One ring of the skin at `y`, in pieces so its near side reads nearer.
    fn hoop(&self, space: &mut Space, y: f32, a: f32, width: f32, ink: Ink) {
        const PIECES: usize = 7;
        for piece in 0..PIECES {
            let points: [V3; 4] = core::array::from_fn(|n| {
                let p = TAU * (piece as f32 + n as f32 / 3.) / PIECES as f32;
                self.place(self.skin(y, p))
            });
            space.line(&points, a, width, ink);
        }
    }

    /// The line the level `y` cuts through every wing, on both lips where that
    /// level is the scan plane itself.
    fn section(&self, space: &mut Space, y: f32, a: f32, width: f32) {
        for side in [-1., 1.] {
            for wing in 0..WINGS {
                for quad in self.wing_cells(side, wing) {
                    let Some(ends) = crossing(&quad, y) else {
                        continue;
                    };
                    for half in [Half::Upper, Half::Lower] {
                        let one_lip = y != self.scan;
                        if one_lip && (y < self.scan) != (half == Half::Upper) {
                            continue;
                        }
                        space.line(&ends.map(|p| self.part(p, half)), a, width, Ink::Muted);
                    }
                }
            }
        }
    }

    /// The four membranes: lit cells, the veins that hold them, and an eye on
    /// each fore wing.
    fn wings(&self, space: &mut Space) {
        for side in [-1., 1.] {
            for wing in 0..WINGS {
                for quad in self.wing_cells(side, wing) {
                    let glow = self.glow(0.5 * (quad[0][1] + quad[2][1]));
                    let ink = if glow > 0.5 { Ink::Muted } else { Ink::Primary };
                    for (half, piece) in self.cut(&quad) {
                        let placed: Vec<V3> = piece.iter().map(|&p| self.part(p, half)).collect();
                        space.sheet(&placed, 0.17 + 0.05 * glow, ink);
                    }
                }
                let at = |f: f32, l: f32| self.wing(side, wing, f, l);
                for vein in 0..=ACROSS {
                    let l = vein as f32 / ACROSS as f32;
                    let edge = vein == 0 || vein == ACROSS;
                    let (a, width) = if edge { (0.6, 1.7) } else { (0.36, 0.8) };
                    self.strand(space, ALONG, 2, a, width, Ink::Primary, |f| at(f, l));
                }
                for vein in 1..ALONG {
                    let f = vein as f32 / ALONG as f32;
                    self.strand(space, ACROSS, 2, 0.26, 0.8, Ink::Primary, |l| at(f, l));
                    for l in [0.25, 0.75] {
                        let node = at(f, l);
                        let glow = self.glow(node[1]);
                        let ink = if glow > 0.3 { Ink::Muted } else { Ink::Primary };
                        space.dot(self.place(node), 1.3 + 1.7 * glow, 0.3 + 0.3 * glow, ink);
                    }
                }
                let (f, l) = if wing == 0 { (0.66, 0.5) } else { (0.62, 0.55) };
                for (r, a) in [(1., 0.5), (0.55, 0.6)] {
                    self.strand(space, 14, 7, a, 1.1, Ink::Muted, |n| {
                        let (sin, cos) = (TAU * n).sin_cos();
                        at(f + 0.085 * r * cos, l + 0.17 * r * sin)
                    });
                }
                let shine = 0.35 + 0.15 * (3. * self.q).sin();
                space.lamp(self.place(at(f, l)), 6., shine, Ink::Muted);
            }
        }
    }

    /// What the clear skin holds: the brain, the beating heart, the coiled gut
    /// and the cord, with the heart's light running down it.
    fn organs(&self, space: &mut Space) {
        let pulse_at = |rate: f32| (0.5 + 0.5 * (rate * self.q).cos()).powi(3);
        // Under load a beat comes in between its beats.
        let beat = pulse_at(6.) * (1. - self.load) + pulse_at(12.) * self.load;
        let organ = |space: &mut Space, y: f32, r: f32, a: f32, turns: f32| {
            let back = self.scan_side(y).sign() * OPENING * pulse((y - self.scan) / FELT);
            let pose = self
                .body
                .moved([self.sway(y), y + back, 0.])
                .turned(unit([0.4, 1., 0.3]), turns * self.q);
            let lit = a + 0.3 * self.glow(y);
            space.gem(
                &pose,
                r,
                Finish {
                    ink: Ink::Muted,
                    face: 0.22 * lit.min(1.),
                    edge: 0.6 * lit.min(1.),
                    width: 0.9,
                },
            );
            space.lamp(pose.place([0.; 3]), 2.2 * r, 0.5 * lit.min(1.), Ink::Muted);
        };
        space.inside(|space| {
            organ(space, -53., 4., 0.6, -2.);
            organ(space, -15., 6.4 + 1.8 * beat, 0.65 + 0.3 * beat, 1.);
            self.strand(space, 48, 3, 0.42, 1.2, Ink::Muted, |f| {
                let y = 10. + 46. * f;
                let r = 0.55 * self.girth(y);
                let p = TAU * 5. * f - 2. * self.q;
                [self.sway(y) + r * p.cos(), y, 0.86 * r * p.sin()]
            });
            self.strand(space, 24, 2, 0.3, 1., Ink::Primary, |f| {
                let y = HEAD + (TAIL - HEAD) * f;
                [self.sway(y), y, 0.]
            });
            for n in 0..5 {
                let f = fract(3. * self.t + n as f32 / 5.);
                let y = HEAD + (TAIL - HEAD) * f;
                let a = 0.6 * (PI * f).sin();
                space.dot(self.place([self.sway(y), y, 0.]), 2.6, a, Ink::Muted);
            }
        });
    }

    /// The two feelers that curl up from the head, barbed on their outer side.
    fn feelers(&self, space: &mut Space) {
        for side in [-1., 1.] {
            let at = |f: f32| {
                let sway = 5. * f * (2. * self.q + 2.5 * f + 0.6 * side).sin();
                let out = 2. + 30. * f.powf(1.3) + 12. * self.whirl.flare * f;
                let at = [
                    self.sway(HEAD) + side * out + sway,
                    HEAD + 7. - 57. * f + 13. * f.powi(3),
                    16. * (PI * f).sin() + 0.5 * sway,
                ];
                self.whirl.trail_y(at, 1.5 * f)
            };
            self.strand(space, FEELER_STEPS, 2, 0.55, 1.3, Ink::Primary, at);
            for step in 2..FEELER_STEPS {
                let f = step as f32 / FEELER_STEPS as f32;
                let root = at(f);
                let long = 9. * (1. - f) + 3.;
                for lean in [-0.55, 0.55] {
                    let barb = add(root, [side * long * 0.6, -0.5 * long, long * lean]);
                    space.line(
                        &[self.place(root), self.place(barb)],
                        0.3,
                        0.7,
                        Ink::Primary,
                    );
                }
            }
            space.lamp(self.place(at(1.)), 6., 0.5, Ink::Muted);
        }
    }

    /// Three pairs of jointed legs folded under the thorax, treading slowly.
    fn legs(&self, space: &mut Space) {
        for side in [-1., 1.] {
            for pair in 0..LEGS {
                let n = pair as f32;
                let tread = 4. * (2. * self.q + 2.1 * n + side).sin();
                let hip = -26. + 13. * n;
                let joints = [
                    [self.sway(hip) + side * 13., hip, -8.],
                    [side * (31. + 4. * n), hip - 12. + 9. * n, -31. - tread],
                    [side * (45. + 3. * n), hip + 13. + 13. * n, -45. + tread],
                    [
                        side * (39. + 6. * n),
                        hip + 35. + 15. * n,
                        -39. + 2. * tread,
                    ],
                ];
                for (joint, bone) in joints.windows(2).enumerate() {
                    let width = 2.4 - 0.7 * joint as f32;
                    self.strand(space, 2, 1, 0.5, width, Ink::Primary, |f| {
                        add(bone[0], scale(sub(bone[1], bone[0]), f))
                    });
                    space.dot(self.place(bone[1]), 2.8, 0.5, Ink::Muted);
                }
            }
        }
    }

    /// The tendrils trailing from the tail, a wave running down each.
    fn tendrils(&self, space: &mut Space) {
        for n in 0..TENDRILS {
            let p = TAU * n as f32 / TENDRILS as f32;
            let long = 44. + 22. * hash(n as i32, 11);
            let at = |f: f32| {
                let wave = (2. * self.q - 5. * f + 2.4 * n as f32).sin();
                let thrash = self.thrash(n, f);
                let r = 3.
                    + 23. * f.powf(0.8)
                    + 6. * f * wave
                    + thrash
                    + 34. * self.whirl.flare * f.powf(1.3);
                let turn = p + 0.5 * f * (self.q + n as f32).sin() - 1.9 * self.whirl.sweep * f;
                [
                    self.sway(TAIL) + r * turn.cos(),
                    TAIL - 5. + long * f * (1. - 0.35 * self.whirl.flare),
                    r * turn.sin(),
                ]
            };
            let ink = if n % 3 == 0 { Ink::Muted } else { Ink::Primary };
            self.strand(space, TENDRIL_STEPS, 2, 0.46, 1.2, ink, at);
            for bead in 1..4 {
                let f = fract(self.t * 2. + bead as f32 / 3. + 0.13 * n as f32);
                let at = self.place(at(f));
                space.dot(at, 1.9, 0.5 * (PI * f).sin(), Ink::Muted);
            }
            space.dot(self.place(at(1.)), 2.4, 0.5, ink);
        }
    }

    /// Spores rising through the rig all round the animal.
    fn spores(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..SPORES {
                let seed = |k: i32| hash(n as i32, k + 20);
                let rise = fract(seed(1) + self.t * if n % 3 == 0 { 2. } else { 1. });
                let p = TAU * seed(2) + 0.7 * (self.q + TAU * seed(3)).sin();
                let r = 24. + 68. * seed(4);
                let at = |back: f32| {
                    let y = 132. - 264. * (rise - back);
                    self.rig.place([r * p.cos(), y, r * p.sin()])
                };
                let near = pulse((132. - 264. * rise - self.scan) / 9.);
                let a = (PI * rise).sin() * (0.24 + 0.2 * seed(5) + 0.2 * near);
                let ink = if near > 0.3 { Ink::Muted } else { Ink::Primary };
                space.line(&[at(0.022), at(0.)], 0.4 * a, 0.7, ink);
                space.dot(at(0.), 1.1 + 1.1 * seed(6) + near, a, ink);
            }
        });
    }

    fn scan_side(&self, y: f32) -> Half {
        if y < self.scan {
            Half::Upper
        } else {
            Half::Lower
        }
    }

    /// The body's skin as cells, each its four corners in turn.
    fn body_cells(&self) -> impl Iterator<Item = [V3; 4]> + '_ {
        let at = |ring: usize, side: usize| {
            let y = HEAD + (TAIL - HEAD) * ring as f32 / RINGS as f32;
            self.skin(y, TAU * side as f32 / SIDES as f32)
        };
        (0..RINGS).flat_map(move |ring| {
            (0..SIDES).map(move |side| {
                [
                    at(ring, side),
                    at(ring, side + 1),
                    at(ring + 1, side + 1),
                    at(ring + 1, side),
                ]
            })
        })
    }

    /// One wing as cells, each its four corners in turn.
    fn wing_cells(&self, side: f32, wing: usize) -> impl Iterator<Item = [V3; 4]> + '_ {
        let at = move |f: usize, l: usize| {
            let (f, l) = (f as f32 / ALONG as f32, l as f32 / ACROSS as f32);
            self.wing(side, wing, f, l)
        };
        (0..ALONG).flat_map(move |f| {
            (0..ACROSS).map(move |l| [at(f, l), at(f + 1, l), at(f + 1, l + 1), at(f, l + 1)])
        })
    }

    /// `corners` parted at the scan plane: what is left of it on each half.
    fn cut(&self, corners: &[V3]) -> impl Iterator<Item = (Half, Vec<V3>)> {
        let scan = self.scan;
        [Half::Upper, Half::Lower]
            .map(|half| (half, keep(corners, scan, half)))
            .into_iter()
            .filter(|(_, piece)| piece.len() > 2)
    }

    /// The curve `at` in `steps`, drawn `each` steps to a piece so its depth
    /// changes along it, and broken where the scan plane parts it.
    #[allow(
        clippy::too_many_arguments,
        reason = "2026-12-27: a curve's sampling, its three drawing values and its shape"
    )]
    fn strand(
        &self,
        space: &mut Space,
        steps: usize,
        each: usize,
        a: f32,
        width: f32,
        ink: Ink,
        at: impl Fn(f32) -> V3,
    ) {
        let points: Vec<V3> = (0..=steps).map(|n| at(n as f32 / steps as f32)).collect();
        for from in (0..steps).step_by(each) {
            let piece = &points[from..=(from + each).min(steps)];
            for half in [Half::Upper, Half::Lower] {
                let mut run: Vec<V3> = Vec::with_capacity(each + 2);
                for pair in piece.windows(2) {
                    let Some([start, end]) = keep_line([pair[0], pair[1]], self.scan, half) else {
                        continue;
                    };
                    if run.is_empty() {
                        run.push(self.part(start, half));
                    }
                    run.push(self.part(end, half));
                }
                if run.len() > 1 {
                    space.line(&run, a, width, ink);
                }
            }
        }
    }
}

/// The scan plane's height `t` of the way through the loop: down through the
/// animal and back, slowest at each end. It passes the thorax as [`gaze`] holds
/// the wings open, once from the front and once from behind.
fn scan(t: f32) -> f32 {
    TRAVEL * (TAU * t - 0.15).sin()
}

/// The way the animal looks once the loop has turned `q`: right round once, but
/// lingering where its wings are open to the viewer.
fn gaze(q: f32) -> f32 {
    q - 0.43 * (2. * q).sin()
}

/// The angle rail `rail` stands at round the rig.
fn rail_angle(rail: usize) -> f32 {
    PI / 4. + rail as f32 * TAU / RAILS as f32
}

/// `pose` moved `y` along its spine and turned so its Z axis runs along it: what
/// a level ring or disc is laid out in.
fn level(pose: &Pose, y: f32) -> Pose {
    pose.moved([0., y, 0.]).turned([1., 0., 0.], PI / 2.)
}

/// Where the line from `a` to `b` meets the level `y`.
fn meet(a: V3, b: V3, y: f32) -> V3 {
    let share = (y - a[1]) / (b[1] - a[1]);
    let at = add(a, scale(sub(b, a), share));
    [at[0], y, at[2]]
}

/// The part of the flat shape `corners` on `half`'s side of the level `y`.
fn keep(corners: &[V3], y: f32, half: Half) -> Vec<V3> {
    let inside = |p: V3| (p[1] - y) * half.sign() >= 0.;
    let mut kept = Vec::with_capacity(corners.len() + 1);
    for (n, &a) in corners.iter().enumerate() {
        let b = corners[(n + 1) % corners.len()];
        if inside(a) {
            kept.push(a);
        }
        if inside(a) != inside(b) {
            kept.push(meet(a, b, y));
        }
    }
    kept
}

/// The part of a line on `half`'s side of the level `y`.
fn keep_line([a, b]: [V3; 2], y: f32, half: Half) -> Option<[V3; 2]> {
    let inside = |p: V3| (p[1] - y) * half.sign() >= 0.;
    match (inside(a), inside(b)) {
        (true, true) => Some([a, b]),
        (true, false) => Some([a, meet(a, b, y)]),
        (false, true) => Some([meet(a, b, y), b]),
        (false, false) => None,
    }
}

/// The line the level `y` cuts across the flat shape `corners`, if it does.
fn crossing(corners: &[V3; 4], y: f32) -> Option<[V3; 2]> {
    let mut met = (0..4).filter_map(|n| {
        let (a, b) = (corners[n], corners[(n + 1) % 4]);
        ((a[1] < y) != (b[1] < y)).then(|| meet(a, b, y))
    });
    Some([met.next()?, met.next()?])
}

#[cfg(test)]
mod tests;
