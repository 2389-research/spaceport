//! Auger: a great screw boring down through cut-open ground, with a pocket of
//! crystal waiting under it.
//!
//! The ground is sliced down the middle of the bore, so the seams show on the
//! cut face and run on round the wall behind the screw. The screw bores down,
//! grinds and throws sparks on the hard cap over the pocket, breaks through and
//! drops into the light, and its flight lifts the spoil away. The ground slides
//! up past it, so the screw is always arriving. Every counted agent has a cage
//! hung on the cables beside the bore. A working one drills the face, an idle
//! one hangs still, a finished one has a crystal aboard, and a blocked one has
//! slipped a cable and hangs askew.

mod ground;

use super::{
    depth::{badge, fitted, glow, mix},
    support::{Bay, bays},
};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, round, sub, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// How far out the flight and the bore reach, and the shaft's own radius.
const FLIGHT: f32 = 45.;
const BORE: f32 = 52.;
const SHAFT: f32 = 8.;
/// How far apart the turns of the flight are, as near as whole turns allow.
const PITCH: f32 = 54.;
/// When the bit meets the hard cap over the pocket, and when it breaks through.
const HARD: f32 = 0.3;
const THROUGH: f32 = 0.5;

pub(super) fn plot(g: &mut G, bench: Bench) {
    // A tall gap is one deep bore, and a wide one has a bore for each bay.
    let tall = bench.down() >= bench.across();
    for bay in bays(bench, 330., if tall { 1 } else { 2 }) {
        let size = fitted(bench, &bay, (222., 262.));
        let (wide, room) = if tall {
            (2. * bench.across(), bay.step)
        } else {
            (bay.step, 2. * bench.down())
        };
        let (wide, room) = ((wide / size) as f32, (room / size) as f32);
        let t = fract(g.t + 0.45 * bay.i as f32);
        let works = Works::at(t, bench.load() as f32, (wide, room));
        works.draw(g, bench.inset((bay.x, bay.y), size), &bay);
    }
}

/// The bore at one instant.
struct Works {
    t: f32,
    load: f32,
    /// How tall the slice of ground is.
    room: f32,
    /// How far the slice reaches to either side.
    reach: f32,
    /// The turns of flight above the bit. The screw turns as many times a loop,
    /// so what rides the flight reaches the top as the loop closes.
    turns: usize,
    /// How hard the bit is grinding, and how brightly the open pocket shines.
    grind: f32,
    shine: f32,
    view: Pose,
}

/// One agent's cage: where it hangs, how far it is tipped and its size.
struct Cage {
    pose: Pose,
    size: f32,
    side: f32,
}

impl Works {
    fn at(t: f32, load: f32, (wide, room): (f32, f32)) -> Self {
        let q = TAU * t;
        let grind = ramp(HARD - 0.02, HARD + 0.06, t) * (1. - ramp(THROUGH - 0.01, THROUGH, t));
        let hum = 0.006 * grind * (60. * q).sin();
        // A deep bore is looked down on less, or its head would lean out of view.
        let lean = (440. / room).min(1.);
        Self {
            t,
            load,
            room,
            // The foot of the slice leans away, so it is cut wider than the gap.
            reach: (0.66 * wide).max(122.),
            turns: ((0.76 * room / PITCH).round() as usize).max(3),
            grind,
            shine: ramp(THROUGH - 0.01, THROUGH + 0.05, t) * (1. - ramp(0.7, 0.92, t)),
            view: Pose::FRONT
                .turned([1., 0., 0.], lean * (-0.27 + 0.07 * (q + 0.6).cos()) + hum)
                .turned([0., 1., 0.], 0.26 * (q - 0.4).sin()),
        }
    }

    /// Where the point of the bit is.
    fn tip(&self) -> f32 {
        0.2 * self.room
    }

    /// How far the screw has bored by `t`, as a share of the ground that passes
    /// in a loop: steady, nearly stopped on the cap, then a drop.
    fn bored(t: f32) -> f32 {
        0.32 * t
            + 0.27 * ramp(0., HARD, t)
            + 0.13 * ramp(THROUGH, THROUGH + 0.06, t)
            + 0.28 * ramp(THROUGH + 0.06, 1., t)
    }

    /// The point on the flight's helix `up` turns above the bit, `r` out.
    fn helix(&self, up: f32, r: f32) -> V3 {
        let (sin, cos) = (TAU * (up + self.turns as f32 * self.t)).sin_cos();
        let y = self.tip() - 0.05 * self.room - up * self.pitch();
        self.view.place([r * cos, y, r * sin])
    }

    fn pitch(&self) -> f32 {
        0.76 * self.room / self.turns as f32
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: &Bay<'_>) {
        let marks = bay.marks;
        let n = marks.len();
        let mut space = Space::behind(self.covers());
        self.ground(&mut space);
        self.pocket(&mut space);
        self.screw(&mut space);
        self.bit(&mut space);
        self.spoil(&mut space);
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        let r = if n > 20 { 3.3 } else { 4.6 };
        let crew: Vec<(Cage, AgentStatus)> = (0..n)
            .map(|j| (self.cage(j, n, marks.get(j)), marks.get(j)))
            .collect();
        self.cables(&mut space, n);
        for (j, (cage, status)) in crew.iter().enumerate() {
            self.hang(&mut space, cage, *status, (j, n));
            glow(&mut space, cage.face(), r, *status, beat);
        }
        show(g, bench, space);
        for (cage, status) in &crew {
            badge(g, bench, cage.face(), r, *status);
        }
    }

    /// The shaft hides the back of the flight.
    fn covers(&self) -> Vec<Cover> {
        let middle = self.tip() - 0.45 * self.room;
        vec![Cover::Panel {
            pose: Pose::FRONT.standing_at(self.view.place([0., middle, 0.])),
            half: (SHAFT, 0.42 * self.room),
        }]
    }

    /// The shaft and the flight wound on it.
    fn screw(&self, space: &mut Space) {
        const STEPS: usize = 14;
        let ink = Ink::Primary;
        let stand = self
            .view
            .moved([0., self.tip() - 0.04 * self.room, 0.])
            .turned([1., 0., 0.], PI / 2.)
            .turned([0., 0., 1.], -TAU * self.turns as f32 * self.t);
        let steel = Finish {
            ink,
            face: 0.8,
            edge: 0.,
            width: 1.,
        };
        let top = 0.8 * self.room;
        let shaft: [(f32, f32); 5] = core::array::from_fn(|n| (SHAFT, top * n as f32 / 4.));
        space.inside(|space| space.lathe(&stand, &shaft, 8, steel));
        for side in [-1., 1.] {
            let at = |f: f32| {
                let y = self.tip() - 0.04 * self.room - top * f;
                self.view.place([side * SHAFT, y, 0.])
            };
            space.curve((4, 1), at, 0.6, 1.2, ink);
        }
        for n in 0..self.turns * STEPS {
            let up = |k: usize| (n + k) as f32 / STEPS as f32;
            let (a, b) = (up(0), up(1));
            // The flight tapers in to the bit over its first half turn.
            let wide = |up: f32| mix(0.7, 1., ramp(0., 0.5, up)) * FLIGHT;
            let rim = [self.helix(a, wide(a)), self.helix(b, wide(b))];
            let blade = [self.helix(a, SHAFT), rim[0], rim[1], self.helix(b, SHAFT)];
            space.sheet(&blade, 0.42 + 0.16 * self.load, ink);
            let lip = rim.map(|p| add(p, [0., 3.4, 0.]));
            space.sheet(&[rim[0], rim[1], lip[1], lip[0]], 0.9, ink);
            space.line(&rim, 0.72, 1.4, ink);
        }
    }

    /// The bit: a cone set with cutters, hot while it grinds on the cap.
    fn bit(&self, space: &mut Space) {
        let deep = 0.075 * self.room;
        let ink = Ink::Primary;
        let shake = 1.6 * self.grind * (90. * TAU * self.t).sin();
        let stand = self
            .view
            .moved([shake, self.tip(), 0.])
            .turned([1., 0., 0.], PI / 2.)
            .turned([0., 0., 1.], -TAU * self.turns as f32 * self.t);
        let steel = Finish {
            ink,
            face: 0.95,
            edge: 0.6,
            width: 1.2,
        };
        let cone = [
            (1.5, 0.),
            (13., 0.38 * deep),
            (33., 0.72 * deep),
            (36., deep),
        ];
        space.lathe(&stand, &cone, 9, steel);
        for n in 0..6 {
            let angle = TAU * n as f32 / 6.;
            for (r, z, size) in [(38., 0.86 * deep, 5.), (24., 0.5 * deep, 4.)] {
                let root = |way: f32, out: f32| {
                    stand.place(add(round(r + out, angle + way * 0.09, z), [0., 0., 2.]))
                };
                let point = stand.place(round(r + 0.7 * size, angle + 0.05, z - 1.5 * size));
                let tooth = [root(-1., -1.), root(1., -1.), point];
                space.sheet(&tooth, 1.1, Ink::Muted);
                space.line(&tooth, 0.7, 1.1, Ink::Muted);
            }
        }
        if self.grind > 0. {
            let at = self.view.place([0., self.tip(), 22.]);
            space.inside(|space| {
                space.lamp(at, 40. + 6. * shake, 0.6 * self.grind, Ink::Muted);
            });
            for n in 0..26 {
                let own = |salt| hash(n, salt);
                let since = fract(14. * self.t + own(3));
                let (sin, cos) = (TAU * own(5)).sin_cos();
                let at = |since: f32| {
                    let r = 26. + mix(14., 52., own(7)) * since;
                    let up = mix(60., 150., own(9)) * since * (1. - since);
                    self.view
                        .place([r * cos, self.tip() - 12. - up, r * sin.abs()])
                };
                let a = 1.2 * self.grind * (1. - since);
                space.line(&[at(since), at(since + 0.12)], a, 1.8, Ink::Muted);
            }
        }
    }

    /// The spoil that rides the flight up: rock, and crystal once the pocket is
    /// open.
    fn spoil(&self, space: &mut Space) {
        const LUMPS: usize = 26;
        for n in 0..LUMPS {
            let own = |salt| hash(n as i32, salt);
            let rise = fract(self.t + n as f32 / LUMPS as f32);
            // A lump keeps to its own side of the bore while the flight turns
            // under it, so it stands `up` turns above the bit.
            let up = self.turns as f32 * rise;
            let r = mix(16., 40., own(11));
            let turn = TAU * own(13);
            let level = fract(turn / TAU - self.turns as f32 * self.t);
            let on = (up - level).round() + level;
            if !(0. ..self.turns as f32).contains(&on) {
                continue;
            }
            let at = add(self.helix(on, r), [0., -2.6, 0.]);
            let size = mix(2.6, 4.8, own(15)) * (1. + 0.3 * self.load);
            // What was cut out of the pocket left the bit after it broke in.
            let cut = fract(self.t - rise);
            let bright = (THROUGH..0.7).contains(&cut);
            let ink = if bright { Ink::Muted } else { Ink::Primary };
            let spin = TAU * own(17);
            let lump: Vec<V3> = (0..5)
                .map(|k| {
                    let jag = mix(0.75, 1.2, hash(n as i32 * 7 + k, 19));
                    add(at, round(size * jag, spin + TAU * k as f32 / 5., 0.))
                })
                .collect();
            let shown = (8. * rise * (1. - rise)).min(1.);
            space.sheet(&lump, if bright { 1.4 } else { 0.8 } * shown, ink);
            space.line(&[lump[0], lump[1], lump[2], lump[3]], 0.6 * shown, 1., ink);
        }
    }

    /// The columns and rows `n` cages hang in, half the columns either side.
    fn stations(n: usize) -> (usize, usize) {
        let columns = if n > 16 { 4 } else { 2 };
        (columns, n.div_ceil(columns).max(1))
    }

    /// How far across column `column` of the cages hangs.
    fn cable(column: usize, columns: usize) -> f32 {
        let side = if column.is_multiple_of(2) { -1. } else { 1. };
        let out = match (columns, column / 2) {
            (2, _) => 73.,
            (_, 0) => 61.,
            _ => 82.,
        };
        side * out
    }

    fn cage(&self, j: usize, n: usize, status: AgentStatus) -> Cage {
        let (columns, rows) = Self::stations(n);
        let (row, column) = (j / columns, j % columns);
        let x = Self::cable(column, columns);
        let size =
            (0.3 * 0.8 * self.room / rows as f32).clamp(4.5, if columns > 2 { 8. } else { 12.5 });
        let own = hash(j as i32, 23);
        // Neighbouring cables hang out of step, so the cages do not form a grid.
        let stagger = if column % 4 == 1 || column % 4 == 2 {
            0.3
        } else {
            -0.2
        };
        let f = (row as f32 + 0.5 + stagger * 0.6) / rows as f32;
        let bob = 1.5 * (TAU * (2. * self.t + own)).sin();
        let y = mix(-0.4, 0.42, f) * self.room + bob;
        let sway = 0.03 * (TAU * (2. * self.t + own + 0.2)).sin();
        let tip = match status {
            AgentStatus::Blocked => {
                let swing = (TAU * (4. * self.t + own)).sin();
                x.signum() * (0.5 + 0.09 * swing)
            }
            AgentStatus::Working => sway + 0.02 * (30. * TAU * self.t).sin(),
            _ => sway,
        };
        Cage {
            pose: self.view.moved([x, y, 18.]).turned([0., 0., 1.], tip),
            size,
            side: x.signum(),
        }
    }

    /// The cables the cages ride on.
    fn cables(&self, space: &mut Space, n: usize) {
        if n == 0 {
            return;
        }
        let columns = Self::stations(n).0.min(n);
        for column in 0..columns {
            let x = Self::cable(column, Self::stations(n).0);
            for off in [-1., 1.] {
                let at = |f: f32| {
                    let y = mix(-0.7, 0.62, f) * self.room;
                    self.view.place([x + 6. * off, y, 18.])
                };
                space.curve((4, 1), at, 0.34, 1., Ink::Muted);
            }
        }
    }

    /// One cage and what its agent is doing in it.
    fn hang(&self, space: &mut Space, cage: &Cage, status: AgentStatus, (j, n): (usize, usize)) {
        let (pose, s) = (&cage.pose, cage.size);
        let ink = Ink::Primary;
        let at = |x: f32, y: f32, z: f32| pose.place([s * x, s * y, s * z]);
        let steel = Finish {
            ink,
            face: 0.8,
            edge: 0.75,
            width: 1.2,
        };
        if n > 20 {
            let front = [
                at(-1., -0.8, 0.6),
                at(1., -0.8, 0.6),
                at(1., 0.8, 0.6),
                at(-1., 0.8, 0.6),
            ];
            space.plate(&front, pose.facing(), steel);
        } else {
            space.block(pose, [s, 0.8 * s, 0.6 * s], steel);
            let roof = [at(-1.2, -0.9, 0.7), at(0., -1.5, 0.), at(1.2, -0.9, 0.7)];
            space.sheet(&roof, 0.7, ink);
            space.line(&roof, 0.8, 1.3, ink);
        }
        let q = TAU * self.t;
        let own = hash(j as i32, 29);
        match status {
            AgentStatus::Working => {
                // A drill that punches at the bore's edge, and the dust it makes.
                let punch = (0.5 + 0.5 * (24. * q + TAU * own).sin()) * 0.35;
                let nose = |out: f32| at(-cage.side * (1. + out + punch), 0.25, 0.);
                space.line(&[nose(-0.2), nose(0.45)], 0.8, 0.4 * s, ink);
                space.line(&[nose(0.45), nose(1.)], 0.9, 1.6, Ink::Muted);
                for k in 0..3 {
                    let since = fract(8. * self.t + own + k as f32 / 3.);
                    let fall = at(
                        -cage.side * (1.9 - 0.3 * since),
                        0.25 + 2. * since * since,
                        0.3,
                    );
                    space.dot(fall, 1.9, 0.8 * (1. - since), Ink::Muted);
                }
            }
            AgentStatus::Done => {
                // A crystal stands on the roof.
                let gem = [
                    (-0.4, -1.2),
                    (-0.45, -1.9),
                    (0., -2.5),
                    (0.45, -1.9),
                    (0.4, -1.2),
                ];
                let gem = gem.map(|(x, y)| at(x, y, 0.2));
                space.sheet(&gem, 1., Ink::Muted);
                space.line(&gem, 0.9, 1.1, Ink::Muted);
                space.line(&[gem[2], at(0., -1.2, 0.3)], 0.7, 1., Ink::Muted);
            }
            AgentStatus::Blocked => {
                // The slipped cable whips loose over the cage.
                let whip = |f: f32| {
                    let wave = 0.5 * f * (4. * q - 5. * f).sin();
                    at(
                        cage.side * (0.9 + 0.5 * f) + wave,
                        -0.9 - 2.1 * f + 1.4 * f * f,
                        0.2,
                    )
                };
                space.curve((8, 4), whip, 0.8, 1.4, Ink::Muted);
            }
            _ => {}
        }
    }
}

impl Cage {
    /// The middle of the cage's near side, where its mark is carried.
    fn face(&self) -> V3 {
        self.pose.place([0., 0., 0.66 * self.size])
    }
}

#[cfg(test)]
mod tests;
