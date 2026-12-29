//! Chit: a loop of punched tape runs round two reels and through a press.
//!
//! The tape is joined to itself with half a turn in it, so it has one side: a
//! chit that leaves the press on the near run comes back the other way up. The
//! press nips at every few rows as they pass. On the reveal it draws back and
//! slams, a wave runs both ways along the tape, a ribbon of foil peels off
//! below the press, and the squares it cut tumble out.
//!
//! Each counted agent is a chit on the tape and rides it once round in a loop,
//! blocked first. A blocked chit is punched with two square holes of its own.
//! The holes are cut through: what lies behind the tape shows in them.

use super::support::{Story, story};
use crate::ambient::{
    bench::{
        Bench, show,
        solid::{badge, glow, mix},
    },
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, scale},
    stage::{TAU, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The length of tape one row takes, and the fewest and most rows on it.
const ROW: f32 = 10.6;
const ROWS: (usize, usize) = (48, 124);
/// The most rows there may be to spare for each agent's chit.
const STEPS: usize = 5;
/// The strokes the press makes in a loop.
const STROKES: f32 = 12.;
/// The squares the slam throws out.
const CONFETTI: i32 = 44;
/// The part of the reveal the slam falls on.
const SLAM: f32 = 0.42;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let half = (bench.across() as f32, bench.down() as f32);
    let tape = Tape::at(g.t, bench.load() as f32, story(g, bench), half);
    let marks = bench.marks();
    let n = marks.len();
    let mut chits = vec![None; tape.rows];
    for j in 0..n {
        chits[tape.berth(j, n)] = Some(marks.get(j));
    }
    let mut space = Space::behind(Vec::new());
    tape.dust(&mut space);
    for end in [-1., 1.] {
        tape.reel(&mut space, end);
    }
    for (row, &chit) in chits.iter().enumerate() {
        tape.row(&mut space, row, chit);
    }
    tape.press(&mut space);
    tape.foil(&mut space);
    tape.confetti(&mut space);
    let beat = 0.5 + 0.5 * (4. * TAU * g.t).sin();
    let r = if n > 24 { 3.6 } else { 4.8 };
    for j in 0..n {
        glow(&mut space, tape.chit(j, n), r, marks.get(j), beat);
    }
    show(g, bench, space);
    for j in 0..n {
        badge(g, bench, tape.chit(j, n), r, marks.get(j));
    }
}

/// The loop of tape at one instant.
///
/// Its own axes are X across the tape, Y along its two runs and Z out through the
/// near one.
struct Tape {
    t: f32,
    load: f32,
    /// How open the reveal is, and how far through it the press is.
    open: f32,
    u: f32,
    view: Pose,
    /// Half the length of a run, the radius of a reel, and half the tape's width.
    run: f32,
    reel: f32,
    wide: f32,
    rows: usize,
}

impl Tape {
    fn at(t: f32, load: f32, story: Story, half: (f32, f32)) -> Self {
        let tall = half.1 >= half.0;
        let (long, short) = if tall { (half.1, half.0) } else { half };
        let short = short.min(0.8 * long);
        let reel = 0.5 * short;
        let run = 0.88 * long - reel;
        let lap = 4. * run + TAU * reel;
        let q = TAU * t;
        let base = if tall {
            Pose::FRONT.turned([1., 0., 0.], 0.1 * (q + 1.).sin())
        } else {
            Pose::FRONT.turned([0., 0., 1.], 0.25 * TAU)
        };
        Self {
            t,
            load,
            open: story.e as f32,
            u: story.u as f32,
            view: base
                .standing_at(if tall {
                    [0.07 * short, 0., 0.]
                } else {
                    [0., 0.07 * short, 0.]
                })
                .turned([0., 1., 0.], -0.74 - 0.16 * q.sin()),
            run,
            reel,
            wide: 0.37 * short,
            rows: ((lap / ROW) as usize).clamp(ROWS.0, ROWS.1),
        }
    }

    /// The length of the tape, once round.
    fn lap(&self) -> f32 {
        4. * self.run + TAU * self.reel
    }

    /// Where the press stands along the tape, as a share of it: on the near run,
    /// a third of the way down.
    fn press_at(&self) -> f32 {
        0.62 * self.run / self.lap()
    }

    /// The tape's own middle at a share `s` of the way round from the top of the
    /// near run, and the way it runs there.
    fn track(&self, s: f32) -> (V3, V3) {
        let along = fract(s) * self.lap();
        let (run, r) = (self.run, self.reel);
        let (straight, bend) = (2. * run, PI * r);
        if along < straight {
            ([0., along - run, r], [0., 1., 0.])
        } else if along < straight + bend {
            let (sin, cos) = ((along - straight) / r).sin_cos();
            ([0., run + r * sin, r * cos], [0., cos, -sin])
        } else if along < 2. * straight + bend {
            ([0., run - (along - straight - bend), -r], [0., -1., 0.])
        } else {
            let (sin, cos) = ((along - 2. * straight - bend) / r).sin_cos();
            ([0., -run - r * sin, -r * cos], [0., -cos, sin])
        }
    }

    /// How far over the tape is turned at a share `s` of the way round: half a
    /// turn each time round, all of it on the far run.
    fn turn(&self, s: f32) -> f32 {
        let along = fract(s) * self.lap();
        let start = 2. * self.run + PI * self.reel;
        PI * (s.floor() + ramp(start, start + 2. * self.run, along))
    }

    /// How far the slam throws the tape off its line at a share `s` of the way
    /// round: a wave that leaves the press both ways and dies down.
    fn wave(&self, s: f32) -> f32 {
        let away = (fract(s - self.press_at() + 0.5) - 0.5).abs() * self.lap();
        let front = 560. * (self.u - SLAM).max(0.);
        let packet = ramp(front - 110., front - 30., away) * (1. - ramp(front - 30., front, away));
        9. * self.open * packet * (TAU * (away - front) / 62.).sin()
    }

    /// The stage's point `v` across the tape, -1 to 1, at a share `s` of the way
    /// round, `off` its outer face.
    fn point(&self, s: f32, v: f32, off: f32) -> V3 {
        let (at, way) = self.track(s);
        let out = [0., -way[2], way[1]];
        let (sin, cos) = self.turn(s).sin_cos();
        let across = add([cos, 0., 0.], scale(out, sin));
        let up = add([-sin, 0., 0.], scale(out, cos));
        let off = off + self.wave(s);
        self.view
            .place(add(at, add(scale(across, v * self.wide), scale(up, off))))
    }

    /// The share of the way round that `row` has reached.
    fn gone(&self, row: f32) -> f32 {
        row / self.rows as f32 + self.t
    }

    /// The row agent `j` of `n` has its chit on.
    fn berth(&self, j: usize, n: usize) -> usize {
        // A small fleet keeps together, so it is read as one run of chits.
        let step = (self.rows as f32 / n.max(1) as f32).min(STEPS as f32);
        (j as f32 * step) as usize % self.rows
    }

    /// Where the mark of agent `j` of `n` is.
    fn chit(&self, j: usize, n: usize) -> V3 {
        self.point(self.gone(self.berth(j, n) as f32 + 0.5), 0., 0.)
    }

    /// The holes across half of a row, as shares of the way out: the feed hole,
    /// then the row's own. The other half has the same, so the tape meets itself
    /// where it is joined.
    fn holes(row: usize, chit: Option<AgentStatus>) -> Vec<(f32, f32)> {
        const FEED: (f32, f32) = (0.76, 0.9);
        const INNER: (f32, f32) = (0.24, 0.4);
        const OUTER: (f32, f32) = (0.48, 0.64);
        let seed = hash(row as i32, 71);
        match chit {
            Some(AgentStatus::Blocked) => vec![(0.3, 0.64), FEED],
            Some(_) if seed < 0.5 => vec![OUTER, FEED],
            Some(_) => vec![FEED],
            None if seed < 0.3 => vec![INNER, FEED],
            None if seed < 0.55 => vec![OUTER, FEED],
            None if seed < 0.72 => vec![INNER, OUTER, FEED],
            None => vec![FEED],
        }
    }

    /// One row: the paper left round its holes, their bright rims, and the tape's
    /// two edges.
    fn row(&self, space: &mut Space, row: usize, chit: Option<AgentStatus>) {
        let s = |f: f32| self.gone(row as f32 + f);
        let quad = |v: (f32, f32), f: (f32, f32)| {
            [
                self.point(s(f.0), v.0, 0.),
                self.point(s(f.0), v.1, 0.),
                self.point(s(f.1), v.1, 0.),
                self.point(s(f.1), v.0, 0.),
            ]
        };
        let holes = Self::holes(row, chit);
        let hot = self.heat(s(0.5));
        let paper = 0.25;
        space.sheet(&quad((-1., 1.), (0., 0.26)), paper, Ink::Primary);
        let first = holes[0].0;
        space.sheet(&quad((-first, first), (0.26, 1.)), paper, Ink::Primary);
        for side in [-1., 1.] {
            for (k, hole) in holes.iter().enumerate() {
                let next = holes.get(k + 1).map_or(1., |next| next.0);
                let left = quad((side * hole.1, side * next), (0.26, 1.));
                space.sheet(&left, paper, Ink::Primary);
                let [a, b, c, d] = quad((side * hole.0, side * hole.1), (0.26, 1.));
                let a_rim = if k + 1 == holes.len() { 0.34 } else { 0.56 };
                space.line(&[a, b, c, d, a], a_rim, 0.9, Ink::Muted);
            }
            let edge = [self.point(s(0.), side, 0.), self.point(s(1.), side, 0.)];
            space.line(&edge, 0.6, 1.7 + 0.8 * hot, Ink::Primary);
        }
        if chit.is_some() {
            for f in [0.02, 1.08] {
                let rule = [self.point(s(f), -1., 0.), self.point(s(f), 1., 0.)];
                space.line(&rule, 0.44, 0.9, Ink::Primary);
            }
        }
    }

    /// How brightly the tape still shows the wave at a share `s` of the way round.
    fn heat(&self, s: f32) -> f32 {
        (self.wave(s).abs() / 6.).min(1.)
    }

    /// One of the two reels: a rim either side, spokes, and the hub.
    fn reel(&self, space: &mut Space, end: f32) {
        const SPOKES: usize = 6;
        let r = self.reel - 3.;
        let hub = self
            .view
            .moved([0., end * self.run, 0.])
            .turned([0., 1., 0.], 0.25 * TAU);
        // The reel turns as the tape does, to the nearest whole spoke.
        let turns = (self.lap() / (TAU * self.reel) * SPOKES as f32).round() / SPOKES as f32;
        let turned = -TAU * turns * self.t;
        let deep = 0.72 * self.wide;
        let steel = Finish {
            ink: Ink::Muted,
            face: 0.2,
            edge: 0.42,
            width: 1.,
        };
        space.lathe(&hub, &[(7., -deep - 3.), (7., deep + 3.)], 8, steel);
        for z in [-deep, deep] {
            space.arc(&hub, (r, z), (0., TAU), 0.46, 1.5, Ink::Muted);
            space.arc(&hub, (0.8 * r, z), (0., TAU), 0.28, 0.9, Ink::Muted);
            for spoke in 0..SPOKES {
                let angle = turned + TAU * spoke as f32 / SPOKES as f32;
                let at = |r: f32, aside: f32| {
                    let (sin, cos) = angle.sin_cos();
                    hub.place([r * cos - aside * sin, r * sin + aside * cos, z])
                };
                let arm = [
                    at(7., -3.4),
                    at(0.8 * r, -1.6),
                    at(0.8 * r, 1.6),
                    at(7., 3.4),
                ];
                space.sheet(&arm, 0.24, Ink::Muted);
                space.line(&[arm[0], arm[1]], 0.42, 1., Ink::Muted);
                space.line(&[arm[2], arm[3]], 0.42, 1., Ink::Muted);
            }
        }
    }

    /// How far the ram stands off the tape.
    fn lift(&self) -> f32 {
        let nip = 0.5 + 0.5 * (TAU * STROKES * self.t).cos();
        let idle = (6. + 5. * self.load) * nip.powf(0.6);
        // It draws well back, then comes down all at once and holds.
        let back = ramp(0.08, SLAM - 0.06, self.u) * (1. - ramp(SLAM - 0.05, SLAM, self.u));
        let held = ramp(SLAM - 0.05, SLAM, self.u) * (1. - ramp(0.62, 0.8, self.u));
        idle * (1. - self.open * held) + 30. * self.open * back
    }

    /// The press: a bed behind the tape, a ram before it with its row of pins,
    /// and the two posts the ram slides on.
    fn press(&self, space: &mut Space) {
        let (at, _) = self.track(self.press_at());
        let wide = self.wide + 11.;
        let steel = Finish {
            ink: Ink::Muted,
            face: 0.25,
            edge: 0.6,
            width: 1.3,
        };
        let piece = |x: f32, z: f32| self.view.moved(add(at, [x, 0., z]));
        let lift = self.lift();
        space.block(&piece(0., -11.), [wide, 9., 5.], steel);
        for side in [-1., 1.] {
            space.block(&piece(side * wide, 13.), [3.2, 3.2, 27.], steel);
        }
        space.block(&piece(0., 12. + lift), [wide + 5., 9., 6.5], steel);
        for pin in 0..4 {
            let x = self.wide * (0.5 * pin as f32 - 0.75);
            let ends = [piece(x, 6. + lift).at, piece(x, 1. + lift).at];
            space.line(&ends, 0.58, 2.6, Ink::Muted);
        }
        let struck = ramp(SLAM - 0.01, SLAM + 0.02, self.u) * (1. - ramp(SLAM, 0.72, self.u));
        let flash = self.open * struck;
        if flash > 0.01 {
            for side in [-1., 1.] {
                let at = piece(side * self.wide, 1.).at;
                space.lamp(at, 7. + 7. * flash, 0.6 * flash, Ink::Primary);
            }
        }
    }

    /// The foil the slam peels off the tape below the press: held at the press
    /// and curling away toward its free end.
    fn foil(&self, space: &mut Space) {
        const CUTS: usize = 16;
        let loose = self.open * ramp(SLAM, SLAM + 0.22, self.u);
        if loose <= 0.01 {
            return;
        }
        let long = (1.15 * self.run).min(190.) / self.lap();
        let at = |cut: usize, v: f32| {
            let f = cut as f32 / CUTS as f32;
            let flutter = 5. * (TAU * (1.4 * f - 9. * self.t)).sin() * f;
            let off = loose * (64. * f.powf(1.7) + flutter);
            self.point(self.press_at() + long * f, v * (1. - 0.25 * f), 2. + off)
        };
        for cut in 0..CUTS {
            let fade = loose * mix(1., 0.55, cut as f32 / CUTS as f32);
            let piece = [at(cut, -1.), at(cut, 1.), at(cut + 1, 1.), at(cut + 1, -1.)];
            space.sheet(&piece, 0.25 * fade, Ink::Muted);
            space.line(&[piece[0], piece[3]], 0.6 * fade, 1.4, Ink::Muted);
            space.line(&[piece[1], piece[2]], 0.6 * fade, 1.4, Ink::Muted);
        }
        space.line(&[at(CUTS, -1.), at(CUTS, 1.)], 0.5 * loose, 1.4, Ink::Muted);
    }

    /// The squares the slam cut, tumbling out and down.
    fn confetti(&self, space: &mut Space) {
        let since = (self.u - SLAM).max(0.) * 4.;
        if since <= 0. || self.open <= 0.01 {
            return;
        }
        let (at, _) = self.track(self.press_at());
        for n in 0..CONFETTI {
            let seed = |k: i32| hash(n, k + 50);
            let aside = 2. * seed(1) - 1.;
            let from = self.view.place(add(at, [aside * self.wide, 0., 8.]));
            let speed = mix(30., 78., seed(2));
            let angle = TAU * seed(3);
            let flown = 1. - (-1.7 * since).exp();
            let thrown = [
                speed * angle.cos() * flown,
                speed * (0.8 * angle.sin() - 0.5) * flown + 24. * since * since,
                mix(10., 70., seed(4)) * flown,
            ];
            let pose = Pose::FRONT
                .standing_at(add(from, thrown))
                .turned([0., 0., 1.], TAU * seed(5))
                .turned([1., 0., 0.], TAU * (seed(6) + (0.4 + seed(7)) * since));
            let r = mix(2., 3.8, seed(8));
            let square =
                [[-r, -r, 0.], [r, -r, 0.], [r, r, 0.], [-r, r, 0.]].map(|p| pose.place(p));
            let ink = if n % 3 == 0 { Ink::Primary } else { Ink::Muted };
            space.sheet(&square, 0.25 * self.open, ink);
            let [a, b, c, d] = square;
            space.line(&[a, b, c, d, a], 0.58 * self.open, 1., ink);
        }
    }

    /// Paper dust in the light, turning slowly round with the tape.
    fn dust(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..26 {
                let seed = |k: i32| hash(n, k + 80);
                let angle = TAU * (seed(1) + self.t);
                let r = self.reel * mix(1.1, 1.9, seed(2));
                let y = (self.run + self.reel) * (2. * seed(3) - 1.);
                let at = self.view.place([r * angle.cos(), y, r * angle.sin()]);
                space.dot(at, 1.3 + 1.4 * seed(4), 0.42, Ink::Muted);
            }
        });
    }
}

#[cfg(test)]
mod tests;
