//! Flux Bridge: two heavy magnets face each other across the panel, one close
//! to the viewer and one far off, and the field between them swells like a
//! barrel. Charges wind along its lines, crowd into the throat at each magnet
//! and are turned back. The magnets draw together until the field can hold no
//! more; then a bridge of light strikes from pole to pole, throws a ring out
//! through each throat, and kicks the magnets apart.
//!
//! Everything lies on one surface, [`Bottle::wide`]: the lines are drawn on it,
//! the charges wind close about it, and the rings of the strike run down it. The
//! camera, the light and what hides what are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, round, scale, sub},
    stage::{TAU, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The field's lines, and the radius of the barrel they make at its middle.
const LINES: usize = 14;
const BARREL: f32 = 66.;
/// The share of that radius a throat lets through.
const THROAT: f32 = 0.24;
/// How far past a throat the lines are drawn, as a share of the way to it.
const PAST: f32 = 1.27;
/// How far from the middle each magnet stands, and what the review control and
/// the draw before the strike change it by.
const POLE: f32 = 105.;
const THROW: f32 = 13.;
const DRAWS: f32 = 15.;
/// When the magnets start to draw in, when the bridge strikes and when it is
/// spent.
const TIGHTENS: f32 = 0.28;
const STRIKES: f32 = 0.55;
const SPENT: f32 = 0.74;
const CHARGES: usize = 18;
const DUST: usize = 32;

pub(super) fn plot(g: &mut G) {
    let bottle = Bottle::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(bottle.covers());
    bottle.barrel(&mut space);
    bottle.lines(&mut space);
    for side in [-1., 1.] {
        bottle.magnet(&mut space, side);
    }
    for n in 0..CHARGES {
        bottle.charge(&mut space, n);
    }
    bottle.strike(&mut space);
    bottle.dust(&mut space);
    bottle.strain(&mut space);
    space.draw(g);
}

/// The magnets and the field between them at one instant.
struct Bottle {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The bottle's middle, its Z axis running from the near pole to the far.
    pose: Pose,
    /// How far from the middle each magnet stands.
    pole: f32,
    /// How far the field is squeezed, and how strongly the bridge burns.
    tight: f32,
    lit: f32,
}

impl Bottle {
    /// `t` of the way through the loop. The review control at `m` sets the
    /// magnets further apart.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let tight = ramp(TIGHTENS, STRIKES - 0.02, t) * ramp(STRIKES + 0.03, STRIKES, t);
        let since = t - STRIKES;
        let kick = if since > 0. {
            13. * (-13. * since).exp() * (30. * since).sin()
        } else {
            0.
        };
        // One end is kept near the viewer, and the whole rocks about its middle.
        let far = [
            0.5 + 0.1 * (q + 0.6).sin(),
            -0.8,
            -0.5 - 0.16 * (q - 0.5).cos(),
        ];
        Self {
            t,
            load,
            pose: Pose::along([0.; 3], far).standing_at([3., 1., -8.]),
            pole: POLE + THROW * m - DRAWS * tight + kick + 2.6 * load * (13. * q).sin(),
            tight,
            lit: ramp(STRIKES - 0.004, STRIKES + 0.006, t)
                * ramp(SPENT, STRIKES + 0.03, t).powf(0.7),
        }
    }

    fn covers(&self) -> Vec<Cover> {
        [-1., 1.]
            .map(|side| Cover::Ring {
                pose: self.pose.moved([0., 0., side * self.pole]),
                inner: 17.,
                outer: 42.,
            })
            .to_vec()
    }

    /// How wide the field is at `f` of the way from the middle to a magnet: a
    /// barrel that narrows into each throat and flares again past it.
    fn wide(&self, f: f32) -> f32 {
        let off = f.abs();
        let share = if off < 1. {
            THROAT + (1. - THROAT) * (0.5 * PI * f).cos().powi(2)
        } else {
            THROAT + 1.7 * (off - 1.).powf(1.4)
        };
        // Under load the field ripples from end to end.
        let ripple = 0.12 * self.load * (3. * PI * f - 6. * TAU * self.t).sin();
        BARREL * share * (1. + ripple + 0.16 * self.tight - 0.12 * self.lit)
    }

    /// The stage's point at `f` along the bottle, `share` of the field's width
    /// out at `angle`.
    fn place(&self, f: f32, share: f32, angle: f32) -> V3 {
        self.pose
            .place(round(share * self.wide(f), angle, f * self.pole))
    }

    /// The angle line `n` runs at: the field is twisted, and turns as one.
    fn bearing(&self, n: usize, f: f32) -> f32 {
        TAU * (n as f32 / LINES as f32 + self.t) + (0.7 + 0.5 * self.tight) * f
    }

    /// The barrel itself: a thin skin between its lines, brighter as the field
    /// tightens and when the bridge lights it from inside.
    fn barrel(&self, space: &mut Space) {
        const STEPS: usize = 14;
        let a = 0.12 + 0.1 * self.tight + 0.16 * self.lit;
        for n in 0..LINES {
            for step in 0..STEPS {
                let f = |step: usize| 2. * step as f32 / STEPS as f32 - 1.;
                let (low, high) = (f(step), f(step + 1));
                let cell = [
                    self.place(low, 1., self.bearing(n, low)),
                    self.place(low, 1., self.bearing(n + 1, low)),
                    self.place(high, 1., self.bearing(n + 1, high)),
                    self.place(high, 1., self.bearing(n, high)),
                ];
                let ink = if n.is_multiple_of(7) {
                    Ink::Muted
                } else {
                    Ink::Primary
                };
                space.sheet(&cell, a, ink);
            }
        }
    }

    /// The field's lines, from the plume past one throat to the plume past the
    /// other, with a brighter length that runs along each.
    fn lines(&self, space: &mut Space) {
        const STEPS: usize = 26;
        for n in 0..LINES {
            let ink = if n.is_multiple_of(7) {
                Ink::Muted
            } else {
                Ink::Primary
            };
            let at = |step: usize| {
                let f = PAST * (2. * step as f32 / STEPS as f32 - 1.);
                (f, self.place(f, 1., self.bearing(n, f)))
            };
            for step in (0..STEPS).step_by(2) {
                let points = [at(step), at(step + 1), at(step + 2)];
                let f = points[1].0;
                let past = ramp(PAST, 1., f.abs());
                let run = pulse((f - self.runner(n)) / 0.2);
                let a = (0.34 + 0.1 * self.tight + 0.26 * run) * past;
                let line = points.map(|(_, p)| p);
                space.line(&line, a, 1. + 0.9 * run, ink);
            }
        }
    }

    /// Where along line `n` its bright length is now.
    fn runner(&self, n: usize) -> f32 {
        let way = if n.is_multiple_of(2) { 1. } else { -1. };
        let along = (hash(n as i32, 1) + 2. * self.t).fract();
        way * 1.7 * (2. * along - 1.)
    }

    /// One magnet: a wound bobbin with a wide flange at each end, the pole piece
    /// it is wound on, and a cut stone at the back of that.
    fn magnet(&self, space: &mut Space, side: f32) {
        // Its own Z axis runs out of the bottle, away from the middle.
        let turn = if side > 0. { 0. } else { PI };
        let pose = self
            .pose
            .moved([0., 0., side * self.pole])
            .turned([1., 0., 0.], turn);
        // The far one is lifted out of the haze it stands in.
        let clear = if side > 0. { 1.5 } else { 1. };
        let iron = Finish {
            ink: Ink::Primary,
            face: 0.36 * clear,
            edge: 0.46 * clear,
            width: 1.1,
        };
        for (from, to) in [(-14., -9.), (9., 14.)] {
            let flange = [(18., from), (42., from), (42., to), (18., to)];
            space.lathe(&pose, &flange, 20, iron);
        }
        let hot = (0.4 * self.tight + self.lit).min(1.);
        let wire = Finish {
            ink: Ink::Muted,
            face: (0.26 + 0.14 * hot) * clear,
            edge: (0.36 + 0.2 * hot) * clear,
            width: 1.2,
        };
        let winding = [
            (34., -9.),
            (37., -6.),
            (34., -3.),
            (37., 0.),
            (34., 3.),
            (37., 6.),
            (34., 9.),
        ];
        space.lathe(&pose, &winding, 20, wire);
        // Bolts round each flange, so its turn can be seen.
        for n in 0..8 {
            let p = TAU * n as f32 / 8.;
            for (z, way) in [(-14.4, -1.), (14.4, 1.)] {
                let at = pose.place(round(30., p, z));
                if space.sees(at, scale(pose.facing(), way)) {
                    space.dot(at, 3., 0.5 * clear, Ink::Primary);
                }
            }
        }
        for z in [-14.6, 14.6] {
            let glow = (0.4 + 0.2 * hot) * clear;
            space.arc(&pose, (18., z), (0., TAU), glow, 1.6, Ink::Muted);
        }
    }

    /// Where charge `n` is at the moment `t`: it winds about its own line, tight
    /// and fast in a throat, wide and slow in the barrel, and is turned back
    /// before it can leave.
    fn wound(&self, n: usize, t: f32) -> V3 {
        let seed = |k: i32| hash(n as i32, k);
        // As the magnets draw in, every charge is driven twice more across.
        let driven = 2. * ramp(TIGHTENS, STRIKES, t);
        let trips = 2. + (n % 3) as f32;
        let f = (0.8 + 0.18 * seed(1)) * (TAU * (seed(2) + trips * t + driven)).sin();
        let share = 0.34 + 0.6 * seed(3);
        let line = TAU * (seed(4) + t) + 0.7 * f;
        let middle = round(share * self.wide(f), line, f * self.pole);
        let gyre = 1.8 + 6.5 * self.wide(f) / BARREL;
        let wind = TAU * (seed(5) + 17. * t) + 5. * f;
        self.pose.place(add(middle, round(gyre, wind, 0.)))
    }

    /// One charge and the coil of light it leaves.
    fn charge(&self, space: &mut Space, n: usize) {
        let ink = if n.is_multiple_of(3) {
            Ink::Muted
        } else {
            Ink::Primary
        };
        const TAIL: usize = 22;
        let points: [V3; TAIL + 1] =
            core::array::from_fn(|k| self.wound(n, self.t - 0.0017 * k as f32));
        for k in (0..TAIL).step_by(2) {
            let fade = 1. - k as f32 / TAIL as f32;
            space.line(&points[k..k + 3], 0.56 * fade, 1.5, ink);
        }
        space.lamp(points[0], 6.5, 0.6, ink);
    }

    /// The strike: a braid of light from pole to pole, a ring thrown each way
    /// down the barrel and out of its throat, and a burst at either end.
    fn strike(&self, space: &mut Space) {
        // It reaches out from both poles before it closes.
        let reach = ramp(STRIKES - 0.09, STRIKES, self.t);
        let live = self
            .lit
            .max(0.75 * reach * ramp(STRIKES + 0.01, STRIKES, self.t))
            // Under load the bridge stands the whole time.
            .max(0.7 * self.load);
        if live > 0.01 {
            const STEPS: usize = 30;
            for strand in 0..4 {
                let own = 1.9 * strand as f32;
                let at = |step: usize| {
                    let f = 2. * step as f32 / STEPS as f32 - 1.;
                    let q = TAU * self.t;
                    let loose = 13. * (1. - f * f);
                    let x = (9. * f + own + 19. * q).sin() + 0.6 * (23. * f - own + 41. * q).sin();
                    let y = (11. * f - own + 23. * q).cos() + 0.6 * (19. * f + own - 37. * q).cos();
                    (
                        f,
                        self.pose
                            .place([loose * x, loose * y, 1.04 * f * self.pole]),
                    )
                };
                for step in 0..STEPS {
                    let ((f, from), (_, to)) = (at(step), at(step + 1));
                    // Before it strikes, only the ends of it are there.
                    if f.abs() < 1. - 1.05 * reach.max(self.load) {
                        continue;
                    }
                    let ends = [from, to];
                    let ink = if strand % 2 == 0 {
                        Ink::Muted
                    } else {
                        Ink::Primary
                    };
                    space.line(&ends, 0.16 * live, 9., ink);
                    space.line(&ends, 0.62 * live, 2., ink);
                }
            }
        }
        let gone = (self.t - STRIKES) / 0.2;
        if !(0. ..1.).contains(&gone) {
            return;
        }
        let out = 1. - (1. - gone).powi(2);
        for side in [-1., 1.] {
            for echo in 0..3 {
                let f = 1.34 * out - 0.12 * echo as f32;
                if f <= 0. {
                    continue;
                }
                let at = (1.06 * self.wide(f), side * f * self.pole);
                let a = 0.6 * (1. - gone) / (1. + 0.5 * echo as f32);
                space.arc(&self.pose, at, (0., TAU), a, 2.6 - gone, Ink::Muted);
            }
            let end = self.pose.place([0., 0., side * self.pole]);
            space.lamp(end, 20., 0.6 * self.lit, Ink::Muted);
        }
    }

    /// Dust about the bottle, drawn in as the field tightens and thrown off by
    /// the strike.
    fn dust(&self, space: &mut Space) {
        let thrown = pulse((self.t - STRIKES - 0.06) / 0.06);
        space.part(Part::Atmosphere, |space| {
            for n in 0..DUST {
                let seed = |k: i32| hash(n as i32, 30 + k);
                let r = 66. + 40. * seed(1) - 14. * self.tight + 16. * thrown;
                let p = TAU * (seed(2) + self.t);
                let z = 1.2 * POLE * (2. * seed(3) - 1.);
                let at = self.pose.place(round(r, p, z));
                let long = self.pose.aim([0., 0., 2. + 9. * thrown]);
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                let a = 0.26 + 0.26 * seed(4);
                space.line(&[sub(at, long), add(at, long)], a, 1.6, ink);
            }
        });
    }

    /// Driven hard, the bottle leaks: charges break out through the field, and
    /// the magnets strike at it.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 40, |charge, gone| {
            let f = 1.7 * charge.seed(1) - 0.85;
            let p = TAU * (charge.seed(2) + 0.12 * gone);
            let r = self.wide(f) + (16. + 30. * charge.seed(3)) * gone;
            self.pose.place(round(r, p, f * self.pole))
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let side = if strike.arc.is_multiple_of(2) {
                1.
            } else {
                -1.
            };
            let p = TAU * strike.seed(1);
            let rim = round(42., p, side * (self.pole - 14.));
            let f = 0.6 * side * strike.seed(2);
            (
                self.pose.place(rim),
                self.place(f, 1., p + 0.6 * strike.seed(3)),
            )
        });
    }
}

#[cfg(test)]
mod tests;
