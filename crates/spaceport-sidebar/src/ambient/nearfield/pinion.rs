//! Pinion: a twisted hull rolls between two banks of pins that feel their way
//! over it.
//!
//! The hull is not round: two ridges wind down it, so as it rolls the pins ride
//! in and out and a wave climbs each bank. On the reveal every pin draws back and
//! then drives home at once. The hull slows in their grip and rings of light run
//! out along it from the middle.
//!
//! Each counted agent is a pin, down the banks from the nose, blocked first, its
//! mark on the housing. A working pin presses on the hull and strikes a spark
//! there, a quiet one hovers just off it, and a blocked one stays back, short of
//! it, whatever the hull does.

use super::support::{Story, story};
use crate::ambient::{
    bench::{
        Bench, show,
        solid::{badge, glow, mix},
    },
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, cross, round, sub, unit},
    stage::{TAU, clamp, hash, ramp},
};
use spaceport_client::protocol::AgentStatus;

/// The room between two pins of a bank, and the fewest and most in it.
const PITCH: f32 = 14.6;
const PINS: (usize, usize) = (20, 56);
/// How far fore and aft of the hull's middle neighbours in a bank stand.
const STAGGER: f32 = 11.;
/// The rings and the sides the hull is cut into.
const RINGS: usize = 26;
const SIDES: usize = 16;
/// How much farther out a ridge stands than the hull's own radius, as a share.
const RIDGE: f32 = 0.3;
/// The turns the ridges wind through from the nose to the stern.
const WIND: f32 = 0.62;
/// How far off the hull a quiet pin hovers, and how far a blocked one stays.
const HOVER: f32 = 4.;
const SHORT: f32 = 15.;
/// The part of the reveal the pins drive home on.
const HOME: f32 = 0.42;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let half = (bench.across() as f32, bench.down() as f32);
    let dock = Dock::at(g.t, bench.load() as f32, story(g, bench), half);
    let marks = bench.marks();
    let n = marks.len();
    let mut crew = vec![None; 2 * dock.pins];
    for j in 0..n {
        crew[dock.berth(j, n)] = Some(marks.get(j));
    }
    let mut space = Space::behind(Vec::new());
    dock.dust(&mut space);
    dock.hull(&mut space);
    dock.rings(&mut space);
    for side in [-1., 1.] {
        dock.rail(&mut space, side);
    }
    for (pin, &status) in crew.iter().enumerate() {
        dock.pin(&mut space, pin, status);
    }
    let beat = 0.5 + 0.5 * (4. * TAU * g.t).sin();
    let r = 4.4;
    for j in 0..n {
        glow(&mut space, dock.mark(j, n), r, marks.get(j), beat);
    }
    show(g, bench, space);
    for j in 0..n {
        badge(g, bench, dock.mark(j, n), r, marks.get(j));
    }
}

/// The hull and its pins at one instant.
///
/// The dock's own axes are X from bank to bank, Y down the hull from its nose and
/// Z toward the viewer.
struct Dock {
    t: f32,
    load: f32,
    /// How open the reveal is, and how far through it the pins are.
    open: f32,
    u: f32,
    view: Pose,
    /// Half the hull's length, and its radius at the widest.
    long: f32,
    girth: f32,
    /// How far out from the middle the housings stand.
    bank: f32,
    /// The pins in each bank.
    pins: usize,
}

impl Dock {
    fn at(t: f32, load: f32, story: Story, half: (f32, f32)) -> Self {
        let tall = half.1 >= half.0;
        let (long, short) = if tall { (half.1, half.0) } else { half };
        let q = TAU * t;
        let base = if tall {
            Pose::FRONT
                .standing_at([0., -0.06 * long, 0.])
                .turned([1., 0., 0.], 0.17)
        } else {
            Pose::FRONT
                .turned([1., 0., 0.], -0.22)
                .turned([0., 0., 1.], 0.25 * TAU)
        };
        let long = 0.84 * long;
        Self {
            t,
            load,
            open: story.e as f32,
            u: story.u as f32,
            view: base.turned([0., 1., 0.], 0.2 + 0.24 * q.sin()),
            long,
            girth: 0.35 * short,
            bank: 0.77 * short,
            pins: ((2. * long / PITCH) as usize).clamp(PINS.0, PINS.1),
        }
    }

    /// The hull's roll. It slows as the pins drive home, and makes it up after.
    fn roll(&self) -> f32 {
        TAU * self.t - 0.8 * (TAU * (self.t - 1. / 3.)).sin()
    }

    /// The hull's radius at a share `f` from its nose at -1 to its stern at 1,
    /// before its ridges.
    fn body(&self, f: f32) -> f32 {
        let nose = ramp(-1., 0.1, f).powf(0.62);
        let stern = 1. - 0.62 * ramp(0.2, 1., f);
        self.girth * nose * stern
    }

    /// The bearing of the first ridge at `f`.
    fn ridge(&self, f: f32) -> f32 {
        self.roll() + TAU * WIND * f
    }

    /// The hull's radius at `f` and `bearing`.
    fn skin(&self, f: f32, bearing: f32) -> f32 {
        self.body(f) * (1. + RIDGE * (2. * (bearing - self.ridge(f))).cos())
    }

    /// The dock's own point of the hull at `f` and `bearing`, `off` its surface.
    fn shell(&self, f: f32, bearing: f32, off: f32) -> V3 {
        let r = self.skin(f, bearing) + off;
        [r * bearing.cos(), f * self.long, r * bearing.sin()]
    }

    /// How far out from the middle the hull's surface is at `f` on `side`, `aft`
    /// toward the viewer: where a pin there would touch.
    fn touch(&self, f: f32, side: f32, aft: f32) -> f32 {
        // The surface leans, so each guess at the bearing is read off the last.
        let mut x = self.body(f);
        for _ in 0..8 {
            let r = self.skin(f, aft.atan2(side * x));
            x = 0.5 * (x + (r * r - aft * aft).max(4.).sqrt());
        }
        x
    }

    /// The hull: its skin, its two ridges, and the vanes at its stern.
    fn hull(&self, space: &mut Space) {
        let f = |ring: usize| {
            // The rings close up at the nose, where the hull turns fastest.
            mix(-1., 1., (ring as f32 / RINGS as f32).powf(1.25))
        };
        let bearing = |side: usize| self.roll() + TAU * side as f32 / SIDES as f32;
        let at = |ring: usize, side: usize| self.view.place(self.shell(f(ring), bearing(side), 0.));
        for ring in 0..RINGS {
            let glint = self.glint(f(ring));
            for side in 0..SIDES {
                let cell = [
                    at(ring, side),
                    at(ring, side + 1),
                    at(ring + 1, side + 1),
                    at(ring + 1, side),
                ];
                let out = unit(cross(sub(cell[3], cell[1]), sub(cell[2], cell[0])));
                if !space.sees(cell[0], out) {
                    continue;
                }
                space.face(&cell, out, 0.25, Ink::Muted);
                if ring % 2 == 0 {
                    space.line(&cell[..2], 0.34 + 0.26 * glint, 0.9 + glint, Ink::Muted);
                }
                // Plates, laid like bricks.
                if (side + ring / 2 * 2) % 4 == 0 {
                    space.line(&[cell[0], cell[3]], 0.3, 0.8, Ink::Muted);
                }
            }
        }
        for ridge in 0..4 {
            let crest = ridge % 2 == 0;
            for ring in 0..RINGS {
                let run = [ring, ring + 1].map(|ring| {
                    let turn = self.ridge(f(ring)) + 0.25 * TAU * ridge as f32;
                    self.view.place(self.shell(f(ring), turn, 0.3))
                });
                let (a, width) = if crest { (0.6, 2.) } else { (0.3, 0.9) };
                let turn = self.ridge(f(ring)) + 0.25 * TAU * ridge as f32;
                if space.sees(run[0], self.view.aim([turn.cos(), 0., turn.sin()])) {
                    space.line(&run, a, width, Ink::Muted);
                }
            }
        }
        for vane in 0..4 {
            let turn = self.ridge(1.) + 0.25 * TAU * vane as f32;
            let at = |r: f32, y: f32| {
                self.view
                    .place([r * turn.cos(), y * self.long, r * turn.sin()])
            };
            let root = self.skin(0.8, turn);
            let blade = [
                at(root, 0.78),
                at(1.12 * self.girth, 0.96),
                at(1.12 * self.girth, 1.06),
                at(0.6 * root, 1.),
            ];
            space.sheet(&blade, 0.25, Ink::Muted);
            space.line(&blade, 0.58, 1.4, Ink::Muted);
        }
        self.fire(space);
    }

    /// The hull's own fire, idling while it is held.
    fn fire(&self, space: &mut Space) {
        let flicker = 0.9 + 0.1 * (TAU * 20. * self.t).sin();
        let long = (10. + 10. * self.load + 12. * self.open) * flicker;
        for k in 0..5 {
            let turn = self.roll() + TAU * k as f32 / 5.;
            let r = 0.26 * self.girth;
            let at = |r: f32, y: f32| {
                self.view
                    .place([r * turn.cos(), self.long + y, r * turn.sin()])
            };
            space.line(&[at(r, 0.), at(0.3 * r, long)], 0.5, 1.8, Ink::Primary);
        }
    }

    /// How brightly a ring of light shows at `f` as it runs out from the middle.
    fn glint(&self, f: f32) -> f32 {
        let gone = 1.5 * ramp(HOME, 0.95, self.u);
        let near = 1. - clamp((f.abs() - gone).abs() / 0.16);
        self.open * near * ramp(HOME, HOME + 0.04, self.u)
    }

    /// The two rings of light, standing a little off the hull.
    fn rings(&self, space: &mut Space) {
        const STEPS: usize = 20;
        let gone = 1.5 * ramp(HOME, 0.95, self.u);
        let a = 0.6 * self.open * ramp(HOME, HOME + 0.04, self.u);
        if a <= 0.01 || gone > 1. {
            return;
        }
        // Each ring has a fainter one on its heels.
        for (f, a) in [(gone, a), (gone - 0.09, 0.5 * a)]
            .into_iter()
            .filter(|&(f, _)| f > 0.)
            .flat_map(|(f, a)| [(-f, a), (f, a)])
        {
            for step in 0..STEPS {
                let run = [step, step + 1].map(|step| {
                    let bearing = TAU * step as f32 / STEPS as f32;
                    self.view.place(self.shell(f, bearing, 5.))
                });
                space.line(&run, a, 2.2, Ink::Primary);
            }
        }
    }

    /// The beam a bank of housings is bolted to.
    fn rail(&self, space: &mut Space, side: f32) {
        const SPANS: usize = 6;
        let steel = Finish {
            ink: Ink::Primary,
            face: 0.2,
            edge: 0.34,
            width: 1.,
        };
        let half = self.long * 1.02 / SPANS as f32;
        for span in 0..SPANS {
            let y = (2. * span as f32 + 1.) * half - SPANS as f32 * half;
            let at = self.view.moved([side * (self.bank + 13.), y, 0.]);
            space.block(&at, [2.6, half, STAGGER + 5.], steel);
        }
    }

    /// Where pin `pin` stands: which bank, how far down the hull, and how far
    /// toward the viewer. Even ones are on the left.
    fn stand(&self, pin: usize) -> (f32, f32, f32) {
        let side = if pin.is_multiple_of(2) { -1. } else { 1. };
        let place = pin / 2;
        let f = 1.84 * (place as f32 + 0.5) / self.pins as f32 - 0.92;
        let aft = if place.is_multiple_of(2) { 1. } else { -1. };
        (side, f, aft * STAGGER)
    }

    /// How far out from the middle the tip of a pin at `stand` is held.
    fn tip(&self, (side, f, aft): (f32, f32, f32), status: Option<AgentStatus>) -> f32 {
        let touch = self.touch(f, side, aft);
        let off = match status {
            Some(AgentStatus::Blocked) => return (touch + SHORT).max(self.bank - 22.),
            Some(AgentStatus::Working) => 0.,
            _ => HOVER,
        };
        let back = ramp(0.08, HOME - 0.06, self.u) * (1. - ramp(HOME - 0.05, HOME, self.u));
        let home = ramp(HOME - 0.05, HOME, self.u) * (1. - ramp(0.66, 0.95, self.u));
        let off = off * (1. - self.open * home) + 11. * self.open * back;
        (touch + off).min(self.bank - 11.)
    }

    /// One pin: its housing, its rod, and the pad that feels the hull.
    fn pin(&self, space: &mut Space, pin: usize, status: Option<AgentStatus>) {
        let stand = self.stand(pin);
        let (side, f, aft) = stand;
        let y = f * self.long;
        let tip = self.tip(stand, status);
        let held = status.is_some();
        let housing = Finish {
            ink: Ink::Primary,
            face: 0.25,
            edge: if held { 0.56 } else { 0.36 },
            width: if held { 1.2 } else { 0.9 },
        };
        let at = |x: f32| self.view.moved([side * x, y, aft]);
        space.block(&at(self.bank), [10., 4.6, 4.6], housing);
        let rod = [at(self.bank - 10.).at, at(tip + 3.).at];
        space.line(&rod, 0.56, 2.8, Ink::Primary);
        let pad = Finish {
            ink: Ink::Muted,
            face: 0.25,
            edge: 0.54,
            width: 1.,
        };
        space.block(&at(tip + 1.5), [1.5, 4., 4.], pad);
        let struck = self.open * ramp(HOME - 0.01, HOME + 0.03, self.u);
        let spark = match status {
            Some(AgentStatus::Blocked) => 0.,
            Some(AgentStatus::Working) => {
                let beat = 0.5 + 0.5 * (TAU * (6. * self.t + 0.37 * pin as f32)).sin();
                (0.35 + 0.3 * beat).max(struck)
            }
            _ => 0.8 * struck,
        };
        if spark > 0.05 {
            space.lamp(at(tip).at, 3. + 5. * spark, 0.6 * spark, Ink::Muted);
        }
    }

    /// The pin agent `j` of `n` has: they are spread down the whole of the hull.
    fn berth(&self, j: usize, n: usize) -> usize {
        let pairs = n.div_ceil(2).max(1);
        let place = (j / 2) * self.pins / pairs + self.pins / (2 * pairs);
        2 * place.min(self.pins - 1) + j % 2
    }

    /// Where the mark of agent `j` of `n` is: on the near face of its housing. The
    /// near ones stand a little outboard, so two neighbours never touch.
    fn mark(&self, j: usize, n: usize) -> V3 {
        let (side, f, aft) = self.stand(self.berth(j, n));
        let out = self.bank + 4. * aft.signum();
        self.view.place([side * out, f * self.long, aft + 5.])
    }

    /// Motes that drift down past the hull.
    fn dust(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..30 {
                let seed = |k: i32| hash(n, k + 90);
                let along = (seed(1) + self.t * (1 + n % 2) as f32).fract();
                let out = round(self.girth * mix(1.4, 3., seed(2)), TAU * seed(3), 0.);
                let at = self
                    .view
                    .place([out[0], mix(-1.1, 1.1, along) * self.long, out[1]]);
                let a = 0.5 * ramp(0., 0.1, along) * (1. - ramp(0.9, 1., along));
                space.dot(at, 1.3 + 1.4 * seed(4), a, Ink::Muted);
            }
        });
    }
}

#[cfg(test)]
mod tests;
