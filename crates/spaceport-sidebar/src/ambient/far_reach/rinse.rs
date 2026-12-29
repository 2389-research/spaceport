//! Rinse: jars on a chain washer, carried round under the jets and through a
//! bath.
//!
//! Two chains run round two pairs of toothed wheels, and the jars hang upright
//! between them all the way round. The chain moves on in steps. In each pause the
//! spray bar down the middle fires both ways. A jar goes down through the spray,
//! under the bath, and comes up streaming. Once a loop the pressure climbs and
//! the whole bar flushes.
//!
//! Every counted agent is a jar with its mark on its glass, and hooks nobody has
//! filled ride round empty. A blocked jar is clamped shut. A busier fleet washes
//! at a higher pressure. The chain runs along whichever way the gap is longer.

use super::depth::{badge, glow, mix};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, scale},
    stage::{TAU, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The steps the chain takes round in a loop.
const STEPS: f32 = 12.;
/// The teeth of a wheel, one to a link of the chain.
const TEETH: usize = 16;
/// How far in front of and behind the jars the two chains run.
const DEEP: f32 = 21.;
/// The fewest hooks on the chain.
const HOOKS: usize = 12;
/// The most jars that hang in a single lane.
const CROWD: usize = 24;
/// When the bar starts its flush, and when it is spent.
const FLUSH: (f32, f32) = (0.5, 0.74);

pub(super) fn plot(g: &mut G, bench: Bench) {
    let marks = bench.marks();
    let n = marks.len();
    let half = (bench.across() as f32, bench.down() as f32);
    let washer = Washer::at(g.t, bench.load() as f32, half, n);
    let mut space = Space::behind(Vec::new());
    washer.housing(&mut space);
    washer.wheels(&mut space);
    washer.chains(&mut space);
    washer.spray(&mut space);
    washer.bath(&mut space);
    let beat = 0.5 + 0.5 * (4. * TAU * washer.t).sin();
    let r = (0.5 * washer.jar).max(3.3);
    let mut jars = Vec::with_capacity(n);
    for hook in 0..washer.hooks {
        let status = washer.rider(hook).map(|j| marks.get(j));
        let at = washer.jar(&mut space, hook, status);
        if let Some(status) = status {
            glow(&mut space, at, r, status, beat);
            jars.push((at, status));
        }
    }
    show(g, bench, space);
    for (at, status) in jars {
        badge(g, bench, at, r, status);
    }
}

/// The washer at one instant.
struct Washer {
    t: f32,
    load: f32,
    /// Whether the chain runs up and down, rather than from side to side.
    upright: bool,
    /// Half the distance between the wheels, their radius, and one link.
    long: f32,
    wheel: f32,
    link: f32,
    links: usize,
    /// The jars on the chain, the hooks they are shared over, and a jar's radius.
    n: usize,
    hooks: usize,
    jar: f32,
    view: Pose,
}

impl Washer {
    fn at(t: f32, load: f32, half: (f32, f32), n: usize) -> Self {
        let q = TAU * t;
        let upright = half.1 >= half.0;
        let (along, across) = if upright {
            (0.89 * half.1 - 26., 0.52 * half.0)
        } else {
            (0.84 * half.0 - 14., 0.45 * half.1)
        };
        let wheel = across.min(62.);
        let link = TAU * wheel / TEETH as f32;
        // An even number of links keeps the wheels' spokes in step with the loop.
        let straight = (2. * (along - wheel) / link).floor().max(1.);
        let long = 0.5 * link * straight;
        let links = TEETH + 2 * straight as usize;
        let hooks = n.max(HOOKS);
        let pitch = links as f32 * link / hooks as f32;
        Self {
            t,
            load,
            upright,
            long,
            wheel,
            link,
            links,
            n,
            hooks,
            // A crowd hangs in two lanes, one behind the other, so its jars can be
            // larger than the room between hooks.
            jar: if n > CROWD {
                (0.4 * pitch).min(9.)
            } else {
                (0.29 * pitch).min(12.)
            },
            view: Pose::FRONT
                .moved([
                    0.,
                    if upright {
                        -8. + 0.12 * (half.1 - 236.).max(0.)
                    } else {
                        -6.
                    },
                    -16.,
                ])
                .turned(
                    [1., 0., 0.],
                    (-0.2 + 0.05 * (q + 1.).sin()) * (236. / half.1).min(1.),
                )
                .turned(
                    [0., 1., 0.],
                    (0.36 + 0.3 * q.sin()) * if upright { 1. } else { 96. / half.0 },
                ),
        }
    }

    /// A point `along` the way the chain runs, `out` from its middle line and
    /// `deep` toward the viewer.
    fn p(&self, along: f32, out: f32, deep: f32) -> V3 {
        if self.upright {
            self.view.place([out, along, deep])
        } else {
            self.view.place([along, out, deep])
        }
    }

    /// How far round the chain has gone, and how far through this step it is.
    fn gone(&self) -> (f32, f32) {
        let at = self.t * STEPS;
        let f = fract(at);
        ((at.floor() + ramp(0.38, 1., f)) / STEPS, f)
    }

    /// The place `u` of the way round the chain: along and out.
    fn round(&self, u: f32) -> (f32, f32) {
        let (long, wheel) = (self.long, self.wheel);
        let (run, bend) = (2. * long, PI * wheel);
        let d = fract(u) * 2. * (run + bend);
        if d < run {
            (d - long, wheel)
        } else if d < run + bend {
            let (sin, cos) = ((d - run) / wheel).sin_cos();
            (long + wheel * sin, wheel * cos)
        } else if d < 2. * run + bend {
            (long - (d - run - bend), -wheel)
        } else {
            let (sin, cos) = ((d - 2. * run - bend) / wheel).sin_cos();
            (-long - wheel * sin, -wheel * cos)
        }
    }

    /// The jar that rides `hook`, if one does: a small fleet is spread round the
    /// chain in its own order.
    fn rider(&self, hook: usize) -> Option<usize> {
        (0..self.n).find(|j| j * self.hooks / self.n == hook)
    }

    fn finish(ink: Ink, face: f32, edge: f32) -> Finish {
        Finish {
            ink,
            face,
            edge,
            width: 1.2,
        }
    }

    /// The pressure in the bar: a pulse in each pause, and the flush.
    fn pressure(&self) -> f32 {
        let (_, f) = self.gone();
        let pulse = ramp(0., 0.1, f) * (1. - ramp(0.4, 0.66, f));
        let (from, to) = FLUSH;
        let flush = ramp(from, from + 0.05, self.t) * (1. - ramp(to - 0.06, to, self.t));
        mix(pulse * mix(0.45, 0.75, self.load), 1., flush)
    }

    /// The frame behind the machine and the floor under it.
    fn housing(&self, space: &mut Space) {
        let (a, b) = (self.long + self.wheel + 16., self.wheel + 26.);
        let back = -DEEP - 26.;
        space.part(Part::Plate, |space| {
            let corners = [(-a, -b), (a, -b), (a, b), (-a, b), (-a, -b)];
            let rim = corners.map(|(a, b)| self.p(a, b, back));
            for pair in rim.windows(2) {
                space.curve(
                    (4, 1),
                    |f| add(scale(pair[0], 1. - f), scale(pair[1], f)),
                    0.5,
                    1.4,
                    Ink::Muted,
                );
            }
            let ribs = ((2. * a) / 42.) as usize;
            for n in 1..ribs {
                let x = mix(-a, a, n as f32 / ribs as f32);
                space.line(
                    &[self.p(x, -b, back), self.p(x, b, back)],
                    0.36,
                    1.,
                    Ink::Muted,
                );
                for side in [-1., 1.] {
                    space.dot(self.p(x, side * (b - 5.), back), 2.4, 0.5, Ink::Muted);
                }
            }
        });
        // The struts that carry the wheels' axles from the frame.
        for end in [-1., 1.] {
            for side in [-1., 1.] {
                let strut = [
                    self.p(end * a, side * b, back),
                    self.p(end * self.long, 0., back + 14.),
                ];
                space.line(&strut, 0.55, 2.6, Ink::Primary);
            }
        }
    }

    /// The two pairs of toothed wheels, each pair on one axle.
    fn wheels(&self, space: &mut Space) {
        let (gone, _) = self.gone();
        let turn = gone * self.links as f32 * TAU / TEETH as f32;
        let way = if self.upright { 1. } else { -1. };
        let steel = Self::finish(Ink::Primary, 0.12, 0.42);
        for end in [-1., 1.] {
            let hub = |deep: f32| self.p(end * self.long, 0., deep);
            let axle = Pose::along(hub(-DEEP - 14.), hub(DEEP + 9.));
            space.lathe(
                &axle,
                &[(4., 0.), (4., 2. * DEEP + 23.), (0.2, 2. * DEEP + 23.5)],
                8,
                steel,
            );
            for deep in [-DEEP, DEEP] {
                let disc =
                    Pose::along(hub(deep - 2.), hub(deep + 2.)).turned([0., 0., 1.], way * turn);
                let rim = self.wheel - 7.;
                let hoop = Self::finish(Ink::Primary, 0.14, 0.);
                space.lathe(&disc, &[(rim - 9., 4.1), (rim, 4.)], 16, hoop);
                space.arc(&disc, (rim, 4.), (0., TAU), 0.5, 1.2, Ink::Primary);
                space.arc(&disc, (rim - 9., 4.), (0., TAU), 0.5, 1.1, Ink::Primary);
                space.arc(&disc, (12., 4.), (0., TAU), 0.6, 1.3, Ink::Primary);
                for n in 0..TEETH {
                    let angle = TAU * n as f32 / TEETH as f32;
                    let at = |r: f32, by: f32| {
                        let (sin, cos) = (angle + by).sin_cos();
                        disc.place([r * cos, r * sin, 2.])
                    };
                    space.sheet(
                        &[
                            at(rim, -0.1),
                            at(self.wheel + 1., -0.03),
                            at(self.wheel + 1., 0.03),
                            at(rim, 0.1),
                        ],
                        0.22,
                        Ink::Primary,
                    );
                    if n % 2 == 0 {
                        space.line(&[at(12., 0.), at(rim - 9., 0.)], 0.5, 2.6, Ink::Primary);
                    }
                }
            }
        }
    }

    /// The two chains: side plates that overlap at every pin.
    fn chains(&self, space: &mut Space) {
        let (gone, _) = self.gone();
        // A long chain shows fewer of its pins.
        let pins = if self.links > 60 { 4 } else { 2 };
        for deep in [-DEEP, DEEP] {
            for n in 0..self.links {
                let [from, to] = [n, n + 1].map(|n| {
                    let (a, b) = self.round(gone + n as f32 / self.links as f32);
                    self.p(a, b, deep + if n % 2 == 0 { 1.2 } else { -1.2 })
                });
                space.line(
                    &[from, to],
                    0.6,
                    if n % 2 == 0 { 3.6 } else { 2. },
                    Ink::Primary,
                );
                if n.is_multiple_of(pins) {
                    space.dot(from, 4., 0.7, Ink::Primary);
                }
            }
        }
    }

    /// How far down the bath's surface lies, how far out its walls stand, and how
    /// deep it is.
    fn tank(&self) -> (f32, f32, f32) {
        if self.upright {
            (
                self.long + 0.3 * self.wheel,
                self.wheel + 21.,
                0.7 * self.wheel + 38.,
            )
        } else {
            (self.wheel + 11., self.long + self.wheel + 6., 32.)
        }
    }

    /// The bath: glass walls, a rim, and a surface that heaves as jars go through.
    fn bath(&self, space: &mut Space) {
        let (top, wide, deep) = self.tank();
        let z = DEEP + 13.;
        let v = |x: f32, y: f32, z: f32| self.view.place([x, y, z]);
        let (lip, foot) = (top - 9., top + deep);
        for (a, b) in [
            ([-wide, z], [wide, z]),
            ([wide, z], [wide, -z]),
            ([wide, -z], [-wide, -z]),
            ([-wide, -z], [-wide, z]),
        ] {
            let wall = [
                v(a[0], lip, a[1]),
                v(b[0], lip, b[1]),
                v(b[0], foot, b[1]),
                v(a[0], foot, a[1]),
            ];
            space.sheet(&wall, 0.12, Ink::Muted);
            space.line(&[wall[0], wall[1]], 0.62, 1.8, Ink::Muted);
            space.line(&[wall[1], wall[2], wall[3]], 0.45, 1.2, Ink::Muted);
        }
        let q = TAU * self.t;
        let surge = 0.8 + 1.8 * self.pressure();
        let heave =
            |x: f32, z: f32| top + surge * (0.09 * x + 5. * q).sin() * (0.08 * z + 3. * q).cos();
        for n in 0..8 {
            let (a, b) = (
                mix(-wide, wide, n as f32 / 8.),
                mix(-wide, wide, (n + 1) as f32 / 8.),
            );
            let piece = [(a, -z), (b, -z), (b, z), (a, z)].map(|(x, z)| v(x, heave(x, z), z));
            space.sheet(&piece, 0.17, Ink::Muted);
        }
        for n in 0..5 {
            let z = mix(-z, z, n as f32 / 4.);
            let line = |f: f32| {
                let x = mix(-wide, wide, f);
                v(x, heave(x, z), z)
            };
            space.curve((24, 4), line, 0.6, 1.2, Ink::Muted);
        }
        // Rings where the jars go in and come out, one with each step.
        let (_, f) = self.gone();
        let doors = if self.upright {
            [-self.wheel, self.wheel]
        } else {
            [-self.long - 0.8 * self.wheel, self.long + 0.8 * self.wheel]
        };
        for x in doors {
            for late in [0., 0.3] {
                let since = fract(f - late);
                let r = 4. + 20. * since;
                let ring = |f: f32| {
                    let (sin, cos) = (TAU * f).sin_cos();
                    let (x, z) = ((x + r * cos).clamp(-wide, wide), 0.9 * r * sin);
                    v(x, heave(x, z), z)
                };
                space.curve(
                    (20, 5),
                    ring,
                    0.8 * (PI * since).sin() * (1. - since),
                    1.4,
                    Ink::Muted,
                );
            }
        }
        // Bubbles that rise through it.
        for n in 0..16 {
            let f = fract(3. * self.t + hash(n, 51));
            let x =
                0.9 * wide * (2. * hash(n, 52) - 1.) + 2. * (TAU * (2. * f + hash(n, 53))).sin();
            let at = v(x, mix(foot - 4., top, f), 0.8 * z * (2. * hash(n, 54) - 1.));
            space.dot(at, 1.6 + 1.4 * f, 0.8 * (PI * f).sin(), Ink::Muted);
        }
    }

    /// The spray bar down the middle, its nozzles, the water they throw both ways
    /// and the gauge that reads the pressure.
    fn spray(&self, space: &mut Space) {
        let reach = self.long - 8.;
        let pipe = Self::finish(Ink::Muted, 0.2, 0.);
        let ends = [self.p(-reach - 12., 0., 0.), self.p(reach, 0., 0.)];
        space.lathe(
            &Pose::along(ends[0], ends[1]),
            &[(4.6, 0.), (4.6, 2. * reach + 12.)],
            8,
            pipe,
        );
        for out in [-4.6, 4.6] {
            let side = [self.p(-reach - 12., out, 0.), self.p(reach, out, 0.)];
            space.curve(
                (6, 1),
                |f| add(scale(side[0], 1. - f), scale(side[1], f)),
                0.6,
                1.3,
                Ink::Muted,
            );
        }
        let nozzles = ((2. * reach / 34.) as i32).clamp(2, 8);
        let pressure = self.pressure();
        let drops = if self.n > CROWD { 7 } else { 15 };
        for k in 0..nozzles {
            let a = mix(-reach + 6., reach - 8., k as f32 / (nozzles - 1) as f32);
            for side in [-1., 1.] {
                let nose = [4., 8., 12.].map(|out| self.p(a, side * out, 0.));
                space.line(&nose[..2], 0.6, 5., Ink::Muted);
                space.line(&nose[1..], 0.7, 3., Ink::Muted);
                if pressure < 0.03 {
                    continue;
                }
                for n in 0..drops {
                    let seed = 40 * k + n + if side > 0. { 20 } else { 0 };
                    // Each drop crosses to the chain a whole number of times a loop.
                    let f = fract(18. * self.t + hash(seed, 61));
                    let fan = 2. * hash(seed, 62) - 1.;
                    let far = (self.wheel - 13.) * mix(0.6, 1.2, pressure);
                    let at = |f: f32| {
                        let (spread, sag) = (22. * fan * f, 9. * f * f);
                        let out = side * (11. + far * f);
                        let deep = 15. * f * (2. * hash(seed, 63) - 1.);
                        if self.upright {
                            self.view.place([out, a + spread + sag, deep])
                        } else {
                            self.view.place([a + spread, out + sag, deep])
                        }
                    };
                    let a = 0.95 * pressure * (1. - f * f);
                    space.line(&[at(f), at(f + 0.2)], a, 1.3 + pressure, Ink::Muted);
                }
            }
        }
        self.gauge(space, pressure);
    }

    /// The dial at the head of the bar.
    fn gauge(&self, space: &mut Space, pressure: f32) {
        space.part(Part::Hud, |space| {
            let head = -self.long - 4.;
            let at = if self.upright {
                [0., head, DEEP + 12.]
            } else {
                [head, 0., DEEP + 12.]
            };
            let dial = self.view.moved(at);
            space.arc(&dial, (13., 0.), (0., TAU), 0.7, 1.5, Ink::Muted);
            space.arc(
                &dial,
                (10., 0.),
                (0.75 * PI, 1.5 * PI),
                0.5,
                2.4,
                Ink::Muted,
            );
            for n in 0..7 {
                let (sin, cos) = (PI * (0.75 + 0.25 * n as f32)).sin_cos();
                let tick = [8., 11.5].map(|r| dial.place([r * cos, r * sin, 0.]));
                space.line(&tick, 0.6, 1.1, Ink::Muted);
            }
            let (sin, cos) = (PI * (0.75 + 1.5 * (0.08 + 0.84 * pressure))).sin_cos();
            space.line(
                &[
                    dial.place([0., 0., 1.]),
                    dial.place([9.5 * cos, 9.5 * sin, 1.]),
                ],
                0.95,
                1.9,
                Ink::Primary,
            );
        });
    }

    /// The jar on `hook`, or its empty cradle, and where a mark on it goes.
    fn jar(&self, space: &mut Space, hook: usize, status: Option<AgentStatus>) -> V3 {
        let (gone, f) = self.gone();
        let u = fract(gone + hook as f32 / self.hooks as f32);
        let (a, b) = self.round(u);
        let r = self.jar;
        let pin = |deep: f32| self.p(a, b, deep);
        space.line(&[pin(-DEEP), pin(DEEP)], 0.5, 1.7, Ink::Primary);
        // It hangs from its rod, and swings on as the chain stops.
        let swing = 0.16 * (3. * TAU * f).sin() * (1. - f) * ramp(0., 0.08, f);
        let crowded = self.n > CROWD;
        let lane = if crowded {
            if hook.is_multiple_of(2) { 11. } else { -9. }
        } else {
            0.
        };
        let hung = self.view.moved(if self.upright {
            [b, a, lane]
        } else {
            [a, b, lane]
        });
        let hung = hung.turned([0., 0., 1.], swing);
        let at = |x: f32, y: f32, z: f32| hung.place([x * r, y * r, z * r]);
        let cradle = [
            at(-1.2, 3.2, 0.),
            at(-1.2, 0.9, 0.),
            at(0., 0., 0.),
            at(1.2, 0.9, 0.),
            at(1.2, 3.2, 0.),
        ];
        space.line(&cradle, 0.5, 1.2, Ink::Primary);
        if !crowded {
            space.line(&[cradle[0], cradle[4]], 0.5, 1.6, Ink::Primary);
        }
        let Some(status) = status else {
            return at(0., 2., 0.);
        };
        let up = Pose::along(at(0., 3.1, 0.), at(0., 0.5, 0.));
        let sides = if crowded { 5 } else { 8 };
        let clear = Self::finish(Ink::Primary, 0.2, 0.);
        let glass = [(0.9, 0.), (1., 1.55), (0.62, 1.95)].map(|(x, z)| (x * r, z * r));
        space.lathe(&up, &glass, sides, clear);
        for (wide, high) in [(0.9, 0.), (1., 1.55)]
            .into_iter()
            .skip(usize::from(crowded))
        {
            let hoop = up.moved([0., 0., high * r]);
            space.arc(&hoop, (wide * r, 0.), (0., TAU), 0.5, 1.1, Ink::Primary);
        }
        space.line(
            &[at(-0.7, 0.95, 0.), at(0.7, 0.95, 0.)],
            0.7,
            0.4 * r,
            Ink::Muted,
        );
        for side in [-1., 1.] {
            space.line(
                &[
                    at(side, 3., 0.),
                    at(side, 1.55, 0.),
                    at(0.62 * side, 1.15, 0.),
                ],
                0.6,
                1.3,
                Ink::Primary,
            );
        }
        if status == AgentStatus::Blocked {
            // The clamp: a bar over the lid with a screw down each side.
            let bar = [
                at(-1.3, 2.4, 1.),
                at(-1.3, 0.55, 1.),
                at(1.3, 0.55, 1.),
                at(1.3, 2.4, 1.),
            ];
            space.line(&bar, 0.7, 2., Ink::Muted);
        }
        self.drips(space, hook, u, at(0., 3.3, 0.));
        at(0., 2.25, 1.05)
    }

    /// The water that runs off a jar once it is out of the bath, less and less.
    fn drips(&self, space: &mut Space, hook: usize, u: f32, foot: V3) {
        let share = 2. * self.long / (self.links as f32 * self.link);
        let out = if self.upright { 0.5 } else { share + 0.12 };
        let wet = ramp(out, out + 0.03, u) * (1. - ramp(out + 0.05, out + 0.42, u));
        if wet < 0.03 {
            return;
        }
        for n in 0..if self.n > CROWD { 2 } else { 4 } {
            let f = fract(14. * self.t + 0.25 * n as f32 + hash(hook as i32, 71));
            let x = self.jar * 1.4 * (hash(hook as i32, 72 + n) - 0.5);
            let fall = add(foot, [x, 34. * f * f, 0.]);
            space.line(
                &[fall, add(fall, [0., 2. + 5. * f, 0.])],
                0.9 * wet * (1. - f),
                1.6,
                Ink::Muted,
            );
        }
    }
}

#[cfg(test)]
mod tests;
