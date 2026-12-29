//! Grist: a great measuring glass hung on an axle, that runs out and is turned.
//!
//! Grain funnels down through the neck and heaps up below. When the last of it
//! has run the glass is thrown over: it swings end over end toward the viewer,
//! the grain slides through its length, and it settles, rocking, to run again.
//! No grain is made or lost, so the glass that ends the loop is the one that
//! began it.
//!
//! Every counted agent is a measuring cup on the posts beside the glass, its mark
//! on its face. A working cup rides up and down on its arm and a blocked one hangs
//! still. A busier fleet pours a thicker stream.

use super::{
    depth::{badge, fitted, glow, mix},
    support::{Bay, bays, crowded},
};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, cross, dot, scale},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// How far out the posts stand, and the widest the glass is.
const POST: f32 = 82.;
const BULB: f32 = 50.;
const NECK: f32 = 3.2;
/// The shares of the loop the grain takes to run, and the glass to turn.
const RUN: f32 = 0.84;
const THROW: (f32, f32) = (0.865, 0.985);
/// How much of a bulb the grain fills, and how steeply it lies.
const FILL: f32 = 0.6;
const SLOPE: f32 = 0.42;
/// The slices a bulb is measured in.
const SLICES: usize = 40;
const GRAINS: i32 = 80;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let bays = bays(bench, 340., 2);
    let crowded = crowded(bench, bays.len(), 12);
    for bay in bays {
        let size = fitted(bench, &bay, (216., 286.));
        let room = if bench.down() >= bench.across() {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        // The loop opens with the glass already running.
        let t = fract(g.t + 0.06 + 0.45 * bay.i as f32);
        let mill = Mill {
            crowded,
            ..Mill::at(t, bench.load() as f32, room as f32)
        };
        mill.draw(g, bench.inset((bay.x, bay.y), size), bay);
    }
}

/// The widest the glass is inside, `u` of the way from its neck to its end.
fn bore(u: f32) -> f32 {
    let shoulder = 1. - 0.42 * ramp(0.72, 1.08, u);
    NECK + (BULB - NECK) * ramp(0.02, 0.62, u).powf(1.15) * shoulder
}

/// How much one bulb holds between its neck and `u`, as a share of the whole.
fn held(u: f32) -> f32 {
    let area = |n: usize| bore(n as f32 / SLICES as f32).powi(2);
    let full: f32 = (0..SLICES).map(|n| 0.5 * (area(n) + area(n + 1))).sum();
    let at = clamp(u) * SLICES as f32;
    let whole = at as usize;
    let mut sum: f32 = (0..whole).map(|n| 0.5 * (area(n) + area(n + 1))).sum();
    if whole < SLICES {
        let part = at - whole as f32;
        sum += part * mix(area(whole), area(whole + 1), 0.5 * part);
    }
    sum / full
}

/// How far from the neck a bulb is full to when it holds `share` of itself.
fn level(share: f32) -> f32 {
    let (mut low, mut high) = (0., 1.);
    for _ in 0..14 {
        let middle = 0.5 * (low + high);
        if held(middle) < share {
            low = middle;
        } else {
            high = middle;
        }
    }
    0.5 * (low + high)
}

/// The mill at one instant.
struct Mill {
    t: f32,
    load: f32,
    /// Half the glass's length.
    half: f32,
    /// Whether the cups are too many to draw in full.
    crowded: bool,
    view: Pose,
    /// How far the glass has been thrown over, and the pose that gives it: its
    /// own Z runs up the glass.
    thrown: f32,
    glass: Pose,
}

impl Mill {
    fn at(t: f32, load: f32, room: f32) -> Self {
        let q = TAU * t;
        let half = clamp((room - 286.) / 190.) * 62. + 102.;
        let view = Pose::FRONT
            .moved([0., -4., -14.])
            .turned([1., 0., 0.], -0.2 + 0.07 * (q + 1.).sin())
            .turned([0., 1., 0.], 0.4 * (q + 0.4).sin());
        let thrown = ramp(THROW.0, THROW.1, t);
        // It rocks on its axle as it comes to rest.
        let rest = clamp(t / 0.16);
        let rock = 0.09 * (3. * TAU * rest).sin() * (1. - rest).powi(2);
        Self {
            t,
            load,
            half,
            crowded: false,
            view,
            thrown,
            glass: view.turned([1., 0., 0.], 0.5 * PI + PI * thrown + rock),
        }
    }

    fn p(&self, at: V3) -> V3 {
        self.view.place(at)
    }

    /// How much of the grain has run through the neck.
    fn run(&self) -> f32 {
        clamp(self.t / RUN)
    }

    /// A point of the glass, `u` from its neck toward the end on `side`.
    fn within(&self, side: f32, u: f32, r: f32, angle: f32) -> V3 {
        let (sin, cos) = angle.sin_cos();
        self.glass.place([r * cos, r * sin, side * u * self.half])
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: Bay) {
        let mut space = Space::behind(Vec::new());
        self.stand(&mut space);
        self.cage(&mut space);
        self.grain(&mut space);
        self.stream(&mut space);
        self.shell(&mut space);
        let n = bay.marks.len();
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        let cups: Vec<(V3, f32, AgentStatus)> = (0..n)
            .map(|j| {
                let status = bay.marks.get(j);
                let (at, r) = self.cup(&mut space, j, n, status);
                glow(&mut space, at, r, status, beat);
                (at, r, status)
            })
            .collect();
        show(g, bench, space);
        for (at, r, status) in cups {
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

    /// The posts, the plinth under them, the axle through them, and the wheel
    /// that throws the glass.
    fn stand(&self, space: &mut Space) {
        let foot = self.half + 20.;
        let iron = Self::finish(Ink::Primary, 0.18, 0.46);
        for x in [-POST, POST] {
            let half = 0.5 * (foot + self.half + 6.);
            let at = self.view.moved([x, foot - half, 0.]);
            space.block(&at, [4., half, 5.], iron);
            for z in [-1., 1.] {
                let stay = [
                    self.p([x, 0.24 * self.half, 5. * z]),
                    self.p([x, foot, 44. * z]),
                ];
                space.line(&stay, 0.5, 2.4, Ink::Primary);
            }
            let ends = [self.p([x - 8., 0., 0.]), self.p([x + 8., 0., 0.])];
            space.lathe(
                &Pose::along(ends[0], ends[1]),
                &[(5., -0.1), (11., 0.), (11., 16.), (5., 16.1)],
                12,
                iron,
            );
        }
        space.block(
            &self.view.moved([0., foot + 3., 0.]),
            [POST + 10., 3., 48.],
            iron,
        );
        let axle = Pose::along(self.p([-POST, 0., 0.]), self.p([POST, 0., 0.]));
        space.lathe(&axle, &[(2.6, 0.), (2.6, 2. * POST)], 6, iron);
        self.wheel(space);
        space.part(Part::Plate, |space| {
            for n in 0..3 {
                let r = POST + 6. + 17. * n as f32;
                let round = |f: f32| {
                    let (sin, cos) = (TAU * f).sin_cos();
                    self.p([r * cos, foot + 6., 0.8 * r * sin])
                };
                space.curve((40, 10), round, 0.5, 1., Ink::Muted);
            }
            for n in 0..16 {
                let (sin, cos) = (TAU * n as f32 / 16.).sin_cos();
                let ray =
                    [POST + 8., POST + 38.].map(|r| self.p([r * cos, foot + 6., 0.8 * r * sin]));
                space.line(&ray, 0.4, 1., Ink::Muted);
            }
        });
    }

    /// The geared wheel on the axle's right end, which turns with the glass, and
    /// the pinion that drives it.
    fn wheel(&self, space: &mut Space) {
        let brass = Self::finish(Ink::Muted, 0.2, 0.56);
        let axle = Pose::along(self.p([POST - 16., 0., 0.]), self.p([POST - 11., 0., 0.]));
        let turned = axle.turned([0., 0., 1.], PI * self.thrown);
        space.lathe(
            &turned,
            &[(17., 0.), (21., 0.1), (21., 4.9), (17., 5.)],
            16,
            brass,
        );
        for n in 0..16 {
            let (sin, cos) = (TAU * n as f32 / 16.).sin_cos();
            let tooth = [21., 25.].map(|r| turned.place([r * cos, r * sin, 2.5]));
            space.line(&tooth, 0.6, 2.8, Ink::Muted);
        }
        for n in 0..4 {
            let (sin, cos) = (0.5 * PI * n as f32).sin_cos();
            let spoke = [4., 17.].map(|r| turned.place([r * cos, r * sin, -0.4]));
            space.line(&spoke, 0.55, 2., Ink::Muted);
        }
        let drive = Pose::along(self.p([POST - 17., 32., 0.]), self.p([POST - 10., 32., 0.]))
            .turned([0., 0., 1.], -3. * PI * self.thrown);
        space.lathe(
            &drive,
            &[(3., -0.1), (6.5, 0.), (6.5, 7.), (3., 7.1)],
            8,
            brass,
        );
        for n in 0..6 {
            let (sin, cos) = (TAU * n as f32 / 6.).sin_cos();
            let tooth = [6.5, 10.].map(|r| drive.place([r * cos, r * sin, 3.5]));
            space.line(&tooth, 0.6, 2.4, Ink::Muted);
        }
    }

    /// The cage the glass is held in: a turned cap at each end, three rods, and a
    /// collar at the neck that rides on the axle.
    fn cage(&self, space: &mut Space) {
        let wood = Self::finish(Ink::Primary, 0.2, 0.56);
        for side in [-1., 1.] {
            let cap = if side > 0. {
                self.glass
            } else {
                self.glass.turned([1., 0., 0.], PI)
            }
            .moved([0., 0., self.half]);
            space.lathe(
                &cap,
                &[
                    (46., 0.),
                    (54., 1.),
                    (54., 6.),
                    (44., 9.),
                    (18., 11.),
                    (0.2, 11.5),
                ],
                18,
                wood,
            );
        }
        // Placed evenly about the axle, so the cage is the same thrown over.
        for angle in [PI / 3., PI, 5. * PI / 3.] {
            let rod = |f: f32| self.within(1., f, 48., angle);
            space.curve((8, 2), |f| rod(2. * f - 1.), 0.6, 2.6, Ink::Primary);
            for f in [-0.5, 0.5] {
                space.dot(rod(f), 5., 0.6, Ink::Primary);
            }
        }
        let collar = self.glass.moved([0., 0., -5.]);
        space.lathe(
            &collar,
            &[(5., 0.), (9., 1.), (9., 9.), (5., 10.)],
            10,
            wood,
        );
        space.part(Part::Hud, |space| {
            for side in [-1., 1.] {
                for n in 1..=9 {
                    let u = n as f32 / 10.;
                    let long = if n % 3 == 0 { 0.3 } else { 0.16 };
                    let mark = |f: f32| {
                        self.within(side, u, bore(u) + 1., -0.5 * PI + long * (2. * f - 1.))
                    };
                    space.curve((3, 3), mark, 0.6, 1.1, Ink::Muted);
                }
            }
        });
    }

    /// The glass: a clear shell, brightest at its two outlines, with a long
    /// highlight down each bulb.
    fn shell(&self, space: &mut Space) {
        let axis = self.glass.facing();
        let across = cross(axis, [0., 0., 1.]);
        // Seen end on, a glass has no outline.
        let side_on = dot(across, across).sqrt();
        let out = scale(across, 1. / side_on.max(0.05));
        for side in [-1., 1.] {
            for hand in [-1., 1.] {
                let outline = |f: f32| {
                    let middle = self.within(side, f, 0., 0.);
                    add(middle, scale(out, hand * (bore(f) + 1.2)))
                };
                space.curve((24, 8), outline, 0.85 * side_on, 1.7, Ink::Muted);
            }
            let gleam = |f: f32| {
                let u = mix(0.42, 0.86, f);
                let middle = self.within(side, u, 0., 0.);
                add(
                    middle,
                    add(scale(out, -0.68 * bore(u)), [0., 0., 0.66 * bore(u)]),
                )
            };
            space.curve((8, 4), gleam, 0.6 * side_on, 2.6, Ink::Muted);
            for u in [0.3, 0.62, 0.98] {
                let ring = self.glass.moved([0., 0., side * u * self.half]);
                space.arc(&ring, (bore(u) + 1., 0.), (0., TAU), 0.3, 0.9, Ink::Muted);
            }
        }
    }

    /// The grain in a bulb: between `near` and `far` of the way from the neck,
    /// with the middle of its open surface `dip` nearer the neck than its rim.
    fn body(&self, space: &mut Space, side: f32, (near, far): (f32, f32), open: Surface) {
        if far - near < 0.004 {
            return;
        }
        let mut profile: Vec<(f32, f32)> = (0..=6)
            .map(|n| {
                let u = mix(near, far, n as f32 / 6.);
                (0.95 * bore(u), u * self.half)
            })
            .collect();
        match open {
            Surface::Funnel(dip) => {
                let rim = 0.95 * bore(far);
                profile.push((0.5 * rim, far * self.half - 0.5 * dip * rim));
                profile.push((0.2, (far * self.half - dip * rim).max(near * self.half)));
            }
            Surface::Heap(rise) => {
                let rim = 0.95 * bore(near);
                profile.insert(0, (0.5 * rim, near * self.half - 0.5 * rise * rim));
                profile.insert(0, (0.2, near * self.half - rise * rim));
            }
        }
        let pose = if side > 0. {
            self.glass
        } else {
            self.glass.turned([1., 0., 0.], PI)
        };
        let grain = Self::finish(Ink::Primary, 0.22, 0.);
        space.lathe(&pose, &profile, 12, grain);
        // The rim of the open surface, and flecks lying on the grain.
        let rim = match open {
            Surface::Funnel(_) => far,
            Surface::Heap(_) => near,
        };
        let ring = pose.moved([0., 0., rim * self.half]);
        space.arc(
            &ring,
            (0.95 * bore(rim), 0.),
            (0., TAU),
            0.7,
            1.5,
            Ink::Primary,
        );
        for n in 0..32 {
            let u = mix(near, far, hash(n, 3));
            let at = self.within(side, u, 0.96 * bore(u), TAU * hash(n, 4));
            space.dot(at, 1.7, 0.7, Ink::Primary);
        }
    }

    /// Where the grain lies in each bulb: the upper drains from its top and the
    /// lower fills from its end. Thrown over, the lower bulb is the upper one, and
    /// its grain slides down to the neck.
    fn grain(&self, space: &mut Space) {
        let run = self.run();
        if self.thrown < 0.5 && run < 0.998 {
            let top = level(FILL * (1. - run));
            let dip = SLOPE * 1.5 * ramp(0., 0.12, run);
            self.body(space, 1., (0., top), Surface::Funnel(dip));
        }
        let (near, far) = self.lower();
        let slid = ramp(0.45, 0.9, self.thrown);
        let open = if slid < 0.5 {
            Surface::Heap(self.heap() * (1. - 2. * slid))
        } else {
            Surface::Funnel(0.)
        };
        self.body(space, -1., (near, far), open);
    }

    /// How steeply the heap stands.
    fn heap(&self) -> f32 {
        SLOPE * ramp(0., 0.05, self.run()) * (1. - ramp(0., 0.3, self.thrown))
    }

    /// The stretch of the lower bulb the grain fills. It holds what has run, and
    /// keeps holding it as it slides.
    fn lower(&self) -> (f32, f32) {
        let share = FILL * self.run();
        let slid = ramp(0.45, 0.9, self.thrown);
        let far = mix(1., level(FILL), slid);
        (level((held(far) - share).max(0.)), far)
    }

    /// The stream through the neck, grain bouncing off the heap, and the dust
    /// thrown through the glass as it goes over.
    fn stream(&self, space: &mut Space) {
        let run = self.run();
        let (near, _) = self.lower();
        let rim = 0.95 * bore(near);
        let land = near * self.half - self.heap() * rim;
        let on = ramp(0., 0.02, run) * (1. - ramp(0.975, 1., run));
        if on > 0.01 {
            let wide = mix(2.2, 5., self.load) * on;
            let fall = |f: f32| self.glass.place([0., 0., -f * land]);
            space.curve((10, 2), fall, 0.6, wide, Ink::Primary);
            space.lamp(
                self.glass.place([0., 0., -land]),
                22.,
                0.5 * on,
                Ink::Primary,
            );
            for n in 0..26 {
                // Whole falls in a loop, each speeding up as it goes.
                let f = fract(22. * self.t + n as f32 / 26.).powi(2);
                let (sin, cos) = (TAU * hash(n, 11)).sin_cos();
                let r = wide * (0.4 + 0.7 * f);
                space.dot(
                    self.glass.place([r * cos, r * sin, -f * land]),
                    2.,
                    0.95 * on,
                    Ink::Primary,
                );
            }
            for n in 0..17 {
                let f = fract(17. * self.t + hash(n, 12));
                let (sin, cos) = (TAU * hash(n, 13)).sin_cos();
                let out = rim * mix(0.3, 0.85, hash(n, 14)) * f;
                let up = 15. * mix(0.4, 1., hash(n, 15)) * 4. * f * (1. - f);
                let at = [out * cos, out * sin, -land - SLOPE * out + up];
                space.dot(self.glass.place(at), 1.9, 0.8 * on * (1. - f), Ink::Primary);
            }
        }
        let loose = (PI * clamp((self.thrown - 0.05) / 0.93)).sin();
        if loose > 0.02 {
            for n in 0..GRAINS {
                let u = mix(1.05, 0.12, clamp(self.thrown * 1.25 - 0.35 * hash(n, 21)))
                    - 0.1 * hash(n, 22);
                let r = 0.9 * bore(u) * hash(n, 23).sqrt();
                let at = self.within(-1., u, r, TAU * hash(n, 24) + 3. * self.thrown);
                space.dot(at, 1.6 + hash(n, 25), 0.9 * loose, Ink::Primary);
            }
        }
    }

    /// Where cup `j` of `n` hangs: down the left post and then the right, in one
    /// file or, for a crowd, in two.
    fn hook(&self, j: usize, n: usize) -> (V3, f32) {
        let left = n.div_ceil(2);
        let (side, k, held) = if j < left {
            (-1., j, left)
        } else {
            (1., j - left, n - left)
        };
        let files = if held > 8 { 2 } else { 1 };
        let rows = left.div_ceil(files).max(1);
        let pitch = (2. * self.half / rows as f32).min(46.);
        let filled = held.div_ceil(files) as f32;
        let y = ((k / files) as f32 - (filled - 1.) / 2.) * pitch;
        let out = if files == 1 {
            6.
        } else {
            -11. + 17. * (k % files) as f32
        };
        let size = (0.32 * pitch).min(if files == 1 { 10.5 } else { 7.6 });
        ([side * (POST + out), y, 13.], size)
    }

    /// One cup on its arm, heaped with what it has measured, and where its mark
    /// goes.
    fn cup(&self, space: &mut Space, j: usize, n: usize, status: AgentStatus) -> (V3, f32) {
        let ([x, y, z], size) = self.hook(j, n);
        let own = TAU * hash(j as i32, 41);
        let q = TAU * self.t;
        let (ride, heap) = match status {
            AgentStatus::Working => (
                0.3 * size * (3. * q + own).sin(),
                0.55 + 0.25 * (3. * q + own).cos(),
            ),
            AgentStatus::Done => (0., 0.9),
            AgentStatus::Idle => (0.08 * size * (q + own).sin(), 0.),
            _ => (0., 0.2),
        };
        let y = y + ride;
        let arm = [
            self.p([x.signum() * POST, y - ride, 5.]),
            self.p([x, y, z - size]),
        ];
        space.line(&arm, 0.55, 1.6, Ink::Primary);
        let up = Pose::along(self.p([x, y + size, z]), self.p([x, y - size, z]));
        let tin = Self::finish(Ink::Primary, 0.22, 0.56);
        let full = [
            (0.7 * size, 0.),
            (size, 0.4),
            (1.02 * size, 1.7 * size),
            (1.16 * size, 1.8 * size),
        ];
        // A crowd's cups are seen small, so they keep only their sides.
        let (profile, sides) = if self.crowded {
            (&full[1..3], 5)
        } else {
            (&full[..], 10)
        };
        space.lathe(&up, profile, sides, tin);
        if heap > 0.05 && !self.crowded {
            let brim = 1.7 * size;
            let pile = [
                (size, brim),
                (0.5 * size, brim + 0.5 * heap * size),
                (0.1, brim + 0.7 * heap * size),
            ];
            space.lathe(&up, &pile, 8, Self::finish(Ink::Primary, 0.22, 0.3));
        }
        (
            self.p([x, y + 0.12 * size, z + 1.1 * size]),
            (0.48 * size).max(2.7),
        )
    }
}

/// The open surface of the grain, by how steeply it falls to or rises from its
/// middle.
enum Surface {
    Funnel(f32),
    Heap(f32),
}

#[cfg(test)]
mod tests;
