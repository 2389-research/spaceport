//! Flashover: arcs climb between two insulator towers until they tear off the top.
//!
//! The towers lean apart. An arc strikes across the narrow gap at their feet, and
//! its own heat carries it up. It stretches as the gap widens, throws branches,
//! and breaks between the crowns as the next one strikes below. The harder the
//! fleet works, the thicker the arc. While anyone is blocked the towers stand
//! closer. On the reveal both crowns flash over to the ring round them and sparks
//! rain to the floor.
//!
//! Each counted agent is a terminal on the outside of a tower, in order from the
//! top, blocked first. A long gap opens more pairs, each with its own share.

use super::support::{Bay, bays, relay, story};
use crate::ambient::{
    bench::{
        Bench, show,
        solid::{badge, fitted, glow, mix},
    },
    draw::{G, Ink, Part},
    momentum::Whirl,
    space::{Finish, Pose, Space, V3, add, round, scale, sub},
    stage::{TAU, fract, hash, ramp},
};
use spaceport_client::protocol::AgentStatus;

/// The length of gap one pair of towers asks for down it and across it, and the
/// most a gap holds.
const PITCH: (f64, f64) = (350., 236.);
const PAIRS: (usize, usize) = (2, 4);
/// The room one pair is composed in.
const ROOM: (f64, f64) = (228., 236.);
/// How many arcs climb in a loop, and how many are on the towers at once.
const STRIKES: f32 = 6.;
const ALOFT: usize = 2;
/// How far apart the towers stand at the foot and at the crown, from the middle.
const FOOT: f32 = 25.;
const CROWN: f32 = 53.;
/// The joints an arc is drawn with.
const JOINTS: usize = 22;
/// The ring round the crowns.
const CAGE: f32 = 82.;
const SPARKS: usize = 26;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let vertical = bench.down() >= bench.across();
    let (pitch, most) = if vertical {
        (PITCH.0, PAIRS.0)
    } else if bench.narrow() {
        (PITCH.1, PAIRS.0)
    } else {
        (PITCH.1, PAIRS.1)
    };
    let near = if bench.count(AgentStatus::Blocked) > 0 {
        0.8
    } else {
        1.
    };
    for bay in bays(bench, pitch, most) {
        let size = fitted(bench, bay.step, ROOM);
        let high = if vertical {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        let lit = relay(story, bay.i, bay.n) as f32;
        let load = bench.load() as f32;
        let pair = Pair::at(
            g.t,
            (load, lit, near),
            (bay.i, high as f32),
            g.whirl.clone(),
        );
        pair.draw(g, bench.inset((bay.x, bay.y), size), &bay);
    }
}

/// One pair of towers at one instant.
struct Pair {
    t: f32,
    load: f32,
    /// How far the reveal has opened.
    lit: f32,
    /// How far apart the towers stand, as a share of their full gap.
    near: f32,
    i: usize,
    /// The towers' height.
    tall: f32,
    /// The floor, its Z axis straight up.
    pose: Pose,
    /// The same floor without its turning, which sparks fly over.
    still: Pose,
    whirl: Whirl,
}

impl Pair {
    fn at(
        t: f32,
        (load, lit, near): (f32, f32, f32),
        (i, high): (usize, f32),
        whirl: Whirl,
    ) -> Self {
        // Thrown outward, the crowns lean apart and the arcs have further to go.
        let near = near * (1. + 0.24 * whirl.flare);
        let load = load + (1. - load) * whirl.vigor();
        let q = TAU * t + 2.3 * i as f32;
        let tall = (0.86 * high - 84.).clamp(112., 290.);
        let still = Pose::FRONT
            .standing_at([0., 0.5 * tall + 14., 0.])
            .turned([0., 0., 1.], whirl.roll)
            .turned(
                [1., 0., 0.],
                0.25 * TAU - 0.24 - 0.05 * q.cos() + whirl.pitch,
            );
        Self {
            t,
            load,
            lit,
            near,
            i,
            tall,
            pose: still.turned([0., 0., 1.], 0.5 * q.sin() - whirl.spin),
            still,
            whirl,
        }
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: &Bay) {
        let mut space = Space::behind(Vec::new());
        self.floor(&mut space);
        for side in [-1., 1.] {
            self.tower(&mut space, side);
        }
        self.cage(&mut space);
        for n in 0..ALOFT {
            self.arc(&mut space, n);
        }
        self.flash(&mut space);
        self.sparks(&mut space);
        space.motes(&self.still, self.tall + 6., &self.whirl.motes);
        let n = bay.c.len();
        let r = if n > 20 { 3.3 } else { 4.2 };
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        for j in 0..n {
            let at = self.terminal(j, n);
            space.line(&[self.clamp_at(j, n), at], 0.5, 1.3, Ink::Primary);
            glow(&mut space, at, r, bay.c.get(j), beat);
        }
        show(g, bench, space);
        for j in 0..n {
            badge(g, bench, self.terminal(j, n), r, bay.c.get(j));
        }
    }

    /// How far from the middle a tower's axis stands at a share `u` of its height.
    fn aside(&self, u: f32) -> f32 {
        self.near * mix(FOOT, CROWN, u.powf(1.35))
    }

    /// The point of the tower on `side`, `u` of the way up it, `out` from its axis
    /// away from the other tower.
    fn spine(&self, side: f32, u: f32, out: f32) -> V3 {
        self.bent([side * (self.aside(u) + out), 0., u * self.tall])
    }

    /// The stage's point for the floor's own point `p`: the higher it is, the more
    /// it lags behind the turning and swings past when that stops.
    fn bent(&self, p: V3) -> V3 {
        let up = (p[2] / self.tall).max(0.);
        self.pose.place(self.whirl.trail_z(p, up.powf(1.4)))
    }

    /// One tower: a stack of ribbed sheds on a core, from its foot to a ringed
    /// crown.
    fn tower(&self, space: &mut Space, side: f32) {
        let porcelain = Finish {
            ink: Ink::Primary,
            face: 0.2,
            edge: 0.42,
            width: 1.,
        };
        let core: Vec<V3> = (0..=4)
            .map(|n| self.spine(side, n as f32 / 4., 0.))
            .collect();
        space.pipe(
            &core,
            |_| 4.6,
            5,
            Finish {
                edge: 0.3,
                ..porcelain
            },
        );
        let sheds = (self.tall / 13.5) as usize;
        let live = self.heights();
        for n in 0..sheds {
            let u = (n as f32 + 0.7) / (sheds as f32 + 0.4);
            // The sheds an arc is passing take its light.
            let lit = live.iter().fold(0., |lit: f32, (at, a)| {
                lit.max(a * (1. - ((u - at) / 0.13).abs()).max(0.))
            });
            let wide = mix(15., 11., u);
            let up = self.spine(side, u + 0.02, 0.);
            let pose = Pose::along(self.spine(side, u, 0.), up);
            let light = 0.08 * self.load + 0.2 * lit;
            shed(space, &pose, wide, light);
        }
        let top = Pose::along(self.spine(side, 1., 0.), self.spine(side, 1.03, 0.));
        let brass = Finish {
            ink: Ink::Muted,
            face: 0.24,
            edge: 0.56,
            width: 1.2,
        };
        let crown = [
            (8., 0.),
            (17., 3.),
            (20., 8.),
            (17., 13.),
            (8., 16.),
            (0., 17.),
        ];
        space.lathe(&top, &crown, 14, brass);
        let foot = self.pose.moved([side * self.aside(0.), 0., -3.]);
        space.lathe(&foot, &[(20., -5.), (20., 2.), (9., 6.)], 12, brass);
    }

    /// The floor the towers stand on, and the light of the arcs over it.
    fn floor(&self, space: &mut Space) {
        for (r, a, width) in [(96., 0.5, 1.4), (91., 0.24, 0.8), (62., 0.22, 0.8)] {
            space.arc(&self.pose, (r, -8.), (0., TAU), a, width, Ink::Primary);
        }
        for n in 0..24 {
            let p = TAU * n as f32 / 24.;
            let long = if n % 3 == 0 { 9. } else { 4. };
            let tick = [91., 91. - long].map(|r| self.pose.place(round(r, p, -8.)));
            space.line(&tick, 0.3, 0.9, Ink::Primary);
        }
        let live = self.heights();
        let low = live.iter().map(|(u, a)| a * (1. - u)).fold(0., f32::max);
        for n in 0..12 {
            let p = |n: usize| TAU * n as f32 / 12.;
            let cell = [
                self.pose.place(round(12., p(n), -8.)),
                self.pose.place(round(62., p(n), -8.)),
                self.pose.place(round(62., p(n + 1), -8.)),
                self.pose.place(round(12., p(n + 1), -8.)),
            ];
            space.sheet(&cell, 0.06 + 0.12 * low.max(self.lit), Ink::Muted);
        }
    }

    /// Where the arcs are now, as a share of the way up, and how brightly each
    /// burns.
    fn heights(&self) -> [(f32, f32); ALOFT] {
        core::array::from_fn(|n| {
            let life = fract(0.5 * STRIKES * self.t + n as f32 / ALOFT as f32);
            // It lingers at the foot, then runs away up the towers.
            let u = mix(0.04, 1.02, life.powf(1.5));
            let a = ramp(0., 0.03, life) * (1. - ramp(0.93, 1., life));
            (u, a)
        })
    }

    /// One arc between the towers: a bright core that bows upward, strands wound
    /// about it, and branches that reach for the air.
    fn arc(&self, space: &mut Space, n: usize) {
        let (u, a) = self.heights()[n];
        if a <= 0.01 {
            return;
        }
        let strands = 2 + (2. * self.load).round() as usize;
        for strand in 0..strands {
            let points: Vec<V3> = (0..=JOINTS)
                .map(|k| self.along(k as f32 / JOINTS as f32, u, (n, strand)))
                .collect();
            let main = strand == 0;
            let bright = a * if main { 0.62 } else { 0.36 };
            for from in (0..JOINTS).step_by(2) {
                let run = &points[from..=from + 2];
                if main {
                    let wide = 8. + 5. * self.load;
                    space.line(run, 0.17 * a, wide, Ink::Muted);
                }
                let width = if main { 2.2 + 1.2 * self.load } else { 1. };
                space.line(run, bright, width, Ink::Muted);
            }
            if main {
                for branch in 0..5 {
                    self.branch(space, points[3 + 4 * branch], a, (n, branch));
                }
                for end in [points[0], points[JOINTS]] {
                    space.lamp(end, 8. + 4. * self.load, 0.6 * a, Ink::Muted);
                }
            }
        }
    }

    /// The point `f` of the way across arc `n`'s strand `strand`, struck `u` of
    /// the way up. Its own ends are always on the metal.
    fn along(&self, f: f32, u: f32, (n, strand): (usize, usize)) -> V3 {
        let x = 2. * f - 1.;
        let reach = self.aside(u.min(1.)) - 9.;
        // Rounding can carry the far end a hair under nothing, which has no root.
        let hold = (0.5 * TAU * f).sin().max(0.);
        let q = TAU * self.t;
        let k = (3 * n + strand + 5 * self.i) as f32;
        // Whole turns only, quick enough to crackle and never enough to strobe.
        let jag = |a: f32, b: f32| {
            (a * f + 17. * q + 2.1 * k).sin() * 0.5
                + (b * f - 29. * q + 1.3 * k).sin() * 0.32
                + (2.3 * b * f + 41. * q - k).sin() * 0.2
        };
        let bow = (12. + 16. * u) * hold;
        let loose = (3. + 7. * u + 3. * strand as f32) * hold.sqrt();
        self.bent([
            x * reach,
            loose * jag(9., 23.),
            u * self.tall + bow + loose * jag(13., 19.),
        ])
    }

    /// A branch off an arc at `from`.
    fn branch(&self, space: &mut Space, from: V3, a: f32, (n, k): (usize, usize)) {
        let seed = |s: i32| hash((7 * n + k) as i32, s + 13);
        let q = TAU * self.t;
        let live = 0.5 + 0.5 * ((11 + 3 * k) as f32 * q + TAU * seed(1)).sin();
        let long = (9. + 17. * seed(2)) * live * mix(0.7, 1.3, self.load);
        let lean = round(1., TAU * seed(3) + 0.6 * (5. * q).sin(), 0.7);
        let mut at = from;
        let mut points = vec![from];
        for step in 1..=3 {
            let kink = round(0.5, TAU * seed(step + 4) + 13. * q, 0.);
            at = add(at, scale(self.pose.aim(add(lean, kink)), long / 3.));
            points.push(at);
        }
        space.line(&points, 0.5 * a * live, 1., Ink::Primary);
    }

    /// The ring hung round the crowns, and its stays.
    fn cage(&self, space: &mut Space) {
        let level = self.tall + 9.;
        let ring = self.pose.turned([0., 0., 1.], -self.whirl.sweep);
        for (lift, a) in [(0., 0.55), (5., 0.34)] {
            space.arc(&ring, (CAGE, level + lift), (0., TAU), a, 1.4, Ink::Primary);
        }
        for n in 0..12 {
            let p = TAU * n as f32 / 12.;
            let stay = [0., 5.].map(|z| self.bent(round(CAGE, p, level + z)));
            space.line(&stay, 0.5, 1.2, Ink::Primary);
        }
        for n in 0..4 {
            let p = TAU * (n as f32 + 0.5) / 4.;
            let leg = |z: f32| self.bent(round(CAGE - 1., p, z));
            space.line(&[leg(-8.), leg(0.5 * level)], 0.26, 1., Ink::Primary);
            space.line(&[leg(0.5 * level), leg(level)], 0.26, 1., Ink::Primary);
        }
    }

    /// The flashover: bolts from both crowns out to the ring.
    fn flash(&self, space: &mut Space) {
        if self.lit <= 0.01 {
            return;
        }
        let q = TAU * self.t;
        for n in 0..8 {
            let side = if n % 2 == 0 { -1. } else { 1. };
            let from = add(self.spine(side, 1., 0.), self.pose.aim([0., 0., 9.]));
            let seed = |s: i32| hash(n, s + 31);
            // Each bolt walks a little way round the ring as it burns.
            let base = if side > 0. { 0. } else { 0.5 * TAU };
            let p = base + (n / 2) as f32 * 0.62 - 0.93 + 0.2 * (3. * q + TAU * seed(1)).sin();
            let to = self.bent(round(CAGE, p, self.tall + 11.));
            let live = self.lit * (0.55 + 0.45 * ((13 + n) as f32 * q + TAU * seed(2)).sin());
            const STEPS: usize = 9;
            let points: Vec<V3> = (0..=STEPS)
                .map(|k| {
                    let f = k as f32 / STEPS as f32;
                    let hold = (0.5 * TAU * f).sin();
                    let straight = add(from, scale(sub(to, from), f));
                    let jag = |s: f32| (s * f * 9. + (19. + s) * q + TAU * seed(3)).sin();
                    let off = [4. * jag(2.), 4. * jag(3.), 7. * jag(1.) + 12.];
                    add(straight, self.pose.aim(scale(off, hold)))
                })
                .collect();
            space.line(&points, 0.16 * live, 7., Ink::Muted);
            space.line(&points, 0.62 * live, 1.8, Ink::Muted);
            space.lamp(to, 11., 0.6 * live, Ink::Muted);
        }
    }

    /// Sparks: a few off each arc's end, and a rain of them on the reveal.
    fn sparks(&self, space: &mut Space) {
        for n in 0..SPARKS as i32 {
            let seed = |s: i32| hash(n + 40 * self.i as i32, s + 47);
            let life = fract(seed(1) + self.t * (6 + n % 3) as f32);
            let few = n % 4 == 0;
            let a = (if few { 0.4 } else { 0. } + 0.5 * self.lit).min(0.6) * (1. - life);
            if a <= 0.01 {
                continue;
            }
            let side = if n % 2 == 0 { -1. } else { 1. };
            let up = if few { 0.4 + 0.5 * seed(2) } else { 1. };
            let from = [side * self.aside(up), 0., up * self.tall];
            let fly = round(30. * life * seed(3), TAU * seed(4), 14. * life);
            let fall = 0.9 * up * self.tall * life * life;
            let at = add(from, add(fly, [0., 0., -fall]));
            let trail = add(at, [0., 0., 3. + 9. * life]);
            let run = [at, trail].map(|p| self.pose.place(p));
            space.line(&run, a, 1.3, Ink::Muted);
        }
        space.part(Part::Atmosphere, |space| {
            for n in 0..22 {
                let seed = |s: i32| hash(n + 40 * self.i as i32, s + 61);
                let up = fract(seed(1) + self.t);
                let at = round(
                    96. * seed(2).sqrt(),
                    TAU * (seed(3) + 0.1 * up),
                    up * self.tall,
                );
                let a = 0.42 * (0.5 * TAU * up).sin();
                space.dot(self.pose.place(at), 1.3 + 1.4 * seed(4), a, Ink::Primary);
            }
        });
    }

    /// The side of the pair terminal `j` is on, and how far up it.
    fn mount(j: usize, n: usize) -> (f32, f32) {
        let side = if j.is_multiple_of(2) { -1. } else { 1. };
        let rows = n.div_ceil(2).max(1) as f32;
        let step = (0.84 / rows).min(0.115);
        (side, 0.93 - step * ((j / 2) as f32 + 0.4))
    }

    /// Where the bracket of terminal `j` leaves its tower.
    fn clamp_at(&self, j: usize, n: usize) -> V3 {
        let (side, u) = Self::mount(j, n);
        self.spine(side, u, 11.)
    }

    /// Where terminal `j` of `n` stands, out from its tower.
    fn terminal(&self, j: usize, n: usize) -> V3 {
        let (side, u) = Self::mount(j, n);
        let hum = 0.8 * (TAU * (3. * self.t + 0.17 * j as f32)).sin();
        // A crowd stands in two files, so no terminal covers the next one down.
        let file = if n > 24 && (j / 2) % 2 == 1 { 9. } else { 0. };
        self.spine(side, u, 25. + file + hum)
    }
}

/// One shed of a tower, `wide` at its skirt: the skirt, the throat it narrows to
/// under it and the collar over it. It is drawn as whole plates, not cut into
/// faces, so a tower can wear many.
fn shed(space: &mut Space, pose: &Pose, wide: f32, light: f32) {
    const SIDES: usize = 14;
    let plate = |r: f32, z: f32| -> [V3; SIDES + 1] {
        core::array::from_fn(|n| pose.place(round(r, TAU * n as f32 / SIDES as f32, z)))
    };
    let skirt = plate(wide, 0.);
    space.sheet(&plate(0.62 * wide, -3.6), 0.13 + 0.4 * light, Ink::Primary);
    space.sheet(&skirt, 0.17 + 0.5 * light, Ink::Primary);
    space.sheet(&plate(0.55 * wide, 3.4), 0.15 + 0.5 * light, Ink::Primary);
    // The far half of the rim is fainter, which is what turns the plate over.
    let half = SIDES / 2;
    for run in [&skirt[..=half], &skirt[half..]] {
        let near = run[half / 2][2] >= pose.place([0., 0., 0.])[2];
        let a = if near { 0.5 } else { 0.32 };
        space.line(run, a + 0.5 * light, 1.1, Ink::Primary);
    }
}

#[cfg(test)]
mod tests;
