//! Facsimile: a machine copies a long, unfamiliar face. Two heads climb beside
//! a turntable, and where they stand they throw a fan of light across it; a
//! slab of the likeness slides in along the light and drops onto the stack. The
//! crown closes, the eyes open, and the copy looks about, finds the viewer and
//! blinks. Then it comes apart from the top, slab by slab.
//!
//! The face is one surface, [`skin`], cut level at each slab's height. The
//! slabs, the ghost of the ones to come and the eyes all read it, so a slab
//! that has landed is exactly where its ghost was. The camera and the light are
//! [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, cross, sub, unit},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The slabs, the chin's end first, and the sides each one is cut to.
const SLABS: usize = 27;
const SIDES: usize = 34;
/// The head's middle, half its height, and where the neck meets the table.
const RISE: f32 = -12.;
const TALL: f32 = 116.;
const TABLE: f32 = 124.;
/// The part of a slab's own share of the height that it fills.
const FILLS: f32 = 0.84;
/// When the first slab sets out, when the last does, and how long one takes.
const BUILDS: (f32, f32) = (0.02, 0.4);
const FLIGHT: f32 = 0.075;
/// When the first slab leaves again, and the last.
const PARTS: (f32, f32) = (0.8, 0.915);
/// When the eyes open and when they shut.
const WAKES: (f32, f32) = (0.49, 0.54);
const SLEEPS: (f32, f32) = (0.755, 0.785);
/// The blink in between, and half its length.
const BLINKS: f32 = 0.675;
const BLINK: f32 = 0.012;
/// How far out the two heads stand.
const GANTRY: f32 = 92.;
const EYE_STEPS: usize = 14;
const DUST: usize = 34;

pub(super) fn plot(g: &mut G) {
    let copy = Copy::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(copy.covers());
    copy.table(&mut space);
    copy.slabs(&mut space);
    copy.eyes(&mut space);
    copy.gantry(&mut space);
    copy.fans(&mut space);
    copy.dust(&mut space);
    copy.strain(&mut space);
    space.draw(g);
}

/// The machine and its copy at one instant.
struct Copy {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The floor of the machine, which holds still.
    base: Pose,
    /// The likeness, turning on the table.
    face: Pose,
}

impl Copy {
    /// `t` of the way through the loop. The review control at `m` turns the
    /// face aside.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let base = Pose::FRONT
            .moved([0., -10., -30.])
            .turned([0., 1., 0.], 0.1 * (TAU * t).sin())
            .turned([1., 0., 0.], -0.17 - 0.05 * (TAU * t + 1.).cos());
        Self {
            t,
            load,
            base,
            face: base.turned([0., 1., 0.], turn(t) + 0.48 * m),
        }
    }

    /// The built part of the head hides what is behind it.
    fn covers(&self) -> Vec<Cover> {
        let mut covers = Vec::new();
        for (y, r, slab) in [(-62., 44., 20), (-16., 48., 14), (44., 32., 8)] {
            if landed(self.t, slab) > 0.9 {
                let at = self.base.place([0., y, 0.]);
                covers.push(Cover::Ball { at, r });
            }
        }
        covers
    }

    /// Slab `k` in flight: how far it still is from its place, and the pose it
    /// is carried in. Odd slabs come from the left head and even from the right.
    fn carried(&self, k: usize) -> (f32, Pose) {
        let home = landed(self.t, k);
        let away = 1. - home;
        let side = if k.is_multiple_of(2) { 1. } else { -1. };
        // It comes in a little high and drops the last of the way.
        let lift = -13. * (PI * clamp(home)).sin();
        // Under load the slabs will not sit true on one another.
        let slip = 5. * self.load * (9. * TAU * self.t + 1.1 * k as f32).sin();
        let slide = self.base.aim([side * 104. * away + slip, lift, 46. * away]);
        let pose = self.face.turned([0., 1., 0.], side * 1.5 * away);
        (home, pose.shifted(slide))
    }

    /// The likeness: the slabs that have landed, and the ghost of the rest.
    fn slabs(&self, space: &mut Space) {
        for k in 0..SLABS {
            let (home, pose) = self.carried(k);
            let y = level(k);
            if home < 0.98 {
                let ghost = 0.24 * (1. - home);
                space.part(Part::Atmosphere, |space| {
                    let rim = |f: f32| self.face.place(skin(TAU * (f - 0.5), y));
                    space.curve((24, 3), rim, ghost, 0.8, Ink::Primary);
                });
            }
            if home > 0.02 {
                self.slab(space, k, (home, &pose));
            }
        }
    }

    /// One slab: its wall all the way round, and its two flats where there is
    /// room to see them.
    fn slab(&self, space: &mut Space, k: usize, (home, pose): (f32, &Pose)) {
        let y = level(k);
        let half = 0.5 * FILLS * 2. * TALL / SLABS as f32;
        let shown = ramp(0., 0.5, home);
        // A slab is hot from the light until a moment after it lands.
        let since = (self.t - sets_out(k)) / FLIGHT;
        let hot = ramp(0.2, 0.8, since) * ramp(2.4, 1., since);
        let woken = pulse((self.t - WAKES.0 - 0.0035 * k as f32 + 0.05) / 0.012);
        let ink = if hot > 0.5 || woken > 0.5 {
            Ink::Muted
        } else {
            Ink::Primary
        };
        let lit = hot.max(woken);
        let edge = |n: usize, dy: f32| {
            // The cuts crowd toward the front, where the features are.
            let s = TAU * n as f32 / SIDES as f32 - PI;
            let [x, y, z] = skin(s - 0.42 * s.sin(), y);
            [x, y + dy, z]
        };
        let place = |p: V3| pose.place(p);
        for n in 0..SIDES {
            let wall = [
                place(edge(n, -half)),
                place(edge(n + 1, -half)),
                place(edge(n + 1, half)),
                place(edge(n, half)),
            ];
            let out = unit(cross(sub(wall[1], wall[0]), sub(wall[3], wall[0])));
            if !space.sees(wall[0], out) {
                continue;
            }
            space.face(&wall, out, (0.3 + 0.1 * lit) * shown, ink);
            space.line(&wall[..2], (0.4 + 0.2 * lit) * shown, 1. + 0.5 * lit, ink);
        }
        let above = if k + 1 == SLABS {
            0.
        } else {
            landed(self.t, k + 1)
        };
        let open = 1. - 0.8 * above.min(home);
        for (dy, up) in [(-half, -1.), (half, 1.)] {
            let flat: Vec<V3> = (0..SIDES).map(|n| place(edge(n, dy))).collect();
            space.face(&flat, pose.aim([0., up, 0.]), 0.2 * open * shown, ink);
        }
    }

    /// The eyes: long lenses set in the sockets, each with a bright ring that
    /// goes where the copy looks.
    fn eyes(&self, space: &mut Space) {
        let open = open(self.t);
        let shown = landed(self.t, 16);
        if shown < 0.98 || self.t > PARTS.0 + 0.02 {
            return;
        }
        // The brows and the mouth are scored in, or the slabs would lose them.
        let score = |space: &mut Space, at: &dyn Fn(f32) -> (f32, f32), a: f32| {
            let line = |f: f32| {
                let (u, y) = at(f);
                let [x, y, z] = skin(u, y);
                self.face.place([x, y, z + 1.5])
            };
            space.curve((12, 4), line, a, 1.9, Ink::Primary);
        };
        let mouth = |f: f32| {
            let across = 2. * f - 1.;
            (0.42 * across, 63. - 4. * across * across)
        };
        score(space, &mouth, 0.6);
        let look = 0.13 * ((self.t - WAKES.1) * 26.).sin() * ramp(0.62, 0.58, self.t);
        for side in [-1., 1.] {
            let lid = |f: f32, edge: f32| {
                let y = -13. - 17. * (f - 0.5) + edge * 11.5 * open * (PI * f).sin();
                let [x, y, z] = skin(side * (0.17 + 0.62 * f), y);
                self.face.place([x, y, z + 2.])
            };
            let mut lens: Vec<V3> = (0..=EYE_STEPS)
                .map(|n| lid(n as f32 / EYE_STEPS as f32, -1.))
                .collect();
            lens.extend((1..EYE_STEPS).map(|n| lid(1. - n as f32 / EYE_STEPS as f32, 1.)));
            lens.push(lens[0]);
            let lift = 5. * (1. - open);
            let brow = |f: f32| (side * (0.1 + 0.8 * f), -28. - 20. * f + lift);
            score(space, &brow, 0.6);
            space.sheet(&lens, 0.5 * open, Ink::Muted);
            space.line(&lens, 0.6, 1.7, Ink::Muted);
            if open < 0.3 {
                continue;
            }
            let at = lid(0.5 + side * look, 0.);
            let ring = Pose::along(at, add(at, self.face.facing()));
            for (r, a, width) in [(6.2, 0.6, 1.8), (3., 0.5, 1.)] {
                space.arc(&ring, (r * open, 1.5), (0., TAU), a, width, Ink::Muted);
            }
            space.lamp(ring.place([0., 0., 2.]), 11., 0.6 * open, Ink::Muted);
        }
    }

    /// The turntable: a stepped disc with a scale round it, and the stub the
    /// neck stands on.
    fn table(&self, space: &mut Space) {
        let up = self.face.turned([1., 0., 0.], PI / 2.);
        let stand = up.moved([0., 0., -TABLE]);
        let finish = Finish {
            ink: Ink::Primary,
            face: 0.2,
            edge: 0.4,
            width: 1.,
        };
        let profile = [
            (62., -14.),
            (62., -6.),
            (50., -4.),
            (50., 0.),
            (25., 1.),
            (23., 14.),
        ];
        space.lathe(&stand, &profile, 20, finish);
        space.part(Part::Plate, |space| {
            for n in 0..40 {
                let p = TAU * n as f32 / 40.;
                let long = n % 5 == 0;
                let ends = [if long { 65. } else { 67. }, 72.].map(|r: f32| {
                    let (sin, cos) = p.sin_cos();
                    stand.place([r * cos, r * sin, -8.])
                });
                let ink = if long { Ink::Muted } else { Ink::Primary };
                space.line(&ends, if long { 0.55 } else { 0.3 }, 1., ink);
            }
        });
    }

    /// Where the light falls: it climbs with the slabs as they are laid, and
    /// runs back down as they leave.
    fn reach(&self) -> f32 {
        let laid = ramp_straight(BUILDS.0, BUILDS.1 + FLIGHT, self.t);
        let gone = ramp(PARTS.0 - 0.02, PARTS.1 + FLIGHT, self.t);
        let (low, high) = (level(0), level(SLABS - 1));
        low + (high - low) * (laid - gone)
    }

    /// The two posts, the scale on each, and the head that climbs it.
    fn gantry(&self, space: &mut Space) {
        let reach = self.reach();
        for side in [-1., 1.] {
            space.part(Part::Plate, |space| {
                const CUTS: usize = 9;
                let at = |n: usize, off: f32| {
                    let y = -132. + 262. * n as f32 / CUTS as f32;
                    self.base.place([side * GANTRY + off, y, 0.])
                };
                for n in 0..CUTS {
                    for off in [-3., 3.] {
                        space.line(&[at(n, off), at(n + 1, off)], 0.36, 1., Ink::Primary);
                    }
                    let brace = [at(n, -3.), at(n + 1, 3.)];
                    space.line(&brace, 0.22, 0.8, Ink::Primary);
                }
            });
            let head = self
                .base
                .moved([side * GANTRY, reach, 0.])
                .turned([0., 1., 0.], -0.5 * side);
            let finish = Finish {
                ink: Ink::Muted,
                face: 0.26,
                edge: 0.55,
                width: 1.2,
            };
            space.block(&head, [7., 8., 8.], finish);
            let nose = head.moved([-9. * side, 0., 0.]);
            space.block(&nose, [2.5, 2.5, 3.], finish);
        }
    }

    /// The fans of light: from each head to the edge of the slab it is laying,
    /// with the spot that traces the edge.
    fn fans(&self, space: &mut Space) {
        let at_work = ramp(0., 0.03, self.t) * ramp(WAKES.0 + 0.01, BUILDS.1 + FLIGHT, self.t);
        let taking = ramp(PARTS.0 - 0.02, PARTS.0, self.t) * ramp(1., 0.97, self.t);
        let a = at_work.max(taking);
        if a <= 0. {
            return;
        }
        let reach = self.reach();
        for side in [-1., 1.] {
            let from = self.base.place([side * (GANTRY - 12.), reach, 0.]);
            const RAYS: usize = 9;
            let turn = turn(self.t);
            let hit = |n: usize| {
                let p = side * PI * (n as f32 + 0.2) / RAYS as f32 - turn;
                self.face.place(skin(p, reach))
            };
            for n in 0..RAYS {
                let fan = [from, hit(n), hit(n + 1)];
                space.sheet(&fan, 0.16 * a, Ink::Muted);
                space.line(&fan[..2], 0.2 * a, 0.7, Ink::Muted);
            }
            let sweep = 0.5 + 0.5 * (12. * TAU * self.t).sin();
            let spot = self.face.place(skin(side * PI * sweep - turn, reach));
            space.line(&[from, spot], 0.6 * a, 1.5, Ink::Muted);
            space.lamp(spot, 9., 0.6 * a, Ink::Muted);
        }
    }

    /// Dust the light picks out as it falls through the machine.
    fn dust(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..DUST {
                let seed = |k: i32| hash(n as i32, k);
                let y = 270. * ((seed(1) + self.t * (1. + (n % 2) as f32)).fract() - 0.5);
                let p = TAU * (seed(2) + self.t);
                let r = 66. + 34. * seed(3);
                let at = self.base.place([r * p.cos(), y, r * p.sin()]);
                let near = pulse((y - self.reach()) / 20.);
                let edge = ramp(135., 110., y.abs());
                let a = (0.24 + 0.36 * near) * edge;
                space.dot(at, 1.2 + seed(4) + near, a, Ink::Primary);
            }
        });
    }

    /// Driven hard, the machine reads the face over and over: lines of light race
    /// up it, sparks fly off the cut, and the heads strike it.
    fn strain(&self, space: &mut Space) {
        const LINES: usize = 5;
        for n in 0..LINES {
            let f = fract(3. * self.t + n as f32 / LINES as f32);
            let y = level(0) + (level(SLABS - 1) - level(0)) * f;
            let a = 0.6 * self.load * (PI * f).sin();
            let rim = |f: f32| {
                let [x, y, z] = skin(TAU * (f - 0.5), y);
                self.face.place([1.03 * x, y, 1.03 * z])
            };
            space.curve((32, 4), rim, 0.3 * a, 6., Ink::Muted);
            space.curve((32, 4), rim, a, 1.8, Ink::Muted);
        }
        strain::flung(space, self.t, self.load, 30, |spark, gone| {
            let p = TAU * spark.seed(1);
            let y = RISE + TALL * (1.5 * spark.seed(2) - 0.75);
            let r = 58. + 40. * gone;
            let fall = 50. * gone * gone - 26. * gone;
            self.base.place([r * p.cos(), y + fall, r * p.sin()])
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let side = if strike.arc.is_multiple_of(2) {
                1.
            } else {
                -1.
            };
            let y = RISE + TALL * (1.3 * strike.seed(1) - 0.65);
            let u = side * (0.3 + strike.seed(2)) - turn(self.t);
            let from = self.base.place([side * (GANTRY - 9.), self.reach(), 0.]);
            (from, self.face.place(skin(u, y)))
        });
    }
}

impl Pose {
    /// This pose carried `by` in the stage's own directions.
    fn shifted(self, by: V3) -> Self {
        // A pose moves along its own axes, so the way there is read on them.
        let own = |axis: V3| {
            let aim = self.aim(axis);
            aim[0] * by[0] + aim[1] * by[1] + aim[2] * by[2]
        };
        self.moved([own([1., 0., 0.]), own([0., 1., 0.]), own([0., 0., 1.])])
    }
}

/// The height slab `k` is cut at.
fn level(k: usize) -> f32 {
    RISE + TALL * (1. - 2. * (k as f32 + 0.5) / SLABS as f32)
}

/// When slab `k` sets out for its place, and when it leaves it again.
fn sets_out(k: usize) -> f32 {
    BUILDS.0 + (BUILDS.1 - BUILDS.0) * k as f32 / (SLABS - 1) as f32
}

fn leaves(k: usize) -> f32 {
    PARTS.1 - (PARTS.1 - PARTS.0) * k as f32 / (SLABS - 1) as f32
}

/// How far home slab `k` is: 0 out of sight, 1 in its place.
fn landed(t: f32, k: usize) -> f32 {
    let came = clamp((t - sets_out(k)) / FLIGHT);
    let went = clamp((t - leaves(k)) / FLIGHT);
    // It arrives fast and stops short, and leaves from rest.
    (1. - (1. - came).powi(3)) * (1. - went * went * (3. - 2. * went))
}

/// How far the likeness has turned from facing the viewer: round to show its
/// profile as it is built, and square on once it wakes.
fn turn(t: f32) -> f32 {
    let settled = ramp(0.45, 0.62, t) * (1. - ramp(0.78, 1., t));
    0.95 * (1. - settled) * (TAU * (t + 0.02)).cos() + 0.16 * settled * (2. * TAU * t).sin()
}

/// How wide the eyes are open.
fn open(t: f32) -> f32 {
    let awake = ramp(WAKES.0, WAKES.1, t) * (1. - ramp(SLEEPS.0, SLEEPS.1, t));
    awake * (1. - 0.94 * pulse((t - BLINKS) / BLINK))
}

/// A straight run from 0 at `a` to 1 at `b`.
fn ramp_straight(a: f32, b: f32, x: f32) -> f32 {
    clamp((x - a) / (b - a))
}

/// The likeness's own surface at height `y`, `u` radians round from the middle
/// of the face: a high skull, a brow over two deep sockets, a long narrow nose,
/// a thin mouth and a small chin.
fn skin(u: f32, y: f32) -> V3 {
    let v = (y - RISE) / TALL;
    let half = 64. * (1. - v * v).max(0.).powf(0.46) * (1. - 0.36 * v);
    let x = half * u.sin();
    let front = u.cos().max(0.);
    let wide = x.abs();
    let socket = pulse((wide - 25.) / 15.) * pulse((y + 12. + 0.36 * (wide - 25.)) / 13.);
    let nose = pulse(x / 7.5) * (20. * pulse((y - 26.) / 16.) + 10. * pulse((y + 2.) / 20.));
    let brow = 8. * pulse((y + 34. + 0.3 * wide) / 9.) * pulse(wide / 40.);
    let mouth = pulse(x / 17.) * (5. * pulse((y - 57.) / 5.) - 5. * pulse((y - 65.) / 3.5));
    let chin = 8. * pulse(x / 15.) * pulse((y - 84.) / 12.);
    let cheek = 5. * pulse((wide - 34.) / 11.) * pulse((y - 22.) / 14.);
    // The skull runs back further than the jaw does.
    let deep = if u.cos() < 0. {
        0.98 - 0.3 * ramp(-0.1, 0.8, v)
    } else {
        0.84
    };
    let features = nose + brow + mouth + chin + cheek - 19. * socket;
    [x, y, deep * half * u.cos() + 6. + features * front.sqrt()]
}

#[cfg(test)]
mod tests;
