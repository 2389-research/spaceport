//! Dunnage: an articulated barge in a night canal, seen from the crane's own cab
//! straight above it, with one crate on its deck for each agent the fleet lists.
//!
//! Once a loop the gantry runs down the quay to the first crate on the manifest,
//! which is a blocked one whenever there is one. It lifts the crate toward the
//! viewer, turns it once in the scanning light, and sets it back on its
//! dunnage. A working crate stirs on the swell and a blocked one stands taller
//! than its neighbours.

use super::super::{
    draw::{G, Ink, Part},
    space::{Pose, Space, V3, add},
    stage::{TAU, fract, hash, ramp},
};
use super::{
    bench::Bench,
    stand::{Lot, deck, finish, hold, lots, prism, token},
    support::{SIDES, ink},
};
use spaceport_client::protocol::AgentStatus;

/// The room one barge is composed for, and the most a gap earns.
const LOT: (f32, f32) = (560., 620.);
const MOST: f32 = 3.;
/// How steeply the cab looks down on the canal, and how far back it stands.
const TILT: f32 = 1.17;
const BACK: f32 = 18.;
/// The largest a crate's own square of the deck is.
const PITCH: f32 = 46.;
/// The room the bow and the stern take at each end of the hold.
const ENDS: f32 = 30.;
/// How high the gantry's beam stands over the deck, and how high it lifts.
const BEAM: f32 = 92.;
const LIFT: f32 = 54.;
/// The crane's shift, as shares of the loop: it reaches the crate, takes it, has
/// it up, starts down with it, lets it go, and is clear to leave.
const REACHES: f32 = 0.14;
const TAKES: f32 = 0.24;
const UP: f32 = 0.38;
const DOWN: f32 = 0.64;
const LEAVES_IT: f32 = 0.78;
const CLEAR: f32 = 0.87;

pub(super) fn plot(b: &Bench, g: &mut G) {
    for lot in lots(b, LOT, MOST) {
        let yard = Yard::at(g.t, &lot);
        let mut space = Space::behind(Vec::new());
        yard.canal(&mut space, b.load);
        yard.barge(&mut space);
        yard.hold(&mut space, &lot);
        yard.gantry(&mut space, b.load);
        b.within(lot.at, 1.).show(g, space);
    }
}

/// The canal and the barge in it at one instant. Places on the deck are given
/// across the barge and along it, so the same yard runs down a tall gap or
/// across a wide one.
struct Yard {
    t: f32,
    ground: Pose,
    /// Whether the barge runs down the gap rather than across it.
    down: bool,
    /// Half the hold's width and half its length.
    half: (f32, f32),
    /// The deck's grid: how many crates across, how many along, and their pitch.
    grid: (usize, usize),
    pitch: f32,
}

impl Yard {
    fn at(t: f32, lot: &Lot) -> Self {
        let t = fract(t + 0.5 * lot.i as f32);
        let q = TAU * t;
        let (wide, high) = lot.half;
        let down = high > wide;
        // The near end of a barge that runs toward the viewer is drawn larger, so
        // its length is what the camera leaves of the gap.
        let (half, rise) = if down {
            let reach = 1.11 * high - 14.;
            let long = reach * (340. + BACK) / (0.92 * 340. + 0.39 * reach);
            ((0.52 * wide, long - ENDS), -0.11 * high)
        } else {
            ((0.44 * high, wide - 18. - ENDS), 0.12 * high)
        };
        let (grid, pitch) = packed(lot.c.total(), half);
        Self {
            t,
            ground: deck(
                // A turned barge is drawn back to the middle at its near end.
                [if down { 0.07 * half.1 } else { 0. }, rise, -BACK],
                TILT + 0.04 * (q + 1.).cos(),
                if down { 0.1 } else { -0.05 } + 0.06 * q.sin(),
            ),
            down,
            half,
            grid,
            pitch,
        }
    }

    /// The deck's own point `across` the barge, `along` it and `up`.
    fn at_deck(&self, across: f32, along: f32, up: f32) -> V3 {
        if self.down {
            [across, along, up]
        } else {
            [along, across, up]
        }
    }

    fn place(&self, across: f32, along: f32, up: f32) -> V3 {
        self.ground.place(self.at_deck(across, along, up))
    }

    /// Half a block's size, given across the barge and along it.
    fn size(&self, across: f32, along: f32, up: f32) -> V3 {
        self.at_deck(across, along, up)
    }

    /// How far the barge's own joints have carried the deck aside at `along`.
    fn sways(&self, along: f32) -> f32 {
        2.6 * (TAU * self.t - along / 90.).sin()
    }

    /// The middle of the deck's square `k`, counted across from the near end,
    /// so the crates that matter most are the ones closest to the viewer.
    fn square(&self, k: usize) -> (f32, f32) {
        let (across, along) = self.grid;
        let (row, column) = (k / across, k % across);
        let row = if self.down { along - 1 - row } else { row };
        let along = (row as f32 + 0.5 - along as f32 / 2.) * self.pitch;
        (
            (column as f32 + 0.5 - across as f32 / 2.) * self.pitch + self.sways(along),
            along,
        )
    }

    /// The water, the light on it, and the quay either side with its rail.
    fn canal(&self, space: &mut Space, load: f32) {
        let (wide, long) = self.half;
        let reach = long + 130.;
        let edge = wide + 19.;
        space.part(Part::Plate, |space| {
            for side in SIDES {
                let stone = finish(Ink::Primary, 0.17, 0.34, 1.);
                let quay = self
                    .ground
                    .moved(self.at_deck(side * (edge + 34.), 0., -10.));
                space.block(&quay, self.size(34., reach, 10.), stone);
                for (off, a) in [(7., 0.4), (11., 0.3)] {
                    let rail = [-reach, -0.4 * reach, 0.2 * reach, reach]
                        .map(|v| self.place(side * (edge + off), v, 0.6));
                    space.line(&rail, a, 1.1, Ink::Primary);
                }
                let posts = (reach / 23.) as i32;
                for n in -posts..=posts {
                    let v = 23. * n as f32;
                    let tie = [5., 13.].map(|off| self.place(side * (edge + off), v, 0.4));
                    space.line(&tie, 0.26, 1.6, Ink::Primary);
                    if n.rem_euclid(4) == 1 {
                        let lamp = self.place(side * (edge + 3.), v, 7.);
                        space.lamp(lamp, 7., 0.42, Ink::Muted);
                    }
                }
            }
        });
        space.part(Part::Atmosphere, |space| {
            for n in 0..60 {
                let side = SIDES[(n % 2) as usize];
                let gone = fract((1. + (n % 3) as f32) * self.t + hash(n, 41));
                let v = reach * (2. * gone - 1.);
                let u = side * (wide + 3. + 14. * hash(n, 42));
                let long = 7. + 17. * hash(n, 43);
                let flow = [0., 0.5, 1.].map(|share| {
                    let v = v + share * long;
                    self.place(u + 1.6 * (v / 9.).sin(), v, -15.)
                });
                let a = (0.3 + 0.3 * hash(n, 44)) * (0.8 + 0.4 * load);
                let ink = if n % 5 == 0 { Ink::Muted } else { Ink::Primary };
                space.line(&flow, a, 1., ink);
            }
        });
    }

    /// The barge: a hull in jointed sections, a pointed bow and the wheelhouse at
    /// the stern.
    fn barge(&self, space: &mut Space) {
        let (wide, long) = self.half;
        let steel = finish(Ink::Primary, 0.22, 0.56, 1.3);
        let joints = (long / 44.).round().max(1.) as usize;
        let each = 2. * long / joints as f32;
        for n in 0..joints {
            let v = (n as f32 + 0.5) * each - long;
            let at = self.at_deck(self.sways(v), v, -7.);
            let hull = self.ground.moved(at);
            space.block(&hull, self.size(wide + 4., each / 2. - 1.6, 7.), steel);
            for side in SIDES {
                let gunwale = self.at_deck(side * (wide + 2.), 0., 9.);
                let size = self.size(1.6, each / 2. - 3., 2.4);
                space.block(
                    &hull.moved(gunwale),
                    size,
                    finish(Ink::Primary, 0.2, 0.3, 0.8),
                );
            }
        }
        let bow = [
            (wide + 4., -long + 1.),
            (wide - 12., -long - 17.),
            (13., -long - 28.),
            (-13., -long - 28.),
            (-wide + 12., -long - 17.),
            (-wide - 4., -long + 1.),
        ];
        let aft = [
            (-wide - 4., long - 1.),
            (-wide + 8., long + 20.),
            (wide - 8., long + 20.),
            (wide + 4., long - 1.),
        ];
        for (end, v) in [(&bow[..], -long), (&aft[..], long)] {
            let outline: Vec<(f32, f32)> = end
                .iter()
                .map(|&(u, v)| self.at_deck(u, v, 0.))
                .map(|p| (p[0], p[1]))
                .collect();
            let hull = self.ground.moved(self.at_deck(self.sways(v), 0., 0.));
            prism(space, &hull, &outline, (-14., 0.), steel);
        }
        let house = self
            .ground
            .moved(self.at_deck(self.sways(long), long + 9., 9.));
        space.block(
            &house,
            self.size(19., 6.5, 9.),
            finish(Ink::Muted, 0.22, 0.56, 1.2),
        );
        for side in SIDES {
            space.lamp(
                self.place(0.6 * side * wide + self.sways(long), long + 12., 3.),
                6.,
                0.46,
                Ink::Muted,
            );
        }
    }

    /// The hold: a crate for each counted agent, and the bare dunnage of every
    /// square nobody stands on.
    fn hold(&self, space: &mut Space, lot: &Lot) {
        for k in 0..self.grid.0 * self.grid.1 {
            let (u, v) = self.square(k);
            match lot.c.get(k) {
                Some(status) => {
                    let (up, turn) = if k == 0 { self.lifted() } else { (0., 0.) };
                    if k == 0 && up > 0. {
                        self.skids(space, (u, v), 0.5);
                    }
                    self.crate_at(space, (k, status), [u, v, up], turn);
                }
                None => self.skids(space, (u, v), 0.3),
            }
        }
    }

    /// The timbers a crate stands on.
    fn skids(&self, space: &mut Space, (u, v): (f32, f32), a: f32) {
        let half = 0.36 * self.pitch;
        for off in [-half, 0., half] {
            let timber = [-half, half].map(|along| self.place(u + off, v + along, 0.6));
            space.line(&timber, a, 1.8, Ink::Primary);
        }
    }

    /// Crate `k`, `up` off its square and turned by `turn`: ribbed walls, a lid in
    /// its agent's colour, and the mark on the lid.
    fn crate_at(&self, space: &mut Space, (k, status): (usize, AgentStatus), at: V3, turn: f32) {
        let half = 0.43 * self.pitch;
        let seed = hash(k as i32, 47);
        let tall = self.pitch
            * match status {
                AgentStatus::Blocked => 0.44,
                _ => 0.2 + 0.13 * seed,
            };
        let stir = match status {
            AgentStatus::Working => 1.3 * (1. + (4. * TAU * self.t + 1.9 * k as f32).sin()),
            _ => 0.,
        };
        let body = self
            .ground
            .moved(self.at_deck(at[0], at[1], at[2] + stir + tall + 1.))
            .turned([0., 0., 1.], turn);
        space.block(
            &body,
            [half, half, tall],
            finish(Ink::Primary, 0.22, 0.56, 1.2),
        );
        for rib in [-0.5, 0., 0.5] {
            let post = [
                [rib * half, half + 0.3, -tall],
                [rib * half, half + 0.3, tall],
            ];
            space.line(&post.map(|p| body.place(p)), 0.34, 0.9, Ink::Primary);
        }
        let lid = body.moved([0., 0., tall + 0.4]);
        let inset = 0.84 * half;
        let face = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
            .map(|[x, y]| lid.place([x * inset, y * inset, 0.]));
        space.face(&face, lid.facing(), 0.3, ink(status));
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let strap = [
                [x * half, y * half, 0.],
                [0.66 * x * half, 0.66 * y * half, 0.],
            ];
            space.line(&strap.map(|p| lid.place(p)), 0.4, 1., Ink::Primary);
        }
        let stands = lid.turned([0., 0., 1.], -turn);
        token(
            space,
            &stands,
            (0.2 * self.pitch).clamp(4., 8.6),
            status,
            1.,
        );
    }

    /// How high the crane holds the first crate, and how far it has turned it.
    fn lifted(&self) -> (f32, f32) {
        let up = LIFT * hold(self.t, (TAKES + 0.02, UP), (DOWN, LEAVES_IT));
        (up, TAU * ramp(UP - 0.02, DOWN + 0.02, self.t))
    }

    /// The gantry: two legs on the quay rails, the beam between them, the trolley
    /// with its cables, and the light it scans a lifted crate with.
    fn gantry(&self, space: &mut Space, load: f32) {
        let (wide, long) = self.half;
        let there = hold(self.t, (0., REACHES), (CLEAR, 1.));
        let (u, v) = self.square(0);
        let along = -0.35 * long + (v + 0.35 * long) * there;
        let across = 0.5 * wide + (u - 0.5 * wide) * there;
        let steel = finish(Ink::Muted, 0.2, 0.56, 1.3);
        let foot = wide + 28.;
        // The beams stand apart, so a lifted crate is seen between them.
        let open = 0.5 * self.pitch + 3.;
        for side in SIDES {
            let leg = self
                .ground
                .moved(self.at_deck(side * foot, along, BEAM / 2.));
            space.block(&leg, self.size(2.6, open, BEAM / 2.), steel);
            let shoe = self.ground.moved(self.at_deck(side * foot, along, 3.));
            space.block(&shoe, self.size(4., open + 8., 3.), steel);
        }
        for off in [-open, open] {
            let beam = self.ground.moved(self.at_deck(0., along + off, BEAM));
            space.block(&beam, self.size(foot + 6., 1.6, 3.), steel);
        }
        let trolley = self.ground.moved(self.at_deck(across, along, BEAM));
        for side in SIDES {
            let truck = trolley.moved(self.at_deck(side * open, 0., 4.));
            let shell = finish(Ink::Primary, 0.24, 0.6, 1.4);
            space.block(&truck, self.size(3.4, open + 3., 3.4), shell);
        }

        // The spreader is down on the crate from the take to the release.
        let (up, turn) = self.lifted();
        let lid = 0.9 * self.pitch + 4.;
        let rest = BEAM - 16.;
        let down = hold(self.t, (REACHES, TAKES), (LEAVES_IT + 0.01, CLEAR));
        let hook = rest + (lid.min(rest) + up - rest) * down;
        let hook = hook.min(rest);
        let spreader = self
            .ground
            .moved(self.at_deck(across, along, hook))
            .turned([0., 0., 1.], turn);
        let reach = 0.41 * self.pitch;
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let cable = [
                trolley.place([open * x, open * y, -1.]),
                spreader.place([reach * x, reach * y, 0.]),
            ];
            space.line(&cable, 0.5, 1., Ink::Muted);
        }
        let frame = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.), (-1., -1.)]
            .map(|(x, y)| spreader.place([reach * x, reach * y, 0.]));
        space.line(&frame, 0.6, 1.8, Ink::Muted);
        self.scan(space, (across, along, up), load);
    }

    /// The scan: a sheet of light from each side of the beam that sweeps the crate
    /// while it hangs there, and the ring it throws on the deck beneath.
    fn scan(&self, space: &mut Space, (across, along, up): (f32, f32, f32), load: f32) {
        let lit = hold(self.t, (UP - 0.04, UP + 0.02), (DOWN - 0.02, DOWN + 0.03));
        if lit <= 0. {
            return;
        }
        let sweep = (2. * TAU * (self.t - UP) / (DOWN - UP)).sin();
        let reach = 0.62 * self.pitch;
        for side in SIDES {
            let head = self.place(across + side * (0.5 * self.pitch + 3.), along, BEAM - 3.);
            let line = [-reach, reach]
                .map(|off| self.place(across + sweep * reach * side, along + off, up + 6.));
            space.sheet(
                &[head, line[0], line[1]],
                (0.3 + 0.1 * load) * lit,
                Ink::Muted,
            );
            space.line(&line, 0.6 * lit, 1.6, Ink::Muted);
            space.lamp(head, 7., 0.56 * lit, Ink::Muted);
        }
        for n in 0..14 {
            let gone = fract(3. * self.t + hash(n, 51));
            let off = [hash(n, 52) - 0.5, hash(n, 53) - 0.5].map(|x| 0.9 * self.pitch * x);
            let at = self.place(across + off[0], along + off[1], up * (1. - gone));
            let dust = add(at, [0., -2.5, 0.]);
            space.line(&[at, dust], 0.5 * lit * (1. - gone), 1., Ink::Muted);
        }
    }
}

/// The grid that stands `n` crates largest on a hold `half` its size either way,
/// filled out to the whole deck, and the pitch it is laid at.
fn packed(n: usize, half: (f32, f32)) -> ((usize, usize), f32) {
    let n = n.max(1);
    let fits = |across: usize| {
        let along = n.div_ceil(across);
        (2. * half.0 / across as f32)
            .min(2. * half.1 / along as f32)
            .min(PITCH)
    };
    let across = (1..=n)
        .max_by(|&a, &b| fits(a).total_cmp(&fits(b)))
        .unwrap_or(1);
    let pitch = fits(across);
    let whole = |half: f32| ((2. * half / pitch + 0.01) as usize).max(1);
    let across = whole(half.0);
    ((across, whole(half.1).max(n.div_ceil(across))), pitch)
}

#[cfg(test)]
mod tests;
