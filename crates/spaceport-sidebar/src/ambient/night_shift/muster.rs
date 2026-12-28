//! Muster: a relay carrier holding station, its star decks threaded on one spine,
//! with a berth on their arms for each agent the fleet lists.
//!
//! Once a loop the watch is called: the call goes round the arms from the one
//! that points at the viewer, and each arm's pods rise off their cradles to
//! answer it. When the last has answered, the mast sends one ring out over the
//! whole carrier. The decks swing against each other the whole time and a cutter
//! flies the round between them, in front of the spine and then behind it.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Pose, Space, V3, add},
    stage::{TAU, clamp, fract, ramp},
};
use super::{
    bench::Bench,
    stand::{Lot, deck, finish, hold, lots, prism, token, wall},
    support::{SIDES, ink, stars},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The room one carrier is composed for, and the most a gap earns.
const LOT: (f32, f32) = (270., 600.);
const MOST: f32 = 4.;
/// The arms a deck has, and how far they reach from its middle.
const ARMS: usize = 5;
const REACH: f32 = 93.;
const HUB: f32 = 17.;
/// The share of the loop the call takes to go round, and when all have answered.
const CALL: (f32, f32) = (0.05, 0.66);
const ANSWERED: f32 = 0.8;

pub(super) fn plot(b: &Bench, g: &mut G) {
    let few = 1. + (b.x * b.y / 28_000.).min(2.);
    stars(b, g, (34. * few) as usize, -b.y, b.y);
    for lot in lots(b, LOT, MOST) {
        let carrier = Carrier::at(g.t, b.load, &lot);
        let mut space = Space::behind(carrier.covers());
        carrier.spine(&mut space);
        carrier.wings(&mut space);
        for tier in 0..carrier.tiers {
            carrier.star(&mut space, tier);
        }
        carrier.aboard(&mut space, &lot);
        carrier.cutter(&mut space);
        carrier.answered(&mut space);
        b.within(lot.at, 1.).show(g, space);
    }
}

/// The carrier at one instant.
struct Carrier {
    t: f32,
    load: f32,
    keel: Pose,
    tiers: usize,
    /// How far apart the decks are threaded, and where the spine starts and ends.
    apart: f32,
    ends: (f32, f32),
    /// Whether a blocked agent is aboard.
    held: bool,
}

/// One arm of a deck, looking out along it: its own X runs out from the hub, its
/// Y across and its Z up.
struct Arm {
    pose: Pose,
    /// How far the call has raised its pods, in 0..1.
    called: f32,
}

impl Carrier {
    fn at(t: f32, load: f32, lot: &Lot) -> Self {
        let t = fract(t + 0.3 * lot.i as f32);
        let q = TAU * t;
        let high = lot.half.1.min(300.);
        let tiers = if high > 175. { 2 } else { 1 };
        Self {
            t,
            load,
            keel: deck([0., 4., 0.], 0.2 + 0.05 * q.sin(), 0.),
            tiers,
            apart: 0.98 * high,
            ends: (-0.99 * high, 0.99 * high),
            held: lot.c.blocked() > 0,
        }
    }

    fn covers(&self) -> Vec<Cover> {
        let (low, high) = self.ends;
        vec![Cover::Panel {
            pose: wall(&self.keel, [0., 0., (low + high) / 2.], 0.),
            half: (6., (high - low) / 2.),
        }]
    }

    /// The height of a deck on the spine, the first at the top.
    fn level(&self, tier: usize) -> f32 {
        self.apart * ((self.tiers - 1) as f32 / 2. - tier as f32)
    }

    /// The plane a deck lies in at a height on the spine. Each is hung level to the
    /// eye rather than to the keel, so the top one shows its face as well.
    fn plane(&self, level: f32) -> Pose {
        let at = self.keel.place([0., 0., level]);
        let tilt = 0.8 - at[1] / 520. + 0.07 * (TAU * self.t).sin();
        deck(at, tilt, 0.)
    }

    /// Arm `n` of the whole carrier, counted round each deck from the one that
    /// points at the viewer.
    fn arm(&self, n: usize) -> Arm {
        let (tier, k) = (n / ARMS, n % ARMS);
        let against = if tier.is_multiple_of(2) { 1. } else { -1. };
        let yaw = against * 0.24 * (TAU * self.t + 0.6).sin();
        let bearing = PI / 2. + TAU * k as f32 / ARMS as f32 + yaw;
        let bob = 2. * (2. * TAU * self.t + PI * tier as f32).sin();
        let round = (self.t - CALL.0) / (CALL.1 - CALL.0) * (self.tiers * ARMS) as f32;
        let since = round - n as f32;
        Arm {
            pose: self
                .plane(self.level(tier) + bob)
                .turned([0., 0., 1.], bearing),
            called: hold(since, (-0.4, 0.3), (0.8, 1.9)),
        }
    }

    /// The spine: a banded keel the decks are threaded on, a mast over it and the
    /// lamp at its head.
    fn spine(&self, space: &mut Space) {
        let steel = finish(Ink::Primary, 0.4, 0.7, 1.2);
        let (low, high) = self.ends;
        let foot = low + 16.;
        let head = high - 34.;
        let bands = 4 * self.tiers;
        for n in 0..bands {
            let at = |n: usize| foot + (head - foot) * n as f32 / bands as f32;
            space.lathe(&self.keel, &[(5.2, at(n)), (5.2, at(n + 1))], 8, steel);
        }
        let barb = [(0.3, low), (7.5, low + 13.), (5.2, foot)];
        space.lathe(&self.keel, &barb, 8, steel);
        let cap = [(5.2, head), (8.5, head + 4.), (2.2, head + 10.), (1., high)];
        space.lathe(&self.keel, &cap, 8, steel);
        for side in SIDES {
            let edge = [[5.2 * side, 0., foot], [5.2 * side, 0., head]];
            space.line(&edge.map(|p| self.keel.place(p)), 0.8, 1.3, Ink::Primary);
        }
        let flash = hold(self.t, (ANSWERED - 0.03, ANSWERED), (ANSWERED, 0.95));
        let mast = self.keel.place([0., 0., high]);
        space.lamp(mast, 7. + 11. * flash, 0.36 + 0.24 * flash, Ink::Muted);
        // The watch bell: a bead of light that drops down the spine with the call.
        let gone = clamp((self.t - CALL.0) / (CALL.1 - CALL.0));
        let shown = hold(self.t, (0.02, CALL.0), (CALL.1, ANSWERED));
        let bead = self.keel.place([0., 7., head + (foot - head) * gone]);
        space.lamp(bead, 9., 0.6 * shown, Ink::Muted);
    }

    /// The house halfway down a two-decked spine, and the collectors it holds out
    /// to the light. They tip slowly, so the sheen crosses them.
    fn wings(&self, space: &mut Space) {
        if self.tiers < 2 {
            return;
        }
        let steel = finish(Ink::Primary, 0.42, 0.8, 1.2);
        let house = self.plane(-4.);
        let drum = [(6., -15.), (14., -9.), (14., 9.), (6., 15.)];
        space.lathe(&house, &drum, 8, steel);
        for side in SIDES {
            let tip = 0.5 + 0.35 * (TAU * self.t + side).sin();
            let vane = house.turned([1., 0., 0.], tip);
            let at = |x: f32, y: f32| vane.place([side * x, y, 0.]);
            space.line(&[at(12., 0.), at(30., 0.)], 0.8, 1.6, Ink::Primary);
            for n in 0..3 {
                let x = 30. + 17. * n as f32;
                let cell = [at(x, -15.), at(x + 15., -15.), at(x + 15., 15.), at(x, 15.)];
                space.plate(&cell, vane.facing(), finish(Ink::Muted, 0.6, 0.7, 1.));
                space.line(&[at(x, 0.), at(x + 15., 0.)], 0.4, 0.9, Ink::Muted);
            }
        }
    }

    /// One deck: its hub, its five arms and the frame that rides round them.
    fn star(&self, space: &mut Space, tier: usize) {
        let steel = finish(Ink::Primary, 0.42, 0.8, 1.3);
        let hub = self.arm(tier * ARMS).pose;
        let drum = [(7., -13.), (HUB, -7.), (HUB, 6.), (10., 11.), (5.2, 12.)];
        space.lathe(&hub, &drum, 10, steel);
        let lamp = if self.held { Ink::Blocked } else { Ink::Muted };
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        space.lamp(
            hub.place([0., 0., 14.]),
            13. + 5. * beat,
            0.34 + 0.2 * beat * (0.4 + 0.6 * self.load),
            lamp,
        );
        for k in 0..ARMS {
            self.boom(space, &self.arm(tier * ARMS + k));
        }
        space.part(Part::Hud, |space| {
            for k in 0..ARMS {
                let pose = self.arm(tier * ARMS + k).pose;
                let r = REACH + 9.;
                space.arc(&pose, (r, 0.), (0.2, TAU / 5. - 0.4), 0.42, 1.1, Ink::Muted);
                for n in 0..5 {
                    let (sin, cos) = (TAU / 10. + 0.09 * (n as f32 - 2.)).sin_cos();
                    let tick = [r - 4., r - if n == 2 { 11. } else { 7. }]
                        .map(|r| pose.place([r * cos, r * sin, 0.]));
                    space.line(&tick, 0.4, 1., Ink::Primary);
                }
            }
        });
    }

    /// One arm: a tapered boom, the struts under it, the lights that run out along
    /// it when it is called and the lamp at its end.
    fn boom(&self, space: &mut Space, arm: &Arm) {
        let lit = arm.called;
        let shape = [
            (HUB - 2., -8.),
            (REACH - 8., -3.6),
            (REACH, 0.),
            (REACH - 8., 3.6),
            (HUB - 2., 8.),
        ];
        let steel = finish(Ink::Primary, 0.42 + 0.3 * lit, 0.74 + 0.26 * lit, 1.2);
        prism(space, &arm.pose, &shape, (-3., 2.), steel);
        for side in SIDES {
            let strut = [[5., 0., -22.], [0.55 * REACH, 3. * side, -3.]];
            space.line(&strut.map(|p| arm.pose.place(p)), 0.4, 1., Ink::Primary);
        }
        for n in 0..6 {
            let x = HUB + 9. + 11. * n as f32;
            let ahead = (3. * TAU * self.t - 0.9 * n as f32).sin().max(0.);
            let a = 0.18 + 0.42 * (0.7 * self.load * ahead).max(lit);
            space.dot(arm.pose.place([x, 0., 2.6]), 2.2, a, Ink::Muted);
        }
        let end = arm.pose.place([REACH + 1., 0., 0.]);
        space.lamp(end, 5. + 7. * lit, 0.3 + 0.3 * lit, Ink::Muted);
    }

    /// Everyone aboard: the census is shared out evenly round the arms in its own
    /// order, so the arm that points at the viewer carries the first of it.
    fn aboard(&self, space: &mut Space, lot: &Lot) {
        let slots = lot.c.slots();
        let arms = self.tiers * ARMS;
        for n in 0..arms {
            let arm = self.arm(n);
            let mine = share(slots.len(), arms, n);
            let berths = mine.len().max(2);
            for berth in 0..berths {
                let place = Berth::of(berth, berths);
                match mine.clone().nth(berth) {
                    Some(j) => self.pod(space, &arm, &place, slots[j]),
                    None => cradle(space, &arm, &place),
                }
            }
        }
    }

    /// One pod on its cradle with its agent's mark held up over it. It rises when
    /// its arm is called. A blocked one never settles all the way back.
    fn pod(&self, space: &mut Space, arm: &Arm, berth: &Berth, status: AgentStatus) {
        let kept = if status == AgentStatus::Blocked {
            6.
        } else {
            0.
        };
        let lift = 3. + kept + 17. * arm.called;
        let (x, y) = berth.at;
        let r = berth.r;
        let foot = arm.pose.moved([x, y, lift]);
        let stem = [[x, 0.35 * y, 0.], [x, y, 0.], [x, y, lift]];
        space.line(&stem.map(|p| arm.pose.place(p)), 0.5, 1.2, Ink::Primary);
        let hull = finish(Ink::Primary, 0.44, 0.7, 1.);
        space.lathe(&foot, &[(0.72 * r, 0.), (r, 0.8 * r)], 6, hull);
        let lid: [V3; 6] = core::array::from_fn(|n| {
            let (sin, cos) = (TAU * n as f32 / 6.).sin_cos();
            foot.place([r * cos, r * sin, 0.8 * r])
        });
        space.face(&lid, foot.facing(), 0.9, ink(status));
        let mark = add(foot.place([0., 0., 0.95 * r]), [0., -0.16 * r, 1.]);
        token(space, &Pose::FRONT.moved(mark), 0.68 * r, status, 1.);
    }

    /// The cutter on its round, with the trail it leaves.
    fn cutter(&self, space: &mut Space) {
        let level = if self.tiers > 1 { 0. } else { 46. };
        let at = |back: f32| {
            let q = TAU * (self.t - back) + 0.9;
            let (sin, cos) = q.sin_cos();
            self.plane(level)
                .place([78. * cos, 78. * sin, 12. * (2. * q).sin()])
        };
        let hull = Pose::along(at(0.), at(-0.012));
        let steel = finish(Ink::Muted, 0.6, 1., 1.2);
        space.lathe(&hull, &[(3.6, -9.), (4.6, -2.), (0.3, 11.)], 6, steel);
        for side in SIDES {
            let fin = [
                [0., 3. * side, 1.],
                [0., 11. * side, -9.],
                [0., 3. * side, -8.],
            ];
            space.sheet(&fin.map(|p| hull.place(p)), 0.5, Ink::Muted);
        }
        space.lamp(hull.place([0., 0., -10.]), 8., 0.6, Ink::Muted);
        for n in 0..9 {
            let trail = [0.012 + 0.012 * n as f32, 0.024 + 0.012 * n as f32].map(at);
            space.line(&trail, 0.5 * (1. - n as f32 / 9.), 1.5, Ink::Muted);
        }
    }

    /// The ring the mast sends out over the carrier when the last arm answers.
    fn answered(&self, space: &mut Space) {
        for late in [0., 0.03] {
            let gone = (self.t - ANSWERED - late) / 0.15;
            if !(0. ..1.).contains(&gone) {
                continue;
            }
            let from = self.ends.1 * (1. - 1.7 * gone);
            let r = 10. + 104. * (1. - (1. - gone).powi(2));
            let a = 0.6 * (1. - ramp(0.45, 1., gone));
            space.arc(&self.plane(from), (r, 0.), (0., TAU), a, 1.6, Ink::Muted);
        }
    }
}

/// Where a berth stands on its arm, and how large its pod is.
struct Berth {
    at: (f32, f32),
    r: f32,
}

impl Berth {
    /// Berth `n` of `of`, in pairs either side of the arm from its end inward.
    fn of(n: usize, of: usize) -> Self {
        let ranks = of.div_ceil(2) as f32;
        let side = if n.is_multiple_of(2) { -1. } else { 1. };
        let pitch = (64. / ranks).min(32.);
        let r = (0.42 * pitch).clamp(6.8, 13.);
        Self {
            at: (REACH - 13. - pitch * (n / 2) as f32, side * (r + 6.)),
            r,
        }
    }
}

/// The slots of `total` that share `n` of `of` carries, kept in order.
fn share(total: usize, of: usize, n: usize) -> core::ops::Range<usize> {
    (n * total).div_ceil(of)..((n + 1) * total).div_ceil(of)
}

/// An empty berth: the open ring a pod would sit in.
fn cradle(space: &mut Space, arm: &Arm, berth: &Berth) {
    let (x, y) = berth.at;
    let ring: [V3; 7] = core::array::from_fn(|n| {
        let (sin, cos) = (TAU * n as f32 / 6.).sin_cos();
        arm.pose
            .place([x + 0.8 * berth.r * cos, y + 0.8 * berth.r * sin, 1.])
    });
    space.line(&ring, 0.3, 1., Ink::Primary);
    let stem = [[x, 0.35 * y, 0.], [x, 0.6 * y, 0.]];
    space.line(&stem.map(|p| arm.pose.place(p)), 0.3, 1., Ink::Primary);
}

#[cfg(test)]
mod tests;
