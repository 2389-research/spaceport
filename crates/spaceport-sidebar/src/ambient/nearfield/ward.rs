//! Ward: a machine cuts the fleet a key.
//!
//! The key lies away from the viewer with its bow at the near end. Two wheels run
//! down it, one along either edge, and leave teeth behind them in a stream of
//! sparks. On the reveal the wheels stand back and the jaws turn the finished key
//! over, light running along its teeth. It leaves over the viewer's shoulder, and
//! a fresh blank comes in from the far end behind it.
//!
//! Each counted agent has a station on the rails either side of the key and the
//! tooth beside it, blocked first and nearest the viewer. A working station's
//! tooth is cut deep. A blocked one is clamped: the wheel lifts over it and the
//! metal there is left whole. A long gap opens another machine.

use super::support::{Bay, bays, relay, story};
use crate::ambient::{
    bench::{
        Bench, show,
        solid::{badge, fitted, glow, mix},
    },
    draw::{G, Ink, Part},
    space::{Cover, EYE, Finish, Pose, Sector, Space, V3, add, round},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The length of gap one machine asks for, down it and across it, and the most a
/// gap holds.
const PITCH: (f64, f64) = (620., 236.);
const MACHINES: (usize, usize) = (2, 3);
/// The room one machine is composed in.
const ROOM: (f64, f64) = (228., 236.);
/// The most the machine leans away from the viewer, in radians.
const LEAN: f32 = 0.36;
/// How far toward the viewer the middle of it is.
const NEARER: f32 = 30.;
/// Half the key's width and half its thickness, and the radius of its bow.
const BLADE: f32 = 28.;
const THICK: f32 = 6.;
const BOW: f32 = 33.;
/// The deepest a tooth is cut, and the radius of a wheel.
const DEEP: f32 = 15.;
const WHEEL: f32 = 17.;
/// How far out from the key the rails are.
const RAIL: f32 = 78.;
/// The length of key one station takes, and the fewest and most down a side.
const STATION: f32 = 27.;
const STATIONS: (usize, usize) = (5, 20);
/// Where the corners of a tooth's cut are, as shares of its station.
const CUT: [f32; 4] = [0.1, 0.32, 0.68, 0.9];
/// How far a wheel stands off the key when it is not cutting.
const CLEAR: f32 = 17.;
/// The seconds of the loop each act starts and ends at. The cut runs over the end
/// of the loop.
const CUTTING: (f32, f32) = (10.7, 16.9);
const TURNING: (f32, f32) = (5.9, 7.2);
const LEAVING: (f32, f32) = (8.2, 9.5);
const COMING: (f32, f32) = (8.7, 10.3);

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let vertical = bench.down() >= bench.across();
    let (pitch, most) = if vertical {
        (PITCH.0, MACHINES.0)
    } else {
        (PITCH.1, MACHINES.1)
    };
    for bay in bays(bench, pitch, most) {
        let size = fitted(bench, bay.step, ROOM);
        let high = if vertical {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        let machine = Machine::at(
            g.t,
            bench.load() as f32,
            relay(story, bay.i, bay.n) as f32,
            high as f32,
            &bay,
        );
        machine.draw(g, bench.inset((bay.x, bay.y), size), &bay);
    }
}

/// One machine at one instant.
///
/// Its own axes are X across the key, Y along it toward its bow, and Z up off its
/// face.
struct Machine {
    /// The second of the loop.
    s: f32,
    load: f32,
    open: f32,
    i: usize,
    view: Pose,
    /// Where the key's tip and the end of its bow are along it.
    ends: (f32, f32),
    /// The stations down either side, and who has each: the left ones first.
    stations: usize,
    crew: Vec<Option<AgentStatus>>,
}

impl Machine {
    fn at(t: f32, load: f32, open: f32, high: f32, bay: &Bay) -> Self {
        let q = TAU * t + 1.4 * bay.i as f32;
        // A longer machine leans less, so its near end stays in the gap.
        let lean = LEAN * (460. / high).min(1.);
        let (sin, cos) = lean.sin_cos();
        // Where along the key the eye meets the two ends of the room.
        let reach = |low: f32| low * (EYE - NEARER) / (EYE * cos + low * sin);
        let ends = (reach(22. - 0.5 * high), reach(0.5 * high - 13.));
        let n = bay.c.len();
        let blade = ends.1 - 2.4 * BOW - ends.0;
        let stations = ((blade / STATION) as usize)
            .clamp(STATIONS.0, STATIONS.1)
            .max(n.div_ceil(2));
        let mut crew = vec![None; 2 * stations];
        for j in 0..n {
            crew[berth(j, n, stations)] = Some(bay.c.get(j));
        }
        Self {
            s: 12. * fract(t),
            load,
            open,
            i: bay.i,
            view: Pose::FRONT
                .standing_at([0., 0., NEARER])
                .turned([1., 0., 0.], lean)
                .turned([0., 1., 0.], 0.12 + 0.26 * q.sin()),
            ends,
            stations,
            crew,
        }
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: &Bay) {
        let covers = [0., 1.].map(|side| {
            let (at, _) = self.wheel(side as usize);
            Cover::Ring {
                pose: self.view.moved(add(at, [0., 0., 4.])),
                inner: 0.,
                outer: WHEEL,
            }
        });
        let mut space = Space::behind(covers.to_vec());
        self.dust(&mut space);
        self.key(&mut space, self.leaving(), true);
        self.key(&mut space, self.coming(), false);
        self.jaws(&mut space);
        space.inside(|space| {
            for side in 0..2 {
                self.rail(space, side);
                self.cutter(space, side);
            }
        });
        let n = bay.c.len();
        let r = if n > 24 { 3.5 } else { 4.6 };
        let beat = 0.5 + 0.5 * (4. * TAU * self.s / 12.).sin();
        for j in 0..n {
            glow(&mut space, self.mark(j, n), r, bay.c.get(j), beat);
        }
        show(g, bench, space);
        for j in 0..n {
            badge(g, bench, self.mark(j, n), r, bay.c.get(j));
        }
    }

    /// How far through an act the loop is, eased.
    fn act(&self, (from, to): (f32, f32)) -> f32 {
        // An act that runs over the end of the loop is read a loop later.
        let s = if to > 12. && self.s < from - 1. {
            self.s + 12.
        } else {
            self.s
        };
        ramp(from, to, s)
    }

    /// How far down the key the wheels are: 0 at its tip and 1 at its shoulder.
    fn feed(&self) -> f32 {
        let (from, to) = CUTTING;
        let s = if self.s < from - 1. {
            self.s + 12.
        } else {
            self.s
        };
        let run = clamp((s - from) / (to - from));
        // They run back up while they stand clear.
        let back = ramp(5.9, 9., self.s) * f32::from(self.s < from);
        let down = run * (1. - back);
        // It starts and stops gently and keeps an even pace between.
        mix(down, ramp(0., 1., down), 0.35)
    }

    /// How far the wheels stand clear of the key.
    fn clear(&self) -> f32 {
        let out = ramp(4.95, 5.5, self.s) * (1. - ramp(10.1, 10.7, self.s));
        CLEAR * out
    }

    /// How far along its own length the key in the jaws has gone toward the
    /// viewer.
    fn leaving(&self) -> f32 {
        let f = clamp((self.s - LEAVING.0) / (LEAVING.1 - LEAVING.0));
        f * f * f * 1.6 * (self.ends.1 - self.ends.0)
    }

    /// How far short of the jaws the next blank is.
    fn coming(&self) -> f32 {
        let f = 1. - clamp((self.s - COMING.0) / (COMING.1 - COMING.0));
        -f * f * 1.5 * (self.ends.1 - self.ends.0)
    }

    /// How far over the jaws have turned the key.
    fn turn(&self) -> f32 {
        let f = self.act(TURNING);
        // It winds back a little first.
        let wind = ramp(5.6, 5.9, self.s) * (1. - ramp(5.9, 6.4, self.s));
        PI * f - 0.22 * wind
    }

    /// Where the blade starts and ends along the key.
    fn blade(&self) -> (f32, f32) {
        (self.ends.0 + 9., self.ends.1 - 2.4 * BOW)
    }

    /// The place along the key `at` stations from its tip.
    fn along(&self, at: f32) -> f32 {
        let (tip, shoulder) = self.blade();
        mix(tip, shoulder, at / self.stations as f32)
    }

    /// How deep the finished key is cut on `side`, `at` stations from its tip.
    fn cut(&self, side: usize, at: f32) -> f32 {
        let station = (at.max(0.) as usize).min(self.stations - 1);
        let f = at - station as f32;
        let slope =
            clamp((f - CUT[0]) / (CUT[1] - CUT[0])).min(clamp((CUT[3] - f) / (CUT[3] - CUT[2])));
        let seed = hash((station + 40 * self.i) as i32, side as i32 + 8);
        let deep = match self.crew[side * self.stations + station] {
            Some(AgentStatus::Blocked) => 0.,
            Some(AgentStatus::Working) => mix(0.82, 1., seed),
            _ => mix(0.3, 0.8, seed),
        };
        DEEP * deep * slope
    }

    /// How deep the key in the jaws is cut so far on `side`, `at` stations from its
    /// tip. Every cut key is whole until the wheels have been by.
    fn made(&self, side: usize, at: f32) -> f32 {
        let by = self.feed() * self.stations as f32;
        let standing = (4.95..COMING.1).contains(&self.s);
        let done = if standing { 1. } else { clamp((by - at) / 0.3) };
        self.cut(side, at) * done
    }

    /// Where a wheel's middle is, and whether it is in the metal.
    fn wheel(&self, side: usize) -> (V3, bool) {
        let way = if side == 0 { -1. } else { 1. };
        let at = self.feed() * self.stations as f32;
        let station = (at as usize).min(self.stations - 1);
        let clamped = self.crew[side * self.stations + station] == Some(AgentStatus::Blocked);
        let f = at - station as f32;
        let over = if clamped {
            9. * ramp(0., 0.25, f) * (1. - ramp(0.75, 1., f))
        } else {
            0.
        };
        let deep = self.cut(side, at);
        let off = self.clear() + over;
        let x = BLADE - deep + WHEEL + off;
        ([way * x, self.along(at), 0.], off < 0.5 && deep > 1.)
    }

    /// A key `gone` along its own length: the one in the jaws, or the next blank.
    fn key(&self, space: &mut Space, gone: f32, held: bool) {
        if held && self.s > LEAVING.1 && self.s < COMING.1 || !held && self.s < COMING.0 {
            return;
        }
        if !held && self.s >= COMING.1 {
            return;
        }
        let turn = if held && self.s < COMING.1 {
            self.turn()
        } else {
            0.
        };
        let gone = if held && self.s >= COMING.1 { 0. } else { gone };
        let pose = self.view.moved([0., gone, 0.]).turned([0., 1., 0.], turn);
        self.steel(space, &pose, held);
        self.bow(space, &pose);
    }

    /// The blade of a key: its two faces, its cut edges and the groove down it.
    fn steel(&self, space: &mut Space, pose: &Pose, held: bool) {
        let steps: Vec<f32> = core::iter::once(0.)
            .chain((0..self.stations).flat_map(|n| CUT.map(|f| n as f32 + f)))
            .chain(core::iter::once(self.stations as f32))
            .collect();
        let edge = |side: usize, at: f32| {
            let way = if side == 0 { -1. } else { 1. };
            let deep = if held { self.made(side, at) } else { 0. };
            // The tip is brought to a point.
            let point = 15. * (1. - ramp(0., 0.6, at));
            way * (BLADE - deep - point)
        };
        let shine = self.open * ramp(6.6, 6.8, self.s) * (1. - ramp(8., 8.3, self.s));
        let sweep = 1.25 * (1. - clamp((self.s - 6.7) / 1.3)) * self.stations as f32;
        for pair in steps.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let y = [self.along(a), self.along(b)];
            let lit = if held {
                shine * (1. - clamp((a - sweep).abs() / 2.6))
            } else {
                0.
            };
            for side in 0..2 {
                let x = [edge(side, a), edge(side, b)];
                for (z, up) in [(THICK, 1.), (-THICK, -1.)] {
                    let face = [
                        pose.place([0., y[0], z]),
                        pose.place([x[0], y[0], z]),
                        pose.place([x[1], y[1], z]),
                        pose.place([0., y[1], z]),
                    ];
                    let out = pose.aim([0., 0., up]);
                    space.face(&face, out, 0.25, Ink::Muted);
                    if space.sees(face[1], out) {
                        let a = 0.58;
                        space.line(&face[1..3], a, 1.6 + 1.6 * lit, Ink::Muted);
                    }
                }
                let wall = [
                    pose.place([x[0], y[0], -THICK]),
                    pose.place([x[1], y[1], -THICK]),
                    pose.place([x[1], y[1], THICK]),
                    pose.place([x[0], y[0], THICK]),
                ];
                let run = [y[1] - y[0], x[0] - x[1]];
                let way = if side == 0 { -1. } else { 1. };
                let long = run[0].hypot(run[1]).max(1e-3);
                let out = pose.aim([way * run[0] / long, way * run[1] / long, 0.]);
                space.face(&wall, out, 0.25, Ink::Primary);
                if lit > 0.05 {
                    space.sheet(&wall, 0.25 * lit, Ink::Muted);
                    space.line(&wall[2..], 0.6 * lit, 2.6, Ink::Primary);
                    space.lamp(wall[3], 7. * lit, 0.5 * lit, Ink::Muted);
                }
            }
        }
        let (from, to) = (self.along(0.7), self.along(self.stations as f32) + 4.);
        for (z, up) in [(THICK, 1.), (-THICK, -1.)] {
            if space.sees(pose.place([0., 0., z]), pose.aim([0., 0., up])) {
                for x in [-4.6, 4.6] {
                    let cuts =
                        [0., 0.25, 0.5, 0.75, 1.].map(|f| pose.place([x, mix(from, to, f), z]));
                    for run in cuts.windows(2) {
                        space.line(run, 0.44, 1.1, Ink::Primary);
                    }
                }
            }
        }
    }

    /// The bow of a key: a thick ring with a ward of three leaves cut in it, and
    /// the shoulder it joins the blade at.
    fn bow(&self, space: &mut Space, pose: &Pose) {
        const PARTS: usize = 9;
        let steel = Finish {
            ink: Ink::Muted,
            face: 0.25,
            edge: 0.56,
            width: 1.5,
        };
        let middle = pose.moved([0., self.ends.1 - BOW, 0.]);
        for part in 0..PARTS {
            let ring = Sector {
                inner: 0.6 * BOW,
                outer: BOW,
                z: (-THICK, THICK),
                start: TAU * part as f32 / PARTS as f32,
                span: TAU / PARTS as f32,
            };
            space.sector(&middle, &ring, steel);
        }
        for leaf in 0..3 {
            let turn = -0.25 * TAU + TAU * leaf as f32 / 3.;
            let at = middle.moved(round(0.27 * BOW, turn, 0.));
            space.arc(&at, (0.24 * BOW, 0.), (0., TAU), 0.5, 1.3, Ink::Primary);
        }
        let shoulder = pose.moved([0., self.ends.1 - 2.2 * BOW, 0.]);
        space.block(&shoulder, [BLADE + 5., 5., THICK + 2.], steel);
    }

    /// The jaws that hold the key by its shoulder and turn it over.
    fn jaws(&self, space: &mut Space) {
        let steel = Finish {
            ink: Ink::Primary,
            face: 0.25,
            edge: 0.52,
            width: 1.2,
        };
        let apart = 13. * ramp(7.8, 8.2, self.s) * (1. - ramp(10.4, 10.7, self.s));
        let turn = if self.s < COMING.1 { self.turn() } else { 0. };
        let pose = self
            .view
            .moved([0., self.ends.1 - 2.2 * BOW, 0.])
            .turned([0., 1., 0.], turn);
        for way in [-1., 1.] {
            space.block(
                &pose.moved([way * (BLADE + 11. + apart), 0., 0.]),
                [7., 8., 9.],
                steel,
            );
            let ram = [18. + apart, 28.].map(|x| pose.place([way * (BLADE + x), 0., 0.]));
            space.line(&ram, 0.5, 4., Ink::Primary);
        }
    }

    /// A rail, with a bracket at every station.
    fn rail(&self, space: &mut Space, side: usize) {
        const SPANS: usize = 7;
        let way = if side == 0 { -1. } else { 1. };
        let (tip, shoulder) = (self.along(0.) - 8., self.along(self.stations as f32) + 6.);
        for x in [RAIL - 4., RAIL + 4.] {
            for span in 0..SPANS {
                let run = [span, span + 1].map(|n| {
                    let y = mix(tip, shoulder, n as f32 / SPANS as f32);
                    self.view.place([way * x, y, -9.])
                });
                space.line(&run, 0.52, 1.8, Ink::Primary);
            }
        }
        for station in 0..self.stations {
            let y = self.along(station as f32 + 0.5);
            let tie = [RAIL - 4., RAIL + 4.].map(|x| self.view.place([way * x, y, -9.]));
            space.line(&tie, 0.4, 1.1, Ink::Primary);
            if self.crew[side * self.stations + station] == Some(AgentStatus::Blocked) {
                self.clamp(space, way, y);
            }
        }
    }

    /// The clamp over a blocked station's length of the key.
    fn clamp(&self, space: &mut Space, way: f32, y: f32) {
        // It lets go while the key is turned and changed.
        let off = 22. * ramp(4.95, 5.5, self.s) * (1. - ramp(10.3, 10.7, self.s));
        let steel = Finish {
            ink: Ink::Primary,
            face: 0.25,
            edge: 0.58,
            width: 1.3,
        };
        let half = (0.3 * self.along(1.) - 0.3 * self.along(0.)).min(8.);
        let x = way * (BLADE + 1. + off);
        for z in [-THICK - 2.4, THICK + 2.4] {
            space.block(
                &self.view.moved([x - way * 3., y, z]),
                [6., half, 1.8],
                steel,
            );
        }
        let arm = [x + way * 3., way * (RAIL - 4.)].map(|x| self.view.place([x, y, -4.]));
        space.line(&arm, 0.5, 2.2, Ink::Primary);
    }

    /// One cutter: its carriage on the rail, its arm, its wheel and the sparks it
    /// strikes.
    fn cutter(&self, space: &mut Space, side: usize) {
        const TEETH: usize = 14;
        let way = if side == 0 { -1. } else { 1. };
        let (at, cutting) = self.wheel(side);
        let steel = Finish {
            ink: Ink::Primary,
            face: 0.25,
            edge: 0.58,
            width: 1.3,
        };
        let carriage = self.view.moved([way * RAIL, at[1], -5.]);
        space.block(&carriage, [8., 11., 5.], steel);
        let arm = [0.5 * (at[0] + way * (RAIL - 8.)), at[1], -6.];
        let long = 0.5 * (RAIL - 8. - at[0].abs()).max(1.);
        space.block(&self.view.moved(arm), [long, 3.4, 2.4], steel);
        let spin = -way * TAU * 40. * self.s / 12.;
        let wheel = self.view.moved(at);
        let saw: Vec<V3> = (0..=2 * TEETH)
            .map(|n| {
                let r = if n % 2 == 0 { WHEEL } else { 0.84 * WHEEL };
                let turn = spin + TAU * n as f32 / (2 * TEETH) as f32;
                wheel.place(round(r, turn, 3.))
            })
            .collect();
        space.face(&saw, wheel.facing(), 0.25, Ink::Primary);
        for run in saw.windows(5).step_by(4) {
            space.line(run, 0.6, 1.4, Ink::Primary);
        }
        space.lathe(
            &wheel,
            &[(0.84 * WHEEL, -3.), (0.84 * WHEEL, 3.)],
            14,
            Finish { edge: 0., ..steel },
        );
        for n in 0..3 {
            let hole = wheel.moved(round(0.5 * WHEEL, spin + TAU * n as f32 / 3., 3.2));
            space.arc(&hole, (2.6, 0.), (0., TAU), 0.5, 1., Ink::Muted);
        }
        space.arc(&wheel, (3., 3.4), (0., TAU), 0.6, 1.6, Ink::Muted);
        if cutting {
            self.sparks(space, add(at, [-way * WHEEL, 0., 2.]), way);
        }
    }

    /// The sparks off a wheel where it meets the key.
    fn sparks(&self, space: &mut Space, from: V3, way: f32) {
        let hot = mix(0.4, 1., self.load);
        for n in 0..26 {
            let seed = |k: i32| hash(n, k + 30);
            let f = fract(seed(1) + 18. * self.s / 12.);
            let spread = 0.9 * (seed(2) - 0.5);
            let reach = mix(34., 96., seed(3)) * hot;
            let at = |f: f32| {
                self.view.place(add(
                    from,
                    [
                        way * reach * f * (0.25 + spread),
                        // They come toward the viewer and drop off the key.
                        reach * f,
                        mix(6., 34., seed(4)) * f * (1.4 - f),
                    ],
                ))
            };
            let a = 0.6 * (1. - f).powf(0.8);
            space.line(&[at(f), at(f + 0.17)], a, 2.1, Ink::Muted);
        }
        space.lamp(self.view.place(from), 9., 0.6 * hot, Ink::Muted);
    }

    /// Where the mark of agent `j` of `n` is: over its station on the rail.
    fn mark(&self, j: usize, n: usize) -> V3 {
        let place = berth(j, n, self.stations);
        let (side, station) = (place / self.stations, place % self.stations);
        let way = if side == 0 { -1. } else { 1. };
        // In a crowd neighbours stand on either side of the rail.
        let aside = match (self.stations > 12, station.is_multiple_of(2)) {
            (false, _) => 0.,
            (true, true) => 6.,
            (true, false) => -7.,
        };
        self.view
            .place([way * (RAIL + aside), self.along(station as f32 + 0.5), 3.])
    }

    /// Filings that hang in the light.
    fn dust(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..26 {
                let seed = |k: i32| hash(n + 30 * self.i as i32, k + 100);
                let f = fract(seed(1) + (1 + n % 2) as f32 * self.s / 12.);
                let at = self.view.place([
                    100. * (2. * seed(2) - 1.),
                    mix(self.ends.0, self.ends.1, f),
                    mix(-40., 40., seed(3)),
                ]);
                let a = 0.5 * ramp(0., 0.1, f) * (1. - ramp(0.9, 1., f));
                space.dot(at, 1.2 + 1.3 * seed(4), a, Ink::Muted);
            }
        });
    }
}

/// The station agent `j` of `n` has, of `stations` down each side: left and right
/// in turn from the near end, spread down the whole of the key.
fn berth(j: usize, n: usize, stations: usize) -> usize {
    let pairs = n.div_ceil(2).max(1);
    let from_bow = (j / 2) * stations / pairs + (stations - 1) / (2 * pairs);
    let station = stations - 1 - from_bow.min(stations - 1);
    (j % 2) * stations + station
}

#[cfg(test)]
mod tests;
