//! Sounder: a pod hangs in the deep under a floe and reads the ice overhead.
//!
//! The viewer is under the ice too, looking up. A blade of sound turns about the
//! pod and climbs to the ceiling, and each spire it crosses lights up and fades
//! behind it. On the reveal the pod sends a ping: a shell opens out from it,
//! breaks on the ice, and every spire answers at once. A busy fleet turns a
//! second blade across from the first.
//!
//! Each counted agent is a lamp on a short line hung from the rim of the floe,
//! in order round it, blocked first. A long gap opens more floes, each with its
//! own share of them.

use super::support::{Bay, bays, relay, story};
use crate::ambient::{
    bench::{
        Bench, show,
        solid::{badge, fitted, glow, mix},
    },
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, round},
    stage::{TAU, clamp, fract, hash, ramp},
};

/// The length of gap one floe asks for down it and across it, and the most a gap
/// holds. A tall gap lets the pod down deeper before it opens another floe.
const PITCH: (f64, f64) = (340., 232.);
const FLOES: (usize, usize) = (2, 4);
/// The room one floe is composed in.
const ROOM: (f64, f64) = (228., 252.);
/// The floe's radius, and the rings and sectors its underside is cut into.
const RIM: f32 = 101.;
const RINGS: usize = 6;
const SECTORS: usize = 30;
/// The floe's thickness, and how far under it the pod hangs: the least
/// and the most.
const THICK: f32 = 11.;
const DEEP: (f32, f32) = (128., 270.);
/// The spires, and how long the longest is.
const SPIRES: usize = 25;
const LONGEST: f32 = 54.;
/// The turns a blade makes in a loop.
const TURNS: f32 = 3.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let vertical = bench.down() >= bench.across();
    let (pitch, most) = if vertical {
        (PITCH.0, FLOES.0)
    } else if bench.narrow() {
        (PITCH.1, FLOES.0)
    } else {
        (PITCH.1, FLOES.1)
    };
    for bay in bays(bench, pitch, most) {
        let size = fitted(bench, bay.step, ROOM);
        let high = if vertical {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        let ping = (relay(story, bay.i, bay.n) as f32, story.u as f32);
        let floe = Floe::at(g.t, bench.load() as f32, ping, (bay.i, high as f32));
        floe.draw(g, bench.inset((bay.x, bay.y), size), &bay);
    }
}

/// One floe and the pod under it at one instant.
struct Floe {
    t: f32,
    load: f32,
    /// How strongly the ping shows, and how far through it the pod is.
    ping: (f32, f32),
    i: usize,
    /// How far under the floe the pod hangs.
    deep: f32,
    /// The floe, its Z axis straight down into the deep.
    pose: Pose,
}

impl Floe {
    fn at(t: f32, load: f32, ping: (f32, f32), (i, high): (usize, f32)) -> Self {
        let q = TAU * t + 1.7 * i as f32;
        // The floe hangs at the top of the room, and the pod sinks until it is seen
        // just clear of the bottom: the deeper it is, the nearer the viewer.
        let (top, foot) = (74. - 0.46 * high, 0.5 * high - 28.);
        let sunk = (354. * foot - 340. * top) / (282. + 0.54 * foot);
        let deep = sunk.clamp(DEEP.0, DEEP.1);
        let spare = 0.3 * (sunk - deep).max(0.);
        Self {
            t,
            load,
            ping,
            i,
            deep,
            pose: Pose::FRONT
                .standing_at([0., top + spare, -14.])
                .turned([1., 0., 0.], -0.98 - 0.09 * q.sin())
                .turned([0., 1., 0.], 0.13 * q.cos()),
        }
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: &Bay) {
        let mut space = Space::behind(Vec::new());
        self.deep(&mut space);
        self.ice(&mut space);
        for n in 0..SPIRES {
            self.spire(&mut space, n);
        }
        self.blade(&mut space, 0., 1.);
        let second = ramp(0.2, 0.5, self.load);
        if second > 0. {
            self.blade(&mut space, 0.5 * TAU, 0.7 * second);
        }
        self.pod(&mut space);
        self.shell(&mut space);
        let n = bay.c.len();
        let r = if n > 18 { 3.4 } else { 4.3 };
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        for j in 0..n {
            let at = self.lamp(j, n);
            space.line(&[self.eyelet(j, n), at], 0.5, 1., Ink::Primary);
            glow(&mut space, at, r, bay.c.get(j), beat);
        }
        show(g, bench, space);
        for j in 0..n {
            badge(g, bench, self.lamp(j, n), r, bay.c.get(j));
        }
    }

    /// The bearing of the first blade.
    fn bearing(&self) -> f32 {
        TAU * (TURNS * self.t + 0.31 * self.i as f32)
    }

    /// How freshly a blade has crossed `bearing`: 1 as it does, fading over most
    /// of a turn. The ping answers everywhere at once.
    fn fresh(&self, bearing: f32) -> f32 {
        let since = |blade: f32| fract((self.bearing() + blade - bearing) / TAU);
        let fade = |since: f32| (1. - since / 0.6).max(0.).powi(2) * ramp(0., 0.012, since);
        let second = ramp(0.2, 0.5, self.load);
        fade(since(0.))
            .max(0.7 * second * fade(since(0.5 * TAU)))
            .max(self.answered())
    }

    /// How brightly the ice still answers the ping.
    fn answered(&self) -> f32 {
        let (level, u) = self.ping;
        level * ramp(0.44, 0.5, u) * (1. - ramp(0.5, 0.86, u))
    }

    /// How far under the floe's own level the ice hangs at `r` and `bearing`,
    /// before its spires.
    fn sag(&self, r: f32, bearing: f32) -> f32 {
        let k = self.i as f32;
        let swell = 5. * (3. * bearing + k).sin() + 3.4 * (7. * bearing - 2. * k).cos();
        let lobe = 9. * (0.055 * r + 1.3 * k).cos();
        (swell + lobe) * ramp(0., 30., r) * (1. - 0.5 * ramp(0.7 * RIM, RIM, r))
    }

    /// The radius of the rim at `bearing`: a floe is broken, not cut round.
    fn rim(&self, bearing: f32) -> f32 {
        let k = self.i as f32;
        RIM * (0.96 + 0.028 * (5. * bearing + k).sin() + 0.026 * (11. * bearing - k).cos())
    }

    /// The stage's point of the ice at a share `u` of the way out.
    fn under(&self, u: f32, bearing: f32) -> V3 {
        let r = u * self.rim(bearing);
        self.pose.place(round(r, bearing, self.sag(r, bearing)))
    }

    /// The underside of the floe, its broken edge, and the seams the blade has
    /// just read.
    fn ice(&self, space: &mut Space) {
        let bearing = |s: usize| TAU * s as f32 / SECTORS as f32;
        let u = |ring: usize| (ring as f32 / RINGS as f32).powf(0.8);
        for s in 0..SECTORS {
            let (from, to) = (bearing(s), bearing(s + 1));
            let lit = self.fresh(0.5 * (from + to));
            for ring in 0..RINGS {
                let cell = [
                    self.under(u(ring), from),
                    self.under(u(ring + 1), from),
                    self.under(u(ring + 1), to),
                    self.under(u(ring), to),
                ];
                space.sheet(&cell, 0.15 + 0.1 * lit, Ink::Primary);
                let seam = [cell[1], cell[2]];
                let edge = ring + 1 == RINGS;
                let a = if edge { 0.62 } else { 0.22 + 0.36 * lit };
                space.line(&seam, a, if edge { 1.9 } else { 0.9 }, Ink::Primary);
            }
            // The edge of the floe, standing up out of the water.
            let top = |b: f32| {
                self.pose
                    .place(round(self.rim(b), b, self.sag(RIM, b) - THICK))
            };
            let (low, high) = (self.under(1., from), top(from));
            let wall = [low, self.under(1., to), top(to), high];
            let out = self.pose.aim(round(1., 0.5 * (from + to), 0.));
            space.face(&wall, out, 0.25, Ink::Primary);
            if space.sees(low, out) {
                space.line(&[high, top(to)], 0.45, 1., Ink::Primary);
                if s % 3 == self.i % 3 {
                    space.line(&[low, high], 0.4, 0.9, Ink::Primary);
                }
            }
        }
    }

    /// Where spire `n` hangs: how far out, at what bearing, and how long.
    fn stand(&self, n: usize) -> (f32, f32, f32) {
        let seed = |k: i32| hash(n as i32 + 40 * self.i as i32, k + 3);
        // Sunflower order keeps them apart without lining them up.
        let share = (n as f32 + 0.9) / SPIRES as f32;
        let r = 0.86 * RIM * share.sqrt();
        let long = LONGEST * mix(0.3, 1., seed(1)) * (1. - 0.45 * share);
        (r, 2.399_963 * n as f32 + 0.3 * seed(2), long)
    }

    /// One spire of ice: a faceted cone, bright while its echo is fresh.
    fn spire(&self, space: &mut Space, n: usize) {
        let (r, bearing, long) = self.stand(n);
        let lit = self.fresh(bearing);
        let foot = self.sag(r, bearing);
        let wide = 4. + 0.13 * long;
        let pose = self.pose.moved(round(r, bearing, foot - 1.));
        let ice = Finish {
            ink: Ink::Primary,
            face: 0.17 + 0.08 * lit,
            edge: 0.,
            width: 1.,
        };
        const SIDES: usize = 5;
        let profile = [(wide, 0.), (0.5 * wide, 0.42 * long), (0., long)];
        space.lathe(&pose, &profile, SIDES, ice);
        for side in 0..SIDES {
            let angle = TAU * side as f32 / SIDES as f32;
            let out = pose.aim(round(1., angle, 0.3));
            let run = profile.map(|(r, z)| pose.place(round(r, angle, z)));
            if space.sees(run[1], out) {
                space.line(&run, 0.34 + 0.26 * lit, 1. + 0.4 * lit, Ink::Primary);
            }
        }
        if lit > 0.05 {
            let tip = pose.place([0., 0., long]);
            space.lamp(tip, 6. + 5. * lit, 0.6 * lit, Ink::Muted);
        }
    }

    /// The pod's own middle.
    fn hung(&self) -> V3 {
        let q = TAU * self.t;
        [2.4 * (2. * q).sin(), 2.4 * q.cos(), self.deep]
    }

    /// One blade of sound: a sheet from the pod up to the ice, and the line it
    /// reads there.
    fn blade(&self, space: &mut Space, aside: f32, strong: f32) {
        const STEPS: usize = 12;
        let bearing = self.bearing() + aside;
        let pod = self.pose.place(self.hung());
        let read: Vec<V3> = (0..=STEPS)
            .map(|n| self.under(n as f32 / STEPS as f32, bearing))
            .collect();
        for pair in read.windows(2) {
            space.sheet(&[pod, pair[0], pair[1]], 0.34 * strong, Ink::Muted);
        }
        for pair in read.windows(3).step_by(2) {
            space.line(pair, 0.6 * strong, 2.1, Ink::Muted);
        }
        space.line(&[pod, read[STEPS]], 0.6 * strong, 1.5, Ink::Muted);
        space.line(&[pod, read[0]], 0.3 * strong, 1., Ink::Muted);
        // The echo runs back down the blade.
        for n in 0..4 {
            let f = fract(9. * self.t + n as f32 / 4.);
            let from = read[3 + 3 * n];
            let at: V3 = core::array::from_fn(|k| mix(from[k], pod[k], f));
            space.dot(at, 2.6, 0.6 * strong * (1. - f), Ink::Muted);
        }
    }

    /// The pod: a turned body in a cage, on its line from the ice.
    fn pod(&self, space: &mut Space) {
        let hung = self.hung();
        let line = [
            self.under(0., 0.),
            self.pose.place(add(hung, [0., 0., -15.])),
        ];
        space.line(&line, 0.42, 1.1, Ink::Primary);
        let pose = self.pose.moved(hung).turned([0., 0., 1.], self.bearing());
        let hull = Finish {
            ink: Ink::Muted,
            face: 0.25,
            edge: 0.56,
            width: 1.2,
        };
        let profile = [
            (2., -15.),
            (6., -12.),
            (11., -3.),
            (11., 4.),
            (5., 11.),
            (0., 13.),
        ];
        space.lathe(&pose, &profile, 10, hull);
        for fin in 0..3 {
            let angle = TAU * fin as f32 / 3.;
            let blade = [
                pose.place(round(10., angle, -4.)),
                pose.place(round(19., angle, 2.)),
                pose.place(round(19., angle, 9.)),
                pose.place(round(9., angle, 6.)),
            ];
            space.sheet(&blade, 0.25, Ink::Muted);
            space.line(&blade, 0.5, 1., Ink::Muted);
        }
        let level = 0.5 + 0.5 * (6. * TAU * self.t).cos();
        let eye = add(hung, [0., 0., -16.]);
        space.lamp(self.pose.place(eye), 12. + 5. * level, 0.6, Ink::Muted);
    }

    /// The ping: hoops of a shell that opens from the pod until it meets the ice.
    fn shell(&self, space: &mut Space) {
        let (level, u) = self.ping;
        let grown = ramp(0.12, 0.5, u);
        let a = level * (1. - ramp(0.46, 0.56, u)) * ramp(0.1, 0.16, u);
        if a <= 0.01 {
            return;
        }
        let r = mix(12., self.deep - 8., grown);
        let centre = self.pose.moved(self.hung());
        for hoop in 0..6 {
            // From near the shell's crown down to its widest.
            let lean = 0.25 * TAU * (hoop as f32 + 0.6) / 6.;
            let (wide, high) = (r * lean.sin(), -r * lean.cos());
            if wide < RIM {
                let faint = a * (0.62 - 0.07 * hoop as f32);
                space.arc(&centre, (wide, high), (0., TAU), faint, 1.3, Ink::Muted);
            }
        }
    }

    /// The bearing lamp `j` of `n` hangs at. The first is nearest the viewer.
    fn berth(j: usize, n: usize) -> f32 {
        // Blocked agents come first in the census, so they take the near side.
        let place = j.div_ceil(2) as f32 * if j.is_multiple_of(2) { 1. } else { -1. };
        0.25 * TAU + TAU * place / n.max(1) as f32
    }

    /// Where the line of lamp `j` is made fast.
    fn eyelet(&self, j: usize, n: usize) -> V3 {
        let rank = if n > 14 { (j / 2 % 3) as f32 } else { 0. };
        self.under(0.97 - 0.13 * rank, Self::berth(j, n))
    }

    /// Where lamp `j` of `n` hangs, stirred a little by the water.
    fn lamp(&self, j: usize, n: usize) -> V3 {
        let bearing = Self::berth(j, n);
        let stir = 2. * (TAU * (2. * self.t + 0.21 * j as f32)).sin();
        // In a crowd neighbours hang at three depths, so no two touch.
        let rank = if n > 14 { (j / 2 % 3) as f32 } else { 0. };
        let r = (0.97 - 0.13 * rank) * self.rim(bearing);
        let drop = self.sag(r, bearing) + 15.;
        self.pose
            .place(add(round(r, bearing, drop), [stir, 0., 0.]))
    }

    /// Bubbles off the pod, and motes in the dark water.
    fn deep(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..34 {
                let seed = |k: i32| hash(n + 50 * self.i as i32, k + 11);
                let up = fract(seed(1) + self.t * (1 + n % 2) as f32);
                let at = [
                    120. * (2. * seed(2) - 1.) + 4. * (TAU * (self.t + seed(3))).sin(),
                    mix(0.9, -0.5, up) * self.deep,
                    130. * (seed(4) - 0.5),
                ];
                let a = 0.5 * clamp(4. * up) * clamp(4. * (1. - up)) * mix(0.4, 1., seed(5));
                space.dot(at, 1.4 + 1.6 * seed(6), a, Ink::Primary);
            }
            for n in 0..9 {
                let up = fract(n as f32 / 9. + 4. * self.t);
                let hung = self.hung();
                let sway = 5. * (TAU * (3. * up + 0.4 * n as f32)).sin() * up;
                let at = add(hung, [sway, 6. * hash(n, 9), -16. - (self.deep - 34.) * up]);
                let a = 0.55 * (1. - up);
                space.arc(
                    &Pose::FRONT.standing_at(self.pose.place(at)),
                    (1.2 + 1.8 * up, 0.),
                    (0., TAU),
                    a,
                    0.8,
                    Ink::Primary,
                );
            }
        });
    }
}

#[cfg(test)]
mod tests;
