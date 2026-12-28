//! Lexicon: three great drums, each faced with plates of a constructed
//! alphabet, roll past a reading gate. They are caught one at a time, left to
//! right, and the gate closes on the row they stopped at. The three plates in
//! it push out toward the viewer, their glyphs stand up off the metal, a sheet
//! of light reads across them, and the word is let go.
//!
//! A drum rolls a whole number of times between letting go and being caught, so
//! the plate it stops at is square to the gate and the loop has no seam. The
//! camera, the light and what hides what are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part, RUNE_POINTS, RUNE_STROKES},
    space::{Cover, Finish, Pose, Space, V3, add, scale},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The drums, the plates round each, and how far apart two drums stand.
const DRUMS: usize = 3;
const PLATES: usize = 13;
const PITCH: f32 = 55.;
/// A drum's radius to the back of its plates, and half a plate each way.
const DRUM: f32 = 122.;
const PLATE: V3 = [25., 27.6, 3.];
/// The whole turns each drum makes in a loop: the middle one rolls the other
/// way.
const ROLLS: [f32; DRUMS] = [2., -1., 1.];
/// When each drum is caught, and when each lets go again.
const CAUGHT: [f32; DRUMS] = [0.3, 0.385, 0.47];
const LETS_GO: [f32; DRUMS] = [0.86, 0.885, 0.91];
/// When the gate has closed, when the plates are out, the sweep of the light
/// across them, and when all of it starts to go back.
const GATED: (f32, f32) = (0.485, 0.525);
const OUT: (f32, f32) = (0.525, 0.6);
const READS: (f32, f32) = (0.6, 0.76);
const BACK: (f32, f32) = (0.79, 0.85);
/// How far a plate is pushed out, and how far its glyph then stands off it.
const PUSH: f32 = 13.;
const STANDS: f32 = 15.;
const MOTES: usize = 34;

pub(super) fn plot(g: &mut G) {
    let press = Press::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(press.covers());
    press.frame(&mut space);
    for drum in 0..DRUMS {
        press.drum(&mut space, drum);
    }
    press.gate(&mut space);
    press.light(&mut space);
    press.motes(&mut space);
    press.strain(&mut space);
    space.draw(g);
}

/// The machine at one instant.
struct Press {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The machine's own axes: X along the axle, Z out through the gate.
    body: Pose,
    /// How far each drum has rolled, in radians.
    rolled: [f32; DRUMS],
}

impl Press {
    /// `t` of the way through the loop. The review control at `m` slips the
    /// drums against one another, so the gate finds another word.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let swung = 0.33 * (q + 0.4).cos();
        // The gate is what stays in the middle of the view, not the axle.
        let body = Pose::FRONT
            .standing_at([-0.72 * DRUM * swung.sin(), -6., -74.])
            .turned([0., 1., 0.], swung)
            .turned([1., 0., 0.], -0.1 - 0.12 * (q + 1.2).sin());
        let slip = |drum: usize| m * TAU / PLATES as f32 * (drum as f32 + 1.);
        Self {
            t,
            load,
            body,
            rolled: core::array::from_fn(|drum| {
                // Under load the drums chatter against their brakes.
                let chatter = 0.05 * load * ((11. + 2. * drum as f32) * q).sin();
                TAU * ROLLS[drum] * travel(t, drum) + knock(t, drum) + slip(drum) + chatter
            }),
        }
    }

    /// The drums are solid enough to dim what stands behind them.
    fn covers(&self) -> Vec<Cover> {
        vec![Cover::Panel {
            pose: self.body.moved([0., 0., 45.]),
            half: (1.5 * PITCH + 6., 0.8 * DRUM),
        }]
    }

    /// Plate `k` of `drum`, `out` from the drum: its middle and its own axes,
    /// with how squarely it faces out of the gate.
    fn plate(&self, drum: usize, k: usize, out: f32) -> (Pose, f32) {
        let angle = self.rolled[drum] + TAU * k as f32 / PLATES as f32;
        let x = PITCH * (drum as f32 - 1.);
        let pose = self
            .body
            .turned([1., 0., 0.], angle)
            .moved([x, 0., DRUM + out]);
        (pose, angle.cos())
    }

    /// How far the plates in the gate are out, 0 to 1.
    fn out(&self) -> f32 {
        let gone = ramp(OUT.0, OUT.1, self.t);
        // They overshoot a little, like something on a spring.
        let spring = 0.12 * pulse((self.t - OUT.1) / 0.018);
        (gone + spring) * (1. - ramp(BACK.0, BACK.1, self.t))
    }

    /// Where the light is across the gate, in the machine's own X, and how
    /// bright it is.
    fn sweep(&self) -> (f32, f32) {
        let f = clamp((self.t - READS.0) / (READS.1 - READS.0));
        let on = ramp(0., 0.08, f) * ramp(1., 0.92, f);
        ((2. * f - 1.) * 1.62 * PITCH, on)
    }

    /// The cradle the axle lies in: two cheeks, a bed under the drums and the
    /// feet it stands on.
    fn frame(&self, space: &mut Space) {
        let finish = Finish {
            ink: Ink::Primary,
            face: 0.24,
            edge: 0.4,
            width: 1.,
        };
        for side in [-1., 1.] {
            let x = side * (1.5 * PITCH + 7.);
            let foot = |z: f32| self.body.place([x, DRUM + 24., z]);
            let hub = self.body.place([x, 0., 0.]);
            for z in [-52., 52.] {
                let leg = Pose::along(foot(z), hub);
                let long = DRUM + 24.;
                space.block(
                    &leg.moved([0., 0., 0.55 * long]),
                    [3., 3., 0.55 * long],
                    finish,
                );
            }
            let boss = self.body.turned([0., 1., 0.], side * PI / 2.);
            let boss = boss.moved([0., 0., 1.5 * PITCH + 2.]);
            let profile = [(17., 0.), (17., 7.), (9., 9.), (9., 14.), (0., 14.)];
            let finish = Finish {
                ink: Ink::Muted,
                ..finish
            };
            space.lathe(&boss, &profile, 12, finish);
        }
        space.part(Part::Plate, |space| {
            let bed = self.body.moved([0., DRUM + 27., 0.]);
            space.block(&bed, [1.5 * PITCH + 11., 3., 60.], finish);
        });
    }

    /// One drum: its end plates, and the plates of the alphabet round it.
    fn drum(&self, space: &mut Space, drum: usize) {
        self.ends(space, drum);
        let out = self.out();
        let held = held(self.t, drum);
        for k in 0..PLATES {
            let read = k == 0;
            let (pose, square) = self.plate(drum, k, if read { PUSH * out } else { 0. });
            if square < -0.2 {
                continue;
            }
            // A plate warms as it comes through the gate, and burns once held.
            let near = 0.5 * pulse(self.body_height(&pose) / 26.);
            let lit = if read { near.max(held) } else { near };
            let ink = if read && held > 0.5 {
                Ink::Muted
            } else {
                Ink::Primary
            };
            let finish = Finish {
                ink,
                face: 0.26 + 0.1 * lit,
                edge: 0.4 + 0.18 * lit,
                width: 1.1,
            };
            space.block(&pose, PLATE, finish);
            let inset = pose.moved([0., 0., PLATE[2] + 1.]);
            let finish = Finish {
                edge: 0.22 + 0.1 * lit,
                width: 0.8,
                ..finish
            };
            space.block(&inset, [20., 22.4, 1.], finish);
            let top = [0., 0., PLATE[2] + 2.4];
            if !space.sees(pose.place(top), pose.facing()) {
                continue;
            }
            let id = (5 * k + 4 * drum + 3) % RUNE_STROKES.len();
            let stands = if read { STANDS * out } else { 0. };
            glyph(space, &pose.moved(top), (16., stands), id, (lit, ink));
            for side in [-1., 1.] {
                let pin = pose.place([side * 22.5, 0., PLATE[2] + 0.5]);
                space.dot(pin, 2., 0.4, ink);
            }
        }
    }

    /// How far a pose stands above or below the middle of the gate.
    fn body_height(&self, pose: &Pose) -> f32 {
        let down = self.body.aim([0., 1., 0.]);
        let from = add(pose.at, scale(self.body.at, -1.));
        from[0] * down[0] + from[1] * down[1] + from[2] * down[2]
    }

    /// The end wall of an outer drum: a rim and the webs that carry it, which
    /// come into view as the camera swings.
    fn ends(&self, space: &mut Space, drum: usize) {
        let x = PITCH * (drum as f32 - 1.);
        let turned = self.body.turned([1., 0., 0.], self.rolled[drum]);
        // Only the outer wall of an outer drum is ever in the open.
        if x != 0. {
            let side = x.signum();
            let wall = x + side * PLATE[0];
            let at = |r: f32, p: f32| turned.place([wall, r * p.sin(), r * p.cos()]);
            let out = turned.aim([side, 0., 0.]);
            if !space.sees(at(0., 0.), out) {
                return;
            }
            for n in 0..PLATES {
                let p = |f: f32| TAU * (n as f32 - 0.5 + f) / PLATES as f32;
                let rim = [
                    at(DRUM, p(0.)),
                    at(DRUM, p(1.)),
                    at(0.78 * DRUM, p(1.)),
                    at(0.78 * DRUM, p(0.)),
                ];
                space.face(&rim, out, 0.24, Ink::Primary);
                space.line(&rim[..2], 0.44, 1.1, Ink::Primary);
                space.line(&rim[2..], 0.3, 0.9, Ink::Primary);
                let web = [
                    at(0.78 * DRUM, p(0.3)),
                    at(0.78 * DRUM, p(0.7)),
                    at(0.18 * DRUM, p(0.7)),
                    at(0.18 * DRUM, p(0.3)),
                ];
                space.face(&web, out, 0.14, Ink::Primary);
                space.line(&[web[0], web[3]], 0.24, 0.9, Ink::Primary);
            }
        }
    }

    /// The gate: two jaws that wait wide of the row and close on it, with a
    /// lamp at each end that burns while it is shut.
    fn gate(&self, space: &mut Space) {
        let shut = ramp(GATED.0, GATED.1, self.t) * (1. - ramp(BACK.0, BACK.1, self.t));
        let jolt = 1.6 * pulse((self.t - GATED.1) / 0.008);
        let high = 52. - 18. * shut - jolt;
        let deep = DRUM + 15.;
        let finish = Finish {
            ink: Ink::Muted,
            face: 0.3,
            edge: 0.5 + 0.1 * shut,
            width: 1.2,
        };
        let wide = 1.5 * PITCH;
        for side in [-1., 1.] {
            let jaw = self.body.moved([0., side * high, deep]);
            space.block(&jaw, [wide, 2.6, 4.], finish);
            for n in -7..=7 {
                let x = 11.6 * n as f32;
                let long = if n % 5 == 0 { 5.5 } else { 3. };
                let tooth = [[x, 0., 4.4], [x, -side * long, 4.4]].map(|p| jaw.place(p));
                space.line(&tooth, 0.5, 1.2, Ink::Muted);
            }
            for end in [-1., 1.] {
                let at = jaw.place([end * wide, 0., 4.]);
                space.lamp(at, 5. + 4. * shut, 0.3 + 0.3 * shut, Ink::Muted);
                // The slides the jaws run on, up the front of the machine.
                let slide = [[end * wide, 0., deep], [end * wide, side * 74., deep - 24.]];
                space.part(Part::Hud, |space| {
                    space.line(&slide.map(|p| self.body.place(p)), 0.4, 1.4, Ink::Primary);
                });
            }
        }
    }

    /// The sheet of light that reads the word, and the word it has read: a rule
    /// that grows under each glyph as the light goes by.
    fn light(&self, space: &mut Space) {
        let (x, on) = self.sweep();
        if on > 0. {
            let deep = DRUM + PUSH + STANDS + 14.;
            let sheet = [
                [x, -37., deep],
                [x, 37., deep],
                [x, 37., DRUM],
                [x, -37., DRUM],
            ]
            .map(|p| self.body.place(p));
            space.sheet(&sheet, 0.5 * on, Ink::Primary);
            let blade = [sheet[0], sheet[1]];
            space.line(&blade, 0.18 * on, 8., Ink::Primary);
            space.line(&blade, 0.6 * on, 2., Ink::Primary);
            for end in blade {
                space.lamp(end, 8., 0.5 * on, Ink::Primary);
            }
        }
        let fades = 1. - ramp(BACK.0, BACK.1, self.t);
        if self.t < READS.0 {
            return;
        }
        for drum in 0..DRUMS {
            let home = PITCH * (drum as f32 - 1.);
            let read = clamp((x - home + 18.) / 36.);
            let at = |f: f32| {
                let z = DRUM + PUSH + STANDS;
                self.body.place([home + 36. * (f - 0.5), 24.5, z])
            };
            if read > 0. {
                space.line(&[at(0.), at(read)], 0.6 * fades, 2.2, Ink::Muted);
            }
        }
    }

    /// Flecks of metal that drift up through the machine and catch the light.
    fn motes(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            let (x, on) = self.sweep();
            for n in 0..MOTES {
                let seed = |k: i32| hash(n as i32, k);
                let up = fract(seed(1) + self.t * (1. + (n % 2) as f32));
                let at = [
                    190. * (seed(2) - 0.5) + 6. * (TAU * (self.t + seed(3))).sin(),
                    150. - 300. * up,
                    DRUM + 26. * (seed(4) - 0.2),
                ];
                let near = on * pulse((at[0] - x) / 16.);
                let a = (0.24 + 0.2 * seed(5) + 0.3 * near) * ramp(0., 0.1, up) * ramp(1., 0.9, up);
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(self.body.place(at), 1. + seed(6) + near, a, ink);
            }
        });
    }

    /// Driven hard, the press runs hot: letters lift off the drums and are gone,
    /// sparks fly from the gate, and light jumps between its jaws.
    fn strain(&self, space: &mut Space) {
        const LETTERS: usize = 15;
        for n in 0..LETTERS {
            let seed = |k: i32| hash(n as i32, k + 330);
            let gone = fract(3. * self.t + seed(1));
            let x = PITCH * ((n % DRUMS) as f32 - 1.) + 24. * (seed(2) - 0.5);
            let y = 150. * (seed(3) - 0.5) - 46. * gone;
            let deep = (DRUM * DRUM - (0.9 * y).powi(2)).max(0.).sqrt();
            let at = [x, y, deep + 12. + 40. * gone];
            let turn = (7. + 4. * seed(4), 1.2 * (seed(5) - 0.5) * gone);
            let a = 0.6 * self.load * (PI * gone).sin();
            space.rune(&self.body, at, turn, n, a, Ink::Muted);
        }
        strain::flung(space, self.t, self.load, 36, |spark, gone| {
            let side = if spark.n.is_multiple_of(2) { 1. } else { -1. };
            let x = 1.5 * PITCH * (2. * spark.seed(1) - 1.);
            let y = side * 44. + 60. * (spark.seed(2) - 0.5) * gone + 40. * gone * gone;
            let out = DRUM + 16. + (20. + 34. * spark.seed(3)) * gone;
            self.body.place([x, y, out])
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let jaw = |k: i32, y: f32| {
                let x = 1.4 * PITCH * (2. * strike.seed(k) - 1.);
                self.body.place([x, y, DRUM + 18.])
            };
            (jaw(1, -46.), jaw(2, 46.))
        });
    }
}

/// Glyph `id` on the plane of `pose`, `r` across, standing `tall` off it: a
/// scored line when it lies flat, and a solid letter with walls once it stands.
fn glyph(space: &mut Space, pose: &Pose, (r, tall): (f32, f32), id: usize, (lit, ink): (f32, Ink)) {
    let stops = RUNE_STROKES[id];
    let at = |n: usize, z: f32| {
        let [x, y] = RUNE_POINTS[stops[n]];
        pose.place([r * x, r * y, z])
    };
    let score = |z: f32| (0..stops.len()).map(|n| at(n, z)).collect::<Vec<V3>>();
    if tall > 0.5 {
        for n in 1..stops.len() {
            let wall = [at(n - 1, 0.), at(n, 0.), at(n, tall), at(n - 1, tall)];
            space.sheet(&wall, 0.42, ink);
            space.line(&[wall[1], wall[2]], 0.34, 0.9, ink);
        }
        space.line(&score(0.), 0.26, 1., ink);
    }
    space.line(&score(tall), 0.18 * lit, 6.5, ink);
    space.line(&score(tall), 0.42 + 0.18 * lit, 1.5 + 0.9 * lit, ink);
}

/// How far `drum` has rolled from letting go to being caught, which it is from
/// the catch until it lets go again. It starts slowly and stops hard.
fn travel(t: f32, drum: usize) -> f32 {
    let took = CAUGHT[drum] + 1. - LETS_GO[drum];
    let gone = clamp(fract(t - LETS_GO[drum]) / took);
    0.55 * ramp(0., 1., gone) + 0.45 * gone * gone
}

/// The shake a drum takes as it is caught, in radians, dying away at once.
fn knock(t: f32, drum: usize) -> f32 {
    let since = t - CAUGHT[drum];
    if since <= 0. {
        return 0.;
    }
    0.075 * (-46. * since).exp() * (170. * since).sin() * ROLLS[drum].signum()
}

/// How firmly `drum` is held: 1 from its catch until it lets go.
fn held(t: f32, drum: usize) -> f32 {
    let caught = ramp(CAUGHT[drum] - 0.005, CAUGHT[drum] + 0.01, t);
    caught * (1. - ramp(LETS_GO[drum] - 0.02, LETS_GO[drum], t))
}

#[cfg(test)]
mod tests;
