//! Peristalsis: the view down a living gullet. The mouth of it widens, a lump
//! comes from behind the viewer and goes down, and the wall clenches shut after
//! it: a ring of folds that chases the lump round the bends in surges until it
//! is gone. The light it leaves at the bottom races back up the two nerve
//! cords, and the wall lets go.
//!
//! The whole wall is one function, [`Gullet::wall`], of how far down it is and
//! how far round. The rings, the folds, the cords and the hairs all read it, so
//! a clench carries everything on it. The tube is seen from inside, so what
//! hides the far end is the wall itself where the tube bends: each of a few
//! rings covers all that is behind it and outside its own opening. The camera
//! and the light are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, scale, unit},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The rings of the wall from the mouth down, and the sides of each.
const RINGS: usize = 23;
const SIDES: usize = 20;
/// How deep the mouth and the bottom stand on the stage.
const MOUTH: f32 = 100.;
const BOTTOM: f32 = -470.;
/// The tube's radius across and down, at rest, and the thickness of its lip.
const BORE: (f32, f32) = (62., 78.);
const LIP: f32 = 14.;
/// The folds the wall gathers into as it clenches.
const FOLDS: f32 = 7.;
/// The lump's radius, and when it sets out and is gone.
const LUMP: f32 = 45.;
const GOES: (f32, f32) = (0.07, 0.72);
/// The surges it goes in.
const SURGES: f32 = 4.;
/// How far behind the lump the wall clenches, as a share of the tube, and how
/// much of the tube the clench takes in.
const BEHIND: f32 = 0.2;
const GRIP: f32 = 0.085;
/// How far a full clench closes the tube. It stops short of shut, so the lump
/// still shows down the middle of the folds.
const TIGHTEST: f32 = 0.68;
/// When the light has run back to the mouth.
const HOME: f32 = 0.9;
const LAMPS: usize = 5;
const HAIRS: usize = 9;
const DRIFT: usize = 36;

pub(super) fn plot(g: &mut G) {
    let gullet = Gullet::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(gullet.covers());
    gullet.walls(&mut space);
    gullet.lip(&mut space);
    gullet.cords(&mut space);
    gullet.hairs(&mut space);
    gullet.lump(&mut space);
    gullet.bottom(&mut space);
    gullet.drift(&mut space);
    gullet.strain(&mut space);
    space.draw(g);
}

/// The gullet at one instant.
struct Gullet {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// How far the tube bends aside, which the review control sets.
    bend: f32,
    /// How far down the lump is: 0 at the mouth and 1 at the bottom.
    lump: f32,
}

impl Gullet {
    fn at(t: f32, m: f32, load: f32) -> Self {
        Self {
            t,
            load,
            bend: 1. + 0.5 * m,
            lump: descent(t),
        }
    }

    /// The middle of the tube `down` it: still at the mouth, and swinging wider
    /// the deeper it is.
    fn middle(&self, down: f32) -> V3 {
        let q = TAU * self.t;
        let loose = down.max(0.).powf(1.2) * self.bend;
        [
            128. * loose * (q + 3. * down).sin(),
            96. * loose * (q + 1.1 - 2.4 * down).cos(),
            MOUTH + (BOTTOM - MOUTH) * down,
        ]
    }

    /// How hard the wall is clenched `down` the tube: hardest just behind the
    /// lump, with a slow ripple when there is nothing to hold. The mouth is
    /// stiffer than the rest, so it still frames the clench inside it.
    fn clench(&self, down: f32) -> f32 {
        let grip = pulse((down - self.lump + BEHIND) / GRIP);
        let held = ramp(-0.1, 0.1, self.lump) * ramp(1.32, 1.12, self.lump);
        let hum = 0.05 + 0.05 * (TAU * (3. * down - 2. * self.t)).cos();
        // Under load it is in spasm: clenches run down it one after another.
        let hum = hum + 0.36 * self.load * strain::beats(2. * down - 5. * self.t, 3);
        let slack = 0.36 + 0.64 * ramp(0., 0.2, down);
        hum + (TIGHTEST - hum) * grip * held * slack
    }

    /// How far the wall stands out round the lump, and at the mouth as it opens
    /// for it.
    fn swell(&self, down: f32) -> f32 {
        let gape = ramp(0., 0.08, self.t) * ramp(0.24, 0.14, self.t) * pulse(down / 0.16);
        0.17 * pulse((down - self.lump) / 0.09) + 0.04 * gape
    }

    /// The wall `down` the tube and `p` round it, `reach` of the way out to it.
    /// Clenched, it draws in, gathers into folds and winds a little.
    fn wall(&self, down: f32, p: f32, reach: f32) -> V3 {
        self.lining(down, p, reach, 0.05 * (TAU * down * 11.).cos())
    }

    /// The wall with its rings standing `ridge` proud of it. The cords run over
    /// the rings rather than into every groove, so they read it with none.
    fn lining(&self, down: f32, p: f32, reach: f32, ridge: f32) -> V3 {
        let clench = self.clench(down);
        let folds = 0.6 * clench * (FOLDS * p + 5. * clench).cos();
        let open = (1. + ridge + self.swell(down)) * (1. - clench) * (1. + folds);
        let turn = p + 0.55 * clench;
        let middle = self.middle(down);
        add(
            middle,
            [
                BORE.0 * reach * open * turn.cos(),
                BORE.1 * reach * open * turn.sin(),
                0.,
            ],
        )
    }

    /// The rings that hide what the bends put behind them. Each covers all but
    /// its own opening.
    fn covers(&self) -> Vec<Cover> {
        let mut covers: Vec<Cover> = [0.12, 0.28, 0.44, 0.62]
            .into_iter()
            .map(|down| self.ring(down))
            .collect();
        let grip = self.lump - BEHIND;
        if (0.04..0.95).contains(&grip) {
            covers.push(self.ring(grip));
        }
        if self.lump_shown() > 0.5 {
            covers.push(Cover::Ball {
                at: self.middle(self.lump),
                r: 0.9 * LUMP,
            });
        }
        covers
    }

    fn ring(&self, down: f32) -> Cover {
        let open = 1. - self.clench(down);
        Cover::Ring {
            pose: Pose::FRONT.moved(self.middle(down)),
            inner: (0.55 * BORE.0 + 0.5 * BORE.1) * open,
            outer: 260.,
        }
    }

    /// How brightly the light running back up the tube shows `down` it.
    fn nerve(&self, down: f32) -> f32 {
        // Under load the cords fire without a rest.
        let train = 0.9 * self.load * strain::beats(2. * down + 6. * self.t, 6);
        let gone = (self.t - GOES.1) / (HOME - GOES.1);
        if !(0. ..1.).contains(&gone) {
            return train;
        }
        let run = pulse((down - 1.08 * (1. - gone)) / 0.1);
        (run * ramp(0., 0.1, gone) * ramp(1., 0.9, gone)).max(train)
    }

    /// How a mark `down` the tube is lifted against the stage's haze, so the
    /// depths still read.
    fn lift(down: f32) -> f32 {
        1. + 1.1 * ramp(0.15, 0.6, down)
    }

    /// The wall: a lit patch for each side of each ring, a line round the crest
    /// of every fold, and the fibres that run down between them.
    fn walls(&self, space: &mut Space) {
        let side = |n: usize| TAU * n as f32 / SIDES as f32;
        for ring in 0..RINGS {
            let down = |n: usize| (ring + n) as f32 / RINGS as f32;
            let lift = Self::lift(down(0));
            let glow = self.nerve(down(0));
            let tight = ramp(0.2, 0.7, self.clench(down(0)));
            for n in 0..SIDES {
                let patch = [
                    self.wall(down(0), side(n), 1.),
                    self.wall(down(0), side(n + 1), 1.),
                    self.wall(down(1), side(n + 1), 1.),
                    self.wall(down(1), side(n), 1.),
                ];
                let a = (0.27 + 0.1 * tight + 0.16 * glow) * lift;
                space.sheet(&patch, a, Ink::Primary);
                if n % 2 == ring % 2 {
                    let a = (0.17 + 0.22 * tight) * lift;
                    space.line(&[patch[0], patch[3]], a, 0.9, Ink::Primary);
                }
            }
            let ink = if glow > 0.5 { Ink::Muted } else { Ink::Primary };
            let a = (0.36 + 0.22 * tight.max(glow)) * lift;
            let crest = |f: f32| self.wall(down(0), TAU * f, 1.);
            space.curve((2 * SIDES, 6), crest, a, 1.1 + 0.6 * tight + glow, ink);
        }
    }

    /// The lip: the thick cut edge of the tube round its mouth, scored where the
    /// muscle runs.
    fn lip(&self, space: &mut Space) {
        const CUTS: usize = 34;
        let at = |n: usize, out: f32, back: f32| {
            let p = TAU * n as f32 / CUTS as f32;
            let [x, y, z] = self.wall(0., p, 1.);
            let lobe = out * (LIP + 2.6 * (FOLDS * p + TAU * self.t).cos());
            [x + lobe * p.cos(), y + lobe * p.sin(), z - back]
        };
        let glow = self.nerve(0.);
        for n in 0..CUTS {
            let (inner, crown, outer) = ((0., 0.), (0.45, -5.), (1., 6.));
            for ((a, back), (b, next), face) in [(inner, crown, 0.3), (crown, outer, 0.38)] {
                let plate = [
                    at(n, a, back),
                    at(n + 1, a, back),
                    at(n + 1, b, next),
                    at(n, b, next),
                ];
                space.sheet(&plate, face + 0.1 * glow, Ink::Primary);
            }
            let rims = [(outer, 0.6, 1.8), (inner, 0.5, 1.2)];
            for ((out, back), a, width) in rims {
                let rim = [at(n, out, back), at(n + 1, out, back)];
                space.line(&rim, a, width, Ink::Primary);
            }
            let score = [at(n, 0.12, -1.5), at(n, 0.45, -5.2), at(n, 0.9, 4.)];
            space.line(&score, 0.32, 0.9, Ink::Primary);
        }
    }

    /// The two nerve cords, one down each side of the tube, with the lamps that
    /// run along them.
    fn cords(&self, space: &mut Space) {
        for side in [0.12 * PI, 1.12 * PI] {
            let along = |f: f32| self.lining(f, side, 0.92, 0.);
            const PIECES: usize = 40;
            for n in 0..PIECES {
                let f = |n: usize| n as f32 / PIECES as f32;
                let glow = self.nerve(f(n));
                let a = (0.52 + 0.4 * glow) * Self::lift(f(n));
                let width = 3. + 2. * glow;
                space.line(&[along(f(n)), along(f(n + 1))], a, width, Ink::Muted);
            }
            for lamp in 0..LAMPS {
                let f = fract(self.t + lamp as f32 / LAMPS as f32);
                let a = 0.6 * (PI * f).sin() * Self::lift(f);
                space.lamp(along(f), 8., a, Ink::Muted);
            }
            let gone = (self.t - GOES.1) / (HOME - GOES.1);
            if (0. ..1.).contains(&gone) {
                let f = clamp(1.08 * (1. - gone));
                let a = Self::lift(f) * ramp(0., 0.1, gone) * ramp(1., 0.9, gone);
                space.lamp(along(f), 17., 0.6 * a, Ink::Muted);
            }
        }
    }

    /// The hairs that stand off the wall, which lean after the lump as it goes
    /// by.
    fn hairs(&self, space: &mut Space) {
        for ring in 0..9 {
            let down = (ring as f32 + 0.5) * 2. / RINGS as f32;
            let swept = pulse((down - self.lump - 0.06) / 0.14);
            for n in 0..HAIRS {
                let seed = |k: i32| hash((ring * HAIRS + n) as i32, k);
                let p = TAU * (n as f32 + 0.7 * seed(1)) / HAIRS as f32;
                let sway = 0.1 * (2. * TAU * self.t + TAU * seed(2)).sin();
                let foot = self.wall(down, p, 0.99);
                let tip = self.wall(down + 0.008, p + 0.5 * sway, 0.86 - 0.06 * seed(3));
                let lean = [0., 0., -26. * swept];
                let a = (0.36 + 0.24 * swept) * Self::lift(down);
                let ink = if n % 3 == 0 { Ink::Muted } else { Ink::Primary };
                space.line(&[foot, add(tip, lean)], a, 1.1, ink);
                if n % 3 == 0 {
                    space.dot(add(tip, lean), 2.4, a, ink);
                }
            }
        }
    }

    /// How much of the lump shows: it fades in past the viewer's shoulder.
    fn lump_shown(&self) -> f32 {
        let [.., z] = self.middle(self.lump);
        ramp(200., 140., z) * ramp(1.06, 0.98, self.lump)
    }

    /// The lump: a rough ball that tumbles as the wall drives it, with a glow
    /// inside.
    fn lump(&self, space: &mut Space) {
        let shown = self.lump_shown();
        if shown <= 0. {
            return;
        }
        let lift = Self::lift(self.lump);
        let at = self.middle(self.lump);
        let pose = Pose::FRONT
            .moved(at)
            .turned(unit([1., 0.3, 0.2]), -2.6 * PI * self.lump)
            .turned([0., 0., 1.], 0.7);
        // The grip behind it squeezes it long as each surge begins.
        const STEPS: usize = 7;
        let profile: Vec<(f32, f32)> = (0..=STEPS)
            .map(|n| {
                let (sin, cos) = (PI * n as f32 / STEPS as f32).sin_cos();
                let rough = 1. + 0.09 * (hash(n as i32, 11) - 0.5) * 2.;
                (LUMP * sin * rough, -LUMP * cos)
            })
            .collect();
        let finish = Finish {
            ink: Ink::Muted,
            face: 0.34 * shown * lift,
            edge: 0.46 * shown * lift,
            width: 1.2,
        };
        space.lathe(&pose, &profile, 11, finish);
        for n in 0..9 {
            let seed = |k: i32| hash(n, k);
            let (sin, cos) = (PI * seed(21)).sin_cos();
            let spot = scale(
                [
                    sin * (TAU * seed(22)).cos(),
                    sin * (TAU * seed(22)).sin(),
                    cos,
                ],
                LUMP,
            );
            if space.sees(pose.place(spot), pose.aim(spot)) {
                space.dot(pose.place(spot), 3.4, 0.5 * shown * lift, Ink::Muted);
            }
        }
        space.inside(|space| {
            space.lamp(at, 0.6 * LUMP, 0.34 * shown * lift, Ink::Muted);
        });
    }

    /// The bottom of the tube: a dim light that flares as the lump reaches it.
    fn bottom(&self, space: &mut Space) {
        let flare = ramp(GOES.1 - 0.05, GOES.1, self.t) * (1. - ramp(GOES.1, 0.86, self.t));
        let at = self.middle(1.);
        space.lamp(at, 44. + 34. * flare, 0.9 + 1.1 * flare, Ink::Muted);
        for n in 0..3 {
            let gone = (self.t - GOES.1 + 0.03 - 0.02 * n as f32) / 0.1;
            if (0. ..1.).contains(&gone) {
                let pose = Pose::FRONT.moved(at);
                let a = 1.7 * (1. - gone);
                space.arc(&pose, (90. * gone, 1.), (0., TAU), a, 3., Ink::Muted);
            }
        }
    }

    /// Motes adrift in the bore, which the lump's wake carries down.
    fn drift(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..DRIFT {
                let seed = |k: i32| hash(n as i32, k);
                let down = fract(seed(1) + self.t * (1. + (n % 2) as f32));
                let at = self.wall(down, TAU * seed(2), 0.2 + 0.6 * seed(3));
                let a = 0.55 * (PI * down).sin() * Self::lift(down);
                let ink = if n % 3 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(at, 1.6 + 1.4 * seed(4), a, ink);
            }
        });
    }

    /// Driven hard, the tube swallows nothing but light: it streams down the bore,
    /// and jumps across it from cord to cord.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 44, |mote, gone| {
            let p = TAU * (mote.seed(1) + 0.3 * gone);
            self.wall(0.85 * gone, p, 0.35 + 0.5 * mote.seed(2))
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let cord = |k: i32, side: f32| self.lining(0.5 * strike.seed(k), side * PI, 0.9, 0.);
            (cord(1, 0.12), cord(2, 1.12))
        });
    }
}

/// How far down the tube the lump is: from behind the viewer to past the
/// bottom, in surges.
fn descent(t: f32) -> f32 {
    let x = clamp((t - GOES.0) / (GOES.1 - GOES.0));
    let surged = x - 0.8 * (TAU * SURGES * x).sin() / (TAU * SURGES);
    -0.24 + 1.62 * surged
}

#[cfg(test)]
mod tests;
