//! Tempest: a ringed gas giant under a squall, watched by the fleet from orbit.
//!
//! The storm is a tower. It comes round the giant's limb, slows as it faces the
//! viewer, stands up out of the cloud and throws lightning, then sinks behind the
//! far side. The cloud belts slide past one another beneath it, a pair of moons
//! passes in front of the giant and behind it, and the rings cross its face.
//! The harder the fleet works, the taller the tower stands and the more it
//! throws.
//!
//! Each counted agent is a satellite on one long orbit, which runs along the
//! gap's own long axis and never passes behind the giant, so no watch is lost.

use super::depth::{badge, glow, mix};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, round, scale, unit},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
};
use core::f32::consts::PI;

/// The cloud belts from pole to pole, and the faces cut round each.
const BELTS: usize = 13;
const FACES: usize = 30;
/// The storm's height above the giant's equator, in radians.
const STORM: f32 = 0.34;
/// The arms wound into the storm, and the hoops its tower is built of.
const ARMS: usize = 5;
const HOOPS: usize = 7;
/// The rings' edges as shares of the giant's radius, a gap between the two.
const RINGS: [(f32, f32); 2] = [(1.3, 1.5), (1.57, 1.82)];
const RING_CUTS: usize = 36;
const STARS: usize = 54;
/// When the storm faces the viewer, as a share of the loop.
const FACING: f32 = 0.5;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let scene = Tempest::at(
        g.t,
        bench.load() as f32,
        (bench.across() as f32, bench.down() as f32),
    );
    let marks = bench.marks();
    let n = marks.len();
    let mut space = Space::behind(vec![Cover::Ball {
        at: [0.; 3],
        r: scene.r,
    }]);
    scene.stars(&mut space);
    scene.track(&mut space);
    scene.rings(&mut space);
    scene.clouds(&mut space);
    scene.storm(&mut space);
    scene.lightning(&mut space);
    scene.moons(&mut space);
    let r = if n > 24 { 3.2 } else { 4.2 };
    let beat = 0.5 + 0.5 * (4. * TAU * scene.t).sin();
    for j in 0..n {
        scene.satellite(&mut space, j, n);
        glow(&mut space, scene.watch(j, n), r, marks.get(j), beat);
    }
    show(g, bench, space);
    for j in 0..n {
        badge(g, bench, scene.watch(j, n), r, marks.get(j));
    }
}

/// The giant and its weather at one instant.
struct Tempest {
    t: f32,
    load: f32,
    half: (f32, f32),
    /// The giant's radius.
    r: f32,
    /// The giant, its spin axis along Z. The rings lie square to it.
    globe: Pose,
    /// The longitude that faces the viewer.
    front: f32,
}

impl Tempest {
    fn at(t: f32, load: f32, half: (f32, f32)) -> Self {
        let q = TAU * t;
        // The axis leans across a tall gap and stands up in a wide one, so the
        // rings always reach along the room there is.
        let lean = if half.1 > half.0 { 0.62 } else { 1.2 } + 0.05 * q.sin();
        let nod = 0.4 + 0.07 * (q + 1.).cos();
        let axis = [nod.cos() * lean.cos(), -nod.cos() * lean.sin(), nod.sin()];
        let globe = Pose::along([0.; 3], axis);
        Self {
            t,
            load,
            half,
            r: 0.6 * half.0.min(half.1),
            front: globe.aim([0., 1., 0.])[2].atan2(globe.aim([1., 0., 0.])[2]),
            globe,
        }
    }

    /// The stage's direction out of the giant at a latitude and longitude.
    fn out(&self, lat: f32, lon: f32) -> V3 {
        self.globe.aim(add(
            scale(round(1., lon, 0.), lat.cos()),
            [0., 0., lat.sin()],
        ))
    }

    /// The longitude of the storm: a whole turn a loop, slowest in front.
    fn eye(&self) -> f32 {
        let q = TAU * (self.t - FACING);
        self.front + q - 0.72 * q.sin()
    }

    /// How squarely the storm faces the viewer, from 0 at the limb.
    fn facing(&self) -> f32 {
        clamp(self.out(STORM, self.eye())[2])
    }

    /// How far the storm has stood up out of the cloud.
    fn risen(&self) -> f32 {
        ramp(0.12, 0.85, self.facing()) * mix(0.55, 1., self.load)
    }

    /// The storm's own axes on the cloud top, its Z straight out of the giant.
    fn site(&self) -> Pose {
        let out = self.out(STORM, self.eye());
        Pose::along(scale(out, self.r), scale(out, 2. * self.r))
    }

    /// The belts: lit cloud, alternately pale and deep, and the wavy seams where
    /// one slides past the next.
    fn clouds(&self, space: &mut Space) {
        let lat = |b: usize| PI * (b as f32 / BELTS as f32 - 0.5);
        for belt in 0..BELTS {
            let deep = belt % 2 == 1;
            let (ink, face) = if deep {
                (Ink::Muted, 0.2)
            } else {
                (Ink::Primary, 0.22)
            };
            for n in 0..FACES {
                let lon = |n: usize| TAU * n as f32 / FACES as f32;
                let corners = [(belt, n), (belt, n + 1), (belt + 1, n + 1), (belt + 1, n)]
                    .map(|(b, n)| scale(self.out(lat(b), lon(n)), self.r));
                let middle = self.out(
                    0.5 * (lat(belt) + lat(belt + 1)),
                    lon(n) + PI / FACES as f32,
                );
                space.face(&corners, middle, face, ink);
            }
        }
        for seam in 1..BELTS {
            self.seam(space, lat(seam), seam);
        }
        // The lit limb, and the thin air over it.
        for (over, a, width) in [(0., 0.55, 1.5), (3., 0.22, 1.)] {
            let limb = self.limb(over);
            space.arc(&Pose::FRONT, (limb, 0.), (0., TAU), a, width, Ink::Primary);
        }
    }

    /// The radius of the circle the giant's outline is seen as, `over` the cloud.
    fn limb(&self, over: f32) -> f32 {
        // The camera sees past the middle of a ball so near, to a wider ring.
        let r = self.r + over;
        r / (1. - (r / 340.).powi(2)).sqrt()
    }

    /// One seam between belts: a wave that runs with its own belt and is drawn
    /// aside round the storm.
    fn seam(&self, space: &mut Space, lat: f32, n: usize) {
        const STEPS: usize = 54;
        // Neighbouring belts blow opposite ways.
        let wind = if n.is_multiple_of(2) { 1. } else { -1. } * (1 + n % 3) as f32;
        let waves = (3 + n % 4) as f32;
        let at = |s: usize| {
            let lon = TAU * s as f32 / STEPS as f32;
            let wave = 0.028 * (waves * lon - wind * TAU * self.t).sin();
            let off = 2. * (0.5 * (lon - self.eye())).sin();
            let near = pulse(off / 0.5) * pulse((lat - STORM) / 0.4);
            let aside = 0.24 * near * (lat - STORM).signum();
            self.out(lat + wave + aside, lon)
        };
        let strong = n.is_multiple_of(3);
        let (a, width) = if strong { (0.6, 1.5) } else { (0.4, 1.) };
        let ink = if n % 4 == 1 { Ink::Muted } else { Ink::Primary };
        for s in (0..STEPS).step_by(3) {
            let run: [V3; 4] = core::array::from_fn(|k| at(s + k));
            let points = run.map(|p| scale(p, self.r));
            if space.sees(points[1], run[1]) {
                space.line(&points, a, width, ink);
            }
        }
    }

    /// The storm: arms wound over the cloud top, and the tower that stands out
    /// of the giant where they meet.
    fn storm(&self, space: &mut Space) {
        let site = self.site();
        if !space.sees(site.place([0.; 3]), site.facing()) {
            return;
        }
        let show = ramp(0.02, 0.3, self.facing());
        let risen = self.risen();
        let spin = 4. * TAU * self.t;
        let wide = 0.4 * self.r;
        space.inside(|space| {
            for arm in 0..ARMS {
                let start = TAU * arm as f32 / ARMS as f32 - spin;
                let at = |f: f32| {
                    let r = wide * (1. - 0.72 * f);
                    // The cloud top falls away from the storm as the giant curves.
                    let fall = self.r - (self.r * self.r - r * r).sqrt();
                    site.place(round(r, start - 3.4 * f, 1. - fall))
                };
                space.curve((18, 3), at, 0.6 * show, 1.6, Ink::Muted);
            }
            let tall = 0.52 * self.r * risen;
            for hoop in 0..HOOPS {
                let f = hoop as f32 / (HOOPS - 1) as f32;
                let r = wide * (0.26 + 0.34 * f * f);
                // The tower bends as it climbs, the top late behind the foot.
                let bend = 5. * f * f;
                let turn = spin - 1.6 * f;
                let level = site.moved(round(bend, turn, tall * f));
                let a = (0.36 + 0.24 * f) * show;
                space.arc(&level, (r, 0.), (turn, 0.8 * TAU), a, 1.4, Ink::Muted);
            }
            for wall in 0..9 {
                let p = TAU * wall as f32 / 9. - spin;
                let at = |f: f32| {
                    let r = wide * (0.26 + 0.34 * f * f);
                    let bend = round(5. * f * f, spin - 1.6 * f, tall * f);
                    site.place(add(bend, round(r, p + 1.5 * f, 0.)))
                };
                space.curve((8, 4), at, 0.42 * show, 1., Ink::Primary);
            }
            let top = site.place([0., 0., tall]);
            space.lamp(top, 11. + 8. * risen, 0.55 * show, Ink::Muted);
        });
    }

    /// How brightly bolt `n` burns now. Each strikes twice, close together, while
    /// the storm faces the viewer.
    fn bolt(&self, n: usize) -> f32 {
        let when = FACING - 0.09 + 0.047 * n as f32;
        let since = self.t - when;
        let strike =
            |at: f32| ramp(at, at + 0.004, since) * (1. - ramp(at + 0.004, at + 0.03, since));
        strike(0.).max(0.7 * strike(0.02))
    }

    /// Bolts that leap from the tower to the cloud about it.
    fn lightning(&self, space: &mut Space) {
        let bolts = 2 + (3. * self.load).round() as usize;
        let site = self.site();
        let tall = 0.52 * self.r * self.risen();
        for n in 0..bolts {
            let lit = self.bolt(n);
            if lit <= 0. {
                continue;
            }
            let seed = |k: i32| hash(n as i32 + 40, k);
            let turn = TAU * (0.1 + 0.37 * n as f32);
            let reach = self.r * (0.5 + 0.3 * seed(1));
            const JOINTS: usize = 7;
            let points: Vec<V3> = (0..=JOINTS)
                .map(|k| {
                    let f = k as f32 / JOINTS as f32;
                    let r = reach * f;
                    let fall = self.r - (self.r * self.r - r * r).max(0.).sqrt();
                    let jag = if k == 0 {
                        0.
                    } else {
                        9. * (seed(k as i32 + 2) - 0.5)
                    };
                    let arch = 0.5 * tall * (PI * f).sin();
                    let z = tall * (1. - f) + arch + 2. - fall;
                    site.place(add(round(r, turn, z), round(jag, turn + PI / 2., 0.)))
                })
                .collect();
            space.inside(|space| {
                space.line(&points, 0.16 * lit, 7., Ink::Primary);
                space.line(&points, 0.6 * lit, 1.7, Ink::Muted);
                space.lamp(points[JOINTS], 15., 0.5 * lit, Ink::Primary);
            });
        }
    }

    /// The rings: two bands of ice, lit from either side, and grains in them.
    fn rings(&self, space: &mut Space) {
        let at = |r: f32, p: f32| self.globe.place(round(r * self.r, p, 0.));
        for (band, (inner, outer)) in RINGS.into_iter().enumerate() {
            let ink = if band == 0 { Ink::Muted } else { Ink::Primary };
            for cut in 0..RING_CUTS {
                let p = |n: usize| TAU * n as f32 / RING_CUTS as f32;
                let piece = [
                    at(inner, p(cut)),
                    at(outer, p(cut)),
                    at(outer, p(cut + 1)),
                    at(inner, p(cut + 1)),
                ];
                space.sheet(&piece, 0.22, ink);
            }
            for (share, a, width) in [(0., 0.55, 1.2), (0.45, 0.25, 0.8), (1., 0.6, 1.4)] {
                let r = self.r * mix(inner, outer, share);
                space.arc(&self.globe, (r, 0.), (0., TAU), a, width, ink);
            }
        }
        for n in 0..34 {
            let seed = |k: i32| hash(n, k + 60);
            // The inner grains lap the outer ones.
            let r = mix(RINGS[0].0, RINGS[1].1, seed(1));
            let turns = if r < 1.54 { 2. } else { 1. };
            let p = TAU * (seed(2) + turns * self.t);
            space.line(&[at(r, p - 0.09), at(r, p)], 0.6, 1.5, Ink::Muted);
        }
    }

    /// The moons: one near the giant and quick, one farther along the gap.
    fn moons(&self, space: &mut Space) {
        let long = self.half.0.max(self.half.1);
        for (n, (reach, size, turns)) in [(0.5, 0.13, 2.), (0.78, 0.2, 1.)].into_iter().enumerate()
        {
            // A shallow gap has no room for the far one to clear the rings.
            if reach * long < 1.9 * self.r && n > 0 {
                continue;
            }
            let p = TAU * (turns * self.t + 0.15 + 0.4 * n as f32);
            let reach = (reach * long).max(1.9 * self.r).min(long - 24.);
            let at = self.along(reach * p.cos(), 0.24 * self.r * p.sin(), 88. * p.sin());
            let r = size * self.r;
            let moon = Pose::FRONT.moved(at).turned(unit([0.3, 1., 0.1]), p);
            let rock = Finish {
                ink: Ink::Muted,
                face: 0.22,
                edge: 0.3,
                width: 0.8,
            };
            space.ball(&moon, r, 12, rock);
            space.arc(
                &Pose::FRONT.moved(at),
                (r, 0.),
                (0., TAU),
                0.5,
                1.1,
                Ink::Muted,
            );
        }
    }

    /// A stage point `s` along the gap's long axis, `w` across it and `z` deep.
    fn along(&self, s: f32, w: f32, z: f32) -> V3 {
        if self.half.1 > self.half.0 {
            [w, s, z]
        } else {
            [s, w, z]
        }
    }

    /// The point of the fleet's orbit at `angle`: clear of the giant on both
    /// sides, nearer on one and farther on the other.
    fn orbit(&self, angle: f32) -> V3 {
        let (wide, long) = (self.half.0.min(self.half.1), self.half.0.max(self.half.1));
        let z = 52. * angle.sin();
        // The near side is drawn larger, so it is brought in to match.
        let side = 0.86 * wide * (340. - z) / 340.;
        self.along((long - 17.) * angle.cos(), side * angle.sin(), z)
    }

    /// Where agent `j` of `n` stands watch: a place of its own on the orbit,
    /// swung to and fro over the loop.
    fn watch(&self, j: usize, n: usize) -> V3 {
        let place = (j as f32 + 0.5) / n.max(1) as f32;
        let swing = 0.3 * (TAU * self.t).sin() + 0.05 * (3. * TAU * self.t).sin() * self.load;
        self.orbit(TAU * place + swing)
    }

    /// The craft under a mark: a pair of panels either side of it, square to its
    /// own path.
    fn satellite(&self, space: &mut Space, j: usize, n: usize) {
        let at = self.watch(j, n);
        let size = if n > 24 { 0.62 } else { 1. };
        let roll = 0.5 * (TAU * (self.t + 0.13 * j as f32)).sin();
        let craft = Pose::FRONT
            .moved(at)
            .turned([1., 0., 0.], -0.5)
            .turned([0., 1., 0.], roll);
        let wing = Finish {
            ink: Ink::Primary,
            face: 0.22,
            edge: 0.5,
            width: 0.9,
        };
        for side in [-1., 1.] {
            let panel = craft.moved([side * 9.6 * size, 0., -3.]);
            space.block(&panel, [3. * size, 4.4 * size, 0.6], wing);
        }
    }

    /// The orbit itself.
    fn track(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            space.curve((96, 3), |f| self.orbit(TAU * f), 0.4, 1., Ink::Primary);
        });
    }

    /// Stars far behind, each breathing on its own beat.
    fn stars(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..STARS as i32 {
                let seed = |k: i32| hash(n, k + 80);
                let at = [
                    1.5 * self.half.0 * (2. * seed(1) - 1.),
                    1.5 * self.half.1 * (2. * seed(2) - 1.),
                    -170.,
                ];
                let twinkle = 0.5 + 0.5 * (TAU * (fract(seed(3)) + 2. * self.t)).sin();
                let a = 0.55 + 0.9 * seed(4) * twinkle;
                space.dot(at, 1.6 + 2. * seed(5), a, Ink::Primary);
            }
        });
    }
}

#[cfg(test)]
mod tests;
