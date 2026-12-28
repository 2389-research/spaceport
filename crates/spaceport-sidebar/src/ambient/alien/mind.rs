//! Mind Map: one thought, followed through a brain of clear glass. A spark
//! climbs the stem, and the two halves swing open as it reaches the core. It
//! forks through the branches of both, comes out at the folds of the cortex and
//! runs over them, crosses from half to half on the fibres between, and falls
//! back the way it came as the halves close.
//!
//! The circuit is grown inward: its tips are set under the folds, and each fork
//! stands between the root and the tips it feeds, so every branch ends where
//! the cortex is. A half carries its own part of the circuit as it swings. The
//! camera and the light are [`space`](super::super::space)'s.

use super::super::strain;
use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, cross, dot, round, scale, sub, unit},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
};
use core::f32::consts::PI;

/// Half the brain's length, the reach of one half to its side, and its height.
const LONG: f32 = 105.;
const WIDE: f32 = 67.;
const HIGH: f32 = 66.;
/// How far each half stands from the fissure between them.
const FISSURE: f32 = 2.5;
/// The cells of one half's cortex, along it and round it.
const ALONG: usize = 22;
const ROUND: usize = 8;
/// The folds along one half, and how high they stand.
const FOLDS: f32 = 6.;
const RELIEF: f32 = 0.075;

/// The limbs of one half's circuit, and the forks of each at both levels.
const LIMBS: usize = 6;
const FORKS: usize = 2;
/// The middle of the brain, where the stem ends and the circuit starts, and the
/// foot of the stem.
const CORE: V3 = [0., 14., -14.];
const FOOT: V3 = [0., 158., -36.];
/// Where the stem, the limbs and the two levels of forks end, as shares of the
/// way a thought runs from the foot of the stem to the cortex.
const STEM: f32 = 0.3;
const LIMB: f32 = 0.55;
const FORK: f32 = 0.78;

/// How far past the cortex the thought runs on, as a share of the same way, so
/// nothing is still lit by it when it turns back.
const PAST: f32 = 1.6;

/// When the thought sets off, has run past the cortex, starts back and is gone.
const SETS_OFF: f32 = 0.02;
const ARRIVES: f32 = 0.42;
const TURNS_BACK: f32 = 0.64;
const GONE: f32 = 0.95;
const MOTES: usize = 28;

pub(super) fn plot(g: &mut G) {
    let mind = Mind::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(mind.covers());
    mind.cradle(&mut space);
    mind.stem(&mut space);
    for half in &mind.halves {
        mind.cortex(&mut space, half);
        mind.circuit(&mut space, half);
    }
    mind.bridge(&mut space);
    mind.core(&mut space);
    mind.motes(&mut space);
    mind.strain(&mut space);
    space.draw(g);
}

/// One half of the brain: the side it lies on, where it stands, and the points
/// of the circuit in it.
struct Half {
    side: f32,
    pose: Pose,
    limbs: [Limb; LIMBS],
}

/// One limb of the circuit: where it ends, where its forks end, and the tips
/// each fork feeds.
#[derive(Clone, Copy, Debug)]
struct Limb {
    end: V3,
    forks: [(V3, [V3; FORKS]); FORKS],
}

/// The brain at one instant.
struct Mind {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    q: f32,
    /// How strongly the circuit answers, which the review control sets.
    recruited: f32,
    /// How far the thought has got from the foot of the stem to the cortex, and
    /// how far along the brain it has run over the folds.
    front: f32,
    sweep: f32,
    pose: Pose,
    halves: [Half; 2],
}

impl Mind {
    /// `t` of the way through the loop, with the review control at `m` and the
    /// machines under `load`.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let pose = Pose::FRONT
            .moved([0., -12., 0.])
            .turned([0., 1., 0.], 0.5 * (q - 0.6).sin())
            .turned([1., 0., 0.], -0.34 + 0.1 * (q + 0.4).cos());
        let open = (1. + 0.25 * m) * ramp(0.14, 0.34, t) * (1. - ramp(0.74, 0.95, t));
        let out = ramp(SETS_OFF, ARRIVES, t);
        let back = ramp(TURNS_BACK, GONE, t);
        Self {
            t,
            load,
            q,
            recruited: 0.85 + 0.15 * m,
            front: PAST * (out - back),
            sweep: (t - 0.27) / 0.24,
            pose,
            halves: [-1., 1.].map(|side| {
                let pose = pose
                    .moved([side * 17. * open, 0., 0.])
                    .turned([0., 1., 0.], side * 0.62 * open);
                Half {
                    side,
                    pose,
                    limbs: core::array::from_fn(|limb| grown(&pose, side, limb)),
                }
            }),
        }
    }

    /// The core hides what is behind it. The glass hides nothing.
    fn covers(&self) -> Vec<Cover> {
        vec![Cover::Ball {
            at: self.pose.place(CORE),
            r: 11.,
        }]
    }

    /// How brightly the thought lights a place `way` along its path.
    fn lit(&self, way: f32) -> f32 {
        let live =
            ramp(SETS_OFF - 0.01, SETS_OFF + 0.03, self.t) * (1. - ramp(GONE - 0.04, GONE, self.t));
        // It leads with a hard edge and dies away behind.
        let behind = self.front - way;
        let trail = if self.t < 0.5 * (ARRIVES + TURNS_BACK) {
            0.2
        } else {
            -0.2
        };
        let bright = if behind * trail > 0. {
            pulse(behind / trail)
        } else {
            pulse(behind / 0.05)
        };
        // Under load thoughts follow one another out without a rest.
        let next = 0.5 + 0.5 * (TAU * (1.4 * way - 6. * self.t)).cos();
        (live * bright * self.recruited).max(0.9 * self.load * next.powi(4))
    }

    /// How brightly the thought lights the folds `u` along the brain: it breaks
    /// over them from the middle out to both ends.
    fn washed(&self, u: f32) -> f32 {
        let next = 0.5 + 0.5 * (TAU * (3. * (u - 0.5).abs() - 6. * self.t)).cos();
        let storm = 0.75 * self.load * next.powi(6);
        if !(0. ..1.).contains(&self.sweep) {
            return storm;
        }
        let out = 1.3 * self.sweep - 2. * (u - 0.5).abs();
        let fade = ramp(0., 0.1, self.sweep) * (1. - ramp(0.7, 1., self.sweep));
        let edge = if out > 0. {
            pulse(out / 0.45)
        } else {
            pulse(out / 0.12)
        };
        (fade * edge * self.recruited).max(storm)
    }

    /// The folded glass of one half. It shows most where it turns away from the
    /// viewer, as glass does, so the circuit is seen through the near side.
    fn cortex(&self, space: &mut Space, half: &Half) {
        let at = |i: usize, j: usize| {
            let (u, v) = (i as f32 / ALONG as f32, j as f32 / ROUND as f32);
            half.pose.place(fold(half.side, u, v, 1.))
        };
        for i in 0..ALONG {
            let u = (i as f32 + 0.5) / ALONG as f32;
            let wash = self.washed(u);
            for j in 0..ROUND {
                let cell = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let normal = unit(cross(sub(cell[2], cell[0]), sub(cell[3], cell[1])));
                let normal = scale(normal, half.side);
                let middle = scale(add(add(cell[0], cell[1]), add(cell[2], cell[3])), 0.25);
                let toward = dot(normal, unit(sub([0., 0., 340.], middle)));
                let (a, normal) = if toward > 0. {
                    (0.1 + 0.16 * (1. - toward).powi(2), normal)
                } else {
                    (0.07, scale(normal, -1.))
                };
                let ink = if wash > 0.35 {
                    Ink::Muted
                } else {
                    Ink::Primary
                };
                space.face(&cell, normal, a + 0.22 * wash, ink);
            }
        }
        self.sulci(space, half);
    }

    /// The lines of the folds: the furrow between each two, the crest of each,
    /// and the lip of the fissure.
    fn sulci(&self, space: &mut Space, half: &Half) {
        const STEPS: usize = 18;
        const EACH: usize = 2;
        for line in 0..2 * FOLDS as usize {
            let furrow = line % 2 == 0;
            let at = |n: usize| {
                let v = n as f32 / STEPS as f32;
                let u = (0.5 * (line as f32 + 1.) - warp(half.side, v)) / FOLDS;
                (clamp(u), v)
            };
            for from in (0..STEPS).step_by(EACH) {
                let piece: [(f32, f32); EACH + 1] = core::array::from_fn(|n| at(from + n));
                let (u, v) = piece[EACH / 2];
                if u <= 0.02 || u >= 0.98 {
                    continue;
                }
                let points = piece.map(|(u, v)| half.pose.place(fold(half.side, u, v, 1.005)));
                // The far side of the glass shows, but only just.
                let out = unit(sub(points[1], half.pose.place(fold(half.side, u, v, 0.8))));
                let near = if space.sees(points[1], out) { 1. } else { 0.34 };
                let wash = self.washed(u);
                let (a, width) = if furrow { (0.5, 1.5) } else { (0.2, 0.8) };
                let ink = if wash > 0.3 { Ink::Muted } else { Ink::Primary };
                space.line(&points, near * a + 0.3 * wash, width, ink);
            }
        }
        for v in [0., 1.] {
            let lip = |u: f32| half.pose.place(fold(half.side, u, v, 1.));
            space.curve((ALONG, 2), lip, 0.56, 1.4, Ink::Primary);
        }
    }

    /// One half's share of the circuit: limbs, forks and tips, each brighter as
    /// the thought passes.
    fn circuit(&self, space: &mut Space, half: &Half) {
        let core = self.pose.place(CORE);
        for (n, limb) in half.limbs.iter().enumerate() {
            let bend = 7. * (self.q + n as f32).sin();
            self.branch(space, [core, limb.end], (STEM, LIMB), (3.2, bend));
            for (k, (fork, tips)) in limb.forks.iter().enumerate() {
                let bend = 5. * (self.q + (n + 3 * k) as f32).cos();
                self.branch(space, [limb.end, *fork], (LIMB, FORK), (2., bend));
                for (n, tip) in tips.iter().enumerate() {
                    self.branch(space, [*fork, *tip], (FORK, 1.), (1.2, -0.6 * bend));
                    let lit = self.lit(1.);
                    space.dot(*tip, 2.4 + 1.6 * lit, 0.44 + 0.16 * lit, Ink::Muted);
                    // One glow is wide enough for the two tips of a fork.
                    if n == 0 && lit > 0.05 {
                        space.lamp(*tip, 12., 0.6 * lit, Ink::Muted);
                    }
                }
                let lit = self.lit(FORK);
                space.dot(*fork, 2.6, 0.5, Ink::Primary);
                if lit > 0.05 {
                    space.lamp(*fork, 9., 0.58 * lit, Ink::Muted);
                }
            }
            let lit = self.lit(LIMB);
            space.lamp(limb.end, 7. + 6. * lit, 0.24 + 0.36 * lit, Ink::Muted);
        }
    }

    /// One branch between two points, bowed by `bend`: `thick` at its root and
    /// thinner at its end, lit piece by piece from `ways` along the path.
    fn branch(
        &self,
        space: &mut Space,
        [from, to]: [V3; 2],
        ways: (f32, f32),
        (thick, bend): (f32, f32),
    ) {
        const PIECES: usize = 3;
        let way = sub(to, from);
        let aside = unit(cross(way, [0.3, 0.2, 1.]));
        let at = |n: usize| {
            let f = n as f32 / PIECES as f32;
            add(
                add(from, scale(way, f)),
                scale(aside, bend * (PI * f).sin()),
            )
        };
        for piece in 0..PIECES {
            let f = (piece as f32 + 0.5) / PIECES as f32;
            let lit = self.lit(ways.0 + (ways.1 - ways.0) * f);
            let ends = [at(piece), at(piece + 1)];
            let width = thick * (1. - 0.4 * f);
            space.line(&ends, 0.44, width, Ink::Primary);
            if lit > 0.05 {
                space.line(&ends, 0.6 * lit, width + 0.6, Ink::Muted);
                // A tip has its own glow, so only the way to it needs one.
                if thick > 1.5 {
                    space.line(&ends, 0.16 * lit, 4. * width + 3., Ink::Muted);
                }
            }
        }
    }

    /// The fibres between the halves: a fan of arches from each limb to the one
    /// across from it, stretched as the halves part, with the thought passing
    /// both ways over them.
    fn bridge(&self, space: &mut Space) {
        const STEPS: usize = 10;
        let crossing = ramp(0.44, 0.5, self.t) * (1. - ramp(0.62, 0.69, self.t));
        let [left, right] = &self.halves;
        let up = self.pose.aim([0., 0., 1.]);
        for (n, (a, b)) in left.limbs.iter().zip(&right.limbs).enumerate() {
            for strand in 0..2 {
                let rise = 15. + 9. * strand as f32;
                let at = |f: f32| {
                    let straight = add(a.end, scale(sub(b.end, a.end), f));
                    add(straight, scale(up, rise * (PI * f).sin()))
                };
                let a = 0.24 + 0.2 * crossing;
                space.curve((STEPS, 2), at, a, 1., Ink::Primary);
                let f = fract(6. * self.t + 0.17 * n as f32 + 0.5 * strand as f32);
                let f = if strand == 0 { f } else { 1. - f };
                space.lamp(at(f), 7., 0.6 * crossing * (PI * f).sin(), Ink::Muted);
            }
        }
    }

    /// Driven hard, the core glares and light jumps from half to half over the
    /// open fissure.
    fn strain(&self, space: &mut Space) {
        space.lamp(self.pose.place(CORE), 30., 0.45 * self.load, Ink::Muted);
        strain::arcs(space, self.t, self.load, |strike| {
            let tip = |half: usize, k: i32| {
                let limb = &self.halves[half].limbs[strike.pick(k, LIMBS)];
                limb.forks[strike.pick(k + 1, FORKS)].1[0]
            };
            (tip(0, 1), tip(1, 3))
        });
    }

    /// The core the circuit grows from: a cut stone that wakes as the thought
    /// goes through it.
    fn core(&self, space: &mut Space) {
        let lit = self.lit(STEM);
        let pose = self
            .pose
            .moved(CORE)
            .turned([0., 1., 0.], self.q)
            .turned([1., 0., 0.], 0.5);
        let finish = Finish {
            ink: Ink::Muted,
            face: 0.24,
            edge: 0.6,
            width: 1.2,
        };
        space.inside(|space| {
            space.gem(&pose, 11. + 2. * lit, finish);
            space.lamp(
                self.pose.place(CORE),
                14. + 10. * lit,
                0.3 + 0.3 * lit,
                Ink::Muted,
            );
        });
    }

    /// The stem: a tapering cord on a column of discs, and the two ribbed lobes
    /// that sit behind it.
    fn stem(&self, space: &mut Space) {
        let cord = |f: f32| {
            let at = add(FOOT, scale(sub(CORE, FOOT), f));
            self.pose.place(add(at, [0., 0., -16. * (PI * f).sin()]))
        };
        const PIECES: usize = 12;
        for piece in 0..PIECES {
            let ends = [piece, piece + 1].map(|n| cord(n as f32 / PIECES as f32));
            let lit = self.lit(STEM * (piece as f32 + 0.5) / PIECES as f32);
            space.line(&ends, 0.5, 3., Ink::Primary);
            space.line(&ends, 0.6 * lit, 3.4, Ink::Muted);
            space.line(&ends, 0.18 * lit, 13., Ink::Muted);
        }
        for disc in 0..7 {
            let f = 0.06 + 0.095 * disc as f32;
            let lit = self.lit(STEM * f);
            let bone = Pose::along(cord(f), cord(f + 0.02));
            let r = 7.5 + 7. * f;
            let finish = Finish {
                ink: if lit > 0.5 { Ink::Muted } else { Ink::Primary },
                face: 0.24,
                edge: 0.44 + 0.16 * lit,
                width: 1.,
            };
            let profile = [(0.8 * r, -2.6), (r, 0.), (0.8 * r, 2.6)];
            space.lathe(&bone, &profile, 7, finish);
        }
        for side in [-1., 1.] {
            let lobe = self
                .pose
                .moved([side * 23., 94., -36.])
                .turned([0., 0., 1.], side * 0.35)
                .turned([1., 0., 0.], PI / 2.);
            let finish = Finish {
                ink: Ink::Primary,
                face: 0.2,
                edge: 0.36,
                width: 0.9,
            };
            space.ball(&lobe, 23., 8, finish);
        }
    }

    /// The ring that holds the stem, ruled and lettered.
    fn cradle(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            let ring = self
                .pose
                .moved([0., 137., -36.])
                .turned([1., 0., 0.], PI / 2.);
            for (r, a) in [(44., 0.44), (52., 0.24)] {
                space.arc(&ring, (r, 0.), (0., TAU), a, 1., Ink::Primary);
            }
            for tick in 0..40 {
                let p = TAU * tick as f32 / 40. + self.q;
                let long = tick % 5 == 0;
                let ends = [44., if long { 57. } else { 48. }].map(|r| ring.place(round(r, p, 0.)));
                let ink = if long { Ink::Muted } else { Ink::Primary };
                space.line(&ends, if long { 0.52 } else { 0.28 }, 1., ink);
            }
        });
    }

    /// Sparks adrift round the brain, drawn upward past it.
    fn motes(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..MOTES {
                let seed = |k: i32| hash(n as i32, k + 120);
                let turns = if n % 3 == 0 { 2. } else { 1. };
                let up = fract(seed(1) + turns * self.t);
                let r = 58. + 48. * seed(2);
                let at = |back: f32| {
                    let p = TAU * seed(3) + self.q - 3. * back;
                    let y = 150. - 300. * (up - back);
                    [r * p.cos(), y, 0.8 * r * p.sin()]
                };
                let a = (PI * up).sin() * (0.24 + 0.3 * seed(4));
                let ink = if n % 3 == 0 { Ink::Muted } else { Ink::Primary };
                space.line(&[at(0.02), at(0.)], 0.5 * a, 0.8, ink);
                space.dot(at(0.), 1.2 + 1.1 * seed(5), a, ink);
            }
        });
    }
}

/// How far the folds are pushed along the brain `v` of the way round `side`:
/// what makes them wander instead of lying in hoops.
fn warp(side: f32, v: f32) -> f32 {
    0.42 * (7. * v + 1.3 * side).sin() + 0.2 * (15. * v - side).sin()
}

/// A point of one half's folded surface in its own frame, `u` along it from the
/// front and `v` round it from the top of the fissure to the bottom, `r` of the
/// way out from the middle.
fn fold(side: f32, u: f32, v: f32, r: f32) -> V3 {
    let (sin, cos) = (PI * u).sin_cos();
    let ring = sin.max(0.).powf(0.72);
    let crest = 1. + RELIEF * (TAU * (FOLDS * u + warp(side, v))).cos() * ring;
    let (out, up) = (PI * v).sin_cos();
    // The underside is flatter than the crown, and the back fuller than the
    // front.
    let high = if up > 0. { HIGH } else { 0.62 * HIGH };
    let full = 1. - 0.12 * cos;
    [
        side * (FISSURE + r * crest * WIDE * full * ring * out),
        -r * LONG * cos * (0.94 + 0.06 * crest),
        r * crest * high * ring * up,
    ]
}

/// Limb `limb` of the circuit in the half on `side` that stands at `pose`,
/// grown inward from its tips under the folds.
fn grown(pose: &Pose, side: f32, limb: usize) -> Limb {
    let seed = |k: usize| hash((limb * 11 + k) as i32, if side < 0. { 3 } else { 9 }) - 0.5;
    let u = 0.1 + 0.8 * (limb as f32 + 0.5) / LIMBS as f32;
    let core = [side * 6., CORE[1], CORE[2]];
    let toward = |from: V3, to: V3, f: f32| add(from, scale(sub(to, from), f));
    let tips: [[V3; FORKS]; FORKS] = core::array::from_fn(|fork| {
        core::array::from_fn(|tip| {
            let k = FORKS * fork + tip;
            let u = u + 0.075 * (2. * tip as f32 - 1.) + 0.06 * seed(k);
            let v = 0.12 + 0.62 * (k as f32 + 0.5) / 4. + 0.1 * seed(k + 4);
            fold(side, u, v, 0.93)
        })
    });
    let forks = tips.map(|tips| toward(core, scale(add(tips[0], tips[1]), 0.5), 0.72));
    let end = toward(core, scale(add(forks[0], forks[1]), 0.5), 0.52);
    Limb {
        end: pose.place(end),
        forks: core::array::from_fn(|fork| {
            (
                pose.place(forks[fork]),
                tips[fork].map(|tip| pose.place(tip)),
            )
        }),
    }
}

#[cfg(test)]
mod tests;
