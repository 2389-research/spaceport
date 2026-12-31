//! A figure turning on its own axis. The hand pulls it through a springy grip that
//! can slip; it has inertia; its loose parts are a second mass on a spring round
//! the first; and its axis leans and circles as a top's does. A weak magnet holds
//! it at its usual place, so a dying spin rocks to a stop there.

use super::{Feel, Hand};
use crate::ambient::{
    space::{V3, add, round, scale},
    stage::{TAU, hash},
};
use std::rc::Rc;

/// The radius a hand pushes at, in the stage's units.
const REACH: f32 = 75.;
/// How hard the grip pulls for each radian it is stretched, and where it slips.
const GRIP: f32 = 120.;
const SLIP: f32 = 0.9;
/// The speed past which the air takes over, in radians a second: 2.2 turns.
const FAST: f32 = 13.8;
/// The slowest turn a press counts as catching.
const TURNING: f32 = 1.;
/// How far the axis leans to and fro, and from side to side.
const PITCH: f32 = 0.6;
const ROLL: f32 = 0.45;
/// How far the loose parts can get ahead of the body or behind it.
const SWEEP: f32 = 1.15;
/// The motion too small to see, as energy: about a third of a hundredth of a radian.
const REST: f32 = 1e-5;
/// The most sparks in the air.
const MOTES: usize = 90;

/// How a turning figure stands. The default is the figure with no hand on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Whirl {
    /// How far it has turned past its own motion, in radians.
    pub spin: f32,
    /// How fast it turns, in radians a second.
    pub speed: f32,
    /// How far its loose parts are ahead of the body, in radians.
    pub sweep: f32,
    /// How far they are thrown outward: about 1 at full speed.
    pub flare: f32,
    pub pitch: f32,
    pub roll: f32,
    /// The sparks it has thrown.
    pub motes: Rc<[Mote]>,
}

impl Whirl {
    /// How fast it turns, as a share of the most it can.
    pub(in crate::ambient) fn vigor(&self) -> f32 {
        (self.speed.abs() / FAST).min(1.)
    }

    /// `p` with the share `loose` of the sweep, turned about the Y axis.
    pub(in crate::ambient) fn trail_y(&self, p: V3, loose: f32) -> V3 {
        let (sin, cos) = (self.sweep * loose).sin_cos();
        [p[0] * cos + p[2] * sin, p[1], p[2] * cos - p[0] * sin]
    }

    /// The same about a Z axis that points up, which turns the other way.
    pub(in crate::ambient) fn trail_z(&self, p: V3, loose: f32) -> V3 {
        let (sin, cos) = (-self.sweep * loose).sin_cos();
        [p[0] * cos - p[1] * sin, p[0] * sin + p[1] * cos, p[2]]
    }
}

/// One spark, on a floor whose Z axis points up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mote {
    pub(in crate::ambient) at: V3,
    pub(in crate::ambient) speed: V3,
    age: f32,
    life: f32,
}

impl Mote {
    /// How much of its light is left, from 1 to 0.
    pub(in crate::ambient) fn light(&self) -> f32 {
        (1. - self.age / self.life).clamp(0., 1.)
    }
}

#[derive(Clone, Copy, Debug)]
struct Grip {
    target: f32,
    pitch: f32,
    age: f32,
}

pub(super) struct Body {
    feel: Feel,
    /// How far below the figure's rim the floor lies, which sparks bounce on.
    floor: f32,
    whirl: Whirl,
    momentum: f32,
    /// The angle and the speed of the loose parts.
    outer: f32,
    outer_speed: f32,
    flare_pace: f32,
    lean_pace: [f32; 2],
    grip: Option<Grip>,
    motes: Vec<Mote>,
    /// The sparks still to be thrown.
    owed: f32,
    /// The number of the last spark, which its place is drawn from.
    born: i32,
}

impl Body {
    pub(super) fn new(feel: Feel, floor: f32) -> Self {
        Self {
            feel,
            floor,
            whirl: Whirl::default(),
            momentum: 0.,
            outer: 0.,
            outer_speed: 0.,
            flare_pace: 0.,
            lean_pace: [0.; 2],
            grip: None,
            motes: Vec::new(),
            owed: 0.,
            born: 0,
        }
    }

    pub(super) fn whirl(&self) -> Whirl {
        Whirl {
            motes: self.motes.as_slice().into(),
            ..self.whirl.clone()
        }
    }

    pub(super) fn is_turning(&self) -> bool {
        self.whirl.speed.abs() > TURNING
    }

    pub(super) fn at_rest(&self) -> bool {
        self.grip.is_none() && self.motes.is_empty() && self.energy() <= 0.
    }

    /// Puts it back where it stands with no hand on it.
    pub(super) fn settle(&mut self) {
        *self = Self::new(self.feel, self.floor);
    }

    /// Turns with the hand and no further.
    pub(super) fn follow(&mut self, moved: (f32, f32)) {
        self.whirl.spin += moved.0 / REACH;
        self.whirl.pitch = (self.whirl.pitch - 0.6 * moved.1 / REACH).clamp(-PITCH, PITCH);
    }

    /// How hard the body is to turn with its loose parts drawn in.
    fn inertia(&self) -> f32 {
        0.35 + 0.2 * self.feel.weight + 0.03 * self.feel.weight.powi(2)
    }

    /// The energy of every motion and spring in it.
    fn energy(&self) -> f32 {
        let whirl = &self.whirl;
        2. * (1. - whirl.spin.cos())
            + [
                whirl.speed,
                self.outer_speed,
                self.flare_pace,
                self.lean_pace[0],
                self.lean_pace[1],
                whirl.sweep,
                whirl.flare,
                whirl.pitch,
                whirl.roll,
            ]
            .into_iter()
            .map(|v| v * v)
            .sum::<f32>()
    }

    pub(super) fn step(&mut self, dt: f32, hand: Option<Hand>) {
        let was = self.whirl.speed;
        let (torque, lean) = self.pull(dt, hand);
        self.turn(dt, torque);
        self.lean(dt, lean);
        self.shed(dt, (was - self.whirl.speed).abs() / dt);
        self.fly(dt);
        if hand.is_none() && self.motes.is_empty() && self.energy() < REST {
            self.settle();
        }
    }

    /// The torque the hand puts on the body, and its push on the axis.
    fn pull(&mut self, dt: f32, hand: Option<Hand>) -> (f32, [f32; 2]) {
        let Some(hand) = hand else {
            self.grip = None;
            return (0., [0.; 2]);
        };
        let i = self.inertia();
        let whirl = &self.whirl;
        let grip = self.grip.get_or_insert(Grip {
            target: whirl.spin,
            pitch: whirl.pitch,
            age: 0.,
        });
        grip.age += dt;
        // The fingers close over a few frames, so a catch is not a jolt.
        let hold = (grip.age / 0.07).min(1.);
        grip.target += hand.moved.0 / REACH;
        grip.pitch = (grip.pitch - 0.6 * hand.moved.1 / REACH).clamp(-PITCH, PITCH);
        // Past what fingers can hold, the figure slides under them.
        let held = (grip.target - whirl.spin).clamp(-SLIP, SLIP);
        grip.target = whirl.spin + held;
        let ease = 1.1 * (GRIP * i * (1. + 0.45 * whirl.flare.powi(2))).sqrt();
        let slip = (hand.moved.0 / REACH / dt - whirl.speed).clamp(-3.5, 3.5);
        let across = hold * (GRIP * held + ease * slip);
        // A pull above or below the middle tips it as well.
        let arm = (hand.from.1 / REACH - 0.2).clamp(-1.6, 1.6);
        (
            across,
            [
                hold * 130. * (grip.pitch - whirl.pitch) / i.sqrt(),
                -hold * 0.3 * GRIP * held * arm / i,
            ],
        )
    }

    /// Turns the body and its loose parts by `torque`, the magnet and the rubbing.
    fn turn(&mut self, dt: f32, mut torque: f32) {
        let i = self.inertia();
        let Feel {
            friction, loose, ..
        } = self.feel;
        let whirl = &mut self.whirl;
        // Parts thrown outward make it harder to turn, so it slows as they open and
        // speeds up as they fold: the same momentum either way.
        let whole = i * (1. + 0.45 * whirl.flare.powi(2));
        torque -= 1.3 * i * whirl.spin.sin();
        let air = 5. * (1. - FAST / whirl.speed.abs().max(FAST));
        let rub = 0.022 * friction + 0.75 / (1. + whirl.speed.powi(2)) + air;
        torque -= whole * (rub * whirl.speed + 0.035 * friction * whirl.speed.clamp(-0.5, 0.5));
        let stiff = 330. / loose;
        let rest = -0.045 * whirl.speed;
        let back =
            stiff * (whirl.sweep - rest) + 0.22 * stiff.sqrt() * (self.outer_speed - whirl.speed);
        torque += 0.25 * i * back;
        self.momentum += torque * dt;
        whirl.speed = self.momentum / whole;
        whirl.spin += whirl.speed * dt;
        self.outer_speed -= back * dt;
        self.outer += self.outer_speed * dt;
        whirl.sweep = self.outer - whirl.spin;
        if whirl.sweep.abs() > SWEEP {
            whirl.sweep = whirl.sweep.clamp(-SWEEP, SWEEP);
            self.outer = whirl.spin + whirl.sweep;
            self.outer_speed = 0.7 * whirl.speed + 0.3 * self.outer_speed;
        }
        let out = 1.5 * whirl.speed.powi(2) / (whirl.speed.powi(2) + 75.);
        self.flare_pace +=
            (0.8 * stiff * (out - whirl.flare) - 0.3 * stiff.sqrt() * self.flare_pace) * dt;
        whirl.flare = (whirl.flare + self.flare_pace * dt).clamp(-0.3, 1.6);
        // Whole turns come off together, so a long spin loses no precision.
        if whirl.spin.abs() > 100. * TAU {
            let turns = TAU * (whirl.spin / TAU).trunc();
            whirl.spin -= turns;
            self.outer -= turns;
            if let Some(grip) = &mut self.grip {
                grip.target -= turns;
            }
        }
    }

    /// Leans the axis on its spring. A turning body answers a push a quarter turn
    /// round from it, so it circles instead of rocking.
    fn lean(&mut self, dt: f32, push: [f32; 2]) {
        let spring = 30. / self.inertia().sqrt();
        let whirl = &mut self.whirl;
        let gyro = 0.32 * whirl.speed;
        let [pitch, roll] = self.lean_pace;
        self.lean_pace[0] += (push[0] - spring * whirl.pitch - 1.5 * pitch - gyro * roll) * dt;
        self.lean_pace[1] += (push[1] - spring * whirl.roll - 1.5 * roll + gyro * pitch) * dt;
        whirl.pitch = (whirl.pitch + self.lean_pace[0] * dt).clamp(-PITCH, PITCH);
        whirl.roll = (whirl.roll + self.lean_pace[1] * dt).clamp(-ROLL, ROLL);
    }

    /// Throws sparks off the rim while it turns fast, and more when `jerk` stops it.
    fn shed(&mut self, dt: f32, jerk: f32) {
        let speed = self.whirl.speed;
        let rate = 9. * (speed.abs() - 5.).max(0.) + 0.9 * (jerk - 45.).clamp(0., 140.);
        self.owed = (self.owed + rate * dt).min(8.);
        while self.owed >= 1. && self.motes.len() < MOTES {
            self.owed -= 1.;
            self.born = (self.born + 1) % 100_000;
            let seed = |k: i32| hash(self.born, k + 420);
            let angle = TAU * seed(1);
            // They leave with the speed the rim had.
            let along = round(-13. * speed, angle + 0.25 * TAU, 0.);
            let kick = round(34. * seed(3), TAU * seed(4), 70. * seed(5) - 15.);
            self.motes.push(Mote {
                at: round(66. + 14. * seed(2), angle, 0.),
                speed: add(along, kick),
                age: 0.,
                life: 0.9 + 1.1 * seed(6),
            });
        }
    }

    /// Moves the sparks: gravity, a little air, and a floor they bounce on.
    fn fly(&mut self, dt: f32) {
        for mote in &mut self.motes {
            mote.age += dt;
            mote.speed = scale(mote.speed, 1. - 0.7 * dt);
            mote.speed[2] -= 330. * dt;
            mote.at = add(mote.at, scale(mote.speed, dt));
            let over = mote.at[0].hypot(mote.at[1]) < 100.;
            if over && mote.at[2] < self.floor && mote.speed[2] < 0. {
                mote.at[2] = self.floor;
                let [x, y, z] = mote.speed;
                mote.speed = [0.7 * x, 0.7 * y, -0.5 * z];
            }
        }
        self.motes.retain(|mote| mote.age < mote.life);
    }
}
