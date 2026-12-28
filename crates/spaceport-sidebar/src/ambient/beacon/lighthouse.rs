//! The beacon's figure: a lighthouse on a rock in a night sea, seen from a boat
//! standing off it.
//!
//! Its light is the only thing in the blocked ink: the lamp, the two beams it
//! throws and what they strike on the water. The tower, the rock and the sea are
//! in the theme's two inks, so the red is always the alarm and never the scenery.
//! The figure is drawn only while an agent is blocked.

use crate::ambient::{
    draw::{G, Ink},
    space::{Cover, Finish, Pose, Space, V3, add, near},
    stage::{TAU, hash, ramp},
};

/// How far the camera looks down on the water, in radians.
const PITCH: f32 = 0.24;
/// Where the sea's surface crosses the tower, down from the stage's middle.
const WATER: f32 = 58.;
/// The tower's height over the rock's top, and the rock's over the water.
const TOWER: f32 = 88.;
const ROCK: f32 = 15.;
/// How far a beam reaches from the lamp.
const BEAM: f32 = 150.;
/// Where the beams stand at the loop's start: a little off the viewer, so the
/// frame a hold keeps shows them both.
const OPENING: f32 = 0.95;
/// The times the lamp turns in a loop. It throws two beams, so one passes the
/// viewer twice a turn.
const TURNS: f32 = 2.;
/// How deep the sea is drawn, in rows from the horizon to the viewer.
const ROWS: usize = 18;

/// The sea and all that stands in it, at one instant.
struct Scene {
    /// The water's own frame: X along the horizon, Y down, Z to the viewer.
    sea: Pose,
    q: f32,
    /// Half the panel's width and half the gap's height, in the stage's units.
    half: (f32, f32),
    /// How much of its light the lamp shows.
    lit: f32,
    /// The least radius the bulb is drawn at, in the stage's units.
    least: f32,
}

/// Draws the lighthouse in a stage `half` its size either way, `lit` of the way
/// to the lamp's full light, with a bulb no smaller than `least`.
pub(super) fn plot(g: &mut G, q: f32, half: (f32, f32), lit: f32, least: f32) {
    let sea = Pose::FRONT
        .moved([0., WATER, 0.])
        .turned([1., 0., 0.], -PITCH);
    let scene = Scene {
        sea,
        q,
        half,
        lit,
        least,
    };
    let mut space = Space::behind(vec![Cover::Ball {
        at: scene.at(0., ROCK + 0.45 * TOWER, 0.),
        r: 9.,
    }]);
    scene.sky(&mut space);
    scene.water(&mut space);
    scene.rock(&mut space);
    scene.tower(&mut space);
    scene.lantern(&mut space);
    scene.boat(&mut space);
    scene.light(&mut space);
    space.draw(g);
}

impl Scene {
    /// The stage's point `x` across, `up` over the water and `z` toward the
    /// viewer from the tower's foot.
    fn at(&self, x: f32, up: f32, z: f32) -> V3 {
        self.sea.place([x, -up, z])
    }

    /// The lamp's place.
    fn lamp(&self) -> V3 {
        self.at(0., ROCK + TOWER + 6.5, 0.)
    }

    /// Where the first beam points, in radians round the tower from the viewer.
    fn aim(&self) -> f32 {
        OPENING + TURNS * self.q
    }

    /// How squarely a beam falls on the water at `x` and `z`, from 0 to 1.
    fn struck(&self, x: f32, z: f32) -> f32 {
        let off = x.atan2(z) - self.aim();
        let far = x.hypot(z);
        // Both beams at once: the angle folds to a half turn.
        let across = off.sin().abs();
        (-(across / 0.16).powi(2)).exp() * ramp(26., 60., far) * (1. - ramp(120., 250., far))
    }

    /// How high the swell stands at a place on the water.
    fn swell(&self, x: f32, z: f32) -> f32 {
        2.1 * (0.045 * x + 0.03 * z - 3. * self.q).sin()
            + 1.3 * (0.021 * x - 0.062 * z + 2. * self.q).sin()
    }

    /// Stars over the horizon, a few of them glinting, and a thin moon.
    fn sky(&self, space: &mut Space) {
        let back = -170.;
        let size = near(back);
        let horizon = self.at(0., 0., -240.)[1];
        let top = -self.half.1 / size;
        let count = (self.half.0 * (self.half.1 + 40.) / 420.).clamp(18., 130.) as i32;
        for n in 0..count {
            let x = (2. * hash(n, 11) - 1.) * self.half.0 / size;
            let y = top + hash(n, 12) * (horizon - 14. - top);
            let glint = 0.7 + 0.3 * (self.q * (1. + (n % 3) as f32) + TAU * hash(n, 13)).sin();
            let ink = if n % 3 == 0 { Ink::Primary } else { Ink::Muted };
            space.dot([x, y, back], 0.7 + 0.9 * hash(n, 14), 1.1 * glint, ink);
        }
        let moon = Pose::FRONT.moved([
            -0.62 * self.half.0 / size,
            (horizon - 128.).max(top + 26.),
            back,
        ]);
        space.arc(&moon, (13., 0.), (0.9, 3.6), 0.9, 1.4, Ink::Muted);
        let bite = moon.moved([5.4, -4.4, 0.]);
        space.arc(&bite, (12.6, 0.), (1.15, 3.1), 0.7, 1., Ink::Muted);
    }

    /// The sea: rows of swell from the horizon to the viewer, brighter on their
    /// crests, with the beams' red wherever they strike one.
    fn water(&self, space: &mut Space) {
        let row = |n: usize| {
            let share = n as f32 / ROWS as f32;
            -240. + 470. * share.powf(0.9)
        };
        for n in 0..=ROWS {
            let z = row(n);
            let base = self.at(0., 0., z);
            // Past the gap's end there is nothing to see.
            if base[1] * near(base[2]) > self.half.1 + 30. {
                break;
            }
            let wide = 1.08 * self.half.0 / near(base[2]);
            let steps = 22;
            let knot = |i: usize, z: f32| {
                let x = (2. * i as f32 / steps as f32 - 1.) * wide;
                (x, self.at(x, self.swell(x, z), z))
            };
            let next = row(n + 1);
            for i in 0..steps {
                let ((x, left), (_, right)) = (knot(i, z), knot(i + 1, z));
                let (_, near_left) = knot(i, next);
                let (_, near_right) = knot(i + 1, next);
                space.sheet(&[left, right, near_right, near_left], 0.16, Ink::Primary);
                let crest = ramp(-2.6, 3.2, self.swell(x, z));
                if x.hypot(z) > 40. {
                    space.line(&[left, right], 0.14 + 0.5 * crest, 0.9, Ink::Primary);
                }
                let struck = self.struck(x, z) * self.lit;
                if struck > 0.05 {
                    space.line(&[left, right], 0.7 * struck, 1.5, Ink::Blocked);
                    space.sheet(
                        &[left, right, near_right, near_left],
                        0.13 * struck,
                        Ink::Blocked,
                    );
                }
            }
        }
    }

    /// The rock: a broken mound with the swell washing round its foot.
    fn rock(&self, space: &mut Space) {
        const SIDES: usize = 14;
        const RINGS: [(f32, f32); 4] = [(17., ROCK), (27., 11.), (37., 6.), (45., -2.)];
        let corner = |ring: usize, side: usize| {
            let (r, up) = RINGS[ring];
            let id = (ring * SIDES + side % SIDES) as i32;
            let rough = if ring == 0 { 0. } else { hash(id, 21) - 0.5 };
            let angle = TAU * (side as f32 + 0.5 * (ring % 2) as f32) / SIDES as f32;
            let r = r * (1. + 0.24 * rough);
            self.at(r * angle.sin(), up + 5. * rough, r * angle.cos())
        };
        for ring in 0..RINGS.len() - 1 {
            for side in 0..SIDES {
                let patch = [
                    corner(ring, side),
                    corner(ring, side + 1),
                    corner(ring + 1, side + 1),
                    corner(ring + 1, side),
                ];
                space.sheet(&patch, 0.42, Ink::Muted);
                space.line(&[patch[0], patch[3], patch[2]], 0.34, 0.8, Ink::Muted);
            }
        }
        for wash in 0..3 {
            let out = (wash as f32 + (self.q * 4. / TAU).rem_euclid(1.)) / 3.;
            let shown = (out * TAU / 2.).sin();
            space.curve(
                (30, 3),
                |u| {
                    let angle = TAU * u;
                    let r = 44. + 20. * out + 2. * (5. * angle + self.q).sin();
                    let (x, z) = (r * angle.sin(), r * angle.cos());
                    self.at(x, self.swell(x, z) + 0.6, z)
                },
                0.6 * shown,
                1.2,
                Ink::Primary,
            );
        }
    }

    /// The tower: five courses in turn dark and light, with a door and a stair of
    /// windows up the side the viewer sees.
    fn tower(&self, space: &mut Space) {
        const COURSES: usize = 5;
        let foot = self.at(0., ROCK, 0.);
        let up = Pose::along(foot, self.at(0., ROCK + 1., 0.));
        let girth = |share: f32| 15.5 - 6.8 * share.powf(0.8);
        for n in 0..COURSES {
            let (low, high) = (n as f32 / COURSES as f32, (n + 1) as f32 / COURSES as f32);
            let (ink, face) = if n % 2 == 0 {
                (Ink::Primary, 0.74)
            } else {
                (Ink::Muted, 0.4)
            };
            let finish = Finish {
                ink,
                face,
                edge: 0.,
                width: 1.,
            };
            space.lathe(
                &up,
                &[(girth(low), low * TOWER), (girth(high), high * TOWER)],
                14,
                finish,
            );
            space.arc(
                &up,
                (girth(high), high * TOWER),
                (0., TAU),
                0.5,
                0.9,
                Ink::Primary,
            );
        }
        for n in 0..3 {
            let share = 0.3 + 0.24 * n as f32;
            let x = [-3., 2.6, -1.6][n];
            let z = (girth(share).powi(2) - x * x).sqrt() + 0.6;
            let at = |dx: f32, dy: f32| self.at(x + dx, ROCK + share * TOWER + dy, z);
            space.sheet(
                &[
                    at(-1.3, 0.),
                    at(-1.3, 4.4),
                    at(0., 5.8),
                    at(1.3, 4.4),
                    at(1.3, 0.),
                ],
                1.3,
                Ink::Muted,
            );
        }
        let door = |x: f32, up: f32| self.at(x, ROCK + up, 16.);
        let frame = [
            door(-3., 0.),
            door(-3., 7.),
            door(0., 9.6),
            door(3., 7.),
            door(3., 0.),
        ];
        space.sheet(&frame, 0.8, Ink::Muted);
        space.line(&frame, 0.8, 1., Ink::Primary);
    }

    /// The gallery, the glazed lantern on it and the dome over that.
    fn lantern(&self, space: &mut Space) {
        const POSTS: usize = 8;
        let deck = self.at(0., ROCK + TOWER, 0.);
        let up = Pose::along(deck, self.at(0., ROCK + TOWER + 1., 0.));
        let iron = Finish {
            ink: Ink::Primary,
            face: 0.6,
            edge: 0.,
            width: 1.,
        };
        space.lathe(
            &up,
            &[(8.7, -4.), (14., -1.), (14., 1.), (7.5, 1.)],
            14,
            iron,
        );
        space.lathe(
            &up,
            &[(9.4, 13.), (7.6, 17.), (4., 20.), (0., 21.4)],
            14,
            iron,
        );
        space.line(
            &[up.place([0., 0., 21.]), up.place([0., 0., 29.])],
            0.8,
            1.1,
            Ink::Primary,
        );
        space.dot(up.place([0., 0., 25.]), 1.3, 0.9, Ink::Primary);
        for rail in [3.6, 6.6] {
            let rail_at = up.moved([0., 0., rail]);
            space.arc(&rail_at, (13.6, 0.), (0., TAU), 0.55, 0.8, Ink::Primary);
        }
        let rim = up.moved([0., 0., 13.]);
        space.arc(&rim, (9.4, 0.), (0., TAU), 0.8, 1.1, Ink::Primary);
        for post in 0..POSTS {
            let (sin, cos) = (TAU * (post as f32 + 0.5) / POSTS as f32).sin_cos();
            let post = |r: f32, z: f32| up.place([r * cos, r * sin, z]);
            space.line(&[post(7.5, 1.), post(7.5, 13.)], 0.5, 0.8, Ink::Primary);
            space.line(&[post(13.6, 1.), post(13.6, 6.6)], 0.45, 0.7, Ink::Primary);
        }
    }

    /// A dinghy riding the swell at its mooring, off the rock's near side.
    fn boat(&self, space: &mut Space) {
        let (x, z) = (0.5 * self.half.0.min(150.), 92.);
        let ride = self.swell(x, z);
        let pose = self
            .sea
            .moved([x, -ride - 1., z])
            .turned([0., 1., 0.], 0.35 + 0.1 * self.q.sin())
            .turned([0., 0., 1.], 0.09 * (2. * self.q + 0.6).sin());
        let wood = Finish {
            ink: Ink::Primary,
            face: 0.6,
            edge: 0.6,
            width: 0.9,
        };
        let bow = [21., -8., 0.];
        for side in [-1., 1.] {
            let hull = [
                bow,
                [4., -5., 7. * side],
                [-15., -5.5, 5. * side],
                [-12., 2.5, 2.5 * side],
                [11., 2.5, 0.],
            ];
            space.sheet(&hull.map(|p| pose.place(p)), wood.face, wood.ink);
            space.line(
                &[
                    pose.place(hull[0]),
                    pose.place(hull[1]),
                    pose.place(hull[2]),
                ],
                wood.edge,
                wood.width,
                wood.ink,
            );
        }
        space.line(
            &[pose.place([1., 0., 0.]), pose.place([1., -38., 0.])],
            0.8,
            1.1,
            Ink::Primary,
        );
        let sail = [[2., -37., 0.], [2., -10., 0.], [18., -11., 3.]].map(|p| pose.place(p));
        space.sheet(&sail, 0.6, Ink::Muted);
        space.line(&[sail[0], sail[2], sail[1]], 0.5, 0.8, Ink::Muted);
        let jib = [[0., -33., 0.], [0., -11., 0.], [-11., -10., 2.]].map(|p| pose.place(p));
        space.sheet(&jib, 0.4, Ink::Muted);
        space.line(&[jib[0], jib[2], jib[1]], 0.4, 0.7, Ink::Muted);
    }

    /// The lamp's own light: the bulb, its glow, and the two beams it throws,
    /// each a hollow cone that thins as it goes out.
    fn light(&self, space: &mut Space) {
        const LENGTHS: usize = 6;
        const SIDES: usize = 10;
        let lamp = self.lamp();
        for side in 0..2 {
            let (sin, cos) = (self.aim() + 0.5 * TAU * side as f32).sin_cos();
            let ahead = self.at(sin, ROCK + TOWER + 6.5 - 0.1, cos);
            let along = Pose::along(lamp, ahead);
            for shell in [1., 0.55] {
                for n in 0..LENGTHS {
                    let (from, to) = (n as f32 / LENGTHS as f32, (n + 1) as f32 / LENGTHS as f32);
                    let girth = |share: f32| shell * (2.6 + 17. * share);
                    let shown = 0.17 * self.lit * (1. - 0.5 * (from + to)).powf(1.2);
                    for turn in 0..SIDES {
                        let corner = |turn: usize, share: f32| {
                            let (sin, cos) = (TAU * turn as f32 / SIDES as f32).sin_cos();
                            let r = girth(share);
                            along.place([r * cos, r * sin, 5. + share * BEAM])
                        };
                        space.sheet(
                            &[
                                corner(turn, from),
                                corner(turn + 1, from),
                                corner(turn + 1, to),
                                corner(turn, to),
                            ],
                            shown,
                            Ink::Blocked,
                        );
                    }
                }
            }
        }
        // In front of the glass, so the lamp is never lost behind a post.
        let bulb = add(lamp, [0., 0., 12.]);
        space.lamp(bulb, 11., self.lit, Ink::Blocked);
        // The bulb itself holds the ink at the ceiling, whatever the glow does.
        space.dot(bulb, self.least.max(3.4), 9., Ink::Blocked);
    }
}
