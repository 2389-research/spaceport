//! Splice: a double helix is read, cut and rejoined. A pair of jaws rides down
//! the molecule, lighting each rung, and stops at its mark. The blades go
//! through; the upper length springs up and frays, a new turn swings in from
//! beside the viewer and lines itself up, and the two ends close on it with a
//! weld at each joint.
//!
//! The new piece is one whole turn long, and the upper length moves up by just
//! that much. So the rejoined molecule is the one the loop began with, and
//! nothing has to be hidden to begin again. Every site is one function of its
//! place in the sequence, [`Molecule::site`]. The camera and the light are
//! [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Finish, Pose, Sector, Space, V3, add, round, scale, unit},
    stage::{TAU, clamp, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The helix's radius, the height of a turn, and the rungs in one.
const REACH: f32 = 43.;
const TURN: f32 = 86.;
const RUNGS: usize = 8;
/// How thick a rail is, and the length of one of its pieces.
const RAIL: f32 = 6.;
const PIECE: f32 = 6.6;
/// How far below the panel's middle the cut is made, and the two ends the
/// molecule tapers away at, measured from the cut.
const LOW: f32 = 38.;
const ENDS: (f32, f32) = (-190., 112.);
/// Where the jaws wait, measured from the cut.
const WAITS: f32 = -136.;
/// When the jaws reach the mark, when they have closed, and when the blades go
/// through.
const ARRIVES: f32 = 0.25;
const CLOSES: f32 = 0.29;
const CUTS: f32 = 0.32;
/// When the ends have drawn apart, and when the new turn sets out and is home.
const APART: f32 = 0.44;
const COMES: (f32, f32) = (0.38, 0.61);
/// When the ends start to close on it, and when they meet it.
const SHUTS: f32 = 0.635;
const JOINS: f32 = 0.69;
/// How much further the ends draw apart than the new turn needs, above it and
/// below.
const ROOM: (f32, f32) = (17., 13.);
const SPARKS: usize = 22;
const MOTES: usize = 34;

pub(super) fn plot(g: &mut G) {
    let molecule = Molecule::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(Vec::new());
    for length in [Length::Upper, Length::Lower, Length::Fresh] {
        molecule.rails(&mut space, length);
        molecule.rungs(&mut space, length);
    }
    molecule.jaws(&mut space);
    molecule.sparks(&mut space);
    molecule.welds(&mut space);
    molecule.motes(&mut space);
    molecule.strain(&mut space);
    space.draw(g);
}

/// The three lengths the molecule is in while it is cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Length {
    Upper,
    Lower,
    /// The turn that is let in between them.
    Fresh,
}

/// The molecule at one instant.
struct Molecule {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The molecule's own axes: its Y axis is the line it winds about, and its
    /// middle is the cut.
    axis: Pose,
    /// The axes the jaws ride on, which lean with the molecule but do not turn.
    rail: Pose,
    /// The height of a turn, which the review control tightens.
    turn: f32,
}

impl Molecule {
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let rail = Pose::FRONT
            .turned([0., 0., 1.], 0.3 + 0.05 * q.sin())
            .turned([1., 0., 0.], 0.26 + 0.12 * (q + 0.7).sin())
            .moved([0., LOW, 0.]);
        Self {
            t,
            load,
            axis: rail.turned([0., 1., 0.], q),
            rail,
            turn: TURN * (1. - 0.16 * m),
        }
    }

    /// How far a length has been moved along the axis from where the loop began.
    fn shift(&self, length: Length) -> f32 {
        let sprung = spring((self.t - CUTS) / (APART - CUTS));
        let shut = ramp(SHUTS, JOINS, self.t);
        match length {
            // Up by a whole turn for good, and by the room it needs for a while.
            Length::Upper => -(self.turn + ROOM.0 * (1. - shut)) * sprung,
            Length::Lower => ROOM.1 * sprung * (1. - shut),
            Length::Fresh => 0.,
        }
    }

    /// The part of the axis a length lies along now, from its upper end.
    fn extent(&self, length: Length) -> (f32, f32) {
        match length {
            Length::Upper => (ENDS.0, self.shift(length)),
            Length::Lower => (self.shift(length), ENDS.1),
            Length::Fresh => (-self.turn, 0.),
        }
    }

    /// How far the new turn still is from its place.
    fn away(&self) -> f32 {
        1. - ramp(COMES.0, COMES.1, self.t)
    }

    /// Whether the new turn is on the stage as a piece of its own.
    fn has(&self, length: Length) -> bool {
        length != Length::Fresh || self.t > COMES.0
    }

    /// How far the two cut ends have frayed.
    fn frayed(&self) -> f32 {
        ramp(CUTS, CUTS + 0.05, self.t) * (1. - ramp(SHUTS, JOINS, self.t))
    }

    /// The axes a length is laid out in: the molecule's, but the upper length
    /// unwinds a little once it is free, and the new turn swings in from beside
    /// the viewer.
    fn frame(&self, length: Length) -> Pose {
        match length {
            Length::Upper => self.axis.turned([0., 1., 0.], -0.5 * self.frayed()),
            Length::Lower => self.axis.turned([0., 1., 0.], 0.3 * self.frayed()),
            Length::Fresh => {
                let away = self.away();
                let from = [128. * away, -0.5 * self.turn + 34. * away, 120. * away];
                self.rail
                    .moved(from)
                    .turned([0., 0., 1.], 1.1 * away)
                    .turned([1., 0., 0.], -0.8 * away)
                    .turned([0., 1., 0.], TAU * self.t + 3.4 * away)
                    .moved([0., 0.5 * self.turn, 0.])
            }
        }
    }

    /// The site at `along` the axis on rail `rail` (0 or 1) of a length, drawn
    /// `reach` of the way out to the rail.
    fn site(&self, length: Length, along: f32, rail: usize, reach: f32) -> V3 {
        let place = along - self.shift(length);
        let end = match length {
            Length::Upper => along - self.extent(length).1,
            Length::Lower => along - self.extent(length).0,
            Length::Fresh => 0.5 * self.turn - (along + 0.5 * self.turn).abs(),
        };
        // A loose end opens out where the rungs have let go of it.
        let fray = self.frayed() * if length == Length::Fresh { 0.4 } else { 1. };
        let out = REACH * reach * (1. + 0.3 * fray * pulse(end / 15.));
        let angle = TAU * place / self.turn + PI * rail as f32;
        let [x, z, _] = round(out, angle, 0.);
        // Under load the whole molecule whips from side to side.
        let q = TAU * self.t;
        let whip = [
            (along / 26. - 6. * q).sin(),
            0.,
            (along / 21. + 5. * q).cos(),
        ];
        let whipped = self.rail.aim(scale(whip, 12. * self.load));
        add(self.frame(length).place([x, along, z]), whipped)
    }

    /// The share of its thickness the molecule keeps `along` the axis: it tapers
    /// away at the panel's two ends.
    fn taper(along: f32) -> f32 {
        ramp(ENDS.0, ENDS.0 + 34., along) * ramp(ENDS.1, ENDS.1 - 34., along)
    }

    /// How brightly the jaws light a site as they pass it, and the welds as they
    /// run out along the rails from the joints.
    fn lit(&self, along: f32) -> f32 {
        let read = pulse((along - self.jaw()) / 13.) * (1. - ramp(CUTS, CUTS + 0.05, self.t));
        let since = (self.t - JOINS) / 0.17;
        let weld = if (0. ..1.).contains(&since) {
            let run = 150. * since;
            let near = along.abs().min((along + self.turn).abs());
            pulse((near - run) / 13.) * (1. - since)
        } else {
            0.
        };
        // Under load it is read end to end without a rest.
        let train = 0.9 * self.load * strain::beats(along / 80. - 6. * self.t, 4);
        read.max(weld).max(train)
    }

    /// How new the let-in turn still looks: bright, until it has settled in.
    fn fresh(&self, length: Length) -> f32 {
        if length == Length::Fresh {
            1. - ramp(JOINS + 0.04, 0.92, self.t)
        } else {
            0.
        }
    }

    /// The two rails of a length, each a pipe in an ink of its own.
    fn rails(&self, space: &mut Space, length: Length) {
        let (from, to) = self.extent(length);
        if !self.has(length) || to - from < 1. {
            return;
        }
        let count = ((to - from) / PIECE).ceil().max(2.) as usize;
        let fresh = self.fresh(length);
        for rail in 0..2 {
            let along = |f: f32| from + (to - from) * f;
            let points: Vec<V3> = (0..=count)
                .map(|n| self.site(length, along(n as f32 / count as f32), rail, 1.))
                .collect();
            space.pipe(
                &points,
                |f| (RAIL + fresh) * Self::taper(along(f)),
                6,
                Finish {
                    ink: if rail == 0 { Ink::Primary } else { Ink::Muted },
                    face: 0.32,
                    edge: 0.36 + 0.2 * fresh,
                    width: 1.1,
                },
            );
        }
    }

    /// The rungs of a length: a beam from each rail, meeting at the axis. Those
    /// by a loose end have parted.
    fn rungs(&self, space: &mut Space, length: Length) {
        if !self.has(length) {
            return;
        }
        let (from, to) = self.extent(length);
        let step = self.turn / RUNGS as f32;
        let shift = self.shift(length);
        let first = ((from - shift) / step - 0.5).ceil() as i32;
        let last = ((to - shift) / step - 0.5).floor() as i32;
        for n in first..=last {
            let along = (n as f32 + 0.5) * step + shift;
            let shown = Self::taper(along);
            if shown < 0.05 {
                continue;
            }
            let lit = self.lit(along).max(0.5 * self.fresh(length));
            let loose = match length {
                Length::Upper => pulse((to - along) / 13.),
                Length::Lower => pulse((along - from) / 13.),
                Length::Fresh => 0.6 * pulse((along - from).min(to - along) / 9.),
            } * self.frayed();
            for rail in 0..2 {
                let ends = [0.9, 0.05 + 0.5 * loose].map(|r| self.site(length, along, rail, r));
                let half = scale(add(ends[1], scale(ends[0], -1.)), 0.5);
                let long = (half[0] * half[0] + half[1] * half[1] + half[2] * half[2]).sqrt();
                let pose = Pose::along(add(ends[0], half), ends[1]);
                let ink = if rail == 0 { Ink::Primary } else { Ink::Muted };
                space.block(
                    &pose,
                    [2.1 + lit, 2.1 + lit, long],
                    Finish {
                        ink,
                        face: (0.26 + 0.12 * lit) * shown,
                        edge: (0.3 + 0.3 * lit) * shown,
                        width: 0.9 + 0.7 * lit,
                    },
                );
                let site = self.site(length, along, rail, 1.);
                space.dot(site, 4. + 2. * lit, (0.5 + 0.1 * lit) * shown, ink);
            }
        }
    }

    /// Where the jaws are along the axis: down to the mark to cut, and back up
    /// once the molecule is whole.
    fn jaw(&self) -> f32 {
        WAITS * (1. - ramp(0.02, ARRIVES, self.t) + ramp(0.8, 0.98, self.t))
    }

    /// The jaws: two half rings that ride down the molecule on either side of
    /// it, close, and send a pair of blades through. They stand back while the
    /// new turn comes in.
    fn jaws(&self, space: &mut Space) {
        let closed = ramp(ARRIVES, CLOSES, self.t) * (1. - ramp(CUTS + 0.02, CUTS + 0.08, self.t));
        let back = ramp(CUTS + 0.03, APART, self.t) * (1. - ramp(JOINS + 0.04, 0.82, self.t));
        let open = 9. * (1. - closed) + 21. * back;
        let slice = ramp(CLOSES, CUTS, self.t) * (1. - ramp(CUTS + 0.01, CUTS + 0.05, self.t));
        let ring = self
            .rail
            .moved([0., self.jaw(), 0.])
            .turned([1., 0., 0.], PI / 2.);
        for side in [-1., 1.] {
            let half = ring.moved([side * open, 0., 0.]);
            let middle = if side > 0. { 0. } else { PI };
            const TEETH: usize = 5;
            let step = (PI - 0.24) / TEETH as f32;
            for tooth in 0..TEETH {
                let start = middle - 0.5 * PI + 0.12 + tooth as f32 * step;
                let heel = tooth == TEETH / 2;
                space.sector(
                    &half,
                    &Sector {
                        inner: 57.,
                        outer: if heel { 76. } else { 69. },
                        z: if heel { (-9., 9.) } else { (-6., 6.) },
                        start: start + 0.02,
                        span: step - 0.04,
                    },
                    Finish {
                        ink: if heel { Ink::Muted } else { Ink::Primary },
                        face: 0.32,
                        edge: 0.56 + 0.04 * closed,
                        width: 1.2,
                    },
                );
            }
            // The jaws are mostly seen edge on, where a sector draws no outline.
            for z in [-6., 6.] {
                let sweep = (middle - 0.5 * PI + 0.12, PI - 0.24);
                space.arc(&half, (69., z), sweep, 0.56, 1.3, Ink::Primary);
            }
            let lamp = half.place(round(57., middle, 0.));
            space.lamp(lamp, 8. + 6. * closed, 0.4 + 0.2 * closed, Ink::Muted);
            // The blade is a wedge with its edge leading.
            let tip = 55. - 58. * slice;
            let at = |x: f32, y: f32, z: f32| half.place([side * x, y, z]);
            for lean in [-1., 1.] {
                let blade = [
                    at(tip, -4., 0.),
                    at(tip, 4., 0.),
                    at(tip + 26., 17., 3. * lean),
                    at(tip + 26., -17., 3. * lean),
                ];
                if slice > 0.02 {
                    space.sheet(&blade, 0.34, Ink::Muted);
                    space.line(&blade, 0.6, 1.4, Ink::Muted);
                }
            }
            // The light the jaws read by: a sheet across the rungs.
            let read = (1. - back) * (1. - slice);
            let sheet: Vec<V3> = (0..=8)
                .map(|n| half.place(round(56., middle + PI * (n as f32 / 8. - 0.5), 0.)))
                .collect();
            space.sheet(&sheet, 0.13 * read, Ink::Muted);
        }
    }

    /// The sparks the blades strike, thrown out round the cut and falling.
    fn sparks(&self, space: &mut Space) {
        let gone = (self.t - CUTS + 0.004) / 0.12;
        if !(0. ..1.).contains(&gone) {
            return;
        }
        for n in 0..SPARKS {
            let seed = |k: i32| hash(n as i32, k);
            let way = unit(round(1., TAU * seed(1), 1.6 * (seed(2) - 0.5)));
            let at = |f: f32| {
                let out = (24. + 74. * seed(3)) * (1. - (1. - f).powi(2));
                let [x, z, y] = scale(way, out);
                self.rail.place([x, y + 46. * f * f, z])
            };
            let a = 0.6 * (1. - gone);
            space.line(&[at((gone - 0.09).max(0.)), at(gone)], a, 1.5, Ink::Muted);
            space.dot(at(gone), 2.4, a, Ink::Muted);
        }
        let flash = (1. - gone).powi(3);
        space.lamp(self.rail.place([0.; 3]), 44., 0.6 * flash, Ink::Muted);
    }

    /// The welds: a ring that shrinks onto each joint as the ends close, then
    /// one thrown out from it.
    fn welds(&self, space: &mut Space) {
        let near = ramp(SHUTS - 0.02, JOINS, self.t);
        let gone = clamp((self.t - JOINS) / 0.13);
        if near <= 0. || gone >= 1. {
            return;
        }
        for joint in [-self.turn, 0.] {
            let ring = self
                .rail
                .moved([0., joint, 0.])
                .turned([1., 0., 0.], PI / 2.);
            let (r, a) = if gone > 0. {
                let out = 1. - (1. - gone).powi(2);
                (REACH + 7. + 44. * out, 0.6 * (1. - gone))
            } else {
                (REACH + 7. + 40. * (1. - near), 0.6 * near)
            };
            space.arc(&ring, (r, 0.), (0., TAU), a, 2.2 - gone, Ink::Muted);
            for rail in 0..2 {
                let flash = near.powi(4) * (1. - gone).powi(2);
                let at = self.site(Length::Fresh, joint, rail, 1.);
                space.lamp(at, 16. * flash, 0.6 * flash, Ink::Muted);
            }
        }
    }

    /// Loose bases adrift round the molecule, some near and some far.
    fn motes(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..MOTES {
                let seed = |k: i32| hash(n as i32, k);
                let y = 300. * ((seed(1) + self.t).fract() - 0.5);
                let p = TAU * (seed(2) - self.t);
                let r = 62. + 44. * seed(3);
                let at = [r * p.cos(), y, r * p.sin()];
                let edge = ramp(150., 120., y.abs());
                let ink = if n % 3 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(at, 1.6 + 1.4 * seed(4), (0.3 + 0.24 * seed(5)) * edge, ink);
            }
        });
    }

    /// Driven hard, bases tear loose all down the molecule, and light jumps
    /// between its rails.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 40, |base, gone| {
            let p = TAU * (base.seed(1) + 0.15 * gone);
            let r = REACH + (24. + 34. * base.seed(2)) * gone;
            let y = -170. + 260. * base.seed(3) + 34. * gone * gone;
            let [x, z, _] = round(r, p, 0.);
            self.rail.place([1.15 * x, y, 1.15 * z])
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let (length, along) = if strike.seed(1) < 0.5 {
                (
                    Length::Upper,
                    self.shift(Length::Upper) - 70. * strike.seed(2),
                )
            } else {
                (
                    Length::Lower,
                    self.shift(Length::Lower) + 50. * strike.seed(2),
                )
            };
            let way = if length == Length::Upper { -1. } else { 1. };
            (
                self.site(length, along, 0, 1.),
                self.site(length, along + 26. * way, 1, 1.),
            )
        });
    }
}

/// A release from 0 to 1 that runs a little past its mark and settles on it.
fn spring(x: f32) -> f32 {
    let x = clamp(x);
    1. - (1. - x).powi(3) * (1. + 3. * x) * (1.5 * PI * x * x).cos()
}

#[cfg(test)]
mod tests;
