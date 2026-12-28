//! Wayfinder: a survey globe set in an armillary compass. The land stands
//! proud of the sea, a meridian hoop holds the globe on its axis, and a heavy
//! card lies round its waist with a needle riding above it. The needle hunts,
//! swings past and settles on a bearing; a route then lifts off the globe and
//! comes down on the waypoint the needle found. It does this three times, and
//! all three waypoints burn together before the needle lets go.
//!
//! A waypoint's longitude is worked back from the needle's bearing and the
//! globe's own turn, so the needle points at the one a route is landing on. The
//! camera and the light are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Sector, Space, V3, add, round, scale, unit},
    stage::{TAU, clamp, hash, ramp},
    strain,
};
use core::f32::consts::PI;

/// The sea's radius, and how far the land stands above it.
const SEA: f32 = 58.;
const LAND: f32 = 4.;
/// The cells the globe is cut into, round it and from pole to pole.
const ROUND: usize = 30;
const DOWN: usize = 15;
/// The hoop the globe hangs in: its two radii.
const HOOP: (f32, f32) = (67., 72.);
/// The card's two radii and half its depth, and the blocks it is cut into.
const CARD: (f32, f32) = (84., 103.);
const CARD_DEEP: f32 = 3.4;
const BLOCKS: usize = 16;
/// How far above the card the needle rides, and its two ends from the axis.
const RIDE: f32 = 7.;
const NEEDLE: (f32, f32) = (63., 101.);

/// The bearings the needle finds in turn, as angles round the card, and the
/// shares of the loop at which it starts for each and has settled on it. The
/// first begins before the loop's seam.
const LEGS: usize = 3;
const BEARINGS: [f32; LEGS] = [0.45 + TAU, 2.6 + TAU, 1.3 + TAU];
const SWINGS: [(f32, f32); LEGS] = [(-0.12, 0.33), (0.36, 0.49), (0.52, 0.65)];
/// How long a route is in the air, as a share of the loop.
const FLIGHT: f32 = 0.11;
/// When the waypoints go out.
const DARK: (f32, f32) = (0.82, 0.9);
/// The latitude of each waypoint, and the port every route leaves from.
const LATITUDES: [f32; LEGS] = [0.12, 0.3, -0.2];
const PORT: (f32, f32) = (1.65, 0.95);
/// How high a route climbs, and the steps along one.
const CLIMB: f32 = 21.;
const STEPS: usize = 18;
const STARS: usize = 34;

pub(super) fn plot(g: &mut G) {
    let compass = Compass::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(compass.covers());
    compass.globe(&mut space);
    compass.hoop(&mut space);
    compass.card(&mut space);
    compass.cradle(&mut space);
    compass.needle(&mut space);
    for leg in 0..LEGS {
        compass.route(&mut space, leg);
        compass.waypoint(&mut space, leg);
    }
    compass.stars(&mut space);
    compass.strain(&mut space);
    space.draw(g);
}

/// The compass at one instant: the frame the card lies in, the globe turning in
/// it, and where the needle points.
struct Compass {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    frame: Pose,
    globe: Pose,
    bearing: f32,
}

impl Compass {
    /// `t` of the way through the loop, with the review control at `m`, which
    /// tips the card toward the viewer or away.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let frame = Pose::FRONT
            .turned(
                [0., 0., 1.],
                0.1 * (q + 0.6).sin() + 0.03 * load * (11. * q).sin(),
            )
            .turned([1., 0., 0.], 1.02 + 0.17 * (q + 2.4).cos() - 0.34 * m)
            .turned([0., 0., 1.], 0.3 * q.sin());
        Self {
            t,
            load,
            frame,
            globe: frame.turned([0., 0., 1.], spin(t)),
            // Under load the needle cannot hold still.
            bearing: bearing(t) + load * (0.13 * (13. * q).sin() + 0.07 * (29. * q).sin()),
        }
    }

    fn covers(&self) -> Vec<Cover> {
        vec![
            Cover::Ball {
                at: [0.; 3],
                r: SEA,
            },
            Cover::Ring {
                pose: self.frame,
                inner: CARD.0,
                outer: CARD.1,
            },
            Cover::Ring {
                pose: self.hoop_pose(),
                inner: HOOP.0,
                outer: HOOP.1,
            },
        ]
    }

    /// The hoop stands on the card's plane, a little off square to the viewer.
    fn hoop_pose(&self) -> Pose {
        self.frame
            .turned([0., 0., 1.], 0.42)
            .turned([1., 0., 0.], PI / 2.)
    }

    /// The globe: a cell of sea or of land at each step, and a cliff where the
    /// two meet, which is what gives the coast its line.
    fn globe(&self, space: &mut Space) {
        let edge = |i: usize, j: usize, r: f32| {
            let across = PI * (j as f32 / DOWN as f32 - 0.5);
            self.globe
                .place(spot(TAU * i as f32 / ROUND as f32, across, r))
        };
        for j in 0..DOWN {
            for i in 0..ROUND {
                let along = TAU * (i as f32 + 0.5) / ROUND as f32;
                let across = PI * ((j as f32 + 0.5) / DOWN as f32 - 0.5);
                let out = self.globe.aim(spot(along, across, 1.));
                let dry = land(i, j);
                let r = if dry { SEA + LAND } else { SEA };
                let cell = [
                    edge(i, j, r),
                    edge(i + 1, j, r),
                    edge(i + 1, j + 1, r),
                    edge(i, j + 1, r),
                ];
                if !space.sees(cell[0], out) && !space.sees(cell[2], out) {
                    continue;
                }
                space.face(&cell, out, if dry { 0.3 } else { 0.09 }, Ink::Primary);
                if !dry {
                    continue;
                }
                let shores = [
                    (land((i + 1) % ROUND, j), [1, 2]),
                    (land((i + ROUND - 1) % ROUND, j), [3, 0]),
                    (j + 1 == DOWN || land(i, j + 1), [2, 3]),
                    (j == 0 || land(i, j - 1), [0, 1]),
                ];
                for (joined, [a, b]) in shores {
                    if !joined {
                        let foot = SEA / (SEA + LAND);
                        let cliff = [cell[a], cell[b], scale(cell[b], foot), scale(cell[a], foot)];
                        space.sheet(&cliff, 0.2, Ink::Primary);
                        space.line(&cliff[..2], 0.56, 1.1, Ink::Primary);
                        // Under load fire runs along the coasts.
                        let fire = strain::beats(2. * along / TAU - 5. * self.t, 3);
                        space.line(&cliff[..2], 0.6 * self.load * fire, 2.4, Ink::Muted);
                    }
                }
            }
        }
        // The equator and the tropics are cut in the sea.
        for across in [-0.42_f32, 0., 0.42] {
            let (r, z) = (SEA * across.cos(), SEA * across.sin());
            space.arc(&self.globe, (r, z), (0., TAU), 0.17, 0.7, Ink::Primary);
        }
    }

    /// The hoop the globe hangs in, and the spindle through its two poles.
    fn hoop(&self, space: &mut Space) {
        let pose = self.hoop_pose();
        const PIECES: usize = 12;
        for n in 0..PIECES {
            space.sector(
                &pose,
                &Sector {
                    inner: HOOP.0,
                    outer: HOOP.1,
                    z: (-2.6, 2.6),
                    start: TAU * n as f32 / PIECES as f32,
                    span: TAU / PIECES as f32,
                },
                metal(0.42, Ink::Primary),
            );
        }
        for side in [-1., 1.] {
            let spindle = self
                .frame
                .turned([1., 0., 0.], if side > 0. { 0. } else { PI });
            let profile = [(2.2, 60.), (2.2, 76.), (5.4, 78.), (4., 84.), (0.4, 97.)];
            space.lathe(&spindle, &profile, 7, metal(0.4, Ink::Muted));
        }
    }

    /// The card: a ring of blocks with a scale on its face, a glyph at each
    /// quarter, and the block under the needle's point burning.
    fn card(&self, space: &mut Space) {
        let step = TAU / BLOCKS as f32;
        for n in 0..BLOCKS {
            let middle = n as f32 * step;
            let near = 0.5 + 0.5 * (middle - self.bearing).cos();
            let lit = near.powi(24);
            let quarter = n % 4 == 0;
            let ink = if quarter { Ink::Muted } else { Ink::Primary };
            space.sector(
                &self.frame,
                &Sector {
                    inner: CARD.0,
                    outer: CARD.1,
                    z: (-CARD_DEEP, CARD_DEEP),
                    start: middle - 0.47 * step,
                    span: 0.94 * step,
                },
                Finish {
                    ink,
                    face: 0.19 + 0.06 * lit,
                    edge: 0.46 + 0.14 * lit,
                    width: 1.15,
                },
            );
            let top = CARD_DEEP + 0.3;
            if quarter {
                space.part(Part::Hud, |space| {
                    let at = round(93.5, middle, top);
                    let turn = (5.6, middle + PI / 2.);
                    space.rune(&self.frame, at, turn, n + 2, 0.6, Ink::Muted);
                });
                continue;
            }
            space.part(Part::Plate, |space| {
                for tick in -2..=2 {
                    let p = middle + tick as f32 * step / 5.5;
                    let inner = if tick == 0 { 90. } else { 95. };
                    let ends = [round(inner, p, top), round(CARD.1 - 1.5, p, top)];
                    let ends = ends.map(|p| self.frame.place(p));
                    let a = if tick == 0 { 0.5 } else { 0.3 };
                    space.line(&ends, a + 0.2 * lit, 0.9, Ink::Primary);
                }
            });
        }
    }

    /// The half hoop that carries the card from below, and its foot.
    fn cradle(&self, space: &mut Space) {
        let pose = self.frame.turned([1., 0., 0.], PI / 2.);
        const PIECES: usize = 7;
        for n in 0..PIECES {
            space.sector(
                &pose,
                &Sector {
                    inner: 95.,
                    outer: 100.,
                    z: (-3., 3.),
                    start: PI + PI * n as f32 / PIECES as f32,
                    span: PI / PIECES as f32,
                },
                metal(0.36, Ink::Primary),
            );
        }
        let foot = self.frame.turned([1., 0., 0.], PI);
        let profile = [(4., 99.), (7., 103.), (13., 108.), (13., 111.)];
        space.lathe(&foot, &profile, 9, metal(0.36, Ink::Primary));
    }

    /// The needle: a collar round the globe with a ridged point on each side,
    /// the leading one in the second ink with a lamp at its tip.
    fn needle(&self, space: &mut Space) {
        let pose = self.frame.turned([0., 0., 1.], self.bearing);
        for r in [NEEDLE.0 - 2.5, NEEDLE.0] {
            space.arc(&pose, (r, RIDE), (0., TAU), 0.36, 1., Ink::Muted);
        }
        for (side, ink) in [(1., Ink::Muted), (-1., Ink::Primary)] {
            let wide = if side > 0. { 10. } else { 7. };
            let at = |x: f32, y: f32, z: f32| pose.place([side * x, y, RIDE + z]);
            let (root, tip) = (at(NEEDLE.0, 0., 3.), at(NEEDLE.1, 0., 0.));
            let ridge = at(NEEDLE.0 + 9., 0., 5.);
            for lean in [-1., 1.] {
                let wing = at(NEEDLE.0 + 9., lean * wide, 0.);
                space.sheet(&[root, wing, ridge], 0.3, ink);
                space.sheet(&[ridge, wing, tip], 0.34, ink);
                space.line(&[root, wing, tip], 0.6, 1.4, ink);
            }
            space.line(&[root, ridge, tip], 0.5, 0.9, ink);
        }
        let tip = pose.place([NEEDLE.1, 0., RIDE]);
        let held = (0..LEGS).map(|leg| self.held(leg)).fold(0., f32::max);
        space.lamp(tip, 6. + 7. * held, 0.3 + 0.3 * held, Ink::Muted);
    }

    /// How firmly the needle is on leg `leg`'s bearing.
    fn held(&self, leg: usize) -> f32 {
        let landed = SWINGS[leg].1;
        let leaves = SWINGS.get(leg + 1).map_or(DARK.0, |next| next.0);
        ramp(landed - 0.03, landed, self.t) * (1. - ramp(leaves, leaves + 0.03, self.t))
    }

    /// How bright leg `leg`'s waypoint and its trail still are.
    fn kept(&self, leg: usize) -> f32 {
        ramp(SWINGS[leg].1 - 0.004, SWINGS[leg].1, self.t) * (1. - ramp(DARK.0, DARK.1, self.t))
    }

    /// Where a craft `f` of the way along leg `leg` is: over the great circle
    /// from the port to the waypoint, highest in the middle.
    fn over(&self, leg: usize, f: f32) -> V3 {
        let port = spot(PORT.0 - spin(0.5), PORT.1, 1.);
        let (along, across) = waypoint(leg);
        let ground = unit(add(scale(port, 1. - f), scale(spot(along, across, 1.), f)));
        self.globe
            .place(scale(ground, SEA + LAND + 1. + CLIMB * (PI * f).sin()))
    }

    /// A route: the craft in the air, and the arc it leaves standing.
    fn route(&self, space: &mut Space, leg: usize) {
        let lands = SWINGS[leg].1;
        let gone = ramp(lands - FLIGHT, lands, self.t);
        let fade = 1. - ramp(DARK.0, DARK.1, self.t);
        if gone <= 0. || fade <= 0. {
            return;
        }
        space.curve(
            (STEPS, 2),
            |f| self.over(leg, f * gone),
            0.56 * fade,
            1.6,
            Ink::Muted,
        );
        if gone < 1. {
            let at = self.over(leg, gone);
            space.lamp(at, 9., 0.6, Ink::Muted);
            space.dot(at, 3.6, 0.6, Ink::Muted);
        }
    }

    /// A waypoint: a pin that rises as the route lands, and the rings its
    /// landing sends out over the ground. All three answer once the last is in.
    fn waypoint(&self, space: &mut Space, leg: usize) {
        let kept = self.kept(leg);
        if kept <= 0. {
            return;
        }
        let (along, across) = waypoint(leg);
        let ground = self.globe.place(spot(along, across, SEA + LAND));
        let pose = Pose::along(ground, scale(ground, 2.));
        let last = SWINGS[LEGS - 1].1 + 0.03;
        for (from, wide) in [(SWINGS[leg].1, 17.), (last, 25.), (last + 0.05, 25.)] {
            let gone = (self.t - from) / 0.1;
            if (0. ..1.).contains(&gone) {
                let out = 1. - (1. - gone).powi(2);
                let a = 0.6 * (1. - gone);
                space.arc(&pose, (2. + wide * out, 1.), (0., TAU), a, 1.6, Ink::Muted);
            }
        }
        let tall = 11. * kept;
        space.line(
            &[ground, pose.place([0., 0., tall])],
            0.6 * kept,
            1.5,
            Ink::Muted,
        );
        let flare = ramp(last - 0.02, last, self.t);
        space.lamp(
            pose.place([0., 0., tall]),
            7. + 5. * flare,
            (0.42 + 0.18 * flare) * kept,
            Ink::Muted,
        );
    }

    /// The stars the compass is read against, which turn slower than it does.
    fn stars(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..STARS {
                let seed = |k: i32| hash(n as i32, k);
                let swing = 0.22 * (TAU * self.t + 0.6).sin();
                let p = TAU * seed(1) + swing;
                let r = 84. + 50. * seed(2);
                let at = [r * p.cos(), 128. * (2. * seed(3) - 1.), r * p.sin() - 20.];
                let twinkle = 0.7 + 0.3 * (2. * TAU * self.t + TAU * seed(4)).sin();
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(at, 1.1 + 1.2 * seed(5), 0.5 * twinkle, ink);
            }
        });
    }

    /// Driven hard, the sky over the globe fills with craft, and light jumps from
    /// the card to the land.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 34, |craft, gone| {
            let (along, across) = (TAU * craft.seed(1), 1.6 * craft.seed(2) - 0.8);
            let from = spot(along, across, 1.);
            let to = spot(
                along + 0.8 + 0.8 * craft.seed(3),
                1.6 * craft.seed(4) - 0.8,
                1.,
            );
            let ground = unit(add(scale(from, 1. - gone), scale(to, gone)));
            let high = (14. + 20. * craft.seed(5)) * (PI * gone).sin();
            self.globe.place(scale(ground, SEA + LAND + 1. + high))
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let p = TAU * strike.seed(1);
            let land = spot(p, strike.seed(2) - 0.3, SEA + LAND);
            let card = round(CARD.0, p + 0.6 * strike.seed(3), CARD_DEEP);
            (self.frame.place(card), self.frame.place(land))
        });
    }
}

/// The frame's own metal, with its edges at `edge`.
fn metal(edge: f32, ink: Ink) -> Finish {
    Finish {
        ink,
        face: 0.2,
        edge,
        width: 1.,
    }
}

/// The point `r` out at longitude `along` and latitude `across`, about the
/// globe's own axis.
fn spot(along: f32, across: f32, r: f32) -> V3 {
    round(r * across.cos(), along, r * across.sin())
}

/// Whether the cell `i` round and `j` down is land.
fn land(i: usize, j: usize) -> bool {
    let along = TAU * (i as f32 + 0.5) / ROUND as f32;
    let across = PI * ((j as f32 + 0.5) / DOWN as f32 - 0.5);
    let shelf = (2. * along + 1.7 * across).sin()
        + 0.8 * (3. * along - 2.6 * across + 1.).cos()
        + 0.6 * (along + 5. * across).sin()
        + 0.8 * hash(i as i32, j as i32);
    shelf > 0.6
}

/// How far the globe has turned: once a loop, and slowly while routes fly.
fn spin(t: f32) -> f32 {
    let q = TAU * t;
    q - 0.78 * (q - 0.5 * TAU).sin()
}

/// Where leg `leg` ends: the ground the needle's bearing crosses as it lands.
fn waypoint(leg: usize) -> (f32, f32) {
    (BEARINGS[leg] - spin(SWINGS[leg].1), LATITUDES[leg])
}

/// Where the needle points: held on each bearing, and swinging to the next.
fn bearing(t: f32) -> f32 {
    // Past the last leg's hold the needle is already on its way to the first.
    let (first, _) = SWINGS[0];
    let t = if t >= 1. + first { t - 1. } else { t };
    let mut at = BEARINGS[LEGS - 1] - TAU;
    for (&(from, to), bearing) in SWINGS.iter().zip(BEARINGS) {
        at += (bearing - at) * swing((t - from) / (to - from));
    }
    at
}

/// A swing from 0 to 1 that starts gently, runs past its mark and settles on it
/// exactly.
fn swing(x: f32) -> f32 {
    let x = clamp(x);
    1. - (1. - x).powi(3) * (1. + 3. * x) * (3.2 * PI * x * x).cos()
}

#[cfg(test)]
mod tests;
