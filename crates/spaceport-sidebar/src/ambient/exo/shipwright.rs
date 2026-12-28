//! Shipwright: a survey craft hangs in the yard in pieces, each on the guide
//! it will slide home along. The pieces come in one after another, each with a
//! shower of sparks as it seats: engines, wings, nose, fin, canopy, and last
//! the hatch over its core. It lights its engines, surges, and rolls right over
//! in a trial burn. Then the burn is cut and it comes apart to be looked over.
//!
//! The craft's own axes run X across its wings, Y out of its back and Z out of
//! its nose. A piece is drawn where it seats, in a pose carried back along its
//! guide, so a piece that is home cannot be out of place. Under it all lies the
//! plan it is built to, with the craft's shadow on it. The camera, the light
//! and what hides what are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, cross, dot, round, scale, sub, unit},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The craft's pieces in the order they are fitted. The hull is always there.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Engines,
    Wings,
    Nose,
    Fin,
    Canopy,
    Hatch,
}

const PIECES: [Piece; 6] = [
    Piece::Engines,
    Piece::Wings,
    Piece::Nose,
    Piece::Fin,
    Piece::Canopy,
    Piece::Hatch,
];

/// When the first piece sets out for its seat, how much later each next one
/// does, and how long one takes.
const FITS: f32 = 0.05;
const STAGGER: f32 = 0.055;
const TAKES: f32 = 0.12;
/// When the first piece comes off again, and the time between two.
const STRIPS: f32 = 0.83;
const LOOSENS: f32 = 0.012;
/// When the engines light, when they are cut, and the roll between.
const LIGHTS: f32 = 0.48;
const CUTS: f32 = 0.77;
const ROLLS: (f32, f32) = (0.54, 0.75);

/// A station down the craft: how far along it, and half its width and height.
type Station = (f32, f32, f32);

const HULL: [Station; 5] = [
    (52., 14.5, 11.),
    (18., 18., 14.),
    (-28., 19., 15.),
    (-62., 15., 12.),
    (-78., 11., 9.),
];
const NOSE: [Station; 5] = [
    (104., 1., 0.8),
    (96., 4.6, 3.6),
    (82., 8.6, 6.4),
    (66., 12., 9.2),
    (54., 14.3, 10.8),
];
const CANOPY: [Station; 4] = [(46., 2., 1.), (36., 7.4, 6.4), (18., 8., 7.), (4., 4., 1.5)];

/// The plan of the right wing and of the fin, each as (out, along) from the
/// craft's own axis.
const WING: [(f32, f32); 5] = [(17., 22.), (38., 0.), (75., -48.), (75., -65.), (17., -50.)];
const FIN: [(f32, f32); 4] = [(12., -26.), (39., -66.), (39., -80.), (10., -72.)];
/// The outline of the hull and nose on the plan.
const KEEL: [(f32, f32); 8] = [
    (0., 104.),
    (9., 80.),
    (15., 50.),
    (19., -20.),
    (11., -78.),
    (-11., -78.),
    (-19., -20.),
    (-15., 50.),
];
/// How far out from the middle each engine hangs.
const ENGINE: f32 = 31.;
/// How far under the craft its plan lies.
const PLAN: f32 = 58.;
const SPARKS: usize = 11;
const STREAKS: usize = 26;

pub(super) fn plot(g: &mut G) {
    let yard = Yard::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(yard.covers());
    yard.plan(&mut space);
    yard.hull(&mut space);
    yard.core(&mut space);
    yard.engines(&mut space);
    yard.wings(&mut space);
    yard.fittings(&mut space);
    for (n, piece) in PIECES.into_iter().enumerate() {
        yard.guides(&mut space, n, piece);
        yard.sparks(&mut space, n, piece);
    }
    yard.streaks(&mut space);
    yard.strain(&mut space);
    space.draw(g);
}

/// The yard at one instant.
struct Yard {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The slip the craft is built on, which its plan is fixed to.
    slip: Pose,
    craft: Pose,
    /// How much further than usual the pieces are pulled apart.
    apart: f32,
}

impl Yard {
    /// `t` of the way through the loop. The review control at `m` pulls the
    /// pieces further apart and walks the camera round.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        // The camera goes in close for the burn, and round behind the engines.
        let close = ramp(0.42, 0.57, t) * ramp(0.94, 0.79, t);
        let slip = Pose::FRONT
            .standing_at([0., 6. - 12. * close, -14. + 50. * close])
            .turned([0., 1., 0.], 0.24 * (q + 0.4).sin() + 0.3 * m)
            .turned([0., 0., 1.], 0.2 * (q + 1.2).cos())
            .turned([1., 0., 0.], 1.38 - 0.42 * (q - 0.88).cos());
        let burn = burn(t);
        // Under load the craft shudders on its slip.
        let shake = 0.7 * burn * (61. * q).sin() + 1.7 * load * (23. * q).sin();
        let craft = slip
            .moved([shake, 5. * (2. * q).sin(), 13. * burn - 5. * squat(t)])
            .turned([0., 0., 1.], TAU * ramp(ROLLS.0, ROLLS.1, t));
        Self {
            t,
            load,
            slip,
            craft,
            apart: 1. + 0.3 * m,
        }
    }

    /// The hull hides what is under it.
    fn covers(&self) -> Vec<Cover> {
        [30., -4., -40.]
            .map(|z| Cover::Ball {
                at: self.craft.place([0., 0., z]),
                r: 13.5,
            })
            .to_vec()
    }

    /// Where piece `n` is on the `side` it goes to: its pose, which is the
    /// craft's own once it is home.
    fn carried(&self, n: usize, side: f32) -> Pose {
        let off = scale(guide(PIECES[n], side), self.apart * (1. - home(self.t, n)));
        self.craft.moved(off)
    }

    /// How a piece is finished: bright and in the second ink as it seats.
    fn finish(&self, n: usize) -> Finish {
        let hot = seated(self.t, n);
        Finish {
            ink: if hot > 0.35 { Ink::Muted } else { Ink::Primary },
            face: 0.36 + 0.1 * hot,
            edge: 0.5 + 0.1 * hot,
            width: 1.1 + 0.6 * hot,
        }
    }

    /// The plan under the craft: its rules, and the shadow of each piece.
    fn plan(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            for n in -4..=4 {
                let x = 22. * n as f32;
                let at = |f: f32| self.slip.place([x, -PLAN, 132. - 252. * f]);
                space.curve((9, 1), at, 0.2, 0.8, Ink::Primary);
            }
            for n in -5..=6 {
                let z = 22. * n as f32;
                let at = |f: f32| self.slip.place([88. * (2. * f - 1.), -PLAN, z]);
                space.curve((6, 1), at, 0.2, 0.8, Ink::Primary);
            }
        });
        let shade = |space: &mut Space, pose: &Pose, outline: &[(f32, f32)]| {
            let flat: Vec<V3> = outline
                .iter()
                .map(|&(x, z)| {
                    // Dropped straight on to the plan, along the slip's own Y.
                    let from = sub(pose.place([x, 0., z]), self.slip.at);
                    let on = |axis: V3| dot(from, self.slip.aim(axis));
                    self.slip.place([on([1., 0., 0.]), -PLAN, on([0., 0., 1.])])
                })
                .collect();
            space.sheet(&flat, 0.3, Ink::Primary);
            let mut rim = flat;
            rim.push(rim[0]);
            space.line(&rim, 0.4, 1., Ink::Muted);
        };
        space.part(Part::Plate, |space| {
            shade(space, &self.craft, &KEEL);
            for side in [-1., 1.] {
                let wing = WING.map(|(x, z)| (side * x, z));
                shade(space, &self.carried(1, side), &wing);
            }
        });
    }

    /// The hull: a lofted body, open at the top where the hatch goes.
    fn hull(&self, space: &mut Space) {
        let finish = Finish {
            ink: Ink::Primary,
            face: 0.36,
            edge: 0.48,
            width: 1.1,
        };
        loft(space, &self.craft, &HULL, finish);
        for side in [-1., 1.] {
            // Ports down each flank.
            for n in 0..5 {
                let z = 30. - 15. * n as f32;
                let at = self.craft.place([side * 17.6, 4.5, z]);
                space.dot(at, 2.4, 0.5, Ink::Muted);
            }
        }
    }

    /// The core in the hull: a cut stone that shows until the hatch is on, and
    /// burns while the engines do.
    fn core(&self, space: &mut Space) {
        let shut = home(self.t, 5);
        let q = TAU * self.t;
        let at = self.craft.moved([0., 14., -26.]);
        let stone = at.turned([0., 0., 1.], 3. * q).turned([1., 0., 0.], 2. * q);
        let open = 1. - shut;
        let finish = Finish {
            ink: Ink::Muted,
            face: 0.4 * open,
            edge: 0.6 * open,
            width: 1.1,
        };
        space.gem(&stone, 10., finish);
        space.lamp(at.at, 16., 0.34 * open, Ink::Muted);
    }

    /// The two engines and what they burn: a pod with a flared nozzle, and a
    /// plume with rings of shock running down it.
    fn engines(&self, space: &mut Space) {
        // Under load the engines are never out, seated or not.
        let burn = burn(self.t).max(0.5 * self.load);
        for side in [-1., 1.] {
            let pose = self.carried(0, side).moved([side * ENGINE, -3., -44.]);
            let pod = [
                (2., 29.),
                (6.5, 24.),
                (9.5, 10.),
                (9.5, -16.),
                (6.5, -24.),
                (9., -34.),
            ];
            space.lathe(&pose, &pod, 10, self.finish(0));
            let throat = 0.24 + 0.36 * burn;
            for (r, z) in [(8., -34.), (5., -30.)] {
                space.arc(&pose, (r, z), (0., TAU), throat, 1.4, Ink::Muted);
            }
            if burn <= 0.02 {
                continue;
            }
            let flick = 1. + 0.08 * (47. * TAU * self.t + side).sin();
            let long = 80. * burn * flick;
            const SIDES: usize = 8;
            const STEPS: usize = 5;
            let at = |step: usize, n: usize| {
                let f = step as f32 / STEPS as f32;
                let r = 9. * (1. - f).powf(0.7) * (1. + 0.7 * (PI * f).sin());
                pose.place(round(r, TAU * n as f32 / SIDES as f32, -35. - long * f))
            };
            for step in 0..STEPS {
                let fade = burn * (1. - step as f32 / STEPS as f32);
                for n in 0..SIDES {
                    let wall = [
                        at(step, n),
                        at(step, n + 1),
                        at(step + 1, n + 1),
                        at(step + 1, n),
                    ];
                    space.sheet(&wall, 0.6 * fade, Ink::Muted);
                    if n % 2 == 0 {
                        space.line(&[wall[0], wall[3]], 0.5 * fade, 1.1, Ink::Muted);
                    }
                }
                let run = fract(16. * self.t);
                let f = (step as f32 + run) / STEPS as f32;
                let r = 9. * (1. - f).powf(0.7) * (1. + 0.7 * (PI * f).sin());
                let a = 0.6 * burn * (1. - f).sqrt();
                space.arc(&pose, (r, -35. - long * f), (0., TAU), a, 1.2, Ink::Muted);
            }
            space.lamp(
                pose.place([0., 0., -38.]),
                15. * burn,
                0.5 * burn,
                Ink::Muted,
            );
        }
    }

    /// The wings, each with its spars, a pod at its tip and the strut that
    /// carries the engine.
    fn wings(&self, space: &mut Space) {
        for side in [-1., 1.] {
            let pose = self.carried(1, side);
            let finish = self.finish(1);
            let wing = WING.map(|(x, z)| (side * x, z));
            slab(space, &pose, &wing, 2.4, finish);
            for f in [0.3, 0.55, 0.8] {
                let along = |f: f32, a: (f32, f32), b: (f32, f32)| {
                    let (x, z) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                    pose.place([side * x, 2.8, z])
                };
                let spar = [along(f, WING[0], WING[2]), along(f, WING[4], WING[3])];
                space.line(&spar, 0.34, 0.9, finish.ink);
            }
            let tip = pose.moved([side * 76., 0., -53.]);
            let pod = [(0., 25.), (3.6, 17.), (3.6, -13.), (1.5, -17.)];
            let muted = Finish {
                ink: Ink::Muted,
                ..finish
            };
            space.lathe(&tip, &pod, 6, muted);
            let beat = pulse((fract(6. * self.t) - 0.5) / 0.14);
            space.lamp(
                tip.place([0., 4., -4.]),
                5. + 3. * beat,
                0.3 + 0.3 * beat,
                Ink::Muted,
            );
        }
    }

    /// The nose with its probe, the fin, the canopy and the hatch.
    fn fittings(&self, space: &mut Space) {
        let nose = self.carried(2, 0.);
        loft(space, &nose, &NOSE, self.finish(2));
        let probe = [[0., 0., 104.], [0., 0., 120.]].map(|p| nose.place(p));
        space.line(&probe, 0.6, 1.4, Ink::Muted);
        // The fin is cut like a wing, and stood on edge.
        let fin = self.carried(3, 0.).turned([0., 0., 1.], PI / 2.);
        slab(space, &fin, &FIN, 2., self.finish(3));
        let canopy = self.carried(4, 0.).moved([0., 11., 0.]);
        let glass = Finish {
            ink: Ink::Muted,
            ..self.finish(4)
        };
        loft(space, &canopy, &CANOPY, glass);
        let hatch = self.carried(5, 0.).moved([0., 15.5, -27.]);
        space.block(&hatch, [9., 1.8, 17.], self.finish(5));
        for n in -2..=2 {
            let z = 6. * n as f32;
            let slat = [[-6., 2., z], [6., 2., z]].map(|p| hatch.place(p));
            space.line(&slat, 0.4, 1., Ink::Muted);
        }
    }

    /// The guide a piece slides on: a dashed line from its seat to where it is,
    /// with a stop at the seat.
    fn guides(&self, space: &mut Space, n: usize, piece: Piece) {
        let out = 1. - home(self.t, n);
        if out <= 0.02 {
            return;
        }
        space.part(Part::Hud, |space| {
            for side in sides(piece) {
                let seat = seat(piece, *side);
                let off = scale(guide(piece, *side), self.apart * out);
                const DASHES: usize = 6;
                let at = |f: f32| self.craft.place(add(seat, scale(off, f)));
                for dash in 0..DASHES {
                    let f = |by: f32| (dash as f32 + by) / DASHES as f32;
                    space.line(
                        &[at(f(0.1)), at(f(0.65))],
                        0.56 * out.sqrt(),
                        1.2,
                        Ink::Muted,
                    );
                }
                space.dot(at(0.), 3., 0.6, Ink::Muted);
            }
        });
    }

    /// The sparks a piece throws as it seats.
    fn sparks(&self, space: &mut Space, n: usize, piece: Piece) {
        let gone = (self.t - lands(n)) / 0.055;
        if !(0. ..1.).contains(&gone) {
            return;
        }
        let out = 1. - (1. - gone).powi(2);
        for (k, side) in sides(piece).iter().enumerate() {
            let seat = seat(piece, *side);
            space.lamp(
                self.craft.place(seat),
                16. * (1. - gone),
                0.6 * (1. - gone),
                Ink::Muted,
            );
            for spark in 0..SPARKS {
                let seed = |j: i32| hash((n * 40 + k * 20 + spark) as i32, j) - 0.5;
                let way = unit([seed(1), seed(2) + 0.35, seed(3)]);
                let long = 16. + 30. * (seed(4) + 0.5);
                let at = |f: f32| self.craft.place(add(seat, scale(way, long * f)));
                let tail = (out - 0.3).max(0.);
                space.line(&[at(tail), at(out)], 0.6 * (1. - gone), 1.4, Ink::Muted);
            }
        }
    }

    /// Dust that stands about the slip, and streams past in the burn.
    fn streaks(&self, space: &mut Space) {
        let burn = burn(self.t);
        space.part(Part::Atmosphere, |space| {
            for n in 0..STREAKS {
                let seed = |k: i32| hash(n as i32, k);
                // The burn carries every one a whole number of lengths on.
                let laps = 2. + (n % 3) as f32;
                let f = fract(seed(1) + self.t + laps * ramp(LIGHTS, CUTS + 0.05, self.t));
                let p = TAU * seed(2);
                let r = 48. + 44. * seed(3);
                let z = 150. - 300. * f;
                let long = 2. + 40. * burn;
                let at = |z: f32| self.slip.place([r * p.cos(), 0.8 * r * p.sin(), z]);
                let a = (0.3 + 0.24 * seed(4)) * ramp(0., 0.12, f) * ramp(1., 0.88, f);
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.line(&[at(z), at(z + long)], a, 1.3, ink);
            }
        });
    }

    /// Driven hard, every seam of the craft is being welded at once: sparks pour
    /// from them, and light jumps up to it from the plan.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 60, |spark, gone| {
            let piece = PIECES[spark.n % PIECES.len()];
            let side = sides(piece)[spark.n / PIECES.len() % sides(piece).len()];
            let way = unit([1, 2, 3].map(|k| spark.seed(k) - 0.5));
            let off = scale(way, (24. + 34. * spark.seed(4)) * gone);
            let at = self.craft.place(add(seat(piece, side), off));
            add(at, [0., 30. * gone * gone, 0.])
        });
        for piece in PIECES {
            for side in sides(piece) {
                let at = self.craft.place(seat(piece, *side));
                let beat = strain::beats(5. * self.t + 0.17 * seat(piece, *side)[2], 2);
                let a = self.load * (0.16 + 0.34 * beat);
                space.inside(|space| space.lamp(at, 9. + 5. * beat, a, Ink::Muted));
            }
        }
        strain::arcs(space, self.t, self.load, |strike| {
            let piece = PIECES[strike.pick(1, PIECES.len())];
            let side = sides(piece)[strike.pick(2, sides(piece).len())];
            let edge = if strike.seed(3) < 0.5 { -88. } else { 88. };
            let post = [edge, -PLAN, 200. * strike.seed(4) - 100.];
            (self.slip.place(post), self.craft.place(seat(piece, side)))
        });
    }
}

/// The way a piece is pulled off the craft and how far, on the `side` it is.
fn guide(piece: Piece, side: f32) -> V3 {
    match piece {
        Piece::Engines => [side * 9., -4., -42.],
        Piece::Wings => [side * 17., 0., -6.],
        Piece::Nose => [0., 0., 25.],
        Piece::Fin => [0., 34., -22.],
        Piece::Canopy => [0., 38., 14.],
        Piece::Hatch => [0., 56., -4.],
    }
}

/// Where on the craft a piece seats.
fn seat(piece: Piece, side: f32) -> V3 {
    match piece {
        Piece::Engines => [side * ENGINE, -1., -30.],
        Piece::Wings => [side * 18., 0., -14.],
        Piece::Nose => [0., 0., 53.],
        Piece::Fin => [0., 11., -56.],
        Piece::Canopy => [0., 12., 26.],
        Piece::Hatch => [0., 15., -27.],
    }
}

/// The sides a piece comes on: both, or the middle alone.
fn sides(piece: Piece) -> &'static [f32] {
    match piece {
        Piece::Engines | Piece::Wings => &[-1., 1.],
        Piece::Nose | Piece::Fin | Piece::Canopy | Piece::Hatch => &[0.],
    }
}

/// When piece `n` reaches its seat.
fn lands(n: usize) -> f32 {
    FITS + STAGGER * n as f32 + TAKES
}

/// How far home piece `n` is: 0 at the end of its guide, 1 in its seat.
fn home(t: f32, n: usize) -> f32 {
    let came = clamp((t - lands(n) + TAKES) / TAKES);
    // The last piece on is the first one off.
    let off = STRIPS + LOOSENS * (PIECES.len() - 1 - n) as f32;
    let went = ramp(off, off + 0.1, t);
    // It draws back a little, then runs in and is stopped by its seat.
    let ran = came * came * (2.4 * came - 1.4);
    ran.min(1.) * (1. - went)
}

/// How freshly piece `n` has seated: 1 as it lands, gone soon after.
fn seated(t: f32, n: usize) -> f32 {
    let since = t - lands(n);
    ramp(-0.004, 0.002, since) * ramp(0.06, 0.01, since)
}

/// How hard the engines burn: a cough, then all of it, then cut.
fn burn(t: f32) -> f32 {
    let cough = 0.35 * pulse((t - LIGHTS) / 0.008);
    cough + ramp(LIGHTS + 0.02, LIGHTS + 0.06, t) * ramp(CUTS + 0.02, CUTS - 0.01, t)
}

/// How far the craft settles back on its slip before the engines push it off.
fn squat(t: f32) -> f32 {
    pulse((t - LIGHTS - 0.01) / 0.018)
}

/// A body through `stations`, eight faces round, with a line down each corner
/// and round each station.
fn loft(space: &mut Space, pose: &Pose, stations: &[Station], finish: Finish) {
    const SIDES: usize = 8;
    let at = |(z, wide, high): Station, n: usize| {
        let p = TAU * (n as f32 + 0.5) / SIDES as f32;
        pose.place([wide * p.cos(), high * p.sin(), z])
    };
    for pair in stations.windows(2) {
        let core = pose.place([0., 0., (pair[0].0 + pair[1].0) / 2.]);
        for n in 0..SIDES {
            let wall = [
                at(pair[0], n),
                at(pair[0], n + 1),
                at(pair[1], n + 1),
                at(pair[1], n),
            ];
            let out = outward(&wall, core);
            if !space.sees(wall[0], out) {
                continue;
            }
            space.face(&wall, out, finish.face, finish.ink);
            space.line(
                &[wall[3], wall[0], wall[1]],
                finish.edge,
                finish.width,
                finish.ink,
            );
        }
    }
}

/// A flat plate of the plan `outline`, as (across, along), `half` its thickness
/// either way.
fn slab(space: &mut Space, pose: &Pose, outline: &[(f32, f32)], half: f32, finish: Finish) {
    for side in [-1., 1.] {
        let flat: Vec<V3> = outline
            .iter()
            .map(|&(x, z)| pose.place([x, side * half, z]))
            .collect();
        space.plate(&flat, pose.aim([0., side, 0.]), finish);
    }
    let count = outline.len() as f32;
    let sum = outline.iter().fold((0., 0.), |s, p| (s.0 + p.0, s.1 + p.1));
    let core = pose.place([sum.0 / count, 0., sum.1 / count]);
    for (n, &(x, z)) in outline.iter().enumerate() {
        let (u, v) = outline[(n + 1) % outline.len()];
        let wall = [[x, -half, z], [u, -half, v], [u, half, v], [x, half, z]];
        let wall = wall.map(|p| pose.place(p));
        space.plate(&wall, outward(&wall, core), finish);
    }
}

/// The way the face `wall` looks, away from `core`.
fn outward(wall: &[V3; 4], core: V3) -> V3 {
    let normal = unit(cross(sub(wall[2], wall[0]), sub(wall[3], wall[1])));
    if dot(normal, sub(wall[0], core)) < 0. {
        scale(normal, -1.)
    } else {
        normal
    }
}

#[cfg(test)]
mod tests;
