//! Knot Lab: a jointed cable tied in a trefoil, with no end to it. A bright
//! lump runs round it, under and over itself. The cable is pumped until it
//! swells and draws up, and its three crossings press together, tremble and
//! throw sparks. Then it is let go: a ring of light jumps out of the knot, and
//! the cable springs loose and shakes itself slack.
//!
//! The curve is [`Knot::curve`], and every ring of the cable stands on it. How
//! thick the cable may be and how far apart its strands pass are set together
//! in [`Knot::at`], so at its tightest two strands touch and none runs through
//! another. A strand hides what is behind it, as the lab's own depth. The
//! camera, the light and what hides what are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Pose, Space, V3, add, cross, dot, round, scale, sub, unit},
    stage::{TAU, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The rings of the cable, and the faces round each.
const RINGS: usize = 90;
const SIDES: usize = 8;
/// The rings to one joint of the cable: a groove, and the collar after it.
const JOINT: usize = 3;
/// How large the trefoil is, loose and drawn tight.
const LOBE: (f32, f32) = (29.5, 27.);
/// Half the space between the middles of two strands where they cross.
const APART: (f32, f32) = (26., 20.);
/// The cable's radius, loose and tight.
const THICK: (f32, f32) = (10.5, 16.3);
/// How much of that the review control adds, and the lump that runs along it.
const THICKEN: f32 = 2.6;
const LUMP: f32 = 4.2;
/// How far round the curve from the middle of a lobe the two strands that press
/// together are, and the share of its whole rise the curve has where they cross.
const PRESSES: f32 = 1.92;
const RISE: f32 = 0.726_184;
/// When the cable starts to swell, when it is tight, and when it is let go.
const SWELLS: f32 = 0.2;
const TIGHT: f32 = 0.5;
const LETS_GO: f32 = 0.66;
/// The balls that stand for the cable where it hides itself.
const BEADS: usize = 45;
const TICKS: usize = 60;
const DUST: usize = 34;

pub(super) fn plot(g: &mut G) {
    let knot = Knot::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(knot.covers());
    knot.gauge(&mut space);
    knot.cable(&mut space);
    knot.lump(&mut space);
    knot.crossings(&mut space);
    knot.release(&mut space);
    knot.dust(&mut space);
    knot.strain(&mut space);
    space.draw(g);
}

/// The knot at one instant.
struct Knot {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    pose: Pose,
    /// How far it is drawn tight, which overshoots as it springs loose.
    tight: f32,
    /// The size of its lobes, how far it rises and dips, and its radius.
    lobe: f32,
    rise: f32,
    thick: f32,
}

impl Knot {
    /// `t` of the way through the loop. The review control at `m` sets how thick
    /// the cable is.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let since = t - LETS_GO;
        let tight = if since <= 0. {
            ramp(SWELLS, TIGHT, t)
        } else {
            // It springs past slack, and shakes.
            (-17. * since).exp() * (38. * since).cos()
        };
        let mix = |(loose, drawn): (f32, f32)| loose + (drawn - loose) * tight;
        let strain = ramp(TIGHT - 0.04, TIGHT + 0.04, t) * ramp(LETS_GO, LETS_GO - 0.01, t);
        let shake = 0.6 * strain * (90. * q).sin() + 1.4 * load * (19. * q).sin();
        Self {
            t,
            load,
            pose: Pose::FRONT
                .standing_at([shake, 0., 2.])
                .turned([0., 1., 0.], 0.62 * (q + 0.3).sin())
                .turned([1., 0., 0.], 0.66 * (q - 0.4).cos())
                .turned([0., 0., 1.], -q),
            tight,
            lobe: mix(LOBE),
            rise: mix(APART) / RISE,
            thick: mix(THICK) + THICKEN * m * (1. - 0.9 * tight.max(0.)),
        }
    }

    /// The cable's own middle at `a` round the knot, before it is posed.
    fn curve(&self, a: f32) -> V3 {
        [
            self.lobe * (a.sin() + 2. * (2. * a).sin()),
            self.lobe * (a.cos() - 2. * (2. * a).cos()),
            -self.rise * (3. * a).sin(),
        ]
    }

    /// Two directions square to the curve at `a` and to each other. The first
    /// lies flat, so the pair comes round to where it began.
    fn across(&self, a: f32) -> [V3; 2] {
        let flat = unit([
            a.sin() - 4. * (2. * a).sin(),
            a.cos() + 4. * (2. * a).cos(),
            0.,
        ]);
        let along = unit(sub(self.curve(a + 0.004), self.curve(a - 0.004)));
        [flat, cross(along, flat)]
    }

    /// Where the lump is on the curve: twice round in a loop.
    fn head(&self) -> f32 {
        2. * TAU * self.t + 0.9
    }

    /// How near `a` is to the lump: 1 on it.
    fn near(&self, a: f32) -> f32 {
        // The way round is the short one.
        let lump = pulse(2. * ((a - self.head()) / 2.).sin() / 0.27);
        // Under load a whole train of them is pumped round.
        lump.max(0.85 * self.load * strain::beats(7. * a / TAU - 9. * self.t, 3))
    }

    /// The cable's radius at `a`. The lump has less room to stand out in the
    /// tighter the cable is.
    fn radius(&self, a: f32) -> f32 {
        self.thick + LUMP * self.near(a) * (1. - self.tight).clamp(0., 1.)
    }

    /// The cable as a row of balls, so that a strand hides the one under it.
    fn covers(&self) -> Vec<Cover> {
        (0..BEADS)
            .map(|n| {
                let a = TAU * n as f32 / BEADS as f32;
                Cover::Ball {
                    at: self.pose.place(self.curve(a)),
                    r: 0.9 * self.thick,
                }
            })
            .collect()
    }

    /// The cable: collars and grooves, lit, ruled round each collar, and hot
    /// where the lump is.
    fn cable(&self, space: &mut Space) {
        let rings: Vec<[V3; SIDES]> = (0..RINGS)
            .map(|ring| {
                let a = TAU * ring as f32 / RINGS as f32;
                let groove = if ring.is_multiple_of(JOINT) { 0.84 } else { 1. };
                let (middle, [flat, up]) = (self.curve(a), self.across(a));
                let r = groove * self.radius(a);
                core::array::from_fn(|side| {
                    let [x, y, _] = round(r, TAU * side as f32 / SIDES as f32, 0.);
                    let off = add(scale(flat, x), scale(up, y));
                    self.pose.place(add(middle, off))
                })
            })
            .collect();
        let strain = self.tight.clamp(0., 1.);
        for ring in 0..RINGS {
            let next = (ring + 1) % RINGS;
            let a = TAU * (ring as f32 + 0.5) / RINGS as f32;
            let hot = self.near(a);
            let middle = self.pose.place(self.curve(a));
            let ink = if hot > 0.3 || (ring / JOINT).is_multiple_of(10) {
                Ink::Muted
            } else {
                Ink::Primary
            };
            let collar = ring % JOINT == 1;
            for side in 0..SIDES {
                let turn = (side + 1) % SIDES;
                let wall = [
                    rings[ring][side],
                    rings[ring][turn],
                    rings[next][turn],
                    rings[next][side],
                ];
                let core = scale(add(add(wall[0], wall[1]), add(wall[2], wall[3])), 0.25);
                let out = unit(cross(sub(wall[2], wall[0]), sub(wall[3], wall[1])));
                let out = if dot(out, sub(core, middle)) < 0. {
                    scale(out, -1.)
                } else {
                    out
                };
                if !space.sees(core, out) {
                    continue;
                }
                let face = if collar { 0.42 } else { 0.3 };
                space.face(&wall, out, face + 0.2 * hot, ink);
                if ring % JOINT != 0 {
                    let edge = 0.4 + 0.1 * strain + 0.14 * hot;
                    space.line(&wall[..2], edge, 1. + 0.8 * hot, ink);
                }
                if collar && side % 2 == 0 {
                    space.line(&[wall[0], wall[3]], 0.3 + 0.2 * hot, 0.9, ink);
                }
            }
        }
    }

    /// The light in the lump, seen through the cable's near side.
    fn lump(&self, space: &mut Space) {
        for back in 0..5 {
            let a = self.head() - 0.075 * back as f32;
            let middle = self.pose.place(self.curve(a));
            // On the side of the cable the viewer sees.
            let toward = unit(sub([0., 0., 340.], middle));
            let at = add(middle, scale(toward, self.radius(a) + 1.));
            let fade = 1. - back as f32 / 5.;
            space.lamp(at, 6. + 5. * fade, 0.5 * fade, Ink::Muted);
        }
    }

    /// The three crossings: while the cable is tight, a hot seam where the two
    /// strands press together, and the sparks it throws.
    fn crossings(&self, space: &mut Space) {
        let strain = ramp(TIGHT - 0.05, TIGHT + 0.03, self.t);
        let held = strain * ramp(LETS_GO + 0.02, LETS_GO, self.t);
        // Under load the crossings never cool.
        let held = held.max(0.85 * self.load);
        if held <= 0. {
            return;
        }
        for lobe in 0..3 {
            let a = TAU * lobe as f32 / 3.;
            let (over, under) = (self.curve(a + PRESSES), self.curve(a - PRESSES));
            let at = scale(add(over, under), 0.5);
            let pose = self.pose.moved(at);
            space.inside(|space| {
                for (r, share) in [(0.55, 0.6), (0.85, 0.36)] {
                    let r = r * self.thick;
                    space.arc(&pose, (r, 0.), (0., TAU), share * held, 1.6, Ink::Muted);
                }
                space.lamp(pose.at, 13., 0.5 * held, Ink::Muted);
            });
            const SPARKS: usize = 9;
            for spark in 0..SPARKS {
                let seed = |k: i32| hash((lobe * 20 + spark) as i32, k);
                // Each spark flies several times, a whole number to the loop.
                let f = (seed(1) + 14. * self.t).fract();
                let p = TAU * seed(2);
                let r = |f: f32| 0.8 * self.thick + (12. + 20. * seed(3)) * f;
                let ends = [r(f), r((f - 0.24).max(0.))]
                    .map(|r| pose.place(round(r, p, 12. * (seed(4) - 0.5) * f)));
                space.line(&ends, 0.6 * held * (1. - f), 1.4, Ink::Muted);
            }
        }
    }

    /// The release: rings thrown out of the knot, in the plane it lies in.
    fn release(&self, space: &mut Space) {
        for echo in 0..3 {
            let gone = (self.t - LETS_GO - 0.014 * echo as f32) / 0.15;
            if !(0. ..1.).contains(&gone) {
                continue;
            }
            let out = 1. - (1. - gone).powi(2);
            let a = 0.6 * (1. - gone) * ramp(0., 0.05, gone);
            let ink = if echo == 0 { Ink::Muted } else { Ink::Primary };
            let r = 46. + (62. - 9. * echo as f32) * out;
            space.arc(&self.pose, (r, 0.), (0., TAU), a, 2.8 - 1.6 * gone, ink);
        }
    }

    /// The lab's gauge: a ring of marks round the knot in its own plane, which
    /// light as the lump goes by and spread as it swells.
    fn gauge(&self, space: &mut Space) {
        let [x, y, _] = self.curve(self.head());
        let bearing = y.atan2(x);
        space.part(Part::Hud, |space| {
            for n in 0..TICKS {
                let p = TAU * n as f32 / TICKS as f32;
                let near = pulse(2. * ((p - bearing) / 2.).sin() / 0.3);
                let long = n.is_multiple_of(5);
                let from = 99. + 2. * self.tight;
                let to = from + if long { 6. } else { 3. } + 4. * near;
                let ends = [from, to].map(|r| self.pose.place(round(r, p, 0.)));
                let ink = if long || near > 0.4 {
                    Ink::Muted
                } else {
                    Ink::Primary
                };
                space.line(&ends, 0.32 + 0.28 * near, 1.1, ink);
            }
        });
    }

    /// Dust that goes round the knot on tilted paths.
    fn dust(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..DUST {
                let seed = |k: i32| hash(n as i32, k);
                let path = Pose::FRONT
                    .turned([0., 0., 1.], TAU * seed(1))
                    .turned([1., 0., 0.], PI * seed(2));
                let r = 60. + 44. * seed(3);
                let at = path.place(round(r, TAU * (seed(4) + self.t), 0.));
                let ink = if n.is_multiple_of(4) {
                    Ink::Muted
                } else {
                    Ink::Primary
                };
                space.dot(at, 1.1 + seed(5), 0.26 + 0.26 * seed(6), ink);
            }
        });
    }

    /// Driven hard, the cable leaks light all along its length, and it jumps from
    /// strand to strand.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 40, |spark, gone| {
            let middle = self.curve(TAU * spark.seed(1));
            let way = unit([2, 3, 4].map(|k| spark.seed(k) - 0.5));
            let r = self.thick + (18. + 26. * spark.seed(5)) * gone;
            self.pose.place(add(middle, scale(way, r)))
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let a = TAU * strike.seed(1);
            let b = a + 1.4 + 1.2 * strike.seed(2);
            (
                self.pose.place(self.curve(a)),
                self.pose.place(self.curve(b)),
            )
        });
    }
}

#[cfg(test)]
mod tests;
