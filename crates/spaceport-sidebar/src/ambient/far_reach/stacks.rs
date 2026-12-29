//! Stacks: the archive takes down one of its flight logs, reads it and puts it
//! back.
//!
//! A deep case of volumes stands over a lectern. One log slides out of its row,
//! turns about as it comes down, lands on the lectern and falls open. Its pages
//! turn one after another and the entries lift off them toward the shelves. Then
//! it shuts and goes home to the gap it left.
//!
//! Each counted agent is a volume with its mark on the spine, blocked first from
//! the top. A working one is being drawn in and out, and a blocked one stands
//! proud of its row with both its clasps shut. The harder the fleet works, the
//! more pages turn.

use super::deck::{Berth, berths, crew, finish, hold};
use super::depth::mix;
use crate::ambient::{
    bench::Bench,
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, scale},
    stage::{TAU, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// Half the case across and in depth, and the thickness of its boards.
const WIDE: f32 = 82.;
const DEEP: f32 = 20.;
const BOARD: f32 = 2.4;
/// The share of the figure's height the cabinet and the lectern before it take,
/// and the least and the most of it.
const DESK: (f32, f32, f32) = (0.29, 86., 126.);
/// The room at the end of every row the log and the plain volumes stand in.
const SPARE: f32 = 24.;
/// The log: how deep it stands, how tall and how thick.
const LOG: V3 = [27., 42., 8.];
/// When the log slides out, comes down, opens, shuts, goes up and slides in.
const OUT: (f32, f32) = (0.03, 0.1);
const DOWN: (f32, f32) = (0.1, 0.26);
const OPEN: (f32, f32) = (0.27, 0.35);
const SHUT: (f32, f32) = (0.7, 0.77);
const UP: (f32, f32) = (0.78, 0.93);
const HOME: (f32, f32) = (0.93, 0.99);

pub(super) fn plot(g: &mut G, bench: Bench) {
    for berth in berths(bench, (330., 250.), (2, 4), (232., 236.)) {
        Archive::at(g.t, bench.load() as f32, &berth).draw(g, &berth);
    }
}

/// One case and its lectern at one instant.
struct Archive {
    t: f32,
    load: f32,
    i: usize,
    /// Half the figure's height.
    tall: f32,
    n: usize,
    rows: usize,
    pose: Pose,
}

/// One volume as it stands: the middle of its spine, and half its size.
struct Volume {
    spine: V3,
    half: V3,
}

impl Archive {
    fn at(t: f32, load: f32, berth: &Berth) -> Self {
        let q = TAU * t + 1.7 * berth.i as f32;
        let tall = 0.86 * berth.half.1;
        let n = berth.marks.len();
        // A crowded case is shelved closer, so every spine keeps room for its mark.
        let shelves = 2. * tall - Self::desk(tall);
        let most = ((shelves / 34.) as usize).clamp(2, 6);
        let rows = ((shelves / 62.).round() as usize)
            .max(n.div_ceil(9))
            .clamp(2, most);
        Self {
            t: fract(t + 0.31 * berth.i as f32),
            load,
            i: berth.i,
            tall,
            n,
            rows,
            pose: Pose::FRONT
                .standing_at([-4., 0.02 * berth.half.1, -8.])
                .turned([1., 0., 0.], -0.17 - 0.03 * (q + 1.).sin())
                .turned([0., 1., 0.], 0.42 + 0.1 * q.sin()),
        }
    }

    fn draw(&self, g: &mut G, berth: &Berth) {
        let mut space = Space::behind(Vec::new());
        self.motes(&mut space);
        self.case(&mut space);
        for j in 0..self.n {
            self.volume(&mut space, j, berth.marks.get(j));
        }
        self.plain(&mut space);
        self.lectern(&mut space);
        self.log(&mut space);
        self.entries(&mut space);
        let r = (0.37 * self.thick(0)).min(4.4);
        crew(g, berth.bench, space, berth.marks, r, |j| {
            self.mark(j, berth.marks.get(j))
        });
    }

    /// How much of a figure `tall` either way the cabinet takes.
    fn desk(tall: f32) -> f32 {
        (2. * DESK.0 * tall).clamp(DESK.1, DESK.2)
    }

    /// The height between two shelves.
    fn pitch(&self) -> f32 {
        (2. * self.tall - Self::desk(self.tall)) / self.rows as f32
    }

    /// The height of the board row `row` stands on.
    fn board(&self, row: usize) -> f32 {
        -self.tall + self.pitch() * (row + 1) as f32
    }

    /// How many agents' volumes row `row` holds, and how thick each is.
    fn on(&self, row: usize) -> usize {
        self.n.saturating_sub(row).div_ceil(self.rows)
    }

    fn thick(&self, row: usize) -> f32 {
        ((2. * WIDE - 8. - SPARE) / self.on(row).max(1) as f32).min(23.)
    }

    /// Which end of row `row` its agents stand at: -1 the left, 1 the right.
    fn end(row: usize) -> f32 {
        if row.is_multiple_of(2) { -1. } else { 1. }
    }

    /// Agent `j`'s volume, as far out of its row as its state draws it.
    fn place(&self, j: usize, status: AgentStatus) -> Volume {
        let (row, k) = (j % self.rows, j / self.rows);
        let thick = self.thick(row);
        let high = self.pitch() * (0.62 + 0.2 * hash(j as i32, 7));
        let out = match status {
            AgentStatus::Blocked => 13.,
            AgentStatus::Working => {
                let turn = TAU * (2. * self.t + 0.29 * j as f32);
                (3. + 8. * self.load) * (0.5 + 0.5 * turn.sin())
            }
            _ => 0.,
        };
        let from = Self::end(row) * (WIDE - 4. - thick * (k as f32 + 0.5));
        Volume {
            spine: [from, self.board(row) - BOARD - 0.5 * high, DEEP - 5. + out],
            half: [0.44 * thick, 0.5 * high, DEEP - 6.],
        }
    }

    /// Where agent `j`'s mark is: on the spine, a little under its middle.
    fn mark(&self, j: usize, status: AgentStatus) -> V3 {
        self.pose
            .place(add(self.place(j, status).spine, [0., 0., 0.8]))
    }

    /// A volume's boards, standing with its spine to the viewer.
    fn stand(&self, space: &mut Space, volume: &Volume, finish: Finish) {
        let middle = add(volume.spine, [0., 0., -volume.half[2]]);
        space.block(&self.pose.moved(middle), volume.half, finish);
    }

    /// A band round a volume `up` its height from the middle.
    fn band(&self, space: &mut Space, volume: &Volume, up: f32, a: f32, ink: Ink) {
        let [x, y, z] = volume.spine;
        let y = y - up * volume.half[1];
        let wide = volume.half[0];
        let run = [
            [x - wide, y, z - 6.],
            [x - wide, y, z],
            [x + wide, y, z],
            [x + wide, y, z - 6.],
        ];
        let across = [run[1], run[2]].map(|p| self.pose.place(p));
        space.line(&across, a, 1.4, ink);
        let round = [run[0], run[1]].map(|p| self.pose.place(p));
        space.line(&round, 0.6 * a, 1., ink);
    }

    /// One agent's volume: its boards, its gilt bands, and the clasps of a
    /// blocked one.
    fn volume(&self, space: &mut Space, j: usize, status: AgentStatus) {
        let volume = self.place(j, status);
        let edge = if self.n > 24 { 0.44 } else { 0.55 };
        self.stand(space, &volume, finish(Ink::Primary, 0.24, edge, 1.));
        for up in [0.8, 0.66, -0.76] {
            self.band(space, &volume, up, 0.42, Ink::Muted);
        }
        if status == AgentStatus::Blocked {
            for up in [0.42, -0.42] {
                let at = add(volume.spine, [0., -up * volume.half[1], -1.]);
                let clasp = [volume.half[0] + 1.2, 1.6, 2.4];
                space.block(
                    &self.pose.moved(at),
                    clasp,
                    finish(Ink::Muted, 0.25, 0.6, 1.1),
                );
            }
        }
    }

    /// Volumes nobody has out, filling the end of each row. The log's own row
    /// keeps its gap.
    fn plain(&self, space: &mut Space) {
        for row in 0..self.rows {
            let used = self.on(row) as f32 * self.thick(row);
            let mut x = -Self::end(row) * (WIDE - 4.);
            let mut room = 2. * WIDE - 12. - used;
            for k in 0..9 {
                let seed = |n: i32| hash((row * 17 + k + 90 * self.i) as i32, n);
                let thick = 6. + 5. * seed(1);
                let log = row == self.home() && k == 0;
                let thick = if log { LOG[2] + 4. } else { thick };
                if room < thick + 3. {
                    break;
                }
                let middle = x + Self::end(row) * 0.5 * thick;
                x += Self::end(row) * thick;
                room -= thick;
                // A gap here and there, wider where the row is nearly empty.
                if log || seed(2) < 0.2 {
                    continue;
                }
                let high = self.pitch() * (0.5 + 0.26 * seed(3));
                let volume = Volume {
                    spine: [middle, self.board(row) - BOARD - 0.5 * high, DEEP - 9.],
                    half: [0.44 * thick, 0.5 * high, DEEP - 9.],
                };
                self.stand(space, &volume, finish(Ink::Muted, 0.18, 0.3, 0.9));
            }
        }
    }

    /// The case: its sides, its back, its boards, and the drawers under them.
    fn case(&self, space: &mut Space) {
        let wood = finish(Ink::Primary, 0.2, 0.5, 1.2);
        let sill = self.board(self.rows - 1);
        for side in [-1., 1.] {
            // Cut at every board, so each length sits at its own depth.
            for row in 0..=self.rows {
                let (top, foot) = if row == self.rows {
                    (sill, self.tall)
                } else {
                    (self.board(row) - self.pitch(), self.board(row))
                };
                let at = [side * (WIDE + BOARD), 0.5 * (top + foot), 0.];
                let half = [BOARD, 0.5 * (foot - top), DEEP];
                space.block(&self.pose.moved(at), half, wood);
            }
        }
        for y in (0..self.rows)
            .map(|row| self.board(row))
            .chain([-self.tall])
        {
            let board = self.pose.moved([0., y, 0.]);
            space.block(&board, [WIDE, BOARD, DEEP], wood);
        }
        let back = [
            [-WIDE, -self.tall],
            [WIDE, -self.tall],
            [WIDE, sill],
            [-WIDE, sill],
        ]
        .map(|[x, y]| self.pose.place([x, y, -DEEP]));
        space.face(&back, self.pose.facing(), 0.13, Ink::Primary);
        self.drawers(space, sill);
        let crown = self.pose.moved([0., -self.tall - 5., 1.]);
        space.block(&crown, [WIDE + 8., 3., DEEP + 4.], wood);
    }

    /// The card drawers under the shelves, each with its pull.
    fn drawers(&self, space: &mut Space, sill: f32) {
        const ACROSS: usize = 6;
        const ROWS: usize = 3;
        let (wide, high) = (
            2. * WIDE / ACROSS as f32,
            (self.tall - sill - 6.) / ROWS as f32,
        );
        for row in 0..ROWS {
            for n in 0..ACROSS {
                let seed = hash((row * ACROSS + n) as i32, 23);
                let slid = if seed > 0.8 { 7. } else { 0. };
                let at = [
                    -WIDE + wide * (n as f32 + 0.5),
                    sill + 4. + high * (row as f32 + 0.5),
                    DEEP - 6. + slid,
                ];
                let half = [0.44 * wide, 0.42 * high, 5.];
                let front = self.pose.moved(at);
                space.block(&front, half, finish(Ink::Primary, 0.16, 0.3, 0.9));
                let pull = [-3., 3.].map(|x| front.place([x, 0., 6.]));
                space.line(&pull, 0.46, 1.6, Ink::Muted);
            }
        }
    }

    /// The row the log lives in.
    fn home(&self) -> usize {
        self.rows / 2
    }

    /// How tall the log is: short enough for its own row.
    fn high(&self) -> f32 {
        LOG[1].min(self.pitch() - 7.)
    }

    /// Where the log's spine stands in its row, and where it lies to be read.
    fn stops(&self) -> (V3, V3) {
        let row = self.home();
        let x = -Self::end(row) * (WIDE - 4. - 0.5 * (LOG[2] + 4.));
        let y = self.board(row) - BOARD - 0.5 * self.high();
        (
            [x, y, DEEP - 5.],
            [2., self.tall - 0.5 * Self::desk(self.tall), 82.],
        )
    }

    /// How far the log has come down to the lectern, from 0 on its shelf.
    fn down(&self) -> f32 {
        hold(self.t, DOWN, UP)
    }

    /// How wide the log lies open, 0 shut to 1.
    fn open(&self) -> f32 {
        hold(self.t, OPEN, SHUT)
    }

    /// The log's own axes: its spine runs along Y and its boards out along Z,
    /// into the case while it stands and toward the viewer once it is down.
    fn held(&self) -> Pose {
        let (shelf, desk) = self.stops();
        let down = self.down();
        let out = hold(self.t, OUT, HOME);
        let from = add(shelf, [0., 0., 34. * out]);
        let arch = (PI * down).sin();
        let at = [
            mix(from[0], desk[0], down) - 16. * arch,
            mix(from[1], desk[1], down) - 12. * arch,
            mix(from[2], desk[2], down) + 26. * arch,
        ];
        let settle = 2. * self.open() * (4. * TAU * self.t).sin();
        self.pose
            .moved(add(at, [0., 0.4 * settle, 0.]))
            .turned([0., 1., 0.], -PI * (1. - down) - 0.3 * down)
            .turned([1., 0., 0.], 0.44 * down)
    }

    /// A point of the leaf that stands `angle` off the log's middle, `out` from
    /// the spine and `up` it.
    fn leaf(angle: f32, out: f32, up: f32) -> V3 {
        [out * angle.sin(), up, out * angle.cos()]
    }

    /// The log: two boards, the pages packed in each side, and the ones turning.
    fn log(&self, space: &mut Space) {
        let held = self.held();
        let size = 1. + 0.8 * self.down();
        let open = self.open();
        let half = 0.5 * mix(self.high(), LOG[1], self.down()) * size;
        let deep = LOG[0] * size;
        // Shut, the boards lie a thickness apart; open, they lie nearly flat.
        let spread = mix(0., 1.42, open);
        let gap = 0.5 * LOG[2] * size * (1. - open) + 0.8;
        let hide = finish(Ink::Muted, 0.25, 0.6, 1.5);
        for side in [-1., 1.] {
            let hinge = held.moved([side * gap, 0., 0.]);
            let board = hinge.turned([0., 1., 0.], side * spread);
            space.block(
                &board.moved([side * 0.8, 0., 0.5 * deep]),
                [0.9, half, 0.5 * deep],
                hide,
            );
            let pack = board.moved([side * -2.4, 0., 0.48 * deep]);
            let page = finish(Ink::Primary, 0.25, 0.36, 0.8);
            space.block(&pack, [1.9, 0.93 * half, 0.45 * deep], page);
            for row in 0..7 {
                let y = half * (0.7 - 0.23 * row as f32);
                let long = 0.5 + 0.3 * hash(row, 31);
                let ends =
                    [0.14, 0.14 + long].map(|f| pack.place([side * -2.4, y, deep * (f - 0.48)]));
                space.line(&ends, 0.46 * open, 1.1, Ink::Primary);
            }
        }
        let back = held.moved([0., 0., -0.6]);
        space.block(&back, [gap + 0.8, half, 1.], hide);
        self.pages(space, &held, (deep, 0.92 * half), spread);
        space.lamp(
            held.place([0., 0., 16.]),
            34. * open,
            0.5 * open,
            Ink::Primary,
        );
    }

    /// The pages in the air, each bowed by the way it is going.
    fn pages(&self, space: &mut Space, held: &Pose, (deep, half): (f32, f32), spread: f32) {
        let turns = 5 + (6. * self.load).round() as usize;
        let span = SHUT.0 - OPEN.1;
        for page in 0..turns {
            let from = OPEN.1 + span * page as f32 / turns as f32;
            let gone = (self.t - from) / (1.5 * span / turns as f32);
            if !(0. ..1.).contains(&gone) || self.t > SHUT.0 {
                continue;
            }
            let across = ramp(0., 1., gone);
            let bow = 0.8 * (PI * gone).sin();
            let at = |f: f32, up: f32| {
                // The free edge follows the hinge.
                let angle = spread * (1. - 2. * across) + bow * f * f;
                held.place(Self::leaf(angle, 0.94 * deep * f, half * (2. * up - 1.)))
            };
            space.drape((5, 1), at, finish(Ink::Primary, 0.25, 0., 1.));
            for up in [0., 1.] {
                space.curve((6, 3), |f| at(f, up), 0.5, 1., Ink::Primary);
            }
            space.line(&[at(1., 0.), at(1., 1.)], 0.6, 1.3, Ink::Primary);
        }
    }

    /// The entries that lift off the open pages and drift up to the shelves.
    fn entries(&self, space: &mut Space) {
        const COUNT: usize = 16;
        let held = self.held();
        for n in 0..COUNT {
            let seed = |k: i32| hash(n as i32, k + 50);
            let from = OPEN.1 + (SHUT.0 - 0.12 - OPEN.1) * n as f32 / COUNT as f32;
            let gone = (self.t - from) / 0.24;
            if !(0. ..1.).contains(&gone) {
                continue;
            }
            let start = held.place(Self::leaf(
                2.4 * (seed(1) - 0.5),
                18.,
                30. * (seed(2) - 0.5),
            ));
            let row = (n % self.rows.max(1)) as f32 + 0.5;
            let end = self.pose.place([
                1.6 * WIDE * (seed(3) - 0.5),
                -self.tall + self.pitch() * row,
                DEEP + 8.,
            ]);
            let f = gone * gone * (3. - 2. * gone);
            let swirl = 14. * (PI * gone).sin();
            let turn = TAU * (gone + seed(4));
            let at = add(
                add(scale(start, 1. - f), scale(end, f)),
                [swirl * turn.cos(), 0., 26. * (PI * gone).sin()],
            );
            let a = 0.6 * ramp(0., 0.12, gone) * (1. - ramp(0.72, 1., gone));
            let face = Pose::FRONT.standing_at(at);
            let lean = 0.5 * turn.sin();
            space.rune(&face, [0.; 3], (5.2 - 2. * f, lean), n, a, Ink::Muted);
        }
    }

    /// The lectern: a sloped top on a turned stem, and its foot.
    fn lectern(&self, space: &mut Space) {
        let (_, desk) = self.stops();
        let wood = finish(Ink::Primary, 0.22, 0.55, 1.2);
        let top = self
            .pose
            .moved(add(desk, [0., 5., -9.]))
            .turned([0., 1., 0.], -0.3)
            .turned([1., 0., 0.], 0.44);
        space.block(&top, [50., 37., 1.8], wood);
        let ledge = top.moved([0., 38., 4.]);
        space.block(&ledge, [50., 1.6, 4.], wood);
        let foot = [desk[0], self.tall - 2., desk[2] - 12.];
        let stem = self.pose.moved(foot).turned([1., 0., 0.], PI / 2.);
        let turned = [
            (17., 0.),
            (17., 3.),
            (5., 6.),
            (3.4, 14.),
            (4.6, 24.),
            (3., 36.),
        ];
        space.lathe(&stem, &turned, 9, finish(Ink::Primary, 0.22, 0.42, 1.));
    }

    /// Dust in the light over the shelves.
    fn motes(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            // The rug the lectern stands on.
            for (ring, a) in [(1., 0.42), (0.86, 0.26)] {
                let (wide, near, far) = (WIDE * 1.02 * ring, 104. * ring, 34. + 8. * (1. - ring));
                let rug = [
                    [-wide, self.tall, far],
                    [wide, self.tall, far],
                    [wide, self.tall, near],
                    [-wide, self.tall, near],
                    [-wide, self.tall, far],
                ]
                .map(|p| self.pose.place(p));
                for side in rug.windows(2) {
                    space.line(side, a, 1.1, Ink::Muted);
                }
            }
        });
        space.part(Part::Atmosphere, |space| {
            for n in 0..30 {
                let seed = |k: i32| hash(n + 60 * self.i as i32, k + 70);
                let rise = fract(seed(1) + self.t);
                let at = [
                    210. * (seed(2) - 0.5) + 6. * (TAU * (self.t + seed(3))).sin(),
                    self.tall * (1. - 2. * rise),
                    90. * seed(4),
                ];
                let a = 0.45 * (PI * rise).sin().max(0.) * (0.5 + 0.5 * seed(5));
                space.dot(at, 1.2 + 1.3 * seed(6), a, Ink::Primary);
            }
        });
    }
}

#[cfg(test)]
mod tests;
