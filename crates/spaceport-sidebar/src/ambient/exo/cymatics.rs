//! Cymatics: two horns sing at each other and hold a drop of liquid in the air
//! between them. The note climbs, and the drop rings with it: first three
//! lobes, then a star of five that turns itself inside out on every beat. At
//! the top of the note the five tips break away and swing round a crown of
//! nine small waves, and as it falls they drop home into the same five lobes.
//!
//! The drop is one surface, [`Drop::skin`], a ball with three standing waves
//! laid over it. A bead leaves and lands only on a beat that has its lobe drawn
//! right out, so the tip it breaks from is really there. The camera, the light
//! and what hides what are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, cross, dot, round, scale, sub, unit},
    stage::{TAU, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The drop's radius at rest, and the cells its skin is cut into.
const DROP: f32 = 53.;
const CELLS: (usize, usize) = (45, 14);
/// How many times in a loop the star turns inside out and back, and the crown.
const BEATS: f32 = 8.;
const CROWN_BEATS: f32 = 13.;
/// The lobes of the star, and with them the beads.
const LOBES: usize = 5;
/// When the beads break away and when they are home, each a whole beat of the
/// star, and how far round they swing: two lobes.
const LEAVES: f32 = 4. / BEATS;
const LANDS: f32 = 6. / BEATS;
const SWINGS: f32 = 2. * TAU / LOBES as f32;
/// A bead's radius, and how far out it swings.
const BEAD: f32 = 7.4;
const ORBIT: f32 = 90.;
/// How far from the middle each horn's mouth stands.
const MOUTH: f32 = 86.;
const RIPPLES: usize = 7;
const MIST: usize = 40;

pub(super) fn plot(g: &mut G) {
    let drop = Drop::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(drop.covers());
    drop.horns(&mut space);
    drop.field(&mut space);
    drop.body(&mut space);
    drop.trace(&mut space);
    drop.beads(&mut space);
    drop.mist(&mut space);
    drop.strain(&mut space);
    space.draw(g);
}

/// The drop and its horns at one instant.
struct Drop {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The horns' frame, whose Y axis runs from one to the other.
    stand: Pose,
    /// The drop's own axes: its star lies square to Z.
    pose: Pose,
    /// How far each standing wave draws the skin out now, as a share of the
    /// drop's radius: the three lobes, the star and the crown.
    waves: [f32; 3],
}

impl Drop {
    /// `t` of the way through the loop. The review control at `m` feeds the
    /// crown, which breaks the star's lobes in two.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let stand = Pose::FRONT
            .turned([0., 0., 1.], 0.07 * (q + 2.).sin())
            .turned([1., 0., 0.], 0.2 + 0.1 * q.cos());
        let pose = Pose::FRONT
            .turned([0., 1., 0.], 0.62 * (q - 0.7).sin())
            .turned([1., 0., 0.], 0.5 * (q + 0.5).cos())
            .turned([0., 0., 1.], PI / 10. + q / LOBES as f32);
        let hold = |from: f32, up: f32, down: f32, to: f32| ramp(from, up, t) * ramp(to, down, t);
        let three = 0.24 * hold(0.05, 0.13, 0.17, 0.27) * (6. * q).cos();
        // The star is at its longest as the beads break from it and come home.
        let away = 0.62 * hold(LEAVES, LEAVES + 0.05, LANDS - 0.05, LANDS);
        let star = 0.44 * hold(0.18, 0.44, LANDS + 0.02, 0.97) * (1. - away) * (BEATS * q).cos();
        let crown = (0.13 * hold(LEAVES - 0.03, 0.58, 0.68, LANDS + 0.04) + 0.11 * m)
            * (CROWN_BEATS * q).cos();
        // Under load the note is never let go, and the skin breaks into chop.
        let three = three + 0.1 * load * (11. * q).cos();
        let star = star + 0.17 * load * (BEATS * q).cos();
        let crown = crown + 0.16 * load * (17. * q).cos();
        Self {
            t,
            load,
            stand,
            pose,
            waves: [three, star, crown],
        }
    }

    /// The drop dims what is behind it. A lobe is thin, so only the middle does.
    fn covers(&self) -> Vec<Cover> {
        vec![Cover::Ball {
            at: [0.; 3],
            r: 0.78 * DROP,
        }]
    }

    /// The skin at `down` from the drop's own axis and `about` it, on the stage.
    fn skin(&self, down: f32, about: f32) -> V3 {
        let (sin, cos) = down.sin_cos();
        let [three, star, crown] = self.waves;
        let lobes = three * sin.powi(3) * (3. * about).cos()
            + star * sin.powi(4) * (LOBES as f32 * about).cos()
            + crown * sin.powi(6) * (9. * about - TAU * self.t / LOBES as f32).cos();
        // What the lobes take is taken from its depth, so the drop flattens.
        let flat = 1. - 0.5 * star.abs() - 0.3 * three.abs();
        let r = DROP * (1. + lobes);
        self.pose.place(round(r * sin, about, DROP * flat * cos))
    }

    /// How strongly the horns are singing: the note climbs, holds and falls.
    fn note(&self) -> f32 {
        (ramp(0.02, 0.42, self.t) * ramp(0.98, 0.76, self.t)).max(0.9 * self.load)
    }

    /// The two horns: a flared bell, a stepped throat and the driver behind it.
    /// The disc in each mouth shakes with the note.
    fn horns(&self, space: &mut Space) {
        let note = self.note();
        for side in [-1., 1.] {
            let back = self.stand.turned([1., 0., 0.], -side * PI / 2.);
            let horn = back.moved([0., 0., MOUTH]);
            let finish = Finish {
                ink: Ink::Primary,
                face: 0.26,
                edge: 0.46,
                width: 1.1,
            };
            let bell = [(44., 0.), (43., 5.), (28., 11.), (17., 18.)];
            space.lathe(&horn, &bell, 20, finish);
            let driver = [(25., 19.), (25., 27.), (14., 29.)];
            let finish = Finish {
                ink: Ink::Muted,
                face: 0.26,
                ..finish
            };
            space.lathe(&horn, &driver, 14, finish);
            let shake = 1.6 * note * (40. * TAU * self.t).sin();
            for (r, a) in [(40., 0.56), (28., 0.3), (16., 0.5)] {
                let a = a * (0.6 + 0.4 * note);
                let z = shake - 0.1 * (44. - r);
                space.arc(&horn, (r, z), (0., TAU), a, 1.2, Ink::Muted);
            }
            let cone: Vec<V3> = (0..20)
                .map(|n| horn.place(round(41., TAU * n as f32 / 20., 0.)))
                .collect();
            space.sheet(&cone, 0.18 + 0.12 * note, Ink::Muted);
        }
    }

    /// The standing sound: rings that leave each mouth, draw in round the drop
    /// and are gone where the two meet.
    fn field(&self, space: &mut Space) {
        let note = 0.25 + 0.75 * self.note();
        space.part(Part::Atmosphere, |space| {
            for side in [-1., 1.] {
                let out = self.stand.turned([1., 0., 0.], -side * PI / 2.);
                for n in 0..RIPPLES {
                    let f = (n as f32 / RIPPLES as f32 + 4. * self.t).fract();
                    let z = MOUTH * (1. - f);
                    // Wider in the middle, where it has to pass the drop.
                    let r = 40. + 30. * ramp(0., 1., f);
                    let a = 0.42 * note * ramp(0., 0.1, f) * ramp(1., 0.5, f);
                    space.arc(&out, (r, z), (0., TAU), a, 1., Ink::Primary);
                }
            }
        });
    }

    /// The drop: its skin in lit cells, ruled round so its lobes read, with a
    /// gleam where it throws the light back.
    fn body(&self, space: &mut Space) {
        let (about, down) = CELLS;
        let ring = |j: usize| -> Vec<V3> {
            let down = PI * (j as f32 + 0.02) / (down as f32 + 0.04);
            (0..about)
                .map(|i| self.skin(down, TAU * i as f32 / about as f32))
                .collect()
        };
        let rings: Vec<Vec<V3>> = (0..=down).map(ring).collect();
        // Halfway between the light and the eye: where a wet skin gleams.
        let shine = unit([-0.442, -0.663, 1.604]);
        for j in 0..down {
            for i in 0..about {
                let next = (i + 1) % about;
                let cell = [
                    rings[j][i],
                    rings[j][next],
                    rings[j + 1][next],
                    rings[j + 1][i],
                ];
                let out = unit(cross(sub(cell[2], cell[0]), sub(cell[1], cell[3])));
                let out = if dot(out, sub(cell[0], [0.; 3])) < 0. {
                    scale(out, -1.)
                } else {
                    out
                };
                if !space.sees(cell[0], out) {
                    continue;
                }
                let gleam = dot(out, shine).max(0.).powi(18);
                space.face(&cell, out, 0.36 + 0.5 * gleam, Ink::Primary);
                if j % 2 == 1 {
                    // The belt carries the star, so it is ruled the brightest.
                    let belt = pulse((j as f32 - down as f32 / 2.) / 2.2);
                    let a = 0.3 + 0.3 * belt + 0.2 * gleam;
                    space.line(&cell[..2], a, 0.8 + 0.7 * belt, Ink::Primary);
                }
            }
        }
        // Its heart, where the sound is held.
        let beat = 0.5 + 0.5 * (BEATS * TAU * self.t).cos();
        let glow = self.note() * beat;
        let heart = self.pose.turned([0., 1., 0.], 2. * TAU * self.t);
        space.inside(|space| {
            let finish = Finish {
                ink: Ink::Muted,
                face: 0.24 + 0.16 * glow,
                edge: 0.4 + 0.2 * glow,
                width: 1.1,
            };
            space.gem(&heart, 10. + 4. * glow, finish);
        });
    }

    /// The second trace: the same waves drawn as a wire round the drop, which
    /// turns the other way.
    fn trace(&self, space: &mut Space) {
        let back = 2. + 1. / LOBES as f32;
        let hoop = self.pose.turned([0., 0., 1.], -back * TAU * self.t);
        let [three, star, crown] = self.waves;
        let at = |f: f32| {
            let p = TAU * f;
            let r = 82. - 26. * (star * (5. * p).cos() + three * (3. * p).cos())
                + 40. * crown * (9. * p).cos();
            hoop.place(round(r, p, 0.))
        };
        space.part(Part::Hud, |space| {
            space.curve((90, 3), at, 0.5, 1.2, Ink::Muted);
        });
    }

    /// The five beads: thrown from the tips of the star, round, and home.
    fn beads(&self, space: &mut Space) {
        let gone = (self.t - LEAVES) / (LANDS - LEAVES);
        if !(0. ..1.).contains(&gone) {
            return;
        }
        for lobe in 0..LOBES {
            let (at, r) = self.bead(lobe, gone);
            let pose = self.pose.standing_at(at).turned([1., 0., 0.], 1.1);
            let finish = Finish {
                ink: Ink::Muted,
                face: 0.42,
                edge: 0.42,
                width: 0.9,
            };
            space.gem(&pose, r, finish);
            space.lamp(add(at, [-0.3 * r, -0.4 * r, r]), 0.7 * r, 0.5, Ink::Muted);
            // The neck it hangs by, which thins and lets go.
            let near = ramp(0.14, 0.03, gone) + ramp(0.93, 0.98, gone);
            if near > 0. {
                let tip = self.skin(PI / 2., self.bearing(lobe, gone));
                space.line(&[tip, at], 0.6 * near, 5. * near, Ink::Muted);
            }
            const TAIL: usize = 7;
            for n in 0..TAIL {
                let f = |n: usize| (gone - 0.018 * n as f32).max(0.);
                let ends = [self.bead(lobe, f(n)).0, self.bead(lobe, f(n + 1)).0];
                let a = 0.44 * (1. - n as f32 / TAIL as f32) * ramp(0., 0.15, gone);
                space.line(&ends, a, 1.6, Ink::Muted);
            }
        }
    }

    /// Where the bead of `lobe` stands about the drop's axis, `gone` of the way
    /// through its flight.
    fn bearing(&self, lobe: usize, gone: f32) -> f32 {
        TAU * lobe as f32 / LOBES as f32 + SWINGS * ramp(0., 1., gone)
    }

    /// The bead of `lobe`: where it is and how large.
    fn bead(&self, lobe: usize, gone: f32) -> (V3, f32) {
        let p = self.bearing(lobe, gone);
        let out = (PI * gone).sin().max(0.).powf(0.6);
        let tip = DROP * 1.36;
        let bob = 16. * (TAU * gone + 2.5 * lobe as f32).sin() * (PI * gone).sin();
        let at = self.pose.place(round(tip + (ORBIT - tip) * out, p, bob));
        (at, BEAD * ramp(0., 0.12, gone) * ramp(1., 0.88, gone))
    }

    /// Mist that hangs in the sound's still places and trembles there.
    fn mist(&self, space: &mut Space) {
        let note = self.note();
        space.part(Part::Atmosphere, |space| {
            for n in 0..MIST {
                let seed = |k: i32| hash(n as i32, k);
                // The still places lie level, one above another.
                let level = (n % 6) as f32 - 2.5;
                let loose = 1. - 0.85 * note;
                let y = 28. * level + 26. * (seed(1) - 0.5) * loose;
                let p = TAU * (seed(2) + self.t);
                let r = 56. + 46. * seed(3);
                let at = self.stand.place([r * p.cos(), y, r * p.sin()]);
                let ink = if n % 5 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(at, 1.1 + 1.1 * seed(4), 0.26 + 0.26 * seed(5), ink);
            }
        });
    }

    /// Driven hard, the drop spits: beads fly off it and fall, and light jumps to
    /// it from the horns.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 44, |bead, gone| {
            let p = TAU * bead.seed(1);
            let up = 1.7 * (bead.seed(2) - 0.5);
            let way = unit(round(1., p, up));
            let r = DROP + (34. + 34. * bead.seed(3)) * gone;
            let [x, z, y] = scale(way, r);
            self.stand.place([x, y + 34. * gone * gone, z])
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let side = if strike.arc.is_multiple_of(2) {
                1.
            } else {
                -1.
            };
            let p = TAU * strike.seed(1);
            let q = p + 0.7 * (strike.seed(2) - 0.5);
            let mouth = [38. * p.cos(), side * MOUTH, 38. * p.sin()];
            let skin = [30. * q.cos(), side * 0.8 * DROP, 30. * q.sin()];
            (self.stand.place(mouth), self.stand.place(skin))
        });
    }
}

#[cfg(test)]
mod tests;
