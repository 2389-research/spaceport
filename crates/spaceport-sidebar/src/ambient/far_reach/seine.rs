//! Seine: a purse net hung in the sea below a boat, seen from under the water,
//! with every counted agent a fish inside it.
//!
//! The net hangs from its ring of floats as an open wall, and the school wheels
//! in it. The purse line runs up to the boat and draws the foot of the wall
//! shut, the winch hauls the bag up until the school boils in it, and then the
//! foot is let go and the net sinks back open. A working fish wheels with the
//! school, an idle one hangs in the middle of it, a finished one circles slowly
//! under the floats, and a blocked one is caught by the gills in the near wall.

mod boat;
mod fish;

use super::{
    depth::{badge, fitted, glow, mix},
    support::{Bay, bays},
};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink},
    space::{Cover, Pose, Space, V3, sub, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use fish::Fish;
use spaceport_client::protocol::AgentStatus;

/// How far the ring of floats reaches from its middle, and how far back that
/// middle stands.
const RING: f32 = 86.;
const BACK: f32 = -36.;
/// The strands that lean each way round the net, and how far round it one runs
/// from the floats to the foot, in turns.
const STRANDS: usize = 20;
const LEAN: f32 = 0.42;
/// Where the rope at the foot of the wall runs.
const FOOT: f32 = 0.985;
/// The fish in the school that carry no mark.
const SCHOOL: usize = 26;

pub(super) fn plot(g: &mut G, bench: Bench) {
    for bay in bays(bench, 330., 2) {
        let size = fitted(bench, &bay, (222., 262.));
        let room = if bench.down() >= bench.across() {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        let t = fract(g.t + 0.45 * bay.i as f32);
        let haul = Haul::at(t, bench.load() as f32, room as f32);
        haul.draw(g, bench.inset((bay.x, bay.y), size), &bay);
    }
}

/// The net at one instant.
struct Haul {
    t: f32,
    load: f32,
    /// How deep the water is that the net hangs in.
    room: f32,
    /// How far the purse line has drawn the foot shut, and how far the bag has
    /// been hauled up, 0 to 1.
    purse: f32,
    up: f32,
    view: Pose,
}

impl Haul {
    fn at(t: f32, load: f32, room: f32) -> Self {
        let q = TAU * t;
        let gone = ramp(0.74, 0.93, t);
        Self {
            t,
            load,
            room,
            purse: ramp(0.12, 0.42, t) * (1. - ramp(0.7, 0.84, t)),
            up: ramp(0.38, 0.6, t) * (1. - gone),
            view: Pose::FRONT
                .moved([0., 0., BACK])
                .turned([1., 0., 0.], 0.05 + 0.07 * q.cos())
                .turned([0., 0., 1.], 0.03 * (q + 1.).sin()),
        }
    }

    /// The height of the surface over the middle of the gap.
    fn surface(&self) -> f32 {
        -0.39 * self.room
    }

    /// How far out the net stands and how deep it hangs, `down` of the way from
    /// the floats to the foot.
    fn wall(&self, down: f32) -> (f32, f32) {
        // The foot closes first, and the rest of the wall is drawn in after it.
        let shut = clamp(1.5 * self.purse - 0.5 * (1. - down));
        let shut = shut * shut * (3. - 2. * shut);
        let open = RING * (1. - 0.1 * down);
        let bag = (RING * (1. - down.powf(2.6)).max(0.).sqrt()).max(3.);
        let bulge = 1. + 0.06 * self.up * (PI * down).sin() * (3. * TAU * self.t).sin();
        let deep = self.room * mix(mix(0.78, 0.72, self.purse), 0.5, self.up);
        (mix(open, bag, shut) * bulge, self.surface() + deep * down)
    }

    /// The point `share` of the way out from the net's axis to its wall.
    fn inside(&self, angle: f32, down: f32, share: f32) -> V3 {
        let (r, y) = self.wall(down);
        let drift = down * (1. - 0.5 * self.up);
        let current = 11. * drift * (TAU * self.t - 1.8 * down).sin();
        let (sin, cos) = angle.sin_cos();
        self.view
            .place([share * r * cos + current, y, share * r * sin])
    }

    /// The point on the net itself, which ripples a little.
    fn net(&self, angle: f32, down: f32) -> V3 {
        let ripple = 0.025 * down * (3. * angle + 6. * down - 2. * TAU * self.t).sin();
        self.inside(angle, down, 1. + ripple)
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: &Bay<'_>) {
        let marks = bay.marks;
        let n = marks.len();
        let blocked = (0..n)
            .filter(|&j| marks.get(j) == AgentStatus::Blocked)
            .count();
        // The free fish keep below the ones the near wall has caught.
        let head = (0.12 + 0.12 * rows(blocked).1 as f32).min(0.36);
        let long = if n > 20 { 21. } else { 38. };
        let mut space = Space::behind(self.covers());
        self.water(&mut space);
        self.vessel(&mut space);
        self.mesh(&mut space);
        self.lines(&mut space);
        for k in 0..SCHOOL {
            self.small(k).draw(&mut space, false);
        }
        self.bubbles(&mut space);
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        let r = if n > 20 { 3.4 } else { 4.6 };
        let catch: Vec<(Fish, AgentStatus)> = (0..n)
            .map(|j| {
                let status = marks.get(j);
                let fish = if status == AgentStatus::Blocked {
                    self.gilled(j, blocked, long)
                } else {
                    self.swimming((j - blocked, n - blocked), status, long, head)
                };
                (fish, status)
            })
            .collect();
        for (fish, status) in &catch {
            fish.draw(&mut space, true);
            glow(&mut space, fish.side(), r, *status, beat);
        }
        show(g, bench, space);
        for (fish, status) in &catch {
            badge(g, bench, fish.side(), r, *status);
        }
    }

    /// The boat's hull stands between the viewer and the water beyond it.
    fn covers(&self) -> Vec<Cover> {
        vec![Cover::Ball {
            at: self.hull().at,
            r: 17.,
        }]
    }

    /// A fish that swims free in the net: `j` of `count`, each at a depth of its
    /// own in the census's order.
    fn swimming(
        &self,
        (j, count): (usize, usize),
        status: AgentStatus,
        long: f32,
        head: f32,
    ) -> Fish {
        let own = |salt| hash(j as i32, salt);
        let f = (j as f32 + 0.5) / count.max(1) as f32;
        // The bag has no room at its foot, so the school crowds up out of it.
        let foot = mix(0.88, 0.84, self.purse);
        let start = TAU * (0.618 * j as f32 + 0.1);
        let (turns, share, sway) = match status {
            AgentStatus::Working => (2., mix(0.6, 0.76, own(3)), 0.),
            AgentStatus::Done => (1., 0.62, 0.),
            _ => (0., mix(0.3, 0.74, own(3)), 0.3),
        };
        let place = |t: f32| {
            let bob = 0.012 * (TAU * (2. * t + own(5))).sin();
            let angle = start + TAU * turns * t + sway * (TAU * (t + own(7))).sin();
            let down = mix(head, foot, f) + bob;
            self.inside(angle, down, share)
        };
        let at = place(self.t);
        let way = if turns > 0. {
            unit(sub(place(self.t + 0.004), at))
        } else {
            let face = if j.is_multiple_of(2) { 0.4 } else { PI - 0.4 };
            let turn = face + 0.5 * (TAU * (self.t + own(9))).sin();
            [turn.cos(), 0.05, turn.sin()]
        };
        Fish {
            at,
            way,
            long,
            beat: TAU * ((6. + 4. * turns) * self.t + own(11)),
            bend: 0.16 + 0.06 * turns,
        }
    }

    /// A blocked fish: it hangs in the near wall of the net, head through the
    /// mesh, and thrashes.
    fn gilled(&self, j: usize, count: usize, long: f32) -> Fish {
        let (columns, rows) = rows(count);
        let (row, column) = (j / columns, j % columns);
        let filled = columns.min(count - row * columns) as f32;
        let across = (column as f32 - (filled - 1.) / 2.) * if columns > 3 { 0.5 } else { 0.66 };
        let angle = PI / 2. - across - 0.12;
        let down = 0.12 + (0.12 * rows as f32).min(0.5) * (row as f32 + 0.5) / rows as f32;
        let at = self.net(angle, down);
        let fight = clamp((TAU * (2. * self.t + hash(j as i32, 13))).sin()).powi(2);
        let side = if across > 0. { 1. } else { -1. };
        Fish {
            at,
            way: unit([side, 0.3 + 0.25 * fight, 0.42]),
            long: 1.12 * long,
            beat: TAU * (14. * self.t + hash(j as i32, 15)),
            bend: 0.1 + 0.32 * fight,
        }
    }

    /// Small fry `k` of the school.
    fn small(&self, k: usize) -> Fish {
        let own = |salt| hash(k as i32, salt);
        let place = |t: f32| {
            let angle = TAU * (2. * t + own(21));
            let wave = 0.05 * (TAU * (3. * t + own(23))).sin();
            let down = mix(0.12, mix(0.9, 0.76, self.purse), own(25)) + wave;
            self.inside(angle, down, mix(0.3, 0.9, own(27)))
        };
        let at = place(self.t);
        Fish {
            at,
            way: unit(sub(place(self.t + 0.004), at)),
            long: mix(13., 20., own(29)),
            beat: TAU * (12. * self.t + own(31)),
            bend: 0.2,
        }
    }

    /// The mesh: strands that lean both ways round the wall, the near half
    /// bright and the far half faint.
    fn mesh(&self, space: &mut Space) {
        const CUTS: usize = 6;
        let axis = self.inside(0., 0.4, 0.)[2];
        for n in 0..2 * STRANDS {
            let lean = if n < STRANDS { LEAN } else { -LEAN };
            let start = TAU * (n % STRANDS) as f32 / STRANDS as f32;
            let at = |down: f32| self.net(start + TAU * lean * down, FOOT * down);
            for cut in 0..CUTS {
                let run: [V3; 4] =
                    core::array::from_fn(|k| at((cut as f32 + k as f32 / 3.) / CUTS as f32));
                let near = ramp(-30., 45., run[1][2] - axis);
                let a = mix(0.16, 0.5, near) * (0.85 + 0.3 * self.load);
                space.line(&run, a, mix(0.9, 1.25, near), Ink::Primary);
            }
        }
        // The ropes the mesh is hung between.
        for (down, a) in [(0., 0.8), (FOOT, 0.8)] {
            let rope = |f: f32| self.net(TAU * f, down);
            space.curve((36, 4), rope, a, 1.7, Ink::Primary);
        }
    }
}

/// The columns and rows `count` blocked fish hang in.
fn rows(count: usize) -> (usize, usize) {
    let columns = if count > 6 { 4 } else { count.clamp(1, 3) };
    (columns, count.div_ceil(columns))
}

#[cfg(test)]
mod tests;
