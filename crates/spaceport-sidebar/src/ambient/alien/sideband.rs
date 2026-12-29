//! Sideband: two carrier waves wound round one line, coming at the viewer out
//! of the distance. Tuned alike they run as one coil. As the second drifts off
//! the first they fall in and out of step along the line: in step they swell
//! into one wide coil, out of step they shrink to a tight braid. The swells ride
//! the line through a gate, and each one that passes throws up the bars of the
//! spectrum below, where the two carriers and their sidebands stand apart by as
//! much as the carriers are out of tune.
//!
//! Both coils, the shell about them and the spectrum read one beat, so nothing
//! here can swell on its own. The camera and the light are
//! [`space`](super::super::space)'s.

use super::super::strain;
use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Sector, Space, V3, add, dot, round, sub},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
};
use core::f32::consts::PI;

/// The line the carriers run along: its far end, high and to the left, and its
/// near one.
const FAR: V3 = [-152., -96., -96.];
const NEAR: V3 = [104., 14., 84.];
/// The turns a carrier makes along the line and the turns it advances in a
/// loop, and the most turns the second drifts off it.
const TURNS: f32 = 8.;
const ADVANCE: f32 = 4.;
const DRIFT: f32 = 3.;
/// The swells that pass any one place in a loop.
const SWELLS: f32 = 4.;
/// A coil's radius out of step and in it, and how thick a carrier is.
const TIGHT: f32 = 9.;
const WIDE: f32 = 47.;
const THICK: f32 = 4.2;
/// The points along one carrier, and the hoops of the shell about them both.
const STEPS: usize = 132;
const HOOPS: usize = 10;

/// How far along the line the gate stands, its radius and its blocks.
const GATE: f32 = 0.55;
const GATE_RING: f32 = 62.;
const BLOCKS: usize = 12;

/// The bars of the spectrum, how far each stands from the next, the level they
/// stand on and the tallest one.
const BARS: i32 = 8;
const PITCH: f32 = 11.4;
const LEVEL: f32 = 101.;
const TALLEST: f32 = 54.;
const MOTES: usize = 34;

pub(super) fn plot(g: &mut G) {
    let beat = Beat::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(beat.covers());
    beat.shell(&mut space);
    beat.carriers(&mut space);
    beat.gate(&mut space);
    beat.spectrum(&mut space);
    beat.motes(&mut space);
    beat.strain(&mut space);
    space.draw(g);
}

/// The two carriers of the pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Carrier {
    First,
    Second,
}

/// The pair at one instant.
struct Beat {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// How many turns the second carrier drifts off the first along the line.
    drift: f32,
    /// The line, its Z axis along it from the far end, and how long it is.
    line: Pose,
    length: f32,
}

impl Beat {
    /// `t` of the way through the loop, with the review control at `m` and the
    /// machines under `load`.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let sway = [10. * q.sin(), 7. * (q + 1.).cos(), 0.];
        let (from, to) = (sub(FAR, sway), add(NEAR, sway));
        let way = sub(to, from);
        let length = dot(way, way).sqrt();
        // In tune as the loop opens, furthest out in the middle of it.
        let out = ramp(0.08, 0.42, t) * (1. - ramp(0.66, 0.95, t));
        Self {
            t,
            load,
            drift: out * (DRIFT + 0.8 * m),
            line: Pose::along(from, to),
            length,
        }
    }

    /// How far the second carrier is ahead of the first, `s` along the line, in
    /// turns.
    fn lead(&self, s: f32) -> f32 {
        self.drift * (s - GATE) - SWELLS * self.t
    }

    /// How nearly in step the two are `s` along the line, from 0 to 1.
    fn swell(&self, s: f32) -> f32 {
        let step = (PI * self.lead(s)).cos();
        step * step
    }

    /// Where `carrier` is, `s` along the line.
    fn coil(&self, carrier: Carrier, s: f32) -> V3 {
        let first = TAU * (TURNS * s - ADVANCE * self.t);
        let (angle, aside) = match carrier {
            Carrier::First => (first, 0.),
            Carrier::Second => (first + TAU * self.lead(s), THICK * 1.3),
        };
        let hiss = match carrier {
            Carrier::First => (TAU * (31. * s - 7. * self.t)).sin(),
            Carrier::Second => (TAU * (37. * s + 5. * self.t)).sin(),
        };
        // Under load each carrier picks up noise of its own.
        let r = TIGHT + (WIDE - TIGHT) * self.swell(s) + 7. * self.load * hiss;
        self.line.place(round(r - aside, angle, s * self.length))
    }

    /// Beads along both carriers hide what is behind them.
    fn covers(&self) -> Vec<Cover> {
        const EACH: usize = 6;
        (0..STEPS)
            .step_by(EACH)
            .flat_map(|n| {
                [Carrier::First, Carrier::Second].map(|carrier| Cover::Ball {
                    at: self.coil(carrier, n as f32 / STEPS as f32),
                    r: 1.1 * THICK,
                })
            })
            .collect()
    }

    /// The two carriers: round pipes, each with a line of light down it.
    fn carriers(&self, space: &mut Space) {
        for (carrier, ink) in [
            (Carrier::First, Ink::Primary),
            (Carrier::Second, Ink::Muted),
        ] {
            let points: Vec<V3> = (0..=STEPS)
                .map(|n| self.coil(carrier, n as f32 / STEPS as f32))
                .collect();
            let finish = Finish {
                ink,
                face: 0.24,
                edge: 0.,
                width: 0.,
            };
            space.pipe(&points, |f| THICK * ends(f), 5, finish);
            for (n, piece) in points.windows(3).enumerate().step_by(2) {
                let s = n as f32 / STEPS as f32;
                let lit = ends(s) * (0.44 + 0.16 * self.swell(s));
                space.line(piece, 0.42 * lit, 2.1 * THICK, ink);
                space.line(piece, lit, 1.6, ink);
            }
        }
    }

    /// The shell about them: hoops as wide as the pair swells, so a swell is a
    /// shape that can be watched down the line.
    fn shell(&self, space: &mut Space) {
        space.part(Part::Hud, |space| {
            for hoop in 0..HOOPS {
                let s = (hoop as f32 + 0.5) / HOOPS as f32;
                let swell = self.swell(s);
                let r = TIGHT + (WIDE - TIGHT) * swell + 9.;
                let a = ends(s) * (0.07 + 0.15 * swell);
                let level = (r, s * self.length);
                space.arc(&self.line, level, (0., TAU), a, 0.8, Ink::Primary);
            }
        });
    }

    /// The gate: a ring of blocks round the line that clench as a swell passes,
    /// and the hoop each swell throws off.
    fn gate(&self, space: &mut Space) {
        let swell = self.swell(GATE);
        let stand = self.line.moved([0., 0., GATE * self.length]);
        for block in 0..BLOCKS {
            let span = TAU / BLOCKS as f32;
            let r = GATE_RING - 3. * swell;
            let ink = if block % 3 == 0 {
                Ink::Muted
            } else {
                Ink::Primary
            };
            space.sector(
                &stand,
                &Sector {
                    inner: r,
                    outer: r + 8.,
                    z: (-6., 6.),
                    start: span * block as f32 + 0.05,
                    span: span - 0.1,
                },
                Finish {
                    ink,
                    face: 0.22,
                    edge: 0.4 + 0.2 * swell,
                    width: 1.1,
                },
            );
            let p = span * (block as f32 + 0.5);
            let tooth = stand.place(round(r - 1., p, 0.));
            space.lamp(tooth, 3. + 5. * swell, 0.2 + 0.4 * swell, ink);
        }
        // A swell crosses the gate each time the lead there is a whole turn.
        let since = fract(SWELLS * self.t);
        let out = 1. - (1. - since).powi(2);
        let level = (GATE_RING + 10. + 24. * out, 10. * out);
        let a = 0.5 * (1. - since).powi(2) * ramp(0., 0.05, since);
        space.arc(&stand, level, (0., TAU), a, 1.3, Ink::Muted);
    }

    /// Driven hard, the gate strikes at the carriers as they go through it, and
    /// sheds sparks down the line.
    fn strain(&self, space: &mut Space) {
        const SPARKS: usize = 24;
        for n in 0..SPARKS {
            let seed = |k: i32| hash(n as i32, k + 270);
            let f = fract(4. * self.t + seed(1));
            let at = |f: f32| {
                let r = GATE_RING + (6. + 40. * seed(2)) * f;
                let s = GATE + (0.05 + 0.4 * seed(3)) * f;
                self.line.place(round(r, TAU * seed(4), s * self.length))
            };
            let a = 0.6 * self.load * (1. - f) * ramp(0., 0.08, f);
            space.line(&[at((f - 0.14).max(0.)), at(f)], a, 1.6, Ink::Muted);
        }
        let stand = self.line.moved([0., 0., GATE * self.length]);
        strain::arcs(space, self.t, self.load, |strike| {
            let block = strike.pick(1, BLOCKS) as f32 + 0.5;
            let from = stand.place(round(GATE_RING, TAU * block / BLOCKS as f32, 0.));
            let carrier = if strike.seed(2) < 0.5 {
                Carrier::First
            } else {
                Carrier::Second
            };
            (
                from,
                self.coil(carrier, GATE + 0.12 * (strike.seed(3) - 0.5)),
            )
        });
    }

    /// How tall the bar `x` of the way from the middle to either end stands: the
    /// two carriers, a share of the drift apart, and the sidebands outside them.
    fn energy(&self, x: f32) -> f32 {
        let off = 0.3 * self.drift / DRIFT;
        let swell = self.swell(GATE);
        let line = |at: f32, high: f32| high * pulse((x - at) / 0.075);
        let carriers = line(-off, 1.).max(line(off, 1.)) * (0.5 + 0.5 * swell);
        let apart = clamp(self.drift);
        let first = line(-2. * off, 0.62).max(line(2. * off, 0.62));
        let second = line(-3. * off, 0.36).max(line(3. * off, 0.36));
        let bands = first.max(second) * apart * swell;
        // Noise lifts the floor between the lines.
        let hiss = (TAU * (2.7 * x + 7. * self.t)).sin() * (TAU * (4.3 * x - 5. * self.t)).cos();
        let noise = self.load * (0.4 + 0.3 * hiss);
        0.05 + 0.95 * carriers.max(bands).max(noise)
    }

    /// The spectrum: a curved rank of solid bars under the line.
    fn spectrum(&self, space: &mut Space) {
        for bar in -BARS..=BARS {
            let x = bar as f32 / BARS as f32;
            let high = TALLEST * self.energy(x);
            let hot = clamp(1.6 * self.energy(x) - 0.3);
            let ink = if bar % 2 == 0 {
                Ink::Primary
            } else {
                Ink::Muted
            };
            // The rank bends round toward the viewer at both ends.
            let foot = [PITCH * bar as f32, LEVEL, 20. + 34. * x * x];
            let pose = Pose::FRONT
                .moved([foot[0], LEVEL - high / 2., foot[2]])
                .turned([0., 1., 0.], -0.6 * x);
            let finish = Finish {
                ink,
                face: 0.2,
                edge: 0.3 + 0.3 * hot,
                width: 1.,
            };
            space.block(&pose, [3.9, high / 2., 3.9], finish);
            let cap = [foot[0], LEVEL - high, foot[2]];
            space.lamp(cap, 3. + 6. * hot, 0.15 + 0.4 * hot, ink);
        }
        space.part(Part::Plate, |space| {
            for (z, a) in [(-8., 0.24), (8., 0.4)] {
                let rail = |f: f32| {
                    let x = 2.2 * f - 1.1;
                    [PITCH * BARS as f32 * x, LEVEL + 1., 20. + 34. * x * x + z]
                };
                space.curve((16, 4), rail, a, 1., Ink::Primary);
            }
        });
    }

    /// Dust drawn down the line through the gate, wound round it as the
    /// carriers are.
    fn motes(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..MOTES {
                let seed = |k: i32| hash(n as i32, k + 80);
                let turns = if n % 3 == 0 { 2. } else { 1. };
                let s = fract(seed(1) + turns * self.t);
                let r = 26. + 62. * seed(2);
                let at = |back: f32| {
                    let along = s - back;
                    let p = TAU * (seed(3) + along);
                    self.line.place(round(r, p, along * self.length))
                };
                let a = ends(s) * (0.3 + 0.3 * seed(4));
                let ink = if n % 3 == 0 { Ink::Muted } else { Ink::Primary };
                space.line(&[at(0.03), at(0.)], 0.5 * a, 0.8, ink);
                space.dot(at(0.), 1.1 + 1.1 * seed(5), a, ink);
            }
        });
    }
}

/// How much of a carrier shows `s` along the line: it comes up out of the
/// distance and goes before it reaches the camera.
fn ends(s: f32) -> f32 {
    ramp(0., 0.16, s) * (1. - ramp(0.86, 1., s))
}

#[cfg(test)]
mod tests;
