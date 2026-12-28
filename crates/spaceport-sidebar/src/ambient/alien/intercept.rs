//! Intercept: something falls out of deep space toward a turning world, and
//! three darts climb from the ground to meet it. The falling body winds down
//! out of the distance with a sight closing round it. The darts leave one after
//! another, curl up through the traffic over the world, and all four tracks end
//! at one point at one moment. The burst throws its pieces out and they burn as
//! they fall.
//!
//! The world is a ball that hides whatever passes behind it, and everything
//! over it keeps a drop line to the ground, which is how high it stands. The
//! camera and the light are [`space`](super::super::space)'s.

use super::super::strain;
use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, cross, round, scale, sub, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;

/// The world's middle and its radius, its cells from the pole down and round,
/// and how far down from the pole they are drawn.
const WORLD: V3 = [0., 104., -30.];
const RADIUS: f32 = 94.;
const LATITUDES: usize = 9;
const LONGITUDES: usize = 26;
const DOWN: f32 = 1.75;

/// Where the four tracks meet, and when.
const MEET: V3 = [-8., -52., 52.];
const MEETS: f32 = 0.6;
/// Where the falling body comes from, and when it is first seen: late in the
/// loop before the one it is met in.
const FROM: V3 = [146., -168., -160.];
const SEEN: f32 = 0.9;
/// The way out of the world to each launch site, and when its dart leaves.
const DARTS: [(V3, f32); 3] = [
    ([-0.8, -0.62, 0.3], 0.24),
    ([0.86, -0.56, 0.24], 0.29),
    ([0.22, -0.66, 0.76], 0.35),
];
/// How long the burst lasts, and the pieces it throws.
const BURNS: f32 = 0.26;
const PIECES: usize = 34;

/// The traffic over the world, the sheets of the sweep, and the stars.
const CONTACTS: usize = 17;
const SWEEP: usize = 7;
const STARS: usize = 54;

pub(super) fn plot(g: &mut G) {
    let sky = Sky::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(vec![Cover::Ball {
        at: WORLD,
        r: RADIUS,
    }]);
    sky.stars(&mut space);
    sky.world(&mut space);
    sky.sweep(&mut space);
    sky.contacts(&mut space);
    sky.falling(&mut space);
    sky.darts(&mut space);
    sky.burst(&mut space);
    sky.strain(&mut space);
    space.draw(g);
}

/// The world and what is over it at one instant.
struct Sky {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    q: f32,
    /// How widely the darts' tracks bow, which the review control sets.
    bow: f32,
    /// The world standing still, its Z axis out of its pole, and turning.
    stand: Pose,
    world: Pose,
}

impl Sky {
    /// `t` of the way through the loop, with the review control at `m` and the
    /// machines under `load`.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let stand = Pose::FRONT
            .moved(WORLD)
            .turned([0., 0., 1.], 0.1 + 0.04 * q.sin())
            .turned([1., 0., 0.], 1.08 + 0.05 * q.cos());
        Self {
            t,
            load,
            q,
            bow: 1. + 0.5 * m,
            stand,
            world: stand.turned([0., 0., 1.], q),
        }
    }

    /// The point `up` over the world, `down` radians from its pole and `p`
    /// round it, on `pose`.
    fn over(pose: &Pose, down: f32, p: f32, up: f32) -> V3 {
        let r = RADIUS + up;
        pose.place(round(r * down.sin(), p, r * down.cos()))
    }

    /// The bearing the sweep reads at, round the world as it stands.
    fn bearing(&self) -> f32 {
        3. * self.q
    }

    /// The world: lit cells in two depths of tone for its land and its seas,
    /// ruled where the light catches them.
    fn world(&self, space: &mut Space) {
        let shock = self.shock();
        let corner = |lat: usize, long: usize| {
            let down = DOWN * (lat as f32 + 0.35) / (LATITUDES as f32 + 0.35);
            let p = TAU * long as f32 / LONGITUDES as f32;
            Self::over(&self.world, down, p, 0.)
        };
        for lat in 0..LATITUDES {
            for long in 0..LONGITUDES {
                let cell = [
                    corner(lat, long),
                    corner(lat, long + 1),
                    corner(lat + 1, long + 1),
                    corner(lat + 1, long),
                ];
                let middle = scale(add(add(cell[0], cell[1]), add(cell[2], cell[3])), 0.25);
                let out = unit(sub(middle, WORLD));
                if !space.sees(middle, out) {
                    continue;
                }
                let land = land(lat, long);
                let dusk = dusk(middle);
                let (tone, rule) = if land { (0.24, 0.44) } else { (0.08, 0.15) };
                space.face(&cell, out, dusk * tone, Ink::Primary);
                let lit = dusk * rule;
                space.line(&cell[..2], lit + 0.3 * dusk * shock, 0.9, Ink::Primary);
                space.line(&cell[1..3], lit, 0.9, Ink::Primary);
                if land && hash(lat as i32, long as i32 + 90) > 0.62 {
                    space.dot(middle, 2.2, 0.6 * dusk, Ink::Muted);
                }
            }
        }
        // The air over the limb: three thin shells seen edge-on.
        space.part(Part::Atmosphere, |space| {
            let limb = Pose::along(WORLD, [0., 0., 340.]);
            for (n, a) in [0.42, 0.24, 0.13].into_iter().enumerate() {
                let r = RADIUS * 1.04 + 3.4 * n as f32;
                // Only the top of the limb shows; the rest is in the dusk.
                for piece in 0..12 {
                    let start = PI * (1. + piece as f32 / 12.);
                    let lit = a * dusk(limb.place(round(r, start, 24.)));
                    space.arc(&limb, (r, 24.), (start, PI / 12.), lit, 1.2, Ink::Primary);
                }
            }
        });
    }

    /// The sweep: a fan of sheets standing off the ground, turning round the
    /// pole, the leading one brightest.
    fn sweep(&self, space: &mut Space) {
        space.part(Part::Hud, |space| {
            const STEPS: usize = 6;
            for sheet in 0..SWEEP {
                let p = self.bearing() - 0.06 * sheet as f32;
                let fade = 1. - sheet as f32 / SWEEP as f32;
                let at = |step: usize, up: f32| {
                    Self::over(
                        &self.stand,
                        0.06 + 1.5 * step as f32 / STEPS as f32,
                        p,
                        1. + up,
                    )
                };
                for step in 0..STEPS {
                    let wall = [
                        at(step, 0.),
                        at(step + 1, 0.),
                        at(step + 1, 24.),
                        at(step, 24.),
                    ];
                    let dusk = dusk(wall[1]);
                    space.sheet(&wall, 0.14 * dusk * fade * fade, Ink::Primary);
                    if sheet == 0 {
                        space.line(&wall[..2], 0.6 * dusk, 1.5, Ink::Primary);
                        space.line(&wall[2..], 0.5 * dusk, 1., Ink::Primary);
                    }
                }
            }
        });
    }

    /// The traffic: small craft on their own rounds, each on a drop line to the
    /// ring it stands over, brightest as the sweep passes it.
    fn contacts(&self, space: &mut Space) {
        for n in 0..CONTACTS {
            let seed = |k: i32| hash(n as i32, k + 19);
            let turns = if n % 4 == 0 { -1. } else { 1. };
            let p = TAU * (n as f32 / CONTACTS as f32 + 0.05 * seed(1)) + turns * self.q;
            let down = 0.22 + 1.05 * seed(2) + 0.08 * (2. * self.q + TAU * seed(3)).sin();
            let up = 9. + 17. * seed(4);
            let behind = fract((self.bearing() - p) / TAU);
            let hot = (-4. * behind).exp();
            let craft = Self::over(&self.stand, down, p, up);
            let foot = Self::over(&self.stand, down, p, 0.8);
            let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
            let dusk = dusk(foot);
            space.line(&[craft, foot], (0.26 + 0.3 * hot) * dusk, 0.9, ink);
            let out = unit(sub(craft, WORLD));
            let ground = Pose::along(foot, craft);
            space.arc(
                &ground,
                (3.4 + 3. * hot, 0.),
                (0., TAU),
                0.42 * dusk,
                0.9,
                ink,
            );
            // A craft is an arrowhead lying along its own way round.
            let ahead = Self::over(&self.stand, down, p + 0.06 * turns, up);
            let way = unit(sub(ahead, craft));
            let wing = scale(cross(way, out), 3.4);
            let tail = add(craft, scale(way, -4.));
            let nose = add(craft, scale(way, 6.));
            let hull = [nose, add(tail, wing), sub(tail, wing)];
            space.sheet(&hull, 0.22 * dusk, ink);
            space.line(
                &[nose, hull[1], craft, hull[2], nose],
                0.56 * dusk,
                1.1,
                ink,
            );
            space.lamp(craft, 4. + 5. * hot, (0.2 + 0.35 * hot) * dusk, ink);
        }
    }

    /// How far down its track the falling body is, and whether it still falls.
    fn fallen(&self) -> Option<f32> {
        let gone = fract(self.t - SEEN) / (MEETS + 1. - SEEN);
        (gone < 1.).then_some(gone)
    }

    /// The falling body, the track behind it, the way it has left to fall, and
    /// the sight closing on it.
    fn falling(&self, space: &mut Space) {
        let Some(gone) = self.fallen() else {
            return;
        };
        let shown = ramp(0., 0.12, gone);
        let at = descent(gone);
        tail(space, 18, 4.6, 0.6 * shown, Ink::Muted, |f| {
            descent(gone - 0.5 * f * gone)
        });
        let stone = Pose::FRONT
            .moved(at)
            .turned([0.6, 0.8, 0.], 5. * self.q)
            .turned([1., 0., 0.], 3. * self.q);
        let finish = Finish {
            ink: Ink::Muted,
            face: 0.22 * shown,
            edge: 0.6 * shown,
            width: 1.2,
        };
        space.gem(&stone, 9., finish);
        space.lamp(at, 18., 0.5 * shown, Ink::Muted);
        space.part(Part::Hud, |space| {
            for n in 1..=12 {
                let ahead = gone + (1. - gone) * n as f32 / 12.;
                space.dot(descent(ahead), 1.7, 0.42 * shown, Ink::Primary);
            }
            // The sight: three hoops, each on its own axis, drawing in.
            let wide = 13. + 34. * (1. - ramp(0.1, 0.8, gone));
            let hoop = Pose::FRONT.moved(at).turned([0., 1., 0.], self.q);
            for (n, axis) in [[1., 0., 0.], [0., 1., 0.], [0.7, 0.7, 0.]]
                .into_iter()
                .enumerate()
            {
                let hoop = hoop.turned(axis, PI / 2. * n as f32 + 2. * self.q);
                for quarter in 0..4 {
                    let start = PI / 2. * quarter as f32 + self.q;
                    let a = 0.5 * shown;
                    space.arc(&hoop, (wide, 0.), (start, 0.9), a, 1.1, Ink::Primary);
                }
            }
        });
    }

    /// The three darts, each with the ring of its launch and its track.
    fn darts(&self, space: &mut Space) {
        for (n, &(site, leaves)) in DARTS.iter().enumerate() {
            let from = add(WORLD, scale(unit(site), RADIUS));
            let ground = Pose::along(WORLD, from).moved([0., 0., RADIUS + 1.]);
            // The site warms before its dart leaves and rings as it does.
            let warm =
                ramp(leaves - 0.1, leaves, self.t) * (1. - ramp(leaves, leaves + 0.12, self.t));
            if warm > 0. {
                space.lamp(from, 14., 0.55 * warm, Ink::Primary);
                space.arc(&ground, (6., 0.), (0., TAU), 0.6 * warm, 1.4, Ink::Primary);
            }
            let blown = (self.t - leaves) / 0.14;
            if (0. ..1.).contains(&blown) {
                let r = 5. + 22. * blown;
                let a = 0.6 * (1. - blown);
                space.arc(&ground, (r, 1.), (0., TAU), a, 1.6, Ink::Primary);
            }
            let gone = (self.t - leaves) / (MEETS - leaves);
            if !(0. ..1.).contains(&gone) {
                continue;
            }
            let at = |f: f32| climb(n, f, self.bow);
            let head = at(gone);
            tail(space, 16, 2.8, 0.6, Ink::Primary, |f| {
                at(gone - 0.6 * gone * f)
            });
            let nose = Pose::along(head, at(gone + 0.01));
            let hull = [(2.8, -7.), (2.4, 2.), (0.2, 9.)];
            let finish = Finish {
                ink: Ink::Primary,
                face: 0.22,
                edge: 0.6,
                width: 1.1,
            };
            space.lathe(&nose, &hull, 5, finish);
            space.lamp(nose.place([0., 0., -8.]), 12., 0.6, Ink::Primary);
        }
    }

    /// How hard the burst shakes the world below it.
    fn shock(&self) -> f32 {
        ramp(MEETS, MEETS + 0.02, self.t) * (1. - ramp(MEETS + 0.02, MEETS + 0.16, self.t))
    }

    /// The burst: a flash, three hoops, and pieces that fly out and fall.
    fn burst(&self, space: &mut Space) {
        let gone = (self.t - MEETS) / BURNS;
        if !(0. ..1.).contains(&gone) {
            return;
        }
        let out = 1. - (1. - gone).powi(3);
        let left = 1. - gone;
        let flash = (-9. * gone).exp();
        space.lamp(MEET, 14. + 22. * flash, 0.6 * flash.sqrt(), Ink::Muted);
        for (n, axis) in [[1., 0., 0.], [0.5, 0.86, 0.], [0.9, -0.42, 0.]]
            .into_iter()
            .enumerate()
        {
            let hoop = Pose::FRONT.moved(MEET).turned(axis, 1.25 + 0.5 * gone);
            let ink = if n == 0 { Ink::Muted } else { Ink::Primary };
            let r = 6. + (74. - 14. * n as f32) * out;
            space.arc(&hoop, (r, 0.), (0., TAU), 0.6 * left, 0.8 + 2. * left, ink);
        }
        for n in 0..PIECES {
            let seed = |k: i32| hash(n as i32, k + 70);
            // Thrown evenly every way: a level and a bearing pick each one's.
            let level = 2. * (n as f32 + 0.5) / PIECES as f32 - 1.;
            let ring = (1. - level * level).sqrt();
            let way = round(ring, 2.399_96 * n as f32, level);
            let far = 40. + 66. * seed(1);
            let at = |gone: f32| {
                let out = 1. - (1. - gone).powi(2);
                let fall = 46. * gone * gone;
                add(MEET, add(scale(way, far * out), [0., fall, 0.]))
            };
            let ink = if n % 3 == 0 { Ink::Muted } else { Ink::Primary };
            let a = 0.6 * left.sqrt();
            space.line(&[at((gone - 0.08).max(0.)), at(gone)], a, 1.3, ink);
            let shard = Pose::FRONT
                .moved(at(gone))
                .turned(way, TAU * (seed(2) + 1.5 * gone));
            let size = 3. + 3.4 * seed(3);
            let flake = [
                [size, 0., 0.],
                [-0.6 * size, 0.7 * size, 0.],
                [-0.3 * size, -size, 0.],
            ];
            let flake = flake.map(|p| shard.place(p));
            space.sheet(&flake, 0.22 * left, ink);
            let [a1, b1, c1] = flake;
            space.line(&[a1, b1, c1, a1], a, 0.9, ink);
        }
    }

    /// Driven hard, the sky comes down: small stones fall on the world in a
    /// shower, more of them the harder it is, and each rings the ground it hits.
    fn strain(&self, space: &mut Space) {
        const STONES: usize = 22;
        for n in 0..STONES {
            let shown = clamp(self.load * STONES as f32 - n as f32);
            if shown <= 0. {
                break;
            }
            let seed = |k: i32| hash(n as i32, k + 250);
            // Two thirds of each round is the fall, and the rest the ring.
            let gone = fract(2. * self.t + seed(1));
            let (down, p) = (0.15 + 1.1 * seed(2), TAU * seed(3));
            let hit = Self::over(&self.stand, down, p, 0.5);
            if gone < 0.66 {
                let f = (gone / 0.66).powi(2);
                let from = add(hit, [96. + 40. * seed(4), -150., 20.]);
                let at = |f: f32| add(from, scale(sub(hit, from), f));
                let a = 0.6 * shown * ramp(0., 0.2, f);
                space.line(&[at((f - 0.2).max(0.)), at(f)], 0.4 * a, 3.4, Ink::Primary);
                space.line(&[at((f - 0.12).max(0.)), at(f)], a, 1.5, Ink::Muted);
                space.lamp(at(f), 6., 0.8 * a, Ink::Muted);
            } else {
                let f = (gone - 0.66) / 0.34;
                let ground = Pose::along(WORLD, hit).moved([0., 0., RADIUS + 1.]);
                let a = 0.6 * shown * (1. - f) * dusk(hit);
                space.arc(&ground, (3. + 20. * f, 0.), (0., TAU), a, 1.5, Ink::Muted);
                space.lamp(hit, 16., a * (1. - f), Ink::Muted);
            }
        }
        strain::arcs(space, self.t, self.load, |strike| {
            let p = TAU * strike.seed(1);
            let at = |p: f32, up: f32| Self::over(&self.stand, 0.2 + 0.8 * strike.seed(2), p, up);
            (at(p, 44.), at(p + 0.3 * (strike.seed(3) - 0.5), 1.))
        });
    }

    /// The stars behind it all, and the few that hang in front of them.
    fn stars(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..STARS {
                let seed = |k: i32| hash(n as i32, k + 50);
                let z = -110. + 90. * seed(3);
                let sway = 5. * (self.q + TAU * seed(4)).sin();
                let at = [300. * (seed(1) - 0.5) + sway, -150. + 190. * seed(2), z];
                let twinkle = 0.7 + 0.3 * (3. * self.q + TAU * seed(5)).sin();
                let ink = if n % 6 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(at, 1.3 + 1.6 * seed(6), 0.9 * twinkle, ink);
            }
        });
    }
}

/// The share of its light a point of the world keeps: the ground runs off into
/// the dusk below the panel's figure instead of being cut there.
fn dusk(at: V3) -> f32 {
    1. - ramp(48., 108., at[1])
}

/// Whether a cell of the world is land: a few broad shapes, not a scatter.
fn land(lat: usize, long: usize) -> bool {
    let p = TAU * long as f32 / LONGITUDES as f32;
    let down = lat as f32;
    (2. * p + 0.7 * down).sin() + 0.8 * (3. * p - 0.9 * down + 1.).cos() > 0.35
}

/// Where the falling body is, `gone` of the way down: a corkscrew that tightens
/// to nothing where the tracks meet.
fn descent(gone: f32) -> V3 {
    let f = clamp(gone).powf(0.8);
    let straight = add(FROM, scale(sub(MEET, FROM), f));
    let wide = 34. * (1. - f) * ramp(0., 0.2, f);
    let p = 2.4 * TAU * f;
    add(
        straight,
        [wide * p.cos(), 0.6 * wide * p.sin(), wide * p.sin()],
    )
}

/// Where dart `n` is, `gone` of the way from its site to the meeting: straight
/// up off the ground, then over in a wide bend, faster all the way.
fn climb(n: usize, gone: f32, bow: f32) -> V3 {
    let out = unit(DARTS[n].0);
    let f = clamp(gone).powf(1.5);
    let from = add(WORLD, scale(out, RADIUS));
    let bend = add(from, scale(out, 62. * bow));
    let (a, b, c) = ((1. - f) * (1. - f), 2. * f * (1. - f), f * f);
    let path = add(add(scale(from, a), scale(bend, b)), scale(MEET, c));
    // The dart weaves as it closes, and has steadied by the end.
    let weave = 9. * bow * (PI * f).sin().powi(2);
    let p = 2. * TAU * f + 2. * n as f32;
    add(path, [weave * p.cos(), 0., weave * p.sin()])
}

/// A track behind something moving: a pipe through `at` from the head, at 0, to
/// where it has faded, at 1.
fn tail(space: &mut Space, steps: usize, r: f32, a: f32, ink: Ink, at: impl Fn(f32) -> V3) {
    for step in 0..steps {
        let (near, far) = (step as f32 / steps as f32, (step + 1) as f32 / steps as f32);
        let ends = [at(near), at(far)];
        let left = 1. - near;
        space.line(&ends, 0.2 * a * left, 2.6 * r * left + 1., ink);
        space.line(&ends, a * left.sqrt(), 0.5 * r * left + 0.5, ink);
    }
}

#[cfg(test)]
mod tests;
