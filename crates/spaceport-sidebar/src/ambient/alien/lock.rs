//! Phase Lock: a vault that hunts for its own combination. Three heavy rotors
//! hang one inside the next as gimbals and tumble end over end about a core.
//! They are caught one at a time, the outer first, until all three lie in one
//! plane with their gaps in line. Four bolts then slide through the gaps, a
//! shutter closes over the core, and the lock discharges along its axis.
//!
//! Every rotor turns a whole number of times between letting go and being
//! caught, so it comes to rest square to the frame and the loop has no seam.
//! The solids, their light and what hides what are [`space`](super::super::space)'s.

use super::super::strain;
use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Sector, Space, V3, add, dot, round, scale, sub, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;

/// The rotors, the outer first, and the segments each one carries.
const ROTORS: usize = 3;
const SEGMENTS: usize = 8;
/// The gap between two segments, in radians: what a bolt slides through.
const GAP: f32 = 0.13;
/// The middle radius of each rotor, and half its depth.
const RADII: [f32; ROTORS] = [83., 65.5, 48.];
const HALF_WIDTH: f32 = 5.6;
const HALF_DEPTH: [f32; ROTORS] = [6.5, 5.2, 4.2];
/// The hinge each rotor hangs from, as an angle in the plane of the one outside
/// it, and the whole turns it makes about the hinge and about its own axis.
const HINGES: [f32; ROTORS] = [0.35, 0.35 + PI / 2., 0.35 + PI / 4.];
const TUMBLES: [f32; ROTORS] = [1., -1., 2.];
const SPINS: [f32; ROTORS] = [-1., 2., -2.];
/// When each rotor is caught, as a share of the loop, and how much later than
/// the one inside it each lets go.
const CAUGHT: [f32; ROTORS] = [0.36, 0.46, 0.56];
const LETS_GO: f32 = 0.86;
const STAGGER: f32 = 0.03;
/// When the last rotor has stopped shaking and the bolts start, when they have
/// gone home, and when the lock discharges.
const SETTLED: f32 = 0.6;
const BOLTED: f32 = 0.645;
const FIRES: f32 = 0.68;

/// The cage round the rotors: its radius, half its depth and its ticks.
const CAGE: f32 = 101.;
const CAGE_DEPTH: f32 = 9.;
const TICKS: usize = 72;
const BOLTS: usize = 4;
/// The shutter round the core: its radius, its blades to each half, and the
/// steps along one.
const SHUTTER: f32 = 29.;
const BLADES: usize = 8;
const BLADE_STEPS: usize = 4;
/// The core's radius.
const CORE: f32 = 14.5;
/// The rings one discharge throws down each side of the axis.
const RIPPLES: usize = 4;
const MOTES: usize = 54;

pub(super) fn plot(g: &mut G) {
    let vault = Vault::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(vault.covers());
    vault.cage(&mut space);
    vault.rotors(&mut space);
    vault.bolts(&mut space);
    vault.core(&mut space);
    vault.shutter(&mut space);
    vault.discharge(&mut space);
    vault.motes(&mut space);
    vault.strain(&mut space);
    space.draw(g);
}

/// The vault at one instant: where the frame and each rotor stand, and how far
/// the lock has got.
struct Vault {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The frame the cage, the bolts and the shutter are fixed to.
    frame: Pose,
    rotors: [Pose; ROTORS],
    /// How far the bolts have gone through, and how far the shutter has shut.
    bolted: f32,
    shut: f32,
}

impl Vault {
    /// `t` of the way through the loop, with the review control at `m` and the
    /// machines under `load`.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        // The whole vault leans back and rocks, so its axis points up the panel.
        let frame = Pose::FRONT
            .turned([0., 1., 0.], 0.34 * q.sin() + 0.5 * m)
            .turned([1., 0., 0.], 0.66 + 0.14 * (q + 0.8).cos())
            .turned([0., 1., 0.], 0.09 * load * (11. * q).sin())
            .turned([1., 0., 0.], 0.08 * load * (13. * q).cos());
        let mut hung = frame;
        let rotors = core::array::from_fn(|j| {
            let hinge = [HINGES[j].cos(), HINGES[j].sin(), 0.];
            hung = hung.turned(hinge, TAU * TUMBLES[j] * travel(t, j));
            hung.turned([0., 0., 1.], TAU * SPINS[j] * travel(t, j) + knock(t, j))
        });
        let hold = |from: f32, to: f32| ramp(from, to, t) * (1. - ramp(0.8, LETS_GO, t));
        Self {
            t,
            load,
            frame,
            rotors,
            bolted: hold(SETTLED, BOLTED),
            shut: hold(BOLTED - 0.05, FIRES),
        }
    }

    /// The rotors and the shut core hide what is behind them.
    fn covers(&self) -> Vec<Cover> {
        let mut covers: Vec<Cover> = (0..ROTORS)
            .map(|j| Cover::Ring {
                pose: self.rotors[j],
                inner: RADII[j] - HALF_WIDTH,
                outer: RADII[j] + HALF_WIDTH,
            })
            .collect();
        covers.push(Cover::Ball {
            at: [0.; 3],
            r: CORE + (SHUTTER - CORE) * self.shut,
        });
        covers
    }

    /// The fixed drum the rotors turn in: two rims, the ticks between them, and
    /// the two hoops that carry it.
    fn cage(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            for z in [-CAGE_DEPTH, CAGE_DEPTH] {
                space.arc(&self.frame, (CAGE, z), (0., TAU), 0.4, 1., Ink::Primary);
            }
            for i in 0..TICKS {
                let p = TAU * i as f32 / TICKS as f32;
                let major = i % 6 == 0;
                let deep = if major { CAGE_DEPTH } else { 0.38 * CAGE_DEPTH };
                space.line(
                    &[
                        self.frame.place(round(CAGE, p, -deep)),
                        self.frame.place(round(CAGE, p, deep)),
                    ],
                    if major { 0.56 } else { 0.27 },
                    if major { 1.3 } else { 0.8 },
                    if major { Ink::Muted } else { Ink::Primary },
                );
            }
            for turn in [PI / 4., -PI / 4.] {
                let hoop = self
                    .frame
                    .turned([0., 0., 1.], turn)
                    .turned([1., 0., 0.], PI / 2.);
                space.arc(&hoop, (CAGE, 0.), (0., TAU), 0.13, 0.8, Ink::Primary);
            }
        });
    }

    /// The rotors: solid segments with a keyed one in the second ink, ribs cut
    /// across them, glyphs on the middle one, and the pins each hangs from.
    fn rotors(&self, space: &mut Space) {
        for (j, pose) in self.rotors.iter().enumerate() {
            let held = held(self.t, j);
            let (r, deep) = (RADII[j], HALF_DEPTH[j]);
            for b in 0..SEGMENTS {
                let start = -PI / 2. + b as f32 * TAU / SEGMENTS as f32 + GAP / 2.;
                let span = TAU / SEGMENTS as f32 - GAP;
                let ink = if b == 0 { Ink::Muted } else { Ink::Primary };
                space.sector(
                    pose,
                    &Sector {
                        inner: r - HALF_WIDTH,
                        outer: r + HALF_WIDTH,
                        z: (-deep, deep),
                        start,
                        span,
                    },
                    Finish {
                        ink,
                        face: 0.22,
                        edge: 0.5 + 0.1 * held,
                        width: 1.25,
                    },
                );
                for side in [-1., 1.] {
                    let top = side * (deep + 0.2);
                    let at = round(r, start + span / 2., top);
                    if !space.sees(pose.place(at), scale(pose.facing(), side)) {
                        continue;
                    }
                    if j == 1 {
                        space.part(Part::Hud, |space| {
                            let turn = start + span / 2. + PI / 2.;
                            space.rune(pose, at, (4., turn), 3 * b + 1, 0.6, ink);
                        });
                    } else {
                        ribs(space, pose, (r, top), (start, span), ink);
                    }
                }
            }
            self.pins(space, j);
            // The bearing lamp burns up as the rotor is caught.
            let bearing = pose.place(round(r + HALF_WIDTH + 2., -PI / 2. + GAP / 2. + 0.33, 0.));
            space.lamp(bearing, 6. + 4. * held, 0.34 + 0.26 * held, Ink::Muted);
        }
    }

    /// The two pins rotor `j` turns on, across the space to the one outside it.
    fn pins(&self, space: &mut Space, j: usize) {
        let outside = if j == 0 {
            CAGE
        } else {
            RADII[j - 1] - HALF_WIDTH
        };
        let hanger = if j == 0 {
            self.frame
        } else {
            // A hinge is fixed to the rotor outside, short of that rotor's spin.
            let spin = TAU * SPINS[j - 1] * travel(self.t, j - 1) + knock(self.t, j - 1);
            self.rotors[j - 1].turned([0., 0., 1.], -spin)
        };
        for p in [HINGES[j], HINGES[j] + PI] {
            let ends = [
                hanger.place(round(RADII[j] + HALF_WIDTH, p, 0.)),
                hanger.place(round(outside, p, 0.)),
            ];
            space.line(&ends, 0.2, 5., Ink::Primary);
            space.line(&ends, 0.56, 1.5, Ink::Muted);
            space.dot(ends[0], 3., 0.6, Ink::Muted);
        }
    }

    /// The four bolts: blocks that wait in the cage and slide inward through the
    /// gaps, once those line up.
    fn bolts(&self, space: &mut Space) {
        let tip = CAGE - 4. - (CAGE - 4. - RADII[ROTORS - 1] + 2.) * self.bolted;
        for i in 0..BOLTS {
            let p = -PI / 2. + i as f32 * PI / 2.;
            space.sector(
                &self.frame,
                &Sector {
                    inner: tip,
                    outer: CAGE + 5.,
                    z: (-3.4, 3.4),
                    start: p - 0.03,
                    span: 0.06,
                },
                Finish {
                    ink: Ink::Muted,
                    face: 0.21,
                    edge: 0.5,
                    width: 1.1,
                },
            );
            let at = self.frame.place(round(tip, p, 3.6));
            space.lamp(
                at,
                4. + 4. * self.bolted,
                0.3 + 0.3 * self.bolted,
                Ink::Muted,
            );
        }
    }

    /// The core: a cut stone turning on its own axis, brighter as the lock takes
    /// and dimmed by the shutter over it.
    fn core(&self, space: &mut Space) {
        let q = TAU * self.t;
        let stone = self
            .frame
            .turned(unit([0.3, 1., 0.2]), 2. * q)
            .turned([1., 0., 0.], q);
        let open = 1. - 0.92 * self.shut;
        space.gem(
            &stone,
            CORE * (1. + 0.3 * self.load * open),
            Finish {
                ink: Ink::Muted,
                face: 0.22 * open,
                edge: 0.42 * open,
                width: 0.9,
            },
        );
        let beat = 0.5 + 0.5 * (4. * q).cos();
        space.lamp(
            [0., 0., CORE],
            20. + 10. * self.flash(),
            (0.16 + 0.1 * beat) * open + 0.4 * self.flash(),
            Ink::Muted,
        );
    }

    /// Driven hard, the vault shudders in its mounts, the core throws light at
    /// the rotors, and arcs jump from ring to ring out to the cage.
    fn strain(&self, space: &mut Space) {
        strain::arcs(space, self.t, self.load, |strike| {
            let j = strike.pick(1, ROTORS);
            let p = TAU * strike.seed(2);
            let out = if j == 0 { CAGE } else { RADII[j - 1] };
            let outer = if j == 0 {
                self.frame
            } else {
                self.rotors[j - 1]
            };
            let from = self.rotors[j].place(round(RADII[j], p, 0.));
            // The nearest of a few places on the ring outside it.
            let to = (0..12)
                .map(|n| outer.place(round(out, TAU * n as f32 / 12., 0.)))
                .min_by(|a, b| {
                    let far = |to: &V3| dot(sub(*to, from), sub(*to, from));
                    far(a).total_cmp(&far(b))
                });
            (from, to.unwrap_or(from))
        });
        const RAYS: usize = 26;
        for ray in 0..RAYS {
            let p = TAU * ray as f32 / RAYS as f32;
            let f = fract(5. * self.t + hash(ray as i32, 77));
            let at = |f: f32| self.frame.place(round(SHUTTER + 72. * f, p, 0.));
            let a = 0.6 * self.load * (PI * f).sin();
            space.line(&[at((f - 0.12).max(0.)), at(f)], a, 2.6, Ink::Muted);
        }
        space.lamp([0., 0., CORE], 46., 0.55 * self.load, Ink::Muted);
    }

    /// The shutter: two halves of blades that slide up over the core from the
    /// middle and twist shut at each end of the axis.
    fn shutter(&self, space: &mut Space) {
        let reach = 0.42 + 1.06 * self.shut;
        let half = PI / BLADES as f32 * 0.94;
        for side in [-1., 1.] {
            for i in 0..BLADES {
                let p = TAU * i as f32 / BLADES as f32;
                let at = |step: usize, edge: f32| {
                    let up = reach * step as f32 / BLADE_STEPS as f32;
                    let twist = 0.7 * up * (0.4 + 0.6 * self.shut);
                    let ring = round(SHUTTER * up.cos(), p + twist + edge * half, 0.);
                    self.frame
                        .place([ring[0], ring[1], side * SHUTTER * up.sin()])
                };
                for step in 0..BLADE_STEPS {
                    let plate = [
                        at(step, -1.),
                        at(step, 1.),
                        at(step + 1, 1.),
                        at(step + 1, -1.),
                    ];
                    // A blade lies on the ball, so it faces straight out of it.
                    let out = unit(add(add(plate[0], plate[1]), add(plate[2], plate[3])));
                    space.face(&plate, out, 0.14 + 0.08 * self.shut, Ink::Primary);
                    if space.sees(plate[0], out) {
                        let edge = 0.3 + 0.28 * self.shut;
                        space.line(&[plate[1], plate[2]], edge, 1., Ink::Primary);
                        space.line(&[plate[0], plate[3]], 0.6 * edge, 0.8, Ink::Primary);
                    }
                }
                let rim = [at(BLADE_STEPS, -1.), at(BLADE_STEPS, 1.)];
                space.line(&rim, 0.56, 1.3, Ink::Primary);
            }
        }
        if self.shut > 0. {
            space.part(Part::Hud, |space| {
                let at = [0., 0., SHUTTER + 3.];
                space.rune(&self.frame, at, (11., 0.), 5, 0.6 * self.shut, Ink::Muted);
            });
        }
    }

    /// How brightly the lock is firing: all at once, and gone before it lets go.
    fn flash(&self) -> f32 {
        ramp(FIRES - 0.012, FIRES, self.t) * (1. - ramp(FIRES, 0.8, self.t))
    }

    /// The discharge: rings thrown both ways along the axis, wider as they go,
    /// and the beam they ride on.
    fn discharge(&self, space: &mut Space) {
        for ripple in 0..RIPPLES {
            let gone = (self.t - FIRES - 0.022 * ripple as f32) / 0.15;
            if !(0. ..1.).contains(&gone) {
                continue;
            }
            let out = 1. - (1. - gone).powi(2);
            let fade = (1. - gone) * ramp(0., 0.06, gone);
            for side in [-1., 1.] {
                let z = side * (SHUTTER + 125. * out);
                space.arc(
                    &self.frame,
                    (12. + 40. * out, z),
                    (0., TAU),
                    0.6 * fade,
                    2.2 - 1.2 * gone,
                    if ripple == 0 {
                        Ink::Muted
                    } else {
                        Ink::Primary
                    },
                );
            }
        }
        let flash = self.flash();
        if flash <= 0. {
            return;
        }
        const STEPS: usize = 10;
        for side in [-1., 1.] {
            for step in 0..STEPS {
                let at = |n: usize| {
                    let z = SHUTTER + 135. * n as f32 / STEPS as f32;
                    self.frame.place([0., 0., side * z])
                };
                let a = flash * (1. - step as f32 / STEPS as f32);
                space.line(&[at(step), at(step + 1)], 0.16 * a, 9., Ink::Primary);
                space.line(&[at(step), at(step + 1)], 0.6 * a, 1.6, Ink::Muted);
            }
        }
    }

    /// Dust on tilted orbits among the rotors, each with a short trail, which
    /// gives the space between the solids a depth of its own.
    fn motes(&self, space: &mut Space) {
        let q = TAU * self.t;
        space.part(Part::Atmosphere, |space| {
            for n in 0..MOTES {
                let seed = |k: i32| hash(n as i32, k);
                let orbit = self
                    .frame
                    .turned([0., 0., 1.], TAU * seed(1))
                    .turned([1., 0., 0.], PI * seed(2));
                let turns = if n % 3 == 0 { -1. } else { 1. + (n % 2) as f32 };
                let r = 36. + 62. * seed(3);
                let at = |back: f32| orbit.place(round(r, TAU * seed(4) + turns * (q - back), 0.));
                let a = 0.24 + 0.3 * seed(5);
                let ink = if n % 5 == 0 { Ink::Muted } else { Ink::Primary };
                space.line(&[at(0.09), at(0.045), at(0.)], 0.4 * a, 0.8, ink);
                space.dot(at(0.), 1.1 + 1.1 * seed(6), a, ink);
            }
        });
    }
}

/// When rotor `j` lets go: the inner one first.
fn lets_go(j: usize) -> f32 {
    LETS_GO + STAGGER * (ROTORS - 1 - j) as f32
}

/// How far rotor `j` has travelled from letting go to being caught, which it is
/// from the catch until it lets go again. It starts slowly and stops hard.
fn travel(t: f32, j: usize) -> f32 {
    let took = CAUGHT[j] + 1. - lets_go(j);
    let gone = clamp(fract(t - lets_go(j)) / took);
    0.5 * ramp(0., 1., gone) + 0.5 * gone * gone
}

/// The shake a rotor takes as it is caught, in radians, dying away at once.
fn knock(t: f32, j: usize) -> f32 {
    let since = t - CAUGHT[j];
    if since <= 0. {
        return 0.;
    }
    0.13 * (-38. * since).exp() * (190. * since).sin()
}

/// How firmly rotor `j` is held: 1 from its catch until it lets go.
fn held(t: f32, j: usize) -> f32 {
    ramp(CAUGHT[j] - 0.01, CAUGHT[j] + 0.01, t) * (1. - ramp(lets_go(j) - 0.02, lets_go(j), t))
}

/// Ribs cut across one flat face of a segment.
fn ribs(space: &mut Space, pose: &Pose, (r, z): (f32, f32), (start, span): (f32, f32), ink: Ink) {
    const RIBS: usize = 5;
    for n in 1..=RIBS {
        let p = start + span * n as f32 / (RIBS + 1) as f32;
        let long = n == 3;
        let reach = if long { 0.72 } else { 0.4 } * HALF_WIDTH;
        space.line(
            &[
                pose.place(round(r - reach, p, z)),
                pose.place(round(r + reach, p, z)),
            ],
            if long { 0.5 } else { 0.28 },
            if long { 1.4 } else { 0.9 },
            ink,
        );
    }
}

#[cfg(test)]
mod tests;
