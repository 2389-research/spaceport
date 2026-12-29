//! Cascade: letters tumble down a great stair of mailboxes, each lid kicking
//! them on to the next.
//!
//! You stand at the foot of the stair. A letter lands on a lid, the lid springs up
//! on its hinge, and the letter goes head over heels to the box below. On the
//! reveal the lids rattle, then fly open in a wave from the top of the stair to
//! the bottom, and every box throws a letter of its own to the next one down.
//!
//! Each counted agent has a box, its mark on the front, from the foot of the
//! stair up, blocked first and nearest the viewer. A blocked box is barred: its
//! lid stays shut whatever lands on it. The width buys flights and the height
//! buys steps.

use super::support::{Story, story};
use crate::ambient::{
    bench::{
        Bench, show,
        solid::{badge, glow, mix},
    },
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, near},
    stage::{TAU, clamp, fract, hash, ramp},
};
use spaceport_client::protocol::AgentStatus;

/// How far out and how far down each step of the stair goes.
const TREAD: f32 = 34.;
const DROP: f32 = 27.;
/// How far down the gap one step takes the eye, and the fewest and most steps.
const STEP: f32 = 47.;
const STEPS: (usize, usize) = (3, 14);
/// The width of one box, and the fewest and most side by side.
const BOX: f32 = 49.;
const FLIGHTS: (usize, usize) = (4, 18);
/// The steps from one letter to the next down a flight, and how many of those a
/// letter covers in a loop.
const APART: f32 = 5.;
const COVERED: f32 = 4.;
/// How far a lid swings up, in radians: when a letter lands, and on the reveal.
const KICK: f32 = 1.15;
const WIDE: f32 = 1.75;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let half = (bench.across() as f32, bench.down() as f32);
    let marks = bench.marks();
    let n = marks.len();
    let stair = Stair::at(g.t, bench.load() as f32, story(g, bench), half, n);
    let mut boxes = vec![None; stair.steps * stair.flights];
    for j in 0..n {
        boxes[stair.berth(j, n)] = Some(marks.get(j));
    }
    let mut space = Space::behind(Vec::new());
    stair.dust(&mut space);
    for (place, &status) in boxes.iter().enumerate() {
        stair.mailbox(&mut space, place, status);
        stair.thrown(&mut space, place, status);
    }
    for flight in 0..stair.flights {
        stair.post(&mut space, flight);
    }
    let beat = 0.5 + 0.5 * (4. * TAU * g.t).sin();
    let r = 5.;
    for j in 0..n {
        glow(&mut space, stair.mark(j, n), r, marks.get(j), beat);
    }
    show(g, bench, space);
    for j in 0..n {
        badge(g, bench, stair.mark(j, n), r, marks.get(j));
    }
}

/// The stair at one instant.
///
/// Its own axes are X across the flights, Y down and Z out toward the viewer.
struct Stair {
    t: f32,
    load: f32,
    /// How strongly the reveal shows, and how far through it the stair is.
    open: f32,
    u: f32,
    view: Pose,
    steps: usize,
    flights: usize,
    /// The width of one box.
    wide: f32,
}

impl Stair {
    fn at(t: f32, load: f32, story: Story, half: (f32, f32), agents: usize) -> Self {
        let q = TAU * t;
        let steps = ((2. * half.1 / STEP).round() as usize).clamp(STEPS.0, STEPS.1);
        let room = 1.48 * half.0;
        let flights = ((room / BOX).round() as usize)
            .max(agents.div_ceil(steps))
            .clamp(FLIGHTS.0, FLIGHTS.1.max(agents.div_ceil(steps)));
        // A wide stair swings less, or its ends would leave the gap.
        let swing = (116. / half.0).min(1.);
        let stair = Self {
            t,
            load,
            open: story.e as f32,
            u: story.u as f32,
            view: Pose::FRONT
                .standing_at([0., 0., -6.])
                .turned([1., 0., 0.], -0.62 - 0.05 * q.cos())
                .turned([0., 1., 0.], swing * (0.04 + 0.19 * q.sin())),
            steps,
            flights,
            wide: room / flights as f32,
        };
        stair.settled(half.1)
    }

    /// This stair moved up or down until its foot stands at the foot of a gap `low`
    /// from its middle, so the front boxes are whole however the view swings.
    fn settled(self, low: f32) -> Self {
        let front = self.tread(self.steps as f32 - 1., 0);
        let sunk = [-front[0], front[0]].map(|x| {
            let foot = add([x, front[1], front[2]], [0., DROP, 0.5 * TREAD]);
            let p = self.view.place(foot);
            (low - 8.) / near(p[2]) - p[1]
        });
        // The far end swings one way as much as the near end swings the other.
        let swung = self.view.aim([0., 0., front[2]])[0];
        let at = add(self.view.at, [-0.5 * swung, sunk[0].min(sunk[1]), 0.]);
        Self {
            view: self.view.standing_at(at),
            ..self
        }
    }

    /// The step and the flight of box `place`: along each step in turn, from the
    /// foot of the stair.
    fn stand(&self, place: usize) -> (usize, usize) {
        (self.steps - 1 - place / self.flights, place % self.flights)
    }

    /// The box agent `j` of `n` has: they are spread over the whole stair.
    fn berth(&self, j: usize, n: usize) -> usize {
        j * self.steps * self.flights / n.max(1)
    }

    /// How far across flight `flight` is.
    fn aside(&self, flight: usize) -> f32 {
        (flight as f32 + 0.5 - 0.5 * self.flights as f32) * self.wide
    }

    /// The middle of the lid on step `step` of `flight`, `step` a number of steps
    /// from the top that need not be whole.
    fn tread(&self, step: f32, flight: usize) -> V3 {
        let down = step - 0.5 * (self.steps as f32 - 1.);
        [self.aside(flight), DROP * down, TREAD * down]
    }

    /// Where the letters down `flight` are, in steps from the top. One not yet on
    /// the stair is above 0.
    fn letters(&self, flight: usize) -> impl Iterator<Item = f32> {
        let run = (self.steps as f32 / APART).ceil() + 1.;
        let late = 1.7 * flight as f32 + 3. * hash(flight as i32, 12);
        let gone = COVERED * self.t;
        (0..run as usize)
            .map(move |n| APART * run * fract((n as f32 + gone + late / APART) / run) - 1.6)
    }

    /// How far the lid on `step` of `flight` is up, in radians.
    fn lid(&self, step: usize, flight: usize, status: Option<AgentStatus>) -> f32 {
        if status == Some(AgentStatus::Blocked) {
            return 0.;
        }
        let kicked = self.letters(flight).map(|at| {
            let since = at - step as f32;
            ramp(0., 0.2, since) * (1. - ramp(0.4, 1.3, since))
        });
        let kick = kicked.fold(0., f32::max) * KICK * mix(0.75, 1., self.load);
        let wave = self.wave(step);
        let flung = ramp(0., 0.12, wave) * (1. - ramp(0.6, 1., wave));
        let rattle = ramp(-0.3, -0.05, wave) * (1. - ramp(-0.05, 0.1, wave));
        let shake = 0.13 * rattle * (0.5 + 0.5 * (TAU * 60. * self.t + step as f32).sin());
        kick.max(self.open.min(1.) * (WIDE * flung + shake))
    }

    /// How far through its own part of the reveal `step` is: under 0 before the
    /// wave gets there, and 1 when its lid has closed again.
    fn wave(&self, step: usize) -> f32 {
        let late = 0.24 * step as f32 / self.steps as f32;
        (self.u - 0.3 - late) / 0.42
    }

    /// One box: its front and sides, the light inside, its lid, and the bar over a
    /// blocked one.
    fn mailbox(&self, space: &mut Space, place: usize, status: Option<AgentStatus>) {
        let (step, flight) = self.stand(place);
        let at = self.tread(step as f32, flight);
        let pose = self.view.moved(at);
        let (x, z) = (0.5 * self.wide - 1.4, 0.5 * TREAD);
        let held = status.is_some();
        let tin = Finish {
            ink: Ink::Primary,
            face: 0.25,
            edge: if held { 0.5 } else { 0.32 },
            width: if held { 1.2 } else { 0.9 },
        };
        let corner = |x: f32, y: f32, z: f32| pose.place([x, y, z]);
        let front = [
            corner(-x, 1., z),
            corner(x, 1., z),
            corner(x, DROP - 1., z),
            corner(-x, DROP - 1., z),
        ];
        space.plate(&front, pose.facing(), tin);
        // The side walls show at the two ends of the stair.
        for (end, side) in [(0, -1.), (self.flights - 1, 1.)] {
            if flight == end {
                let foot = 2.4 * DROP;
                let wall = [
                    corner(side * x, 1., -z),
                    corner(side * x, 1., z),
                    corner(side * x, foot, z),
                    corner(side * x, foot, -z),
                ];
                let steel = Finish { edge: 0., ..tin };
                space.plate(&wall, pose.aim([side, 0., 0.]), steel);
                space.line(&wall[..3], 0.42, 1., Ink::Primary);
            }
        }
        let up = self.lid(step, flight, status);
        let ajar = clamp(up / KICK);
        if ajar > 0.02 {
            let mouth = [
                corner(-x + 2., 1., -z + 2.),
                corner(x - 2., 1., -z + 2.),
                corner(x - 2., 1., z - 1.),
                corner(-x + 2., 1., z - 1.),
            ];
            space.sheet(&mouth, 0.25 * ajar, Ink::Muted);
            space.lamp(corner(0., 3., -2.), 5., 0.42 * ajar, Ink::Muted);
        }
        let hinge = pose.moved([0., 0., -z]).turned([1., 0., 0.], up);
        space.block(&hinge.moved([0., -1., z]), [x, 1.4, z - 1.], tin);
        let lip = [-x, x].map(|x| hinge.place([x, -2.4, 2. * z - 1.]));
        space.line(&lip, 0.6, 1.8 + 0.8 * ajar, Ink::Muted);
        // The slot in the front, or the bar that holds a blocked lid down.
        if status == Some(AgentStatus::Blocked) {
            let bar = Finish {
                ink: Ink::Muted,
                face: 0.25,
                edge: 0.6,
                width: 1.3,
            };
            space.block(&pose.moved([0., -4., 3.]), [x + 1., 1.8, 3.2], bar);
            for side in [-1., 1.] {
                space.block(&pose.moved([side * x, 4., 3.]), [1.8, 8., 3.2], bar);
            }
        } else {
            let slot = [-0.55 * x, 0.55 * x].map(|x| corner(x, 5., z + 0.4));
            space.line(&slot, 0.48, 1.4, Ink::Primary);
        }
    }

    /// The letters on their way down `flight`.
    fn post(&self, space: &mut Space, flight: usize) {
        let last = self.steps as f32 - 1.;
        for at in self.letters(flight) {
            let shown = ramp(-1.6, -0.8, at) * (1. - ramp(last + 0.5, last + 1.4, at));
            if shown <= 0.01 {
                continue;
            }
            let from = at.floor();
            self.hop(
                space,
                (from, flight),
                at - from,
                (15. + 9. * self.load, 1.),
                shown,
            );
        }
    }

    /// The letter box `place` throws on the reveal.
    fn thrown(&self, space: &mut Space, place: usize, status: Option<AgentStatus>) {
        if self.open <= 0.01 || status == Some(AgentStatus::Blocked) {
            return;
        }
        let (step, flight) = self.stand(place);
        let f = clamp((self.wave(step) - 0.04) / 0.8);
        let shown = self.open * ramp(0., 0.1, f) * (1. - ramp(0.86, 1., f));
        if shown <= 0.01 {
            return;
        }
        let high = 46. + 26. * hash(place as i32, 7);
        let turns = 1. + (place % 2) as f32;
        self.hop(space, (step as f32, flight), f, (high, turns), shown);
    }

    /// Where a letter is, `f` of the way through its hop off step `from`, and the
    /// way it is turned.
    fn flight(&self, (from, flight): (f32, usize), f: f32, (high, turns): (f32, f32)) -> Pose {
        let start = self.tread(from, flight);
        let end = self.tread(from + 1., flight);
        let along: V3 = core::array::from_fn(|k| mix(start[k], end[k], f));
        let lift = 4. * high * f * (1. - f) + 4.;
        // It leaves flat, turns over in the air, and lands flat.
        let over = TAU * turns * ramp(0.05, 0.95, f);
        self.view
            .moved(add(along, [0., -lift, 0.]))
            .turned([1., 0., 0.], 0.25 * TAU - over)
    }

    /// One letter part way through a hop: its envelope and its flap.
    fn hop(&self, space: &mut Space, from: (f32, usize), f: f32, how: (f32, f32), shown: f32) {
        let pose = self.flight(from, f, how);
        let (x, y) = (0.32 * self.wide.min(56.), 0.21 * self.wide.min(56.));
        let [a, b, c, d] =
            [[-x, -y], [x, -y], [x, y], [-x, y]].map(|[x, y]| pose.place([x, y, 0.]));
        space.sheet(&[a, b, c, d], 0.25 * shown, Ink::Muted);
        space.sheet(
            &[a, b, pose.place([0., 0.2 * y, 0.])],
            0.25 * shown,
            Ink::Muted,
        );
        space.line(&[a, b, c, d, a], 0.6 * shown, 1.5, Ink::Muted);
        let flap = [a, pose.place([0., 0.2 * y, 0.]), b];
        space.line(&flap, 0.6 * shown, 1.2, Ink::Muted);
    }

    /// Where the mark of agent `j` of `n` is: on the front of its box.
    fn mark(&self, j: usize, n: usize) -> V3 {
        let (step, flight) = self.stand(self.berth(j, n));
        let at = self.tread(step as f32, flight);
        self.view
            .place(add(at, [0., 0.58 * DROP, 0.5 * TREAD + 0.6]))
    }

    /// Scraps of paper that drift down over the stair.
    fn dust(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..30 {
                let seed = |k: i32| hash(n, k + 40);
                let along = fract(seed(1) + self.t * (1 + n % 2) as f32);
                let mut at = self.tread(mix(-1.5, self.steps as f32, along), 0);
                at[0] = self.wide * self.flights as f32 * (seed(2) - 0.5);
                at[1] -= mix(16., 70., seed(3)) + 5. * (TAU * (3. * along + seed(4))).sin();
                let a = 0.5 * ramp(0., 0.1, along) * (1. - ramp(0.9, 1., along));
                space.dot(self.view.place(at), 1.4 + 1.4 * seed(5), a, Ink::Muted);
            }
        });
    }
}

#[cfg(test)]
mod tests;
