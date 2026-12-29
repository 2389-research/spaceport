//! Vector Hive: a wall of comb, bent like the side of a barrel, with every cell
//! shut under three petals. A beacon at each side calls, and the two calls run
//! out over the comb as rings of opening cells. Where they meet, down the
//! middle, a cell opens on both at once and a vector darts out of it. The swarm
//! flies right round the comb, behind it and back, while the calls run home;
//! and as they cross again each vector dives into the cell opposite its own.
//!
//! The beacons stand opposite each other about the middle of the comb, so two
//! opposite cells hear both calls at the same moments. That is why a vector
//! never finds its new cell shut. The camera, the light and what hides what are
//! [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, cross, dot, round, scale, sub, unit},
    stage::{TAU, clamp, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// A cell's middle to its corner, and how much of that its mouth takes.
const CELL: f32 = 15.6;
const MOUTH: f32 = 0.9;
/// The space between two cells of a row, and between two rows.
const ACROSS: f32 = 27.02;
const DOWN: f32 = 23.4;
/// The rows over and under the middle one, and half the comb's size.
const ROWS: i32 = 5;
const COMB: (f32, f32) = (99., 134.);
/// How deep a cell is, and the radius the wall is bent to.
const DEEP: f32 = 25.;
const BEND: f32 = 138.;
/// How far from the middle each beacon stands.
const BEACON: f32 = 2. * ACROSS;
/// When a call sets out and has crossed the comb, when it turns back and is
/// home, and how far it starts behind its beacon and runs in all.
const CALLS: (f32, f32) = (0.05, 0.45);
const HOMES: (f32, f32) = (0.55, 0.95);
const BEHIND: f32 = 40.;
const RUNS: f32 = 250.;
/// How wide a call is as it passes.
const WIDTH: f32 = 17.;
/// How far out the swarm flies round the comb.
const ORBIT: f32 = 96.;
const POLLEN: usize = 38;

pub(super) fn plot(g: &mut G) {
    let hive = Hive::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(hive.covers());
    for cell in cells() {
        hive.cell(&mut space, cell);
    }
    hive.calls(&mut space);
    hive.beacons(&mut space);
    for (n, cell) in docks().enumerate() {
        hive.vector(&mut space, n, cell);
    }
    hive.pollen(&mut space);
    hive.strain(&mut space);
    space.draw(g);
}

/// The hive at one instant.
struct Hive {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The comb's middle: X along its rows, Y down it and Z out of its mouths.
    comb: Pose,
    /// How far from the middle the beacons stand now.
    beacon: f32,
}

/// The middle of one cell, on the comb before it is bent.
type Cell = (f32, f32);

impl Hive {
    /// `t` of the way through the loop. The review control at `m` moves the
    /// beacons apart, so the calls meet later.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        Self {
            t,
            load,
            comb: Pose::FRONT
                .standing_at([0., 0., -6.])
                .turned([0., 1., 0.], 0.5 * (q + 0.5).cos())
                .turned([1., 0., 0.], -0.08 + 0.12 * (q + 0.3).sin()),
            beacon: BEACON + 15. * m,
        }
    }

    /// The stage's point `out` from the mouth of the comb at (`x`, `y`).
    fn wall(&self, (x, y): Cell, out: f32) -> V3 {
        let (sin, cos) = (x / BEND).sin_cos();
        let r = BEND + out;
        let bow = y * y / 640.;
        self.comb.place([r * sin, y, r * cos - BEND - bow])
    }

    /// The comb's back, as three flat panels: it hides the swarm behind it and
    /// leaves the insides of its cells alone.
    fn covers(&self) -> Vec<Cover> {
        let lean = 0.5;
        [-1., 0., 1.]
            .into_iter()
            .map(|side| {
                let pose = self
                    .comb
                    .moved([0., 0., -BEND])
                    .turned([0., 1., 0.], side * lean)
                    .moved([0., 0., BEND - DEEP - 4.]);
                Cover::Panel {
                    pose,
                    half: (0.27 * BEND, 0.86 * COMB.1),
                }
            })
            .collect()
    }

    /// How far each beacon's call has run from it.
    fn reach(&self) -> f32 {
        let out = clamp((self.t - CALLS.0) / (CALLS.1 - CALLS.0));
        let back = clamp((self.t - HOMES.0) / (HOMES.1 - HOMES.0));
        RUNS * (out - back) - BEHIND
    }

    /// How strongly each call is passing the cell at `cell`: the left beacon's,
    /// then the right one's.
    fn heard(&self, cell: Cell) -> [f32; 2] {
        [-1., 1.].map(|side| {
            let off = (cell.0 - side * self.beacon).hypot(cell.1);
            pulse((off - self.reach()) / WIDTH)
        })
    }

    /// When a call passes the dock at `cell` going out, which is when its vector
    /// leaves, and when one passes it coming home, which is when one lands.
    fn passes(&self, cell: Cell) -> (f32, f32) {
        let off = [-1., 1.].map(|side: f32| (cell.0 - side * self.beacon).hypot(cell.1));
        let share = ((off[0] + off[1]) / 2. + BEHIND) / RUNS;
        (
            CALLS.0 + share * (CALLS.1 - CALLS.0),
            HOMES.1 - share * (HOMES.1 - HOMES.0),
        )
    }

    /// One cell: its mouth, the inside of it where its petals have opened, the
    /// petals, and its outer walls where the comb ends.
    fn cell(&self, space: &mut Space, cell: Cell) {
        let [left, right] = self.heard(cell);
        let open = clamp(left + right).max(self.alarm(cell));
        let both = clamp(4. * left * right);
        // A cell takes the ink of the call that opens it, and is plain when shut.
        let ink = if right > left && open > 0.1 {
            Ink::Muted
        } else {
            Ink::Primary
        };
        let at = |n: usize, by: f32, out: f32| {
            let [x, y, _] = round(CELL * by, TAU * (n as f32 + 0.5) / 6., 0.);
            self.wall((cell.0 + x, cell.1 + y), out)
        };
        let middle = self.wall(cell, 0.);
        let facing = unit(sub(self.wall(cell, 1.), middle));
        if !space.sees(middle, facing) {
            return;
        }
        let rim: Vec<V3> = (0..=6).map(|n| at(n, 0.97, 0.)).collect();
        space.line(&rim, 0.4 + 0.2 * open, 1.1 + 0.7 * open, ink);
        if open > 0.04 {
            for n in 0..6 {
                let wall = [
                    at(n, MOUTH, 0.),
                    at(n + 1, MOUTH, 0.),
                    at(n + 1, MOUTH, -DEEP),
                    at(n, MOUTH, -DEEP),
                ];
                let foot = scale(add(add(wall[0], wall[1]), add(wall[2], wall[3])), 0.25);
                let inward = unit(sub(self.wall(cell, -DEEP / 2.), foot));
                space.face(&wall, inward, 0.4 * open, ink);
                if space.sees(wall[0], inward) {
                    space.line(&[wall[1], wall[2]], 0.3 * open, 0.9, ink);
                }
            }
            let floor: Vec<V3> = (0..6).map(|n| at(n, MOUTH, -DEEP)).collect();
            space.face(&floor, facing, (0.2 + 0.4 * both) * open, ink);
            space.lamp(self.wall(cell, 5. - DEEP), 5. + 5. * both, 0.6 * open, ink);
        }
        self.petals(space, cell, open, ink);
        for n in 0..6 {
            let [x, y, _] = round(2. * CELL * (PI / 6.).cos(), TAU * (n as f32 + 1.) / 6., 0.);
            if in_comb((cell.0 + x, cell.1 + y)) {
                continue;
            }
            let wall = [
                at(n, 1., 0.),
                at(n + 1, 1., 0.),
                at(n + 1, 1., -DEEP),
                at(n, 1., -DEEP),
            ];
            let out = unit(cross(sub(wall[1], wall[0]), sub(wall[3], wall[0])));
            let away = sub(wall[0], middle);
            let out = if dot(out, away) < 0. {
                scale(out, -1.)
            } else {
                out
            };
            if space.sees(wall[0], out) {
                space.face(&wall, out, 0.34, Ink::Primary);
                space.line(&wall[1..], 0.36, 1., Ink::Primary);
            }
        }
    }

    /// The three petals over a cell: a low cap while it is shut, folded back
    /// past its rim while it is `open`.
    fn petals(&self, space: &mut Space, cell: Cell, open: f32, ink: Ink) {
        let fold = 2.3 * open;
        for petal in 0..3 {
            let p = |n: usize| TAU * ((2 * petal + n) as f32 + 0.5) / 6.;
            let corner = |n: usize| {
                let [x, y, _] = round(CELL * MOUTH, p(n), 0.);
                self.wall((cell.0 + x, cell.1 + y), 0.5)
            };
            // The tip swings about the chord its two outer corners make.
            let hinge = 0.5 * CELL * MOUTH;
            let (sin, cos) = (fold + 0.28).sin_cos();
            let [x, y, _] = round(hinge - hinge * 1.04 * cos, p(1), 0.);
            let tip = self.wall((cell.0 + x, cell.1 + y), hinge * 1.04 * sin);
            let leaf = [tip, corner(0), corner(1), corner(2)];
            space.sheet(&leaf, 0.3 + 0.1 * open, ink);
            space.line(&[corner(0), tip, corner(2)], 0.34 + 0.22 * open, 1., ink);
        }
    }

    /// The two calls: a ring drawn on the comb just ahead of the cells it opens.
    fn calls(&self, space: &mut Space) {
        let reach = self.reach();
        if reach <= 2. {
            return;
        }
        const CUTS: usize = 40;
        for (side, ink) in [(-1., Ink::Primary), (1., Ink::Muted)] {
            let at = |n: usize| {
                let [x, y, _] = round(reach, TAU * n as f32 / CUTS as f32, 0.);
                (side * self.beacon + x, y)
            };
            for n in 0..CUTS {
                if on_comb(at(n)) && on_comb(at(n + 1)) {
                    let ends = [self.wall(at(n), 9.), self.wall(at(n + 1), 9.)];
                    space.line(&ends, 0.14, 6., ink);
                    space.line(&ends, 0.6, 1.5, ink);
                }
            }
        }
    }

    /// The beacons: a cut stone over each one's cell, which leaps as it calls
    /// and as its call comes home.
    fn beacons(&self, space: &mut Space) {
        let calling = pulse((self.reach() + 0.4 * BEHIND) / 26.);
        for (side, ink) in [(-1., Ink::Primary), (1., Ink::Muted)] {
            let at = self.wall((side * self.beacon, 0.), 16. + 6. * calling);
            let stone = self
                .comb
                .standing_at(at)
                .turned([0., 1., 0.], side * TAU * 2. * self.t)
                .turned([1., 0., 0.], TAU * self.t);
            let finish = Finish {
                ink,
                face: 0.4,
                edge: 0.56,
                width: 1.,
            };
            space.gem(&stone, 7. + 3. * calling, finish);
            space.lamp(at, 9. + 8. * calling, 0.2 + 0.3 * calling, ink);
            space.part(Part::Hud, |space| {
                let ring = Pose::along(at, self.wall((side * self.beacon, 0.), 60.));
                let turn = side * TAU * 2. * self.t;
                for n in 0..3 {
                    let start = turn + TAU * n as f32 / 3.;
                    space.arc(&ring, (14., 0.), (start, 1.3), 0.5, 1.2, ink);
                }
            });
        }
    }

    /// Where vector `n`, out of `cell`, is `f` of the way round: straight out of
    /// its cell, round the comb behind it, and straight into the one opposite.
    fn flight(&self, n: usize, cell: Cell, f: f32) -> V3 {
        let way = if n.is_multiple_of(2) { 1. } else { -1. };
        let turned = way * TAU * f * f * (3. - 2. * f);
        // It has to be clear of the comb before it can go round the side.
        let out = (PI * f).sin().max(0.).powf(0.55);
        let y = cell.1 * (1. - 2. * ramp(0.12, 0.88, f));
        let bob = 13. * (TAU * f + 1.9 * n as f32).sin() * (PI * f).sin();
        let r = (ORBIT - 9. * hash(n as i32, 5)) * out;
        let (sin, cos) = turned.sin_cos();
        // The cells it leaves and enters stand either side of the middle.
        let x = cell.0 * (1. - 2. * ramp(0.4, 0.6, f)) * (1. - out);
        let home = self.wall((x, y), -3.);
        let (sin, cos) = (sin * r, cos * r);
        add(home, self.comb.aim([sin, bob, cos]))
    }

    /// One vector: a folded dart with its wake, while it is out of the comb.
    fn vector(&self, space: &mut Space, n: usize, cell: Cell) {
        let (leaves, lands) = self.passes(cell);
        let f = (self.t - leaves) / (lands - leaves);
        if !(0. ..1.).contains(&f) {
            return;
        }
        let at = self.flight(n, cell, f);
        let ahead = unit(sub(
            self.flight(n, cell, (f + 0.004).min(1.)),
            self.flight(n, cell, (f - 0.004).max(0.)),
        ));
        let side = unit(cross(ahead, self.comb.aim([0., 1., 0.])));
        let up = cross(side, ahead);
        let shown = ramp(0., 0.03, f) * ramp(1., 0.97, f);
        let place = |along: f32, across: f32, lift: f32| {
            let off = add(scale(ahead, along), scale(side, across));
            add(at, add(off, scale(up, lift)))
        };
        let ink = if n.is_multiple_of(2) {
            Ink::Primary
        } else {
            Ink::Muted
        };
        let (nose, tail) = (place(11., 0., 0.), place(-5., 0., 0.));
        for wing in [-1., 1.] {
            let tip = place(-8., 7. * wing, 2.5);
            space.sheet(&[nose, tip, tail], 0.6 * shown, ink);
            space.line(&[nose, tip, tail], 0.6 * shown, 1.2, ink);
        }
        let keel = place(-7., 0., -4.5);
        space.sheet(&[nose, keel, tail], 0.5 * shown, ink);
        space.line(&[nose, keel, tail], 0.44 * shown, 1., ink);
        const WAKE: usize = 9;
        let back = |step: usize| self.flight(n, cell, (f - 0.012 * step as f32).max(0.));
        for step in 0..WAKE {
            let a = 0.5 * shown * (1. - step as f32 / WAKE as f32);
            space.line(&[back(step), back(step + 1)], a, 1.3, ink);
        }
    }

    /// Pollen that hangs before the comb and is blown out by a passing call.
    fn pollen(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..POLLEN {
                let seed = |k: i32| hash(n as i32, k);
                let q = TAU * self.t;
                let at = (
                    COMB.0 * (2. * seed(1) - 1.) + 7. * (q + TAU * seed(2)).sin(),
                    COMB.1 * (2. * seed(3) - 1.) + 7. * (q + TAU * seed(4)).cos(),
                );
                let [left, right] = self.heard(at);
                let blown = left.max(right);
                let out = 22. + 34. * seed(5) + 14. * blown;
                let a = 0.22 + 0.2 * seed(6) + 0.18 * blown;
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(self.wall(at, out), 1. + seed(7) + blown, a, ink);
            }
        });
    }

    /// How far the cell at `cell` has started open by itself: under load they do
    /// all over the comb, each at its own moments.
    fn alarm(&self, (x, y): Cell) -> f32 {
        let own = hash(x.round() as i32, y.round() as i32 + 350);
        // At most about half of them can be open at once.
        self.load * strain::beats(3. * self.t + own, 2)
    }

    /// Driven hard, the hive swarms: more fly round the comb than it has docks
    /// for, and the beacons strike at it.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 54, |bee, gone| {
            let way = if bee.n.is_multiple_of(2) { 1. } else { -1. };
            let p = TAU * (bee.seed(1) + 0.6 * way * gone);
            let r = ORBIT - 16. * bee.seed(2);
            let y = COMB.1 * (1.7 * bee.seed(3) - 0.85) + 18. * (TAU * gone).sin();
            self.comb.place([r * p.sin(), y, 0.7 * r * p.cos() - 4.])
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let side = if strike.arc.is_multiple_of(2) {
                1.
            } else {
                -1.
            };
            let cell = cells().nth(strike.pick(1, 60)).unwrap_or_default();
            (
                self.wall((side * self.beacon, 0.), 18.),
                self.wall(cell, 4.),
            )
        });
    }
}

/// Every cell of the comb, a row at a time from the top.
fn cells() -> impl Iterator<Item = Cell> {
    (-ROWS..=ROWS).flat_map(|row| {
        // Every other row stands half a cell across.
        let shift = if row % 2 == 0 { 0. } else { 0.5 };
        (-4..=4)
            .map(move |column| ((column as f32 + shift) * ACROSS, row as f32 * DOWN))
            .filter(|&cell| in_comb(cell))
    })
}

/// The cells a vector leaves from: those the two calls reach together.
fn docks() -> impl Iterator<Item = Cell> {
    cells().filter(|cell| cell.0.abs() < 0.6 * ACROSS && cell.1.abs() < 4.5 * DOWN)
}

/// Whether the comb has a cell whose middle is at `cell`.
fn in_comb((x, y): Cell) -> bool {
    let (u, v) = (x / COMB.0, y / COMB.1);
    u * u + v * v < 1. && y.abs() < (ROWS as f32 + 0.5) * DOWN
}

/// Whether a point lies on the comb, out to the far side of its last cells.
fn on_comb((x, y): Cell) -> bool {
    let (u, v) = (x / (COMB.0 + 0.5 * CELL), y / (COMB.1 + 0.2 * CELL));
    u * u + v * v < 1.
}

#[cfg(test)]
mod tests;
