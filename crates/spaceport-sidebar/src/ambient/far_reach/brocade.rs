//! Brocade: a loom weaving, seen from its front corner.
//!
//! Every pick goes the same way round. The heddles part the warp, the shuttle
//! flies through the shed trailing its weft, the beater swings forward and packs
//! the course home, and the cloth moves on by one. The patterned cloth comes
//! toward the viewer, folds over the breast beam and hangs down to its roller.
//!
//! Each counted agent feeds the loom from a bobbin of its own on the creel above,
//! its mark on the cap. A working bobbin spins on a taut thread, an idle one lets
//! its thread hang slack, and a blocked one has stopped with its thread broken.
//! A busier fleet opens a deeper shed.

use super::{
    depth::{badge, fitted, glow, mix},
    support::{Bay, bays, crowded},
};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink},
    space::{Finish, Pose, Space, V3, add, scale},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The picks of a loop. Even, so the shed ends the way it began, and as many as
/// the courses of one motif, so the pattern does too.
const PICKS: usize = 12;
/// How far each pick moves the cloth.
const COURSE: f32 = 3.6;
/// Half the cloth's width, and half the race the shuttle runs along.
const CLOTH: f32 = 56.;
const RACE: f32 = 88.;
const ENDS: usize = 24;
/// How deep the back beam, the heddles, the fell and the breast beam stand.
const BACK: f32 = -108.;
const HEDDLES: [f32; 2] = [-34., -20.];
const FELL: f32 = 34.;
const BREAST: f32 = 76.;
/// The radius of the breast beam, and of the roller the cloth winds on.
const BEAM: f32 = 6.;
const ROLL: f32 = 12.;
/// Where the castle's beam runs over the heddles, and how deep the creel stands.
const CASTLE: f32 = -64.;
const CREEL: f32 = -30.;
/// How finely a course is cut into floats.
const FLOATS: usize = 42;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let bays = bays(bench, 340., 2);
    let crowded = crowded(bench, bays.len(), 16);
    for bay in bays {
        let size = fitted(bench, &bay, (212., 308.));
        let room = if bench.down() >= bench.across() {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        // The second loom runs half a pick behind the first.
        let t = fract(g.t + bay.i as f32 * 2.5 / PICKS as f32);
        let loom = Loom {
            crowded,
            ..Loom::at(t, bench.load() as f32, room as f32, bay.marks.len())
        };
        loom.draw(g, bench.inset((bay.x, bay.y), size), bay);
    }
}

/// The loom at one instant.
struct Loom {
    t: f32,
    /// Which pick this is, and how far through it.
    pick: usize,
    f: f32,
    load: f32,
    view: Pose,
    /// How far the cloth hangs from the breast beam to its roller, and how high
    /// the creel stands over the castle.
    drop: f32,
    lift: f32,
    /// The creel's columns and the pitch its bobbins stand at.
    columns: usize,
    pitch: f32,
    /// Whether the bobbins are too many to draw in full.
    crowded: bool,
}

impl Loom {
    fn at(t: f32, load: f32, room: f32, n: usize) -> Self {
        let q = TAU * t;
        let rows = match n {
            0..=7 => 1,
            8..=16 => 2,
            _ => n.div_ceil(9),
        };
        let columns = n.div_ceil(rows).max(1);
        let pitch = (138. / columns as f32).min(27.);
        // What the bay's height leaves over goes to the cloth and the creel.
        let spare = (room / 1.13 - 56.) / 0.92 + CASTLE - 26. - pitch * rows as f32;
        let drop = (0.62 * spare).clamp(34., 200.);
        let lift = (0.38 * spare).clamp(8., 90.);
        let (top, foot) = (CASTLE - lift - pitch * rows as f32, drop + ROLL);
        let along = t * PICKS as f32;
        Self {
            t,
            pick: along as usize % PICKS,
            f: fract(along),
            load,
            view: Pose::FRONT
                .moved([0., -0.46 * (top + foot) - 6., 0.])
                .turned([1., 0., 0.], -0.4 + 0.05 * (q + 0.6).sin())
                .turned([0., 1., 0.], -0.36 + 0.17 * q.sin()),
            drop,
            lift,
            columns,
            pitch,
            crowded: false,
        }
    }

    fn p(&self, at: V3) -> V3 {
        self.view.place(at)
    }

    /// How far the shed is open, from one way through closed to the other: even
    /// picks lift the first set of ends and odd picks the second.
    fn shed(&self) -> f32 {
        let way = if self.pick.is_multiple_of(2) { 1. } else { -1. };
        let open = ramp(0., 0.24, self.f) * (1. - ramp(0.66, 0.9, self.f));
        way * open * mix(10., 17., self.load)
    }

    /// How deep the beater stands: back while the shuttle flies, then forward to
    /// the fell.
    fn beater(&self) -> f32 {
        let hit = ramp(0.68, 0.84, self.f) * (1. - ramp(0.86, 1., self.f));
        mix(4., FELL - 1., hit)
    }

    /// Where the shuttle is along its race.
    fn shuttle(&self) -> f32 {
        let from = if self.pick.is_multiple_of(2) { -1. } else { 1. };
        let gone = ramp(0.24, 0.66, self.f);
        from * (RACE - 13.) * (1. - 2. * gone)
    }

    /// The cloth's surface `s` past the fell and `x` across: level to the breast
    /// beam, round it, and down to the roller.
    fn cloth(&self, x: f32, s: f32) -> V3 {
        let level = BREAST - FELL;
        let bend = 0.5 * PI * BEAM;
        let (y, z) = if s < level {
            (0., FELL + s)
        } else if s < level + bend {
            let angle = (s - level) / BEAM;
            (BEAM * (1. - angle.cos()), BREAST + BEAM * angle.sin())
        } else {
            (BEAM + s - level - bend, BREAST + BEAM)
        };
        self.p([x, y, z])
    }

    /// How much cloth there is between the fell and the roller.
    fn length(&self) -> f32 {
        BREAST - FELL + 0.5 * PI * BEAM + self.drop - BEAM
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: Bay) {
        let mut space = Space::behind(Vec::new());
        self.frame(&mut space);
        self.warp(&mut space);
        self.heddles(&mut space);
        self.weave(&mut space);
        self.reed(&mut space);
        self.pass(&mut space);
        let n = bay.marks.len();
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        let r = (0.23 * self.pitch).clamp(2.7, 4.8);
        let caps: Vec<(V3, AgentStatus)> = (0..n)
            .map(|j| {
                let status = bay.marks.get(j);
                let at = self.bobbin(&mut space, j, n, status);
                glow(&mut space, at, r, status, beat);
                (at, status)
            })
            .collect();
        show(g, bench, space);
        for (at, status) in caps {
            badge(g, bench, at, r, status);
        }
    }

    fn wood(face: f32, edge: f32) -> Finish {
        Finish {
            ink: Ink::Primary,
            face,
            edge,
            width: 1.2,
        }
    }

    /// A round beam across the loom, turned by `turn`, with a notch on its end
    /// that shows it.
    fn beam(&self, space: &mut Space, (y, z): (f32, f32), r: f32, half: f32, turn: f32) {
        let ends = [-half, half].map(|x| self.p([x, y, z]));
        let axle = Pose::along(ends[0], ends[1]);
        let long = 2. * half;
        space.lathe(
            &axle,
            &[(0.3 * r, -0.1), (r, 0.), (r, long), (0.3 * r, long + 0.1)],
            12,
            Self::wood(0.2, 0.5),
        );
        for n in 0..3 {
            let angle = turn + TAU * n as f32 / 3.;
            let spoke = [0.3, 0.86]
                .map(|f| axle.place([f * r * angle.cos(), f * r * angle.sin(), long + 0.4]));
            space.line(&spoke, 0.55, 1.4, Ink::Primary);
        }
    }

    /// The posts, the rails that join them, the castle over the heddles and the
    /// loom's three beams.
    fn frame(&self, space: &mut Space) {
        let floor = self.drop + ROLL + 4.;
        let side = CLOTH + 13.;
        let timber = Self::wood(0.16, 0.42);
        for x in [-side, side] {
            for (z, top) in [(BREAST, -3.), (BACK, -8.), (-28., CASTLE - 4.)] {
                let half = 0.5 * (floor - top);
                space.block(
                    &self.view.moved([x, top + half, z]),
                    [3.4, half, 3.4],
                    timber,
                );
            }
            for y in [8., floor - 10.] {
                let half = 0.5 * (BREAST - BACK);
                let at = [x, y, BREAST - half];
                space.block(&self.view.moved(at), [2., 3., half - 3.4], timber);
            }
        }
        space.block(
            &self.view.moved([0., CASTLE, -28.]),
            [side + 4., 4., 9.],
            timber,
        );
        // The pawl lets the roller on as each course is beaten home.
        let on = TAU * (self.pick as f32 + ramp(0.86, 1., self.f)) / PICKS as f32;
        self.beam(space, (4., BACK), 10., CLOTH + 8., -on);
        self.beam(space, (BEAM, BREAST), BEAM - 0.6, CLOTH + 8., -2. * on);
        self.beam(
            space,
            (self.drop, BREAST - ROLL + BEAM),
            ROLL - 0.6,
            CLOTH + 8.,
            -on,
        );
    }

    /// The warp: ends drawn from the back beam through the heddles to the fell,
    /// parted by the shed.
    fn warp(&self, space: &mut Space) {
        let shed = self.shed();
        for n in 0..ENDS {
            let x = CLOTH * (2. * (n as f32 + 0.5) / ENDS as f32 - 1.);
            let set = n % 2;
            let y = if set == 0 { -shed } else { shed };
            let eye = [x, y, HEDDLES[set]];
            let ends = [[x, -6., BACK], eye, [x, 0., FELL]].map(|p| self.p(p));
            space.line(&[ends[0], ends[1]], 0.6, 0.9, Ink::Primary);
            space.line(&[ends[1], ends[2]], 0.56, 0.9, Ink::Primary);
        }
    }

    /// The two heddle frames, hung from the castle, each carrying every other end
    /// through an eye.
    fn heddles(&self, space: &mut Space) {
        let shed = self.shed();
        for (set, z) in HEDDLES.into_iter().enumerate() {
            let y = if set == 0 { -shed } else { shed };
            for bar in [-26., 26.] {
                let at = self.view.moved([0., y + bar, z]);
                space.block(&at, [CLOTH + 5., 2.2, 1.6], Self::wood(0.22, 0.56));
            }
            for x in [-0.8, -0.27, 0.27, 0.8] {
                let x = x * CLOTH;
                let cord = [self.p([x, CASTLE + 4., z]), self.p([x, y - 28., z])];
                space.line(&cord, 0.55, 1.2, Ink::Primary);
            }
            for n in (set..ENDS).step_by(2) {
                let x = CLOTH * (2. * (n as f32 + 0.5) / ENDS as f32 - 1.);
                let wire = [self.p([x, y - 24., z]), self.p([x, y + 24., z])];
                space.line(&wire, 0.36, 0.8, Ink::Muted);
                space.dot(self.p([x, y, z]), 2.2, 0.8, Ink::Muted);
            }
        }
    }

    /// Whether the weft floats over the warp at a point of the pattern: `u`
    /// motifs across and `v` along. A lozenge in a lozenge, with a flower between.
    fn floats(u: f32, v: f32) -> bool {
        let away = |u: f32, v: f32| (fract(u) - 0.5).abs() + (fract(v) - 0.5).abs();
        let (lozenge, flower) = (away(u, v), away(u + 0.5, v + 0.5));
        lozenge < 0.15 || (0.24..0.38).contains(&lozenge) || flower < 0.13
    }

    /// The cloth: lit panels, then every course on them, its floats caught by the
    /// light. It moves on by one course as each is beaten home.
    fn weave(&self, space: &mut Space) {
        let long = self.length();
        let mut stops = vec![0., 0.5 * (BREAST - FELL), BREAST - FELL];
        stops.extend([0.4, 1.].map(|f| BREAST - FELL + 0.5 * PI * BEAM * f));
        let hung = BREAST - FELL + 0.5 * PI * BEAM;
        stops.extend([1., 2., 3., 4.].map(|n| hung + (long - hung) * n / 4.));
        for pair in stops.windows(2) {
            for n in 0..4 {
                let (a, b) = (
                    CLOTH * (0.5 * n as f32 - 1.),
                    CLOTH * (0.5 * n as f32 - 0.5),
                );
                let corners = [
                    self.cloth(a, pair[0]),
                    self.cloth(b, pair[0]),
                    self.cloth(b, pair[1]),
                    self.cloth(a, pair[1]),
                ];
                let level = pair[1] <= BREAST - FELL + 0.1;
                space.sheet(&corners, if level { 0.15 } else { 0.1 }, Ink::Primary);
            }
        }
        let on = ramp(0.84, 1., self.f);
        let courses = (long / COURSE) as usize;
        for i in 0..courses {
            let s = COURSE * (i as f32 + on);
            // The pick this course was laid in, which its pattern belongs to.
            let laid = (self.pick + PICKS * (1 + courses / PICKS) - i) % PICKS;
            let v = (laid as f32 + 0.5) / PICKS as f32;
            let float = |k: usize| Self::floats(3. * (k as f32 + 0.5) / FLOATS as f32, v);
            let x = |k: usize| CLOTH * (2. * k as f32 / FLOATS as f32 - 1.);
            if i % 2 == 0 {
                space.line(
                    &[self.cloth(-CLOTH, s), self.cloth(CLOTH, s)],
                    0.2,
                    0.8,
                    Ink::Primary,
                );
            }
            let mut k = 0;
            while k < FLOATS {
                let start = k;
                while k < FLOATS && float(k) {
                    k += 1;
                }
                if k > start {
                    let run = [self.cloth(x(start), s), self.cloth(x(k), s)];
                    space.line(&run, 0.62, 2.1, Ink::Muted);
                }
                k += 1;
            }
        }
        for x in [-CLOTH, CLOTH] {
            space.curve((24, 8), |f| self.cloth(x, long * f), 0.6, 1.5, Ink::Primary);
        }
    }

    /// The beater: the reed in its frame on two swords that swing from the floor.
    fn reed(&self, space: &mut Space) {
        let z = self.beater();
        let pivot = self.drop.min(80.) + 6.;
        // It swings about its foot, so its top travels farther than the race.
        let lean = |y: f32| 4. + (z - 4.) * (pivot - y) / pivot;
        for x in [-CLOTH - 6., CLOTH + 6.] {
            let sword = [self.p([x, pivot, 4.]), self.p([x, -34., lean(-34.)])];
            space.line(&sword, 0.6, 3.4, Ink::Primary);
        }
        for (y, half, deep) in [(-34., CLOTH + 9., 3.), (19., CLOTH + 9., 3.)] {
            let at = self.view.moved([0., y, lean(y)]);
            space.block(&at, [half, 3., deep], Self::wood(0.22, 0.6));
        }
        for n in (0..=26).step_by(if self.crowded { 2 } else { 1 }) {
            let x = CLOTH * (n as f32 / 13. - 1.);
            let dent = [self.p([x, -31., lean(-31.)]), self.p([x, 16., lean(16.)])];
            space.line(&dent, 0.3, 0.8, Ink::Primary);
        }
        // The boxes the shuttle waits in, at the ends of its race.
        for side in [-1., 1.] {
            let at = self.view.moved([side * (RACE - 13.), 8., lean(8.) + 6.]);
            space.block(&at, [15., 1.6, 6.], Self::wood(0.2, 0.5));
        }
    }

    /// The shuttle and the weft it trails back to the fell.
    fn pass(&self, space: &mut Space) {
        let (x, z) = (self.shuttle(), self.beater() + 9.);
        let from = if self.pick.is_multiple_of(2) { -1. } else { 1. };
        let boat = Finish {
            ink: Ink::Muted,
            face: 0.22,
            edge: 0.62,
            width: 1.3,
        };
        let ends = [self.p([x - 15., 1.5, z]), self.p([x + 15., 1.5, z])];
        let hull = [(0.2, 0.), (4.4, 10.), (4.4, 20.), (0.2, 30.)];
        space.lathe(&Pose::along(ends[0], ends[1]), &hull, 7, boat);
        space.lamp(self.p([x, 0., z]), 20., 0.4, Ink::Muted);
        let flown = ramp(0.24, 0.66, self.f);
        if (0.01..0.99).contains(&flown) {
            for n in 0..3 {
                let y = 3. * (n as f32 - 1.);
                let back = from * mix(18., 40., hash(n, 5)) * (PI * flown).sin();
                let streak = [
                    self.p([x + from * 16., y, z]),
                    self.p([x + from * 16. + back, y, z]),
                ];
                space.line(&streak, 0.5, 1.2, Ink::Muted);
            }
        }
        // The weft runs slack from the cloth's edge, and the beater packs it in.
        let home = ramp(0.7, 0.84, self.f);
        if flown > 0.01 && home < 0.99 {
            let edge = from * CLOTH;
            let last = if flown > 0.98 { -edge } else { x + from * 12. };
            let weft = |f: f32| {
                let bow = 4. * f * (1. - f);
                self.p([
                    mix(edge, last, f),
                    0.,
                    mix(FELL, z, f.min(1. - home)) + 5. * bow * (1. - home),
                ])
            };
            space.curve((12, 6), weft, 0.95, 1.7, Ink::Muted);
        }
    }

    /// Where bobbin `j` of `n` stands on the creel: the first row lowest, nearest
    /// the loom.
    fn peg(&self, j: usize, n: usize) -> V3 {
        let (row, column) = (j / self.columns, j % self.columns);
        let filled = self.columns.min(n - row * self.columns) as f32;
        [
            (column as f32 - (filled - 1.) / 2.) * self.pitch,
            CASTLE - self.lift - self.pitch * (row as f32 + 0.5),
            CREEL,
        ]
    }

    /// Bobbin `j` with its rail and its thread, and where its mark goes.
    fn bobbin(&self, space: &mut Space, j: usize, n: usize, status: AgentStatus) -> V3 {
        let at = self.peg(j, n);
        let (wide, long) = (0.42 * self.pitch, 0.62 * self.pitch.min(24.));
        if j.is_multiple_of(self.columns) {
            let half = 0.5 * self.pitch * self.columns as f32 + 4.;
            let rail = self.view.moved([0., at[1], CREEL - 3.]);
            space.block(&rail, [half, 1.8, 1.6], Self::wood(0.18, 0.4));
            for x in [-half + 2., half - 2.] {
                let post = [
                    self.p([x, at[1], CREEL - 3.]),
                    self.p([x, CASTLE, CREEL - 3.]),
                ];
                space.line(&post, 0.45, 2.2, Ink::Primary);
            }
        }
        let foot = self.p([at[0], at[1], CREEL]);
        let axle = Pose::along(foot, self.p([at[0], at[1], CREEL + long]));
        let wound = 0.76 * wide;
        let full = [
            (wide, 0.),
            (wide, 1.4),
            (wound, 1.5),
            (0.9 * wound, long - 1.5),
            (wide, long - 1.4),
            (wide, long),
        ];
        // A crowded creel is seen small, so its bobbins keep only their outline.
        let (profile, sides) = if self.crowded {
            (&full[2..5], 5)
        } else {
            (&full[..], 9)
        };
        space.lathe(&axle, profile, sides, Self::wood(0.2, 0.42));
        let cap: Vec<V3> = (0..12)
            .map(|k| {
                let (sin, cos) = (TAU * k as f32 / 12.).sin_cos();
                axle.place([wide * cos, wide * sin, long])
            })
            .collect();
        space.sheet(&cap, 0.2, Ink::Primary);
        let own = hash(j as i32, 31);
        let turns = if status == AgentStatus::Working {
            6.
        } else {
            0.
        };
        for k in 0..if self.crowded { 1 } else { 3 } {
            let angle = TAU * (turns * self.t + own + k as f32 / 3.);
            let notch = [0.66, 0.92]
                .map(|f| axle.place([f * wide * angle.cos(), f * wide * angle.sin(), long + 0.3]));
            space.line(&notch, 0.6, 1.4, Ink::Primary);
        }
        self.thread(
            space,
            [at[0] + wound, at[1], CREEL + 0.5 * long],
            own,
            status,
        );
        self.p([at[0], at[1], CREEL + long + 0.6])
    }

    /// The thread from a bobbin at `from` down to the back beam.
    fn thread(&self, space: &mut Space, from: V3, own: f32, status: AgentStatus) {
        let to = [
            clamp(0.5 + 0.42 * from[0] / 73.) * 2. * CLOTH - CLOTH,
            -6.,
            BACK,
        ];
        let q = TAU * (self.t + own);
        if status == AgentStatus::Blocked {
            // Broken: a short end hangs from the bobbin and sways.
            let end = |f: f32| self.p([from[0] + 4. * f * f * q.sin(), from[1] + 24. * f, from[2]]);
            space.curve((6, 6), end, 0.6, 1.2, Ink::Primary);
            return;
        }
        let slack = if status == AgentStatus::Working {
            1.4 * (8. * q).sin()
        } else {
            13. + 2. * q.sin()
        };
        let at = |f: f32| {
            let hang = 4. * f * (1. - f);
            let p = add(scale(from, 1. - f), scale(to, f));
            self.p(add(p, [0., 0., slack * hang]))
        };
        space.curve((8, 8), at, 0.5, 0.9, Ink::Primary);
    }
}

#[cfg(test)]
mod tests;
