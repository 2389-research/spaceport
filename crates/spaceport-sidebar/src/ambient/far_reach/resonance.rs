//! Resonance: a dish of magnetic fluid that stands up in spikes under a coil.
//!
//! The coil comes down over a still, black pool. At a certain nearness the pool
//! gives way: spikes break out at the middle and run outward ring by ring until
//! the whole dish is a crown, and it hums. The tallest throws a drop up to the
//! coil. Then the power is cut. The crown falls back, the drop lets go, rings run
//! out to the rim, and the coil is drawn up again.
//!
//! Every counted agent is a pickup standing round the rim with its mark on its
//! face. A working one rides up and down with the hum and a blocked one is stuck.
//! A busier fleet hums louder.

use super::{
    depth::{badge, fitted, glow, mix},
    support::{Bay, bays, crowded},
};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, cross, dot, scale, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The pool's radius, and the dish's own rim.
const POOL: f32 = 80.;
const RIM: f32 = 87.;
/// How far apart the spikes stand, and how many rings of them there are.
const GAP: f32 = 17.;
const RINGS: i32 = 4;
/// When the coil starts down, when it is down, when the power is cut and when
/// the coil is home.
const LOWER: (f32, f32) = (0.06, 0.34);
const CUT: f32 = 0.64;
const RAISE: (f32, f32) = (0.7, 0.95);
/// When the first spike breaks out, and how much later each ring follows.
const BREAK: f32 = 0.24;
const SPREAD: f32 = 0.028;
/// When the drop leaves the middle spike, when it meets the coil, and when it is
/// back in the pool.
const DROP: (f32, f32, f32) = (0.5, 0.55, 0.7);
/// How near the coil comes to the pool.
const NEAR: f32 = 86.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let bays = bays(bench, 330., 2);
    let crowded = crowded(bench, bays.len(), 24);
    for bay in bays {
        let size = fitted(bench, &bay, (238., 282.));
        let room = if bench.down() >= bench.across() {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        let t = fract(g.t + 0.45 * bay.i as f32);
        let field = Field {
            crowded,
            ..Field::at(t, bench.load() as f32, room as f32)
        };
        field.draw(g, bench.inset((bay.x, bay.y), size), bay);
    }
}

/// The dish and its coil at one instant.
struct Field {
    t: f32,
    load: f32,
    /// The stage's own pose: the pool is its level Y = 0, and up is -Y.
    view: Pose,
    /// How high the coil's face hangs over the pool, and its carriage over that.
    coil: f32,
    carriage: f32,
    /// Whether the pickups are so many that the field and its scale are drawn with
    /// every other line.
    crowded: bool,
}

/// One spike: where it stands from the middle of the pool, and which ring it is
/// in.
#[derive(Clone, Copy)]
struct Seat {
    x: f32,
    z: f32,
    ring: i32,
}

/// Every place a spike can stand: a lattice of triangles in rings about the
/// middle one.
fn seats() -> Vec<Seat> {
    let mut seats = Vec::new();
    for a in -RINGS..=RINGS {
        for b in -RINGS..=RINGS {
            let ring = a.abs().max(b.abs()).max((a + b).abs());
            if ring <= RINGS {
                let (a, b) = (a as f32, b as f32);
                seats.push(Seat {
                    x: GAP * (a + 0.5 * b),
                    z: GAP * 0.75f32.sqrt() * b,
                    ring,
                });
            }
        }
    }
    seats
}

impl Field {
    fn at(t: f32, load: f32, room: f32) -> Self {
        let q = TAU * t;
        let spare = (room - 282.).max(0.);
        let carriage = 178. + 0.6 * spare;
        let down = ramp(LOWER.0, LOWER.1, t) * (1. - ramp(RAISE.0, RAISE.1, t));
        Self {
            t,
            load,
            view: Pose::FRONT
                .moved([0., 52. + 0.32 * spare, -8.])
                .turned([1., 0., 0.], -0.5 - 0.13 * (q - 0.7).sin())
                .turned([0., 1., 0.], 0.2 * (q + 2.).sin()),
            coil: mix(NEAR + 26. + 0.36 * spare, NEAR, down),
            carriage,
            crowded: false,
        }
    }

    /// How many of the field's lines and its scale's ticks one is drawn for.
    fn every(&self) -> usize {
        if self.crowded { 2 } else { 1 }
    }

    /// A point `up` over the pool.
    fn p(&self, x: f32, up: f32, z: f32) -> V3 {
        self.view.place([x, -up, z])
    }

    /// A ring's own point: `r` out and `angle` round from the viewer's side.
    fn ring(&self, r: f32, angle: f32, up: f32) -> V3 {
        let (sin, cos) = angle.sin_cos();
        self.p(r * sin, up, r * cos)
    }

    /// How strong the field is: nothing until the coil is powered, full while it
    /// is down.
    fn power(&self) -> f32 {
        ramp(LOWER.0 + 0.04, LOWER.1, self.t) * (1. - ramp(CUT, CUT + 0.02, self.t))
    }

    /// How far a spike of ring `ring` has stood up. It breaks out past its full
    /// height and settles, and falls fastest from the rim.
    fn stood(&self, ring: i32) -> f32 {
        let since = (self.t - BREAK - SPREAD * ring as f32) / 0.1;
        if since <= 0. {
            return 0.;
        }
        let settle = 1. - (-4.5 * since).exp() * (2.2 * PI * since).cos();
        let late = 0.006 * (RINGS - ring) as f32;
        let fallen = ramp(CUT + late, CUT + late + 0.05, self.t);
        settle * (1. - fallen)
    }

    /// How tall the spike of a seat is now: tallest at the middle, and humming in
    /// waves that run outward.
    fn height(&self, seat: Seat) -> f32 {
        let away = seat.x.hypot(seat.z) / (GAP * RINGS as f32);
        let full = mix(60., 16., away.powf(0.8));
        let hum = mix(0.06, 0.24, self.load) * (TAU * (9. * self.t - 1.1 * away)).sin();
        // The middle one draws out before its drop leaves, and springs back.
        let reach = if seat.ring == 0 {
            let pulled = ramp(DROP.0 - 0.06, DROP.0, self.t);
            0.3 * pulled * (1. - ramp(DROP.0, DROP.0 + 0.03, self.t))
        } else {
            0.
        };
        full * self.stood(seat.ring) * (1. + hum * ramp(0.3, 0.4, self.t) + reach)
    }

    /// How the pool heaves `r` out: the rings the falling crown sends to the rim,
    /// the ones the drop makes, and a tremble under the field.
    fn heave(&self, r: f32) -> f32 {
        let rings = |from: f32, high: f32| {
            let since = self.t - from;
            if since <= 0. {
                return 0.;
            }
            let front = 560. * since;
            let shape = (0.24 * (front - r)).sin() * ramp(0., 24., front - r);
            let left = (1. - ramp(0.04, 0.3, since)) * ramp(0., 0.02, since);
            high * shape * left / (1. + 0.012 * r)
        };
        let tremble = 0.7 * self.power() * (0.35 * r - 14. * TAU * self.t).sin();
        rings(CUT + 0.02, 7.) + rings(DROP.2, 6.) + tremble
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: Bay) {
        let mut space = Space::behind(Vec::new());
        self.floor(&mut space);
        self.dish(&mut space);
        self.pool(&mut space);
        for seat in seats() {
            self.spike(&mut space, seat);
        }
        self.magnet(&mut space);
        self.flux(&mut space);
        self.drop(&mut space);
        let n = bay.marks.len();
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        let pickups: Vec<(V3, f32, AgentStatus)> = (0..n)
            .map(|j| {
                let status = bay.marks.get(j);
                let (at, r) = self.pickup(&mut space, j, n, status);
                glow(&mut space, at, r, status, beat);
                (at, r, status)
            })
            .collect();
        show(g, bench, space);
        for (at, r, status) in pickups {
            badge(g, bench, at, r, status);
        }
    }

    fn finish(ink: Ink, face: f32, edge: f32) -> Finish {
        Finish {
            ink,
            face,
            edge,
            width: 1.2,
        }
    }

    /// The bench the dish stands on, and the scale round it that reads the field.
    fn floor(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            for n in 0..3 {
                let r = 84. + 22. * n as f32;
                space.curve(
                    (40, 10),
                    |f| self.ring(r, TAU * f, -46.),
                    0.5,
                    1.,
                    Ink::Muted,
                );
            }
            for n in (0..20).step_by(self.every()) {
                let angle = TAU * n as f32 / 20.;
                let ray = [84., 128.].map(|r| self.ring(r, angle, -46.));
                space.line(&ray, 0.4, 1., Ink::Muted);
            }
        });
        space.part(Part::Hud, |space| {
            let read = clamp(self.power() * (0.8 + 0.2 * (9. * TAU * self.t).sin() * self.load));
            for n in (0..36).step_by(self.every()) {
                let f = n as f32 / 35.;
                let angle = mix(-0.36, 0.36, f) * TAU;
                let lit = f <= read && read > 0.01;
                let long = if n % 6 == 0 { 9. } else { 5. };
                let tick = [116., 116. - long].map(|r| self.ring(r, angle, -46.));
                space.line(
                    &tick,
                    if lit { 0.95 } else { 0.35 },
                    if lit { 2. } else { 1.1 },
                    Ink::Muted,
                );
            }
        });
    }

    /// The dish: a turned bowl on a stem.
    fn dish(&self, space: &mut Space) {
        let up = Pose::along(self.p(0., -44., 0.), self.p(0., 0., 0.));
        let bowl = [
            (34., 0.),
            (30., 4.),
            (13., 9.),
            (13., 20.),
            (52., 28.),
            (RIM - 5., 38.),
            (RIM + 2., 45.),
            (RIM + 2., 48.),
            (RIM - 4., 48.),
        ];
        space.lathe(&up, &bowl, 20, Self::finish(Ink::Primary, 0.2, 0.34));
        for (r, a) in [(RIM + 2., 0.62), (RIM - 4., 0.5)] {
            space.curve(
                (40, 10),
                |f| self.ring(r, TAU * f, 4.),
                a,
                1.6,
                Ink::Primary,
            );
        }
    }

    /// The pool's surface: a dark sheet, and rings on it that heave.
    fn pool(&self, space: &mut Space) {
        for (inner, outer) in [(0., 0.34), (0.34, 0.68), (0.68, 1.)] {
            for n in 0..10 {
                let angles = [n, n + 1].map(|n| TAU * n as f32 / 10.);
                let at = |f: f32, angle: f32| self.ring(POOL * f, angle, self.heave(POOL * f));
                let piece = [
                    at(inner, angles[0]),
                    at(outer, angles[0]),
                    at(outer, angles[1]),
                    at(inner, angles[1]),
                ];
                space.sheet(&piece, 0.13, Ink::Primary);
            }
        }
        for n in 1..=9 {
            let r = POOL * n as f32 / 9.;
            let up = self.heave(r);
            // A crest catches the light and a trough loses it.
            let a = 0.24 + 0.1 * clamp(up.abs() / 3.) + 0.07 * up.clamp(0., 5.);
            space.curve(
                (36, 12),
                |f| self.ring(r, TAU * f, up),
                a,
                1.1 + 0.16 * up.max(0.),
                Ink::Primary,
            );
        }
        // Two long gleams that lie still on the pool while it moves.
        for (r, from) in [(0.8, 0.56), (0.62, 0.6)] {
            let gleam = |f: f32| {
                self.ring(
                    POOL * r,
                    TAU * (from + 0.13 * f),
                    self.heave(POOL * r) + 0.5,
                )
            };
            space.curve((8, 2), gleam, 0.6, 2.4, Ink::Muted);
        }
    }

    /// One spike, drawn out thin toward the coil and leaning with the field.
    fn spike(&self, space: &mut Space, seat: Seat) {
        let high = self.height(seat);
        if high < 0.8 {
            return;
        }
        // The lattice turns a sixth of the way round in a loop, onto itself.
        let (sin, cos) = (TAU / 6. * self.t).sin_cos();
        let (x, z) = (seat.x * cos - seat.z * sin, seat.x * sin + seat.z * cos);
        let away = 0.42 / (GAP * RINGS as f32);
        let foot = self.p(x, self.heave(x.hypot(z)), z);
        let lean = unit([x * away, -1., z * away]);
        let way = self.view.aim(lean);
        let pose = Pose::along(foot, add(foot, scale(way, high)));
        let wide = 0.5 * GAP * ramp(0., 8., high).max(0.3);
        let shape =
            [(1., 0.), (0.56, 0.2), (0.25, 0.55), (0.03, 1.)].map(|(r, z)| (r * wide, z * high));
        space.lathe(&pose, &shape, 6, Self::finish(Ink::Primary, 0.22, 0.));
        // Its outline, and a gleam down the side that faces the light.
        let across = cross(way, [0., 0., 1.]);
        let side_on = dot(across, across).sqrt();
        if side_on < 0.05 {
            return;
        }
        let out = scale(across, 1. / side_on);
        let edge = |n: usize, hand: f32| {
            let (r, z) = shape[n];
            add(add(foot, scale(way, z)), scale(out, hand * r))
        };
        let outline = [
            (0, 1.),
            (1, 1.),
            (2, 1.),
            (3, 0.),
            (2, -1.),
            (1, -1.),
            (0, -1.),
        ];
        let outline = outline.map(|(n, hand)| edge(n, hand));
        space.line(&outline, 0.8 * side_on, 1.3, Ink::Primary);
        let gleam = [1, 2, 3].map(|n| edge(n, 0.35));
        space.line(&gleam, 0.6 * side_on, 1.3, Ink::Muted);
    }

    /// The coil: an iron core with its windings between two flanges, hung on a rod
    /// from its carriage.
    fn magnet(&self, space: &mut Space) {
        let face = self.coil;
        let up = |from: f32, to: f32| Pose::along(self.p(0., from, 0.), self.p(0., to, 0.));
        let iron = Self::finish(Ink::Primary, 0.22, 0.56);
        let pose = up(face, face + 10.);
        space.lathe(&pose, &[(5., 0.), (13., 5.), (13., 12.)], 12, iron);
        space.lathe(
            &pose,
            &[(13., 12.), (35., 12.1), (35., 16.), (24., 16.1)],
            14,
            iron,
        );
        space.lathe(
            &pose,
            &[(24., 46.), (35., 46.1), (35., 50.), (8., 50.1)],
            14,
            iron,
        );
        let wound = Self::finish(Ink::Muted, 0.2, 0.);
        space.lathe(
            &pose,
            &[(29., 16.), (31., 18.), (31., 44.), (29., 46.)],
            14,
            wound,
        );
        let live = self.power();
        let hum = 1. + 0.3 * (18. * TAU * self.t).sin();
        for n in 0..8 {
            let turn = pose.moved([0., 0., 19. + 3.5 * n as f32]);
            let a = 0.36 + 0.5 * live * hum * fract(0.37 * n as f32 + 0.4);
            space.arc(&turn, (31.4, 0.), (0., TAU), a, 1.7, Ink::Muted);
        }
        space.lamp(self.p(0., face, 0.), 26., 0.6 * live, Ink::Muted);
        let head = self.carriage.max(face + 62.);
        space.lathe(
            &up(face + 50., head),
            &[(3.4, 0.), (3.4, head - face - 50.)],
            6,
            iron,
        );
        // The cable that feeds it is taken up in loops as it rises.
        let slack = 1. - clamp((face - NEAR) / 60.);
        let cable = |f: f32| {
            let angle = TAU * 5. * f + 0.6;
            let r = mix(9., 6., slack) + 3. * (PI * f).sin();
            self.p(r * angle.cos(), mix(face + 50., head, f), r * angle.sin())
        };
        space.curve((90, 30), cable, 0.55, 1.6, Ink::Muted);
        space.block(&self.view.moved([0., -head - 4., 0.]), [30., 5., 14.], iron);
    }

    /// The field: lines that loop out of the coil's face and into the pool, with
    /// beads of light running down them.
    fn flux(&self, space: &mut Space) {
        let live = self.power();
        if live < 0.02 {
            return;
        }
        space.part(Part::Atmosphere, |space| {
            for n in (0..12).step_by(self.every()) {
                let angle = TAU * (n as f32 / 12. + self.t / 6.);
                for (shell, wide, foot) in [(0, 46., 40.), (1, 84., 74.)] {
                    let from = if shell == 0 { 10. } else { 36. };
                    let top = if shell == 0 {
                        self.coil + 3.
                    } else {
                        self.coil + 34.
                    };
                    let at = |f: f32| {
                        let e = 1. - f;
                        let r = e * e * from + 2. * e * f * wide * 1.24 + f * f * foot;
                        let up = e * e * top + 2. * e * f * (0.72 * top) + f * f * 4.;
                        self.ring(r, angle, up)
                    };
                    let hum = 0.8 + 0.2 * (9. * TAU * self.t + n as f32).sin();
                    space.curve((12, 12), at, 0.34 * live * hum, 1., Ink::Muted);
                    let f = fract(7. * self.t + hash(n, 3 + shell));
                    space.dot(at(f), 2.6, 0.9 * live * (PI * f).sin(), Ink::Muted);
                }
            }
        });
    }

    /// The drop: up from the middle spike, held against the coil's face until the
    /// power goes, and down.
    fn drop(&self, space: &mut Space) {
        let (leaves, meets, lands) = DROP;
        if self.t < leaves || self.t > lands {
            return;
        }
        let high = self.coil - 4.;
        let up = if self.t < meets {
            let f = (self.t - leaves) / (meets - leaves);
            mix(66., high, f * f)
        } else {
            let f = clamp((self.t - CUT) / (lands - CUT));
            mix(high, 0., f * f)
        };
        let held = ramp(meets - 0.01, meets + 0.01, self.t) * (1. - ramp(CUT, CUT + 0.012, self.t));
        let shiver = 0.8 * held * (24. * TAU * self.t).sin();
        let ball = self.view.moved([0., -up, 0.]);
        space.ball(&ball, 5. + shiver, 8, Self::finish(Ink::Primary, 0.22, 0.6));
        space.dot(self.p(-1.6, up + 1.8, 4.6), 2.2, 0.95, Ink::Muted);
        // The neck it leaves by, thinning until it parts.
        let part = (self.t - leaves) / (meets - leaves);
        if part < 0.6 {
            let neck = [self.p(0., 58., 0.), self.p(0., up, 0.)];
            space.line(
                &neck,
                0.9 * (1. - part / 0.6),
                2.6 * (1. - part),
                Ink::Primary,
            );
        }
    }

    /// Where pickup `j` of `n` stands: round the rim from the front, a crowd in
    /// two ranks.
    fn stand(j: usize, n: usize) -> (f32, f32) {
        let ranks = if n > 22 { 2 } else { 1 };
        let angle = TAU * (j as f32 + 0.5) / n as f32 - 0.5 * TAU * (n.min(3) as f32) / n as f32;
        let out = if ranks == 1 {
            RIM + 9.
        } else {
            RIM + 3. + 12. * (j % 2) as f32
        };
        (out, angle)
    }

    /// Pickup `j`: a pin on the rim with a small head that faces the viewer, and
    /// where its mark goes.
    fn pickup(&self, space: &mut Space, j: usize, n: usize, status: AgentStatus) -> (V3, f32) {
        let (out, angle) = Self::stand(j, n);
        let half = (0.36 * TAU * out / n as f32).clamp(5.2, 8.);
        let ride = match status {
            AgentStatus::Working => {
                let hum = (TAU * (9. * self.t - 1.4)).sin() * self.power();
                3. + 3.4 * hum + 1.4 * (TAU * (2. * self.t + hash(j as i32, 9))).sin()
            }
            AgentStatus::Done => 1.2 * (TAU * (self.t + hash(j as i32, 9))).sin(),
            _ => 0.,
        };
        let foot = self.ring(out, angle, 0.);
        let up = 11. + ride;
        let bracket = [self.ring(RIM, angle, 2.), foot, self.ring(out, angle, up)];
        space.line(&bracket, 0.6, 2.2, Ink::Primary);
        let (sin, cos) = angle.sin_cos();
        let head = self.view.moved([out * sin, -up, out * cos]);
        let edge = if n > 22 { 0.4 } else { 0.6 };
        space.block(
            &head,
            [half, half, 0.55 * half],
            Self::finish(Ink::Primary, 0.22, edge),
        );
        (head.place([0., 0., 0.6 * half]), (0.5 * half).max(2.8))
    }
}

#[cfg(test)]
mod tests;
