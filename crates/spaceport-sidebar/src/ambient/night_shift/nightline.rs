//! Nightline: cable cars crossing a ring ferry's shaft, one lit window for each
//! passenger the fleet lists.
//!
//! The viewer hangs in the middle of the shaft, so the landings overhead show
//! their undersides and the ones below show their decks. Each car runs its own
//! diagonal, out of the far side of the shaft and up to the near one, slows,
//! docks and goes back; no two are in step, so one is always arriving. A car
//! with a blocked passenger runs on its brake lamps and holds its station at red.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Pose, Space, V3, add, round},
    stage::{TAU, clamp, fract, hash, ramp},
};
use super::{
    bench::Bench,
    stand::{Lot, deck, finish, hoop, lots, prism, token},
    support::{SIDES, Slice, ink, marks, stars},
};
use core::f32::consts::PI;

/// The room one shaft is composed for, and the most a gap earns.
const LOT: (f32, f32) = (290., 470.);
const MOST: f32 = 3.;
/// The room one car's line takes down the shaft.
const LINE: f32 = 158.;
/// The shaft's radius, and the room between two of its landings.
const SHAFT: f32 = 102.;
const LANDING: f32 = 74.;
/// How far each side of the middle a car runs, how far back and forward its line
/// carries it on the way, and how far the cable hangs under its own weight.
const RUN: f32 = 47.;
const LEAN: f32 = 0.5;
const SAG: f32 = 17.;
/// Half a car's length, height and depth, and how far under the cable it hangs.
const CAR: V3 = [43., 18., 14.];
const HANGS: f32 = 43.;
/// The share of a round trip a car spends crossing one way; the rest it is docked.
const CROSSING: f32 = 0.4;

pub(super) fn plot(b: &Bench, g: &mut G) {
    stars(b, g, 46, -b.y, b.y);
    for lot in lots(b, LOT, MOST) {
        let lines = (2. * lot.half.1 / LINE + 0.3).floor().clamp(2., 3.) as usize;
        let cars: Vec<Car> = (0..lines).map(|n| Car::at(g.t, n, lines, &lot)).collect();
        let covers = cars.iter().map(Car::cover).collect();
        let mut space = Space::behind(covers);
        shaft(&mut space, g.t, lot.half.1);
        for (n, car) in cars.iter().enumerate() {
            let riders = marks(lot.c.slots(), n, lines);
            car.line(&mut space, &riders);
            car.body(&mut space, b.load);
            car.windows(&mut space, &riders);
            car.sparks(&mut space);
        }
        b.within(lot.at, 1.).show(g, space);
    }
}

/// One car at one instant, and the line it runs on.
struct Car {
    n: usize,
    /// How far down the shaft its line crosses the middle.
    level: f32,
    /// 1 when its near end is on the right, -1 when it is on the left.
    side: f32,
    /// Where it is along its run, from -1 at the far end to 1 at the near one.
    along: f32,
    /// How fast it is going along its own length, from -1 to 1.
    ahead: f32,
    /// How hard it is braking or pulling away, from -1 to 1.
    pull: f32,
    pose: Pose,
}

impl Car {
    fn at(t: f32, n: usize, lines: usize, lot: &Lot) -> Self {
        let pitch = 2. * lot.half.1 / lines as f32;
        let level = (n as f32 + 0.5 - lines as f32 / 2.) * 0.9 * pitch - 0.21 * pitch;
        let side = if (n + lot.i).is_multiple_of(2) {
            1.
        } else {
            -1.
        };
        let (along, speed, pull) = trip(fract(t + n as f32 / lines as f32 + 0.5 * lot.i as f32));
        let hung = cable(level, side, side * (RUN * along - 5.));
        let sway = 0.13 * pull * side + 0.018 * (3. * TAU * t + n as f32).sin();
        let pose = Pose::FRONT
            .moved(hung)
            .turned([0., 1., 0.], -side * LEAN.atan())
            .turned([0., 0., 1.], sway);
        Self {
            n,
            level,
            side,
            along,
            ahead: side * speed,
            pull,
            pose,
        }
    }

    fn hull(&self) -> Pose {
        self.pose.moved([0., HANGS, 0.])
    }

    fn cover(&self) -> Cover {
        Cover::Panel {
            pose: self.hull().moved([0., 0., CAR[2]]),
            half: (CAR[0], CAR[1]),
        }
    }

    /// The cables and the station at each end, at red while a rider is blocked.
    fn line(&self, space: &mut Space, riders: &Slice) {
        for (lift, a, width) in [(0., 0.52, 1.7), (-5., 0.3, 0.9)] {
            space.curve(
                (24, 3),
                |share| {
                    let x = 250. * (share - 0.5);
                    add(cable(self.level, self.side, x), [0., lift, 0.])
                },
                a,
                width,
                Ink::Primary,
            );
        }
        let blocked = riders.blocked() > 0;
        for end in SIDES {
            let head = cable(self.level, self.side, end * 97.);
            let stand = Pose::FRONT
                .moved(head)
                .turned([0., 1., 0.], -self.side * LEAN.atan());
            let steel = finish(Ink::Primary, 0.18, 0.44, 1.1);
            space.block(&stand.moved([5. * end, 4., 0.]), [6., 9., 9.], steel);
            space.part(Part::Plate, |space| {
                space.block(&stand.moved([0., 66., 0.]), [13., 2.4, 17.], steel);
                for z in [-13., 13.] {
                    let post = [
                        stand.place([8. * end, 13., z]),
                        stand.place([8. * end, 64., z]),
                    ];
                    space.line(&post, 0.36, 1.1, Ink::Primary);
                }
                let brace = [
                    stand.place([8. * end, 13., -13.]),
                    stand.place([8. * end, 64., 13.]),
                ];
                space.line(&brace, 0.22, 0.8, Ink::Muted);
            });
            // The lamp burns up as the car comes in to it.
            let near = ramp(0.55, 1., self.along * end * self.side);
            let lamp = stand.place([5. * end, -8., 0.]);
            let ink = if blocked { Ink::Blocked } else { Ink::Muted };
            space.lamp(lamp, 7. + 5. * near, 0.34 + 0.26 * near, ink);
        }
    }

    /// The car: its hull and roof, the hanger with its two wheels, and the lamp at
    /// each end.
    fn body(&self, space: &mut Space, load: f32) {
        let hull = self.hull();
        let [long, tall, deep] = CAR;
        let cut = 9.;
        let outline = [
            (-long + cut, -tall),
            (long - cut, -tall),
            (long, -tall + cut),
            (long, tall - cut),
            (long - cut, tall),
            (-long + cut, tall),
            (-long, tall - cut),
            (-long, -tall + cut),
        ];
        let shell = finish(Ink::Primary, 0.22, 0.6, 1.4);
        prism(space, &hull, &outline, (-deep, deep), shell);
        space.block(&hull.moved([0., -tall - 3., 0.]), [25., 3., 9.], shell);
        for (y, a, ink) in [
            (tall - 4.6, 0.56, Ink::Muted),
            (tall - 1.6, 0.3, Ink::Primary),
        ] {
            let rail = [[-long + 6., y, deep + 0.3], [long - 6., y, deep + 0.3]];
            space.line(&rail.map(|p| hull.place(p)), a, 1.6, ink);
        }
        for x in [-15., 15.] {
            let arm = [[x * 0.7, HANGS - tall - 6., 0.], [x, 3., 0.]].map(|p| self.pose.place(p));
            space.line(&arm, 0.58, 2.2, Ink::Primary);
            let wheel = self.pose.moved([x, 0., 1.5]);
            hoop(space, &wheel, (4.6, 0.), 0.58, 1.5, Ink::Muted);
            let spoke = round(4., 9. * self.along + x, 0.);
            space.line(
                &[wheel.place([0.; 3]), wheel.place(spoke)],
                0.5,
                1.1,
                Ink::Muted,
            );
        }
        let bar = [[-17., 3.4, 0.], [17., 3.4, 0.]].map(|p| self.pose.place(p));
        space.line(&bar, 0.5, 2., Ink::Primary);
        for end in SIDES {
            space.lamp(
                hull.place([end * (long + 1.), 3., 0.]),
                6. + 3. * load,
                0.34 + 0.2 * load,
                Ink::Muted,
            );
        }
        self.beam(space, load);
    }

    /// The light the car throws ahead of it while it is moving.
    fn beam(&self, space: &mut Space, load: f32) {
        let shown = self.ahead.abs() * (0.16 + 0.08 * load);
        let hull = self.hull();
        let way = self.ahead.signum();
        for spread in [9., 17.] {
            let cone = [
                [way * (CAR[0] + 1.), 2., 0.],
                [way * (CAR[0] + 52.), 6. - spread, 0.],
                [way * (CAR[0] + 52.), 6. + spread, 0.],
            ];
            space.sheet(&cone.map(|p| hull.place(p)), shown, Ink::Muted);
        }
    }

    /// The windows: one pane lit for each of the car's riders, and the rest of the
    /// two decks dark. A fuller car has narrower windows, and then a third deck.
    fn windows(&self, space: &mut Space, riders: &Slice) {
        let hull = self.hull().moved([0., 0., CAR[2] + 0.4]);
        let (rows, columns, pitch, r) = match riders.total() {
            0..=10 => (2, 5, (15.6, 13.6), 5.1),
            11..=14 => (2, 7, (11.4, 13.6), 4.2),
            _ => (3, 7, (11.4, 9.6), 3.7),
        };
        for k in 0..rows * columns {
            let (row, column) = (k / columns, k % columns);
            let at = [
                (column as f32 - (columns as f32 - 1.) / 2.) * pitch.0,
                (row as f32 - (rows as f32 - 1.) / 2.) * pitch.1 - 3.6,
                0.,
            ];
            let pane = hull.moved(at);
            let (w, h) = (pitch.0 / 2. - 0.9, pitch.1 / 2. - 0.7);
            let glass = [[-w, -h, 0.], [w, -h, 0.], [w, h, 0.], [-w, h, 0.]];
            let glass = glass.map(|p| pane.place(p));
            match riders.get(k) {
                Some(status) => {
                    space.face(&glass, pane.facing(), 0.42, ink(status));
                    token(space, &pane, r, status, 1.);
                }
                None => {
                    let [a, b, c, d] = glass;
                    space.line(&[a, b, c, d, a], 0.2, 0.8, Ink::Primary);
                }
            }
        }
    }

    /// Sparks off the wheels as the car takes up its brakes.
    fn sparks(&self, space: &mut Space) {
        let hot = ramp(0.45, 1., self.pull.abs());
        if hot <= 0. {
            return;
        }
        for k in 0..12 {
            let seed = |j: i32| hash((20 * self.n) as i32 + k, j);
            let gone = fract(4. * self.along.abs() + seed(1));
            let from = if k % 2 == 0 { -15. } else { 15. };
            let way = 30. * (seed(2) - 0.5);
            let at = |gone: f32| {
                let fall = 5. + 26. * gone * gone;
                self.pose.place([from + way * gone, fall - 6. * gone, 3.])
            };
            let a = 0.56 * hot * (1. - gone);
            space.line(&[at(gone), at(gone + 0.12)], a, 1.1, Ink::Muted);
        }
    }
}

/// Where a car is, how fast it goes and how hard it pulls, `p` of the way through its round trip:
/// across, a wait, back, and a wait. The pull is the run's own acceleration,
/// which is nothing at either end, so a docked car hangs still.
fn trip(p: f32) -> (f32, f32, f32) {
    let (gone, way) = if p < 0.5 {
        (clamp(p / CROSSING), 1.)
    } else {
        (clamp((p - 0.5) / CROSSING), -1.)
    };
    let eased = gone * gone * gone * (gone * (gone * 6. - 15.) + 10.);
    let pull = gone * (gone * (gone * 120. - 180.) + 60.) / 5.774;
    let speed = 16. * (gone * (1. - gone)).powi(2);
    (way * (2. * eased - 1.), way * speed, way * pull)
}

/// The line at `level` where it is `x` across the shaft: it hangs lowest in the
/// middle, and its `side` end is the near one.
fn cable(level: f32, side: f32, x: f32) -> V3 {
    let sag = SAG * (1. - (x / 125.).powi(2));
    [x, level + sag - 0.09 * side * x, LEAN * side * x]
}

/// The shaft: the landings round it, the wall behind them with its ribs, and the
/// lamps that climb it.
fn shaft(space: &mut Space, t: f32, high: f32) {
    let around = deck([0., 0., 0.], 0., 0.);
    let landings = ((1.3 * high) / LANDING).ceil() as i32;
    space.part(Part::Plate, |space| {
        for n in -landings..=landings {
            let up = (n as f32 + 0.5) * LANDING;
            // The far half of a landing is its rail and its lip; the near half is
            // the lip alone, so it never clutters a car it crosses.
            for (r, z, a) in [(SHAFT, 0., 0.46), (SHAFT, 9., 0.26), (SHAFT - 12., 0., 0.4)] {
                space.arc(&around, (r, up + z), (PI, PI), a, 1.1, Ink::Primary);
            }
            space.arc(&around, (SHAFT, up), (0., PI), 0.2, 1., Ink::Primary);
            // The landing's own deck, round the far half of the shaft.
            const PLATES: usize = 9;
            for k in 0..PLATES {
                let at = |step: usize, r: f32| {
                    around.place(round(r, PI + PI * step as f32 / PLATES as f32, up))
                };
                let plate = [
                    at(k, SHAFT - 12.),
                    at(k + 1, SHAFT - 12.),
                    at(k + 1, SHAFT),
                    at(k, SHAFT),
                ];
                space.sheet(&plate, 0.4, Ink::Primary);
                let wall = [at(k, SHAFT), at(k + 1, SHAFT)];
                let head = wall.map(|p| add(p, [0., -0.62 * LANDING, 0.]));
                space.sheet(&[wall[0], wall[1], head[1], head[0]], 0.2, Ink::Primary);
            }
        }
        let reach = (landings as f32 + 0.5) * LANDING;
        for rib in 0..=10 {
            let angle = PI + PI * rib as f32 / 10.;
            let foot = |up: f32| around.place(round(SHAFT, angle, up));
            space.line(&[foot(-reach), foot(reach)], 0.24, 1., Ink::Primary);
            let climb = fract(t * (1. + (rib % 2) as f32) + hash(rib, 5));
            let up = reach * (2. * climb - 1.);
            let glow = (PI * climb).sin();
            space.line(&[foot(up - 15.), foot(up)], 0.5 * glow, 1.6, Ink::Muted);
        }
    });
}

#[cfg(test)]
mod tests;
