//! What the crater does when the machines work harder, and when an agent changes
//! state.
//!
//! Load is the heat under the lake. The lake climbs its wall and boils, throws
//! up jets, and at the top of the range hurls rocks down the mountain under a
//! plume with lightning in it. It changes how much there is and how high it
//! goes, never how fast the loop runs.
//!
//! An agent that finishes sets off one tall fountain. One that becomes blocked
//! sends a ring of its own colour down the mountain, which the marks still
//! outshine.

use super::{BREACH, Crater, FOOT, LAKE, RIM, mix};
use crate::ambient::{
    draw::{Ink, Part},
    space::{Space, V3, add, round},
    stage::{TAU, clamp, fract, hash, ramp},
};
use spaceport_client::protocol::AgentStatus;

const BUBBLES: usize = 7;
const JETS: usize = 3;
/// The sparks in each jet, and in the fountain an agent sets off.
const SPRAY: usize = 14;
const SPARKS: usize = 40;
const BOMBS: usize = 9;
/// How often in a loop the plume may flash, which is once a second.
const FLASHES: f32 = 12.;

impl Crater {
    /// The shore the lake has climbed to at `bearing`.
    pub(super) fn shore(&self, bearing: f32) -> V3 {
        let r = LAKE + 8. * self.heat;
        round(
            r,
            bearing,
            self.rise(r, bearing).max(0.) * self.heat.min(1.),
        )
    }

    /// Everything the heat adds to the picture.
    pub(super) fn boil(&self, space: &mut Space) {
        // Craters that share a panel share its shapes too: there the eruption dies
        // down while the creature is up.
        let spare = if self.craters > 1 {
            1. - ramp(0., 0.25, self.rear)
        } else {
            1.
        };
        if self.heat * spare > 0. {
            self.bubbles(space, spare);
            self.jets(space, spare);
            self.bombs(space, spare);
            space.part(Part::Atmosphere, |space| {
                self.fallout(space, spare);
                self.lightning(space);
            });
        }
        // One of each at a time: a second would fill the lake or the mountain.
        let latest = |status| self.news.of(status).next();
        if let Some(age) = latest(AgentStatus::Done) {
            self.fountain(space, age);
        }
        if let Some(age) = latest(AgentStatus::Blocked) {
            self.alarm(space, age);
        }
    }

    /// A spark `f` of the way along its arc: out from `from` along `bearing`,
    /// `far` away and `high` up at the top.
    fn thrown(&self, from: V3, bearing: f32, (far, high): (f32, f32), f: f32) -> V3 {
        let up = 4. * high * f * (1. - f);
        self.pose.place(add(from, round(far * f, bearing, up)))
    }

    /// Domes that swell on the lake and burst.
    fn bubbles(&self, space: &mut Space, spare: f32) {
        for n in (0..BUBBLES).step_by(self.craters) {
            let turn = 3. * self.t + n as f32 / BUBBLES as f32;
            let life = fract(turn);
            let seed = |k: i32| hash(n as i32 + 9 * (turn.floor() as i32 % 3), k + 200);
            let at = round(LAKE * 0.85 * seed(1).sqrt(), TAU * seed(2), 1.);
            let r = mix(5., 10., seed(3)) * ramp(0., 0.7, life);
            let whole = spare * self.heat * (1. - ramp(0.68, 0.74, life));
            for (wide, up) in [(1., 0.), (0.82, 0.55), (0.42, 0.9)] {
                let hoop: Vec<V3> = (0..=10)
                    .map(|k| {
                        let edge = round(r * wide, TAU * k as f32 / 10., r * up);
                        self.pose.place(add(at, edge))
                    })
                    .collect();
                space.line(&hoop, 0.55 * whole, 1.1, Ink::Muted);
            }
            let burst = ramp(0.7, 0.74, life) * (1. - ramp(0.8, 1., life));
            if burst > 0. {
                let f = clamp((life - 0.7) / 0.3);
                for k in 0..5 {
                    let bearing = TAU * k as f32 / 5. + seed(4);
                    let arc = (14., 9.);
                    let run = [f, (f + 0.14).min(1.)].map(|f| self.thrown(at, bearing, arc, f));
                    space.line(&run, 0.6 * spare * self.heat * burst, 1.4, Ink::Muted);
                }
            }
        }
    }

    /// Jets that stand on the lake and grow with the heat.
    fn jets(&self, space: &mut Space, spare: f32) {
        let heat = ramp(0.15, 1., self.heat);
        for jet in 0..JETS {
            let from = round(24., TAU * (jet as f32 / JETS as f32 + 0.1), 0.);
            for n in (0..SPRAY).step_by(self.craters) {
                let seed = |k: i32| hash(n as i32 + 20 * jet as i32, k + 220);
                let f = fract(seed(1) + 7. * self.t);
                let arc = (
                    mix(3., 20., seed(2)),
                    self.tall * mix(0.3, 0.85, seed(3)) * heat,
                );
                let run = [f, (f + 0.06).min(1.), (f + 0.12).min(1.)]
                    .map(|f| self.thrown(from, TAU * seed(4), arc, f));
                space.line(&run, 0.6 * spare * heat * (1. - 0.5 * f), 2.1, Ink::Muted);
            }
        }
    }

    /// Glowing rocks thrown over the rim, each with its trail.
    fn bombs(&self, space: &mut Space, spare: f32) {
        let heat = ramp(0.45, 1., self.heat);
        if heat <= 0. {
            return;
        }
        for n in (0..BOMBS).step_by(self.craters) {
            let seed = |k: i32| hash(n as i32, k + 240);
            let f = fract(seed(1) + 2. * self.t);
            let from = round(10., TAU * seed(2), 0.);
            let arc = (mix(RIM, FOOT, seed(3)), self.tall * mix(0.45, 0.8, seed(4)));
            let at = |f: f32| self.thrown(from, TAU * seed(5), arc, f.max(0.));
            let a = spare * heat * ramp(0., 0.06, f) * (1. - ramp(0.8, 1., f));
            space.line(
                &[at(f - 0.1), at(f - 0.05), at(f)],
                0.45 * a,
                1.6,
                Ink::Muted,
            );
            space.dot(at(f), 3.2, 0.6 * a, Ink::Muted);
        }
    }

    /// More embers, and higher, than the lake gives off on its own.
    fn fallout(&self, space: &mut Space, spare: f32) {
        for n in (0..28).step_by(self.craters) {
            let shown = clamp(28. * self.heat - n as f32);
            let seed = |k: i32| hash(n, k + 260);
            let up = fract(seed(1) + (2 + n % 2) as f32 * self.t);
            let r = LAKE * (0.3 + seed(2)) * (1. + up);
            let at = round(r, TAU * (seed(3) + 0.3 * up), 1.4 * self.tall * up);
            let a = 0.6 * spare * shown * ramp(0., 0.1, up) * (1. - up);
            space.dot(self.pose.place(at), 1.3 + 1.5 * seed(4), a, Ink::Muted);
        }
    }

    /// Lightning in the plume when the heat is near its most.
    fn lightning(&self, space: &mut Space) {
        let strength = ramp(0.65, 1., self.heat);
        let beat = FLASHES * self.t;
        let (flash, gone) = (beat.floor() as i32 % FLASHES as i32, fract(beat));
        let seed = |k: i32| hash(flash + 13 * self.i as i32, k + 280);
        if strength <= 0. || seed(0) > 0.75 {
            return;
        }
        let mut at = [30. * (seed(1) - 0.5), -40., 1.05 * self.tall];
        let mut bolt = vec![self.pose.place(at)];
        for k in 0..6 {
            at = add(at, [26. * (seed(2 + k) - 0.5), 2., -0.1 * self.tall]);
            bolt.push(self.pose.place(at));
        }
        let a = strength * (1. - gone).powi(3);
        space.line(&bolt, 0.3 * a, 4., Ink::Primary);
        space.line(&bolt, 0.6 * a, 1.4, Ink::Primary);
    }

    /// The fountain an agent sets off as it finishes, `age` seconds ago.
    fn fountain(&self, space: &mut Space, age: f32) {
        for n in (0..SPARKS).step_by(self.craters) {
            let seed = |k: i32| hash(n as i32, k + 300);
            let f = (age - 1.3 * seed(1)) / mix(1.5, 2.5, seed(2));
            if !(0. ..1.).contains(&f) {
                continue;
            }
            let arc = (mix(8., 78., seed(3)), self.tall * mix(0.6, 1., seed(4)));
            let run = [f, (f + 0.05).min(1.)].map(|f| self.thrown([0.; 3], TAU * seed(5), arc, f));
            let ink = if n.is_multiple_of(3) {
                Ink::Done
            } else {
                Ink::Muted
            };
            let a = 0.6 * (1. - ramp(0.6, 1., f));
            space.line(&run, a, 2.1, ink);
            if n.is_multiple_of(3) {
                space.dot(run[1], 2.2, a, ink);
            }
        }
    }

    /// The ring an agent sends down the mountain as it becomes blocked.
    fn alarm(&self, space: &mut Space, age: f32) {
        for ring in 0..if self.craters > 1 { 1 } else { 2 } {
            let f = (age - 0.7 * ring as f32) / 2.;
            if !(0. ..1.).contains(&f) {
                continue;
            }
            let r = mix(RIM, FOOT, f);
            const STEPS: usize = 48;
            let at = |n: usize| {
                let bearing = BREACH + TAU * n as f32 / STEPS as f32;
                self.pose.place(self.ground(r, bearing, 2.))
            };
            for n in (0..STEPS).step_by(8) {
                let run: [V3; 9] = core::array::from_fn(|k| at(n + k));
                space.line(&run, 0.55 * (1. - f), 2.2, Ink::Blocked);
            }
        }
    }
}
