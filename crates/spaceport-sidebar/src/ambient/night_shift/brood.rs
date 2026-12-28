//! Brood: the inside of a hive ferry's incubator, a bowl of comb that curves
//! toward the viewer on every side, with one egg in its cups for each agent the
//! fleet lists.
//!
//! A nurse lamp makes one round of the bowl a loop, out in front of the comb.
//! Cups rise toward it as it passes and settle behind it. Halfway round, the
//! whole clutch takes one breath: a ring of warmth spreads from the middle and
//! the comb swells under it.

use super::super::{
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add},
    stage::{TAU, fract, ramp},
};
use super::{
    bench::Bench,
    stand::{Lot, finish, hoop, lots, token},
    support::ink,
};
use spaceport_client::protocol::AgentStatus;

/// The room one incubator is composed for, and the most a gap earns.
const LOT: (f32, f32) = (290., 600.);
const MOST: f32 = 4.;
/// How far back the middle of the bowl sits, and the rise to its edge.
const DEEP: f32 = 84.;
/// How far in front of the comb the nurse lamp flies.
const FLIES: f32 = 46.;
/// When the clutch breathes, and how long the ring takes to cross it.
const BREATH: f32 = 0.5;
const CROSSES: f32 = 0.24;

pub(super) fn plot(b: &Bench, g: &mut G) {
    for lot in lots(b, LOT, MOST) {
        let bowl = Bowl::at(g.t, b.load, &lot);
        let mut space = Space::behind(Vec::new());
        bowl.comb(&mut space, &lot);
        bowl.nurse(&mut space);
        b.within(lot.at, 1.).show(g, space);
    }
}

/// The incubator at one instant.
struct Bowl {
    t: f32,
    load: f32,
    root: Pose,
    half: (f32, f32),
    /// The room between two cups' middles.
    pitch: f32,
}

/// One cup of the comb, where it lies across the bowl.
#[derive(Clone, Copy, Debug)]
struct Cup {
    u: f32,
    v: f32,
}

impl Bowl {
    fn at(t: f32, load: f32, lot: &Lot) -> Self {
        let t = fract(t + 0.35 * lot.i as f32);
        let q = TAU * t;
        let half = lot.half;
        // A broad bowl is combed a little coarser, so its cups keep their size on it.
        let widest = 54. + 8. * ramp(120., 160., half.0);
        let cups = (1.95 * lot.c.total() as f32).max(20.);
        Self {
            t,
            load,
            root: Pose::FRONT
                .turned([0., 1., 0.], 0.13 * q.sin())
                .turned([1., 0., 0.], 0.07 * (q + 1.).cos()),
            half,
            pitch: (4. * half.0 * half.1 / 0.866 / cups).sqrt().min(widest),
        }
    }

    /// How deep the bowl is at a point, and how steeply it climbs there.
    fn wall(&self, u: f32, v: f32) -> (f32, f32, f32) {
        let (a, b) = (self.half.0, self.half.1);
        let z = DEEP * (0.62 * (u / a).powi(2) + 0.5 * (v / b).powi(2) - 1.);
        let slope = (1.24 * DEEP * u / (a * a), DEEP * v / (b * b));
        (z, slope.0, slope.1)
    }

    /// The frame of a cup: its Z looks out of the comb toward the bowl's middle.
    fn frame(&self, cup: Cup) -> Pose {
        let (z, across, down) = self.wall(cup.u, cup.v);
        self.root
            .moved([cup.u, cup.v, z])
            .turned([0., 1., 0.], -across.atan())
            .turned([1., 0., 0.], down.atan())
    }

    /// Every cup of the comb, the ones a clutch fills first at the front: those
    /// with room for a whole mark, from the bowl's middle out.
    fn cups(&self) -> (Vec<Cup>, usize) {
        let p = self.pitch;
        let rows = (self.half.1 / (0.866 * p)).ceil() as i32;
        let columns = (self.half.0 / p).ceil() as i32;
        let far = |c: &Cup| (c.u / self.half.0).hypot(c.v / self.half.1);
        let (mut whole, mut cut) = (Vec::new(), Vec::new());
        for row in -rows..=rows {
            for column in -columns..=columns {
                let shift = if row % 2 == 0 { 0. } else { 0.5 };
                let cup = Cup {
                    u: p * (column as f32 + shift),
                    v: 0.866 * p * row as f32,
                };
                let inside =
                    cup.u.abs() < self.half.0 - 0.36 * p && cup.v.abs() < self.half.1 - 0.42 * p;
                let shown = cup.u.abs() < self.half.0 + 0.4 * p;
                match (inside, shown) {
                    (true, _) => whole.push(cup),
                    (false, true) => cut.push(cup),
                    _ => (),
                }
            }
        }
        whole.sort_by(|a, b| far(a).total_cmp(&far(b)));
        let n = whole.len();
        whole.extend(cut);
        (whole, n)
    }

    /// Where the nurse lamp is `back` of a loop ago.
    fn lamp(&self, back: f32) -> V3 {
        let (sin, cos) = (TAU * (self.t - back) - 1.9).sin_cos();
        let (u, v) = (0.6 * self.half.0 * cos, 0.62 * self.half.1 * sin);
        let (z, _, _) = self.wall(u, v);
        self.root
            .place([u, v, z + FLIES + 8. * (3. * TAU * (self.t - back)).sin()])
    }

    /// How warm a cup is: from the lamp over it, and from the breath as its ring
    /// goes by.
    fn warmth(&self, cup: Cup) -> f32 {
        let lamp = self.lamp(0.);
        let away = (cup.u - lamp[0]).hypot(cup.v - lamp[1]) / 52.;
        let near = (-away * away).exp();
        let out = cup.u.hypot(cup.v) / self.half.0.hypot(self.half.1);
        let since = (self.t - BREATH - CROSSES * out) / 0.05;
        near.max(0.9 * (-since * since).exp())
    }

    /// The comb: open cups all over the bowl, and the clutch in the middle ones.
    fn comb(&self, space: &mut Space, lot: &Lot) {
        let (cups, _) = self.cups();
        let slots = lot.c.slots();
        for (j, &cup) in cups.iter().enumerate() {
            match slots.get(j) {
                Some(&status) => self.brooding(space, cup, status, j),
                None => space.part(Part::Plate, |space| self.open(space, cup)),
            }
        }
    }

    /// An empty cup: its rim, the walls that go down from it and its floor.
    fn open(&self, space: &mut Space, cup: Cup) {
        let warm = self.warmth(cup);
        let frame = self.frame(cup);
        let r = 0.56 * self.pitch;
        let (rim, floor) = (0.2 * self.pitch * warm, -0.62 * self.pitch);
        let wax = finish(Ink::Primary, 0.4 + 0.5 * warm, 0.42, 0.9);
        walls(space, &frame, (r, 0.74 * r), (rim, floor), wax);
        let bottom = hexagon(&frame, 0.74 * r, floor);
        space.face(&bottom, frame.facing(), 0.3 + 0.6 * warm, Ink::Primary);
        let mouth = hexagon(&frame, r, rim);
        space.line(&closed(&mouth), 0.42 + 0.3 * warm, 1.2, Ink::Primary);
    }

    /// A cup with an egg in it: a cell that stands out of the comb, further the
    /// warmer it is, with its agent's mark on the shell.
    fn brooding(&self, space: &mut Space, cup: Cup, status: AgentStatus, j: usize) {
        let p = self.pitch;
        let warm = self.warmth(cup);
        let blocked = status == AgentStatus::Blocked;
        // A blocked egg knocks twice a beat and rests, so it is never quite still.
        let beat = fract(4. * self.t + 0.31 * j as f32);
        let knock = if blocked {
            (TAU * 3. * beat).sin() * (1. - ramp(0.2, 0.5, beat))
        } else {
            0.
        };
        let frame = self.frame(cup).turned([0., 0., 1.], 0.05 * knock);
        let r = 0.55 * p;
        let rim = 0.16 * p + (0.62 * warm + if blocked { 0.12 } else { 0. }) * p;
        let wax = finish(Ink::Primary, 0.55 + 0.45 * warm, 0.62, 1.1);
        for (wall, normal) in sides(&frame, r, (rim, -2.)) {
            space.plate(&wall, normal, wax);
        }
        // The egg fills the mouth, so the walls inside it are shaded but not ruled.
        let shade = finish(Ink::Primary, wax.face, 0., 1.);
        walls(space, &frame, (r, 0.8 * r), (rim, rim - 0.4 * p), shade);
        let mouth = closed(&hexagon(&frame, r, rim));
        space.line(&mouth, 0.85 + 0.15 * warm, 1.5, Ink::Primary);
        self.egg(space, &frame.moved([1.4 * knock, 0., rim]), status, warm);
    }

    /// The egg: a domed shell in its agent's colour with the light on its
    /// shoulder, and round a working one the motes of what it is busy at.
    fn egg(&self, space: &mut Space, mouth: &Pose, status: AgentStatus, warm: f32) {
        let r = 0.37 * self.pitch;
        let tint = ink(status);
        for (share, up, a) in [(1., -0.3, 0.7), (0.8, 0.06, 0.45), (0.5, 0.28, 0.3)] {
            let ring: [V3; 9] = core::array::from_fn(|n| {
                let (sin, cos) = (TAU * n as f32 / 9.).sin_cos();
                mouth.place([share * r * cos, share * r * sin, up * r])
            });
            space.face(&ring, mouth.facing(), a * (0.75 + 0.6 * warm), tint);
        }
        hoop(space, mouth, (r, -0.3 * r), 0.7, 1.1, Ink::Primary);
        let shine: [V3; 5] = core::array::from_fn(|n| {
            let (sin, cos) = (3.5 + 0.28 * n as f32).sin_cos();
            mouth.place([0.8 * r * cos, 0.8 * r * sin, 0.])
        });
        space.line(&shine, 0.5 + 0.5 * warm, 1.6, Ink::Muted);
        token(
            space,
            &mouth.moved([0., 0., 0.34 * r]),
            0.46 * r,
            status,
            1.,
        );
        if status == AgentStatus::Working {
            for n in 0..2 {
                let (sin, cos) = (TAU * (2. * self.t + 0.5 * n as f32)).sin_cos();
                let at = mouth.place([1.12 * r * cos, 1.12 * r * sin, 0.4 * r * sin]);
                space.dot(at, 2.4, 0.36 + 0.24 * self.load, Ink::Muted);
            }
        }
    }

    /// The nurse lamp: a hot core in two gimbal hoops, the warmth it lets down on
    /// the comb and the trail of its round.
    fn nurse(&self, space: &mut Space) {
        let at = self.lamp(0.);
        let q = TAU * self.t;
        let body = Pose::FRONT.moved(at);
        let r = 20.;
        space.lamp(
            at,
            34. + 8. * self.load,
            0.44 + 0.16 * self.load,
            Ink::Muted,
        );
        space.ball(
            &body.turned([1., 0., 0.], q),
            9.5,
            8,
            finish(Ink::Muted, 0.8, 0.8, 1.),
        );
        for (axis, turns) in [([1., 0., 0.], 2.), ([0., 1., 0.], 3.)] {
            let gimbal = body.turned(axis, 0.9 + turns * q);
            space.arc(&gimbal, (r, 0.), (0., TAU), 0.95, 1.5, Ink::Muted);
        }
        // What it warms: a soft skirt of light from the lamp to the comb.
        let foot = |n: usize| {
            let (sin, cos) = (TAU * n as f32 / 9.).sin_cos();
            let (u, v) = (at[0] + 44. * cos, at[1] + 44. * sin);
            self.root.place([u, v, self.wall(u, v).0 + 9.])
        };
        for n in 0..9 {
            let (sin, cos) = (TAU * (n as f32 + 0.5) / 9.).sin_cos();
            let neck = add(at, [5. * cos, 5. * sin, 0.]);
            space.sheet(&[neck, foot(n), foot(n + 1)], 0.2, Ink::Muted);
        }
        for n in 0..14 {
            let back = 0.012 + 0.011 * n as f32;
            let a = 0.6 * (1. - n as f32 / 14.);
            space.line(
                &[self.lamp(back), self.lamp(back + 0.009)],
                a,
                2.,
                Ink::Muted,
            );
        }
        self.breath(space);
    }

    /// The ring of warmth that crosses the comb when the clutch breathes.
    fn breath(&self, space: &mut Space) {
        let gone = (self.t - BREATH) / CROSSES;
        if !(0. ..1.).contains(&gone) {
            return;
        }
        let a = 0.7 * (1. - ramp(0.5, 1., gone)) * ramp(0., 0.1, gone);
        let far = self.half.0.hypot(self.half.1);
        space.curve(
            (18, 4),
            |share| {
                let (sin, cos) = (TAU * share).sin_cos();
                let (u, v) = (gone * far * cos, gone * far * sin);
                let edge = (u.abs() / self.half.0).max(v.abs() / self.half.1).max(1.);
                let (u, v) = (u / edge, v / edge);
                self.root
                    .place([u, v, self.wall(u, v).0 + 0.4 * self.pitch])
            },
            a,
            1.5,
            Ink::Muted,
        );
    }
}

/// The six corners of a cup `r` across at `z` over its frame.
fn hexagon(frame: &Pose, r: f32, z: f32) -> [V3; 6] {
    core::array::from_fn(|n| {
        let (sin, cos) = (TAU * (n as f32 + 0.5) / 6.).sin_cos();
        frame.place([r * cos, r * sin, z])
    })
}

/// A hexagon's outline, its first corner repeated so the stroke meets itself.
fn closed(ring: &[V3; 6]) -> [V3; 7] {
    core::array::from_fn(|n| ring[n % 6])
}

/// The six outer walls of a cell between two heights, each with the way it faces.
fn sides(frame: &Pose, r: f32, (top, foot): (f32, f32)) -> [([V3; 4], V3); 6] {
    let (upper, lower) = (hexagon(frame, r, top), hexagon(frame, r, foot));
    core::array::from_fn(|n| {
        let next = (n + 1) % 6;
        let (sin, cos) = (TAU * (n as f32 + 1.) / 6.).sin_cos();
        (
            [upper[n], upper[next], lower[next], lower[n]],
            frame.aim([cos, sin, 0.]),
        )
    })
}

/// The inside of a cup, from its mouth down to a narrower floor.
fn walls(
    space: &mut Space,
    frame: &Pose,
    (mouth, floor): (f32, f32),
    (top, foot): (f32, f32),
    wax: Finish,
) {
    let (upper, lower) = (hexagon(frame, mouth, top), hexagon(frame, floor, foot));
    for n in 0..6 {
        let next = (n + 1) % 6;
        let (sin, cos) = (TAU * (n as f32 + 1.) / 6.).sin_cos();
        let wall = [upper[n], upper[next], lower[next], lower[n]];
        space.plate(&wall, frame.aim([-cos, -sin, 0.3]), wax);
    }
}

#[cfg(test)]
mod tests;
