//! Switchyard: two banks of sockets face each other across a yard, and every
//! packet has to change places with the one opposite. Ten of them run in along
//! curving tracks, five from each end, and draw up on a turntable. It lifts
//! clear of its well, carries them all half way round and sets down with a
//! jolt, and each runs on to the far bank, where a meter leaps as it arrives.
//!
//! A half turn takes the slot a packet stopped in to the slot its new track
//! starts from, so nothing on the table has to be moved or swapped: the figure
//! is one table and one [`Pose`]. The table is the same either way round, so
//! the loop has no seam. The camera, the light and what hides what are
//! [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, round},
    stage::{TAU, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The tracks at each end of the yard, and the space between two on the table.
const LANES: i32 = 5;
const GAUGE: f32 = 18.5;
/// The turntable's radius and its well's, and how deep the well goes.
const TABLE: f32 = 56.;
const WELL: f32 = 60.;
const DEEP: f32 = 34.;
/// How far from the middle a packet stops on the table.
const SLOT: f32 = 23.;
/// How far from the middle each bank stands, and how wide its tracks spread:
/// the far one first. The far bank is the wider, since it is seen smaller.
const BANKS: [(f32, f32); 2] = [(-150., 43.), (130., 30.)];
/// When the first packet sets out, how much later each next one does, and how
/// long a run takes.
const SETS_OUT: f32 = 0.07;
const STAGGER: f32 = 0.013;
const RUN: f32 = 0.18;
/// When the table lifts, when it turns, and when it has set down again.
const LIFTS: (f32, f32) = (0.315, 0.36);
const TURNS: (f32, f32) = (0.36, 0.575);
const LANDS: (f32, f32) = (0.59, 0.612);
/// When the first packet leaves the table.
const LEAVES: f32 = 0.64;
/// Half a packet, across, along and up.
const PACKET: V3 = [5.2, 10., 4.6];
/// The faces round the table and its well.
const SIDES: usize = 24;
const DUST: usize = 36;

pub(super) fn plot(g: &mut G) {
    let yard = Yard::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(yard.covers());
    yard.ground(&mut space);
    yard.well(&mut space);
    yard.tracks(&mut space);
    yard.table(&mut space);
    yard.packets(&mut space);
    yard.banks(&mut space);
    yard.jolt(&mut space);
    yard.dust(&mut space);
    yard.strain(&mut space);
    space.draw(g);
}

/// The yard at one instant.
struct Yard {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The ground: its Z axis stands up out of it, and Y runs to the near bank.
    ground: Pose,
    /// The turntable, lifted and turned.
    table: Pose,
}

/// Where a packet is: on its first track, on the table, or on its last.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leg {
    Arriving,
    Aboard,
    Leaving,
}

impl Yard {
    /// `t` of the way through the loop. The review control at `m` walks the
    /// camera round the yard.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let ground = Pose::FRONT
            .standing_at([0., -12., -26.])
            .turned([1., 0., 0.], 0.7 + 0.1 * (q + 0.5).cos())
            .turned([0., 0., 1.], 0.1 * (q - 0.6).sin() + 0.3 * m);
        let table = ground
            .moved([0., 0., 15. * lift(t) + 1.6 * load * (17. * q).sin()])
            // Under load the table will not lie still in its well.
            .turned([0., 0., 1.], turn(t) + 0.045 * load * (13. * q).sin())
            .turned([1., 0., 0.], 0.035 * load * (11. * q).cos());
        Self {
            t,
            load,
            ground,
            table,
        }
    }

    fn covers(&self) -> Vec<Cover> {
        vec![Cover::Ring {
            pose: self.table,
            inner: 0.,
            outer: TABLE,
        }]
    }

    /// The packet that set out from `bank` on track `lane`: the leg it is on,
    /// where it is, and its own axes.
    fn packet(&self, bank: usize, lane: i32) -> (Leg, Pose) {
        let late = STAGGER * (lane + LANES / 2) as f32;
        let came = run((self.t - SETS_OUT - late) / RUN);
        let went = run((self.t - LEAVES - late) / RUN);
        let side = side(bank);
        if came < 1. {
            (Leg::Arriving, self.on_track(bank, lane, 1. - came))
        } else if went <= 0. {
            let slot = [GAUGE * lane as f32, side * SLOT, PACKET[2] + 1.5];
            (Leg::Aboard, self.table.moved(slot))
        } else {
            // Half a turn has put it at the other side, in the opposite slot.
            (Leg::Leaving, self.on_track(1 - bank, -lane, went))
        }
    }

    /// A packet's pose `out` of the way from its slot to the bank along a track.
    fn on_track(&self, bank: usize, lane: i32, out: f32) -> Pose {
        let along = |out: f32| {
            let y = SLOT + (BANKS[bank].0.abs() - SLOT) * out;
            track(bank, lane, y)
        };
        let (x, y) = along(out);
        let (u, v) = along(out + 0.01);
        self.ground
            .moved([x, y, PACKET[2] + 1.5])
            .turned([0., 0., 1.], -((u - x) / (v - y)).atan())
    }

    /// The floor far under the tracks: a few long rules that lie on it.
    fn ground(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            for n in -4..=4 {
                let x = 26. * n as f32;
                let at = |f: f32| self.ground.place([x, -165. + 310. * f, -DEEP]);
                space.curve((8, 1), at, 0.2, 0.8, Ink::Primary);
            }
            for n in -5..=4 {
                let y = 10. + 31. * n as f32;
                let at = |f: f32| self.ground.place([104. * (2. * f - 1.), y, -DEEP]);
                space.curve((6, 1), at, 0.16, 0.8, Ink::Primary);
            }
        });
    }

    /// The well the table stands in: its far wall, its lip and the dial on it.
    fn well(&self, space: &mut Space) {
        let at = |n: usize, r: f32, z: f32| self.ground.place(round(r, slice(n), z));
        for n in 0..SIDES {
            let inward = self
                .ground
                .aim(round(-1., (slice(n) + slice(n + 1)) / 2., 0.));
            let wall = [
                at(n, WELL, -DEEP),
                at(n + 1, WELL, -DEEP),
                at(n + 1, WELL, 0.),
                at(n, WELL, 0.),
            ];
            space.face(&wall, inward, 0.3, Ink::Primary);
            if space.sees(wall[0], inward) {
                space.line(&[wall[0], wall[3]], 0.2, 0.8, Ink::Primary);
            }
            let lip = [
                at(n, WELL, 0.),
                at(n + 1, WELL, 0.),
                at(n + 1, WELL + 5., 0.),
                at(n, WELL + 5., 0.),
            ];
            space.sheet(&lip, 0.26, Ink::Primary);
            space.line(&lip[..2], 0.5, 1.2, Ink::Primary);
        }
        let foot = 0.24 + 0.3 * lift(self.t);
        space.arc(
            &self.ground,
            (WELL, -DEEP),
            (0., TAU),
            foot,
            1.,
            Ink::Primary,
        );
        space.part(Part::Hud, |space| {
            const TICKS: usize = 48;
            for n in 0..TICKS {
                let p = TAU * n as f32 / TICKS as f32;
                let long = n % 6 == 0;
                let ends = [WELL + 7., WELL + if long { 14. } else { 10. }]
                    .map(|r| self.ground.place(round(r, p, 0.)));
                // The dial lights where the table's two marks go by.
                let near = pulse(6. * (p - turn(self.t)).sin());
                let ink = if long { Ink::Muted } else { Ink::Primary };
                space.line(&ends, 0.26 + 0.34 * near, 1.1, ink);
            }
        });
    }

    /// The tracks from each bank to the well: a raised bed on piers, two rails
    /// and the sleepers under them.
    fn tracks(&self, space: &mut Space) {
        const CUTS: usize = 8;
        for (bank, &(reach, _)) in BANKS.iter().enumerate() {
            for lane in lanes() {
                let y = |f: f32| {
                    // It starts at the well's lip, which is a circle.
                    let foot = (WELL * WELL - (GAUGE * lane as f32).powi(2)).sqrt() + 4.;
                    foot + (reach.abs() - foot) * f
                };
                let at = |f: f32, off: f32, z: f32| {
                    let (x, y) = track(bank, lane, y(f));
                    self.ground.place([x + off, y, z])
                };
                for n in 0..CUTS {
                    let (a, b) = (n as f32 / CUTS as f32, (n + 1) as f32 / CUTS as f32);
                    let top = [
                        at(a, -5.6, 0.),
                        at(a, 5.6, 0.),
                        at(b, 5.6, 0.),
                        at(b, -5.6, 0.),
                    ];
                    space.face(&top, self.ground.facing(), 0.2, Ink::Primary);
                    for off in [-5.6, 5.6] {
                        let wall = [
                            at(a, off, 0.),
                            at(b, off, 0.),
                            at(b, off, -6.),
                            at(a, off, -6.),
                        ];
                        let out = self.ground.aim([off.signum(), 0., 0.]);
                        space.face(&wall, out, 0.2, Ink::Primary);
                    }
                    for off in [-3.4, 3.4] {
                        space.line(&[at(a, off, 0.6), at(b, off, 0.6)], 0.46, 1.1, Ink::Primary);
                    }
                    space.line(
                        &[at(a, -4.6, 0.3), at(a, 4.6, 0.3)],
                        0.26,
                        0.9,
                        Ink::Primary,
                    );
                    if n % 3 == 1 {
                        space.line(&[at(a, 0., -6.), at(a, 0., -DEEP)], 0.2, 1.6, Ink::Primary);
                    }
                }
            }
        }
    }

    /// The turntable: a thick disc with a skirt, five tracks across it, and a
    /// signal lamp on the hub they all stop at.
    fn table(&self, space: &mut Space) {
        let up = self.table.facing();
        let at = |n: usize, r: f32, z: f32| self.table.place(round(r, slice(n), z));
        let going = lift(self.t);
        for n in 0..SIDES {
            let marked = n % (SIDES / 2) == 0;
            let ink = if marked { Ink::Muted } else { Ink::Primary };
            for (inner, outer) in [(9., 34.), (34., TABLE)] {
                let top = [
                    at(n, inner, 0.),
                    at(n, outer, 0.),
                    at(n + 1, outer, 0.),
                    at(n + 1, inner, 0.),
                ];
                space.face(&top, up, 0.22, ink);
            }
            let skirt = [
                at(n, TABLE, -9.),
                at(n + 1, TABLE, -9.),
                at(n + 1, TABLE, 0.),
                at(n, TABLE, 0.),
            ];
            let out = self
                .table
                .aim(round(1., (slice(n) + slice(n + 1)) / 2., 0.));
            space.face(&skirt, out, 0.34, ink);
            if space.sees(skirt[0], out) {
                space.line(&skirt[..2], 0.4, 1., ink);
                space.line(&[skirt[0], skirt[3]], 0.3, 0.9, ink);
            }
            space.line(&skirt[2..], 0.56, 1.5, ink);
        }
        for lane in lanes() {
            let x = GAUGE * lane as f32;
            let half = (TABLE * TABLE - x * x).sqrt() - 2.;
            let stop = if lane == 0 { 10. } else { 0. };
            for end in [-1., 1.] {
                const CUTS: usize = 4;
                let y = |n: usize| end * (stop + (half - stop) * n as f32 / CUTS as f32);
                for n in 0..CUTS {
                    for off in [-3.4, 3.4] {
                        let rail = [[x + off, y(n), 0.6], [x + off, y(n + 1), 0.6]];
                        space.line(&rail.map(|p| self.table.place(p)), 0.4, 1., Ink::Primary);
                    }
                    let tie = [[x - 4.6, y(n), 0.3], [x + 4.6, y(n), 0.3]];
                    space.line(&tie.map(|p| self.table.place(p)), 0.24, 0.9, Ink::Primary);
                }
            }
        }
        let hub = [(8., 0.), (8., 9.), (4.5, 13.), (4.5, 20.), (0., 23.)];
        let finish = Finish {
            ink: Ink::Muted,
            face: 0.3,
            edge: 0.5,
            width: 1.,
        };
        space.lathe(&self.table, &hub, 8, finish);
        let lamp = self.table.place([0., 0., 25.]);
        space.lamp(lamp, 7. + 5. * going, 0.36 + 0.24 * going, Ink::Muted);
    }

    /// The ten packets. Those from the near bank carry the second ink.
    fn packets(&self, space: &mut Space) {
        for bank in 0..BANKS.len() {
            for lane in lanes() {
                let (leg, pose) = self.packet(bank, lane);
                let shown = self.shown(leg, lane);
                if shown <= 0. {
                    continue;
                }
                let ink = [Ink::Primary, Ink::Muted][bank];
                let finish = Finish {
                    ink,
                    face: 0.4 * shown,
                    edge: 0.58 * shown,
                    width: 1.2,
                };
                space.block(&pose, PACKET, finish);
                let cap = pose.moved([0., 0., PACKET[2] + 1.6]);
                space.block(&cap, [3., 6., 1.6], finish);
                self.wake(space, (bank, lane), (leg, &pose), shown);
            }
        }
    }

    /// The light a packet leaves on its track, and the lamps at its ends.
    fn wake(
        &self,
        space: &mut Space,
        (bank, lane): (usize, i32),
        (leg, pose): (Leg, &Pose),
        shown: f32,
    ) {
        let ink = [Ink::Primary, Ink::Muted][bank];
        for end in [-1., 1.] {
            let at = pose.place([0., end * (PACKET[1] + 0.5), 0.]);
            space.lamp(at, 4.5, 0.5 * shown, ink);
        }
        let (track, out, way) = match leg {
            Leg::Arriving => ((bank, lane), 1., 1.),
            Leg::Leaving => ((1 - bank, -lane), 0., -1.),
            Leg::Aboard => return,
        };
        let late = STAGGER * (lane + LANES / 2) as f32;
        let from = if leg == Leg::Arriving {
            SETS_OUT
        } else {
            LEAVES
        };
        let now = run((self.t - from - late) / RUN);
        // It is as long as the packet is fast, so it draws in as one stops.
        let then = run((self.t - 0.035 - from - late) / RUN);
        const CUTS: usize = 5;
        for n in 0..CUTS {
            let f = |n: usize| {
                let back = now + (then - now) * n as f32 / CUTS as f32;
                self.on_track(track.0, track.1, out - way * back)
                    .place([0., 0., -5.])
            };
            let a = 0.6 * shown * (1. - n as f32 / CUTS as f32);
            space.line(&[f(n), f(n + 1)], a, 2.6, ink);
        }
    }

    /// How much of a packet is out of its socket.
    fn shown(&self, leg: Leg, lane: i32) -> f32 {
        let late = STAGGER * (lane + LANES / 2) as f32;
        match leg {
            Leg::Arriving => ramp(0., 0.03, self.t - SETS_OUT - late + 0.01),
            Leg::Aboard => 1.,
            Leg::Leaving => 1. - ramp(-0.05, -0.02, self.t - LEAVES - late - RUN),
        }
    }

    /// How full the meter over a socket stands: it charges, empties as its
    /// packet leaves, and leaps as another comes home.
    fn charge(&self, bank: usize, lane: i32) -> f32 {
        let step = |lane: i32| STAGGER * (lane + LANES / 2) as f32;
        let left = self.t - SETS_OUT - step(lane);
        // The packet that comes here set out opposite, on the other hand.
        let home = self.t - LEAVES - step(-lane) - RUN;
        let full = 0.62;
        let held = full * (1. - ramp(-0.01, 0.07, left)) + full * ramp(-0.01, 0.02, home);
        let hum = 0.05 * (3. * TAU * self.t + 1.7 * lane as f32 + bank as f32).sin();
        // Under load every meter swings up to the top of its scale.
        let beat = (5. * TAU * self.t + 2.3 * lane as f32 + 1.4 * bank as f32).sin();
        held + 0.42 * leap(home) + hum + 0.06 + self.load * (0.4 + 0.3 * beat)
    }

    /// The two banks: a socket at the end of each track with its meter over it.
    fn banks(&self, space: &mut Space) {
        for (bank, &(reach, _)) in BANKS.iter().enumerate() {
            let side = side(bank);
            for lane in lanes() {
                let (x, y) = track(bank, lane, reach.abs());
                let here = self.ground.moved([x, y + 7. * side, 0.]);
                let ink = [Ink::Primary, Ink::Muted][bank];
                // The far bank is lifted out of the haze it stands in.
                let clear = [1.7, 1.][bank];
                let finish = Finish {
                    ink,
                    face: 0.3 * clear,
                    edge: 0.5 * clear,
                    width: 1.1,
                };
                space.block(&here.moved([0., 0., 5.]), [8., 6., 8.], finish);
                let charge = self.charge(bank, lane);
                let home = self.t - LEAVES - STAGGER * (LANES / 2 - lane) as f32 - RUN;
                let lit = leap(home);
                // A meter is a stack of cells, and the charge lights them.
                const CELLS: usize = 5;
                for cell in 0..CELLS {
                    let full = ramp(0., 1., charge * CELLS as f32 - cell as f32);
                    let at = here.moved([0., 2. * side, 16. + 6.4 * cell as f32]);
                    let finish = Finish {
                        ink: if lit > 0.4 { Ink::Muted } else { ink },
                        face: (0.06 + 0.36 * full) * clear,
                        edge: (0.14 + 0.44 * full) * clear,
                        width: 0.9,
                    };
                    space.block(&at, [6., 3., 2.3], finish);
                }
                if lit > 0.02 {
                    let at = here.place([0., -7. * side, 6.]);
                    space.lamp(at, 6. + 8. * lit, 0.6 * lit, Ink::Muted);
                }
            }
        }
    }

    /// The jolt as the table sets down: a ring thrown out over the yard, and the
    /// grit it knocks up.
    fn jolt(&self, space: &mut Space) {
        let gone = (self.t - LANDS.1 + 0.004) / 0.13;
        if !(0. ..1.).contains(&gone) {
            return;
        }
        let out = 1. - (1. - gone).powi(2);
        for (n, ink) in [Ink::Muted, Ink::Primary].into_iter().enumerate() {
            let r = WELL + (46. - 20. * n as f32) * out;
            let a = 0.6 * (1. - gone) * ramp(0., 0.05, gone);
            space.arc(&self.ground, (r, 2.), (0., TAU), a, 2. - gone, ink);
        }
        const GRIT: usize = 26;
        for n in 0..GRIT {
            let seed = |k: i32| hash(n as i32, 20 + k);
            let p = TAU * (n as f32 + seed(1)) / GRIT as f32;
            let r = WELL + (14. + 30. * seed(2)) * out;
            let z = (50. + 50. * seed(3)) * gone * (1. - gone);
            let at = self.ground.place(round(r, p, z));
            space.dot(at, 1.4 + 1.2 * seed(4), 0.6 * (1. - gone), Ink::Primary);
        }
    }

    /// Dust over the yard, which the turning table draws round with it.
    fn dust(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..DUST {
                let seed = |k: i32| hash(n as i32, k);
                let r = 24. + 90. * seed(1);
                let p = TAU * (seed(2) + self.t) + 0.4 * (TAU * self.t + 6. * seed(3)).sin();
                let z = 22. + 50. * seed(4) + 6. * (TAU * (self.t + seed(5))).sin();
                let a = 0.22 + 0.26 * seed(6);
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(self.ground.place(round(r, p, z)), 1.1 + seed(3), a, ink);
            }
        });
    }

    /// Driven hard, light pours down every track, grit flies out of the well, and
    /// the meters strike at the hub.
    fn strain(&self, space: &mut Space) {
        let count = 2 * LANES as usize;
        strain::flung(space, self.t, self.load, 4 * count, |spark, gone| {
            let bank = spark.n % 2;
            let lane = (spark.n % count) as i32 / 2 - LANES / 2;
            let far = BANKS[bank].0.abs();
            // Half of it runs in to the table and half runs out.
            let gone = if spark.n < 2 * count { gone } else { 1. - gone };
            let (x, y) = track(bank, lane, far + (WELL - far) * gone);
            self.ground.place([x, y, 3.])
        });
        strain::flung(space, self.t, self.load, 24, |grit, gone| {
            let p = TAU * grit.seed(1);
            let up = (30. + 40. * grit.seed(2)) * 4. * gone * (1. - gone);
            self.ground.place(round(WELL + 26. * gone, p, up))
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let bank = strike.pick(1, BANKS.len());
            let lane = strike.pick(2, LANES as usize) as i32 - LANES / 2;
            let (x, y) = track(bank, lane, BANKS[bank].0.abs());
            (
                self.ground.place([x, y, 44.]),
                self.table.place([0., 0., 25.]),
            )
        });
    }
}

/// The tracks of one bank, from the left.
fn lanes() -> impl Iterator<Item = i32> {
    -(LANES / 2)..=LANES / 2
}

/// Which way along the yard `bank` stands from the table.
fn side(bank: usize) -> f32 {
    BANKS[bank].0.signum()
}

/// The angle of cut `n` round the table.
fn slice(n: usize) -> f32 {
    TAU * n as f32 / SIDES as f32
}

/// Track `lane` of `bank` at `y` out from the table's middle: straight across
/// the table, then out to its socket.
fn track(bank: usize, lane: i32, y: f32) -> (f32, f32) {
    let (reach, wide) = BANKS[bank];
    let bend = ramp(WELL - 6., reach.abs() - 8., y);
    let x = lane as f32 * (GAUGE + (wide - GAUGE) * bend);
    (x, y * reach.signum())
}

/// How far a run has got: away hard, and slow into its stop.
fn run(f: f32) -> f32 {
    let f = f.clamp(0., 1.);
    1. - (1. - f * f * (3. - 2. * f)).powf(1.6)
}

/// How far the table is off its bearings, 0 to 1.
fn lift(t: f32) -> f32 {
    ramp(LIFTS.0, LIFTS.1, t) * (1. - ramp(LANDS.0, LANDS.1, t))
}

/// How far the table has turned: a small pull back, half a turn, and a swing
/// past it that dies away.
fn turn(t: f32) -> f32 {
    let back = -0.1 * pulse((t - TURNS.0) / 0.022);
    let since = t - TURNS.1 + 0.02;
    let swing = if since > 0. {
        0.09 * (-60. * since).exp() * (110. * since).sin()
    } else {
        0.
    };
    PI * ramp(TURNS.0, TURNS.1, t) + back + swing
}

/// How brightly a socket answers, `since` its packet came home.
fn leap(since: f32) -> f32 {
    ramp(-0.012, 0.003, since) * (1. - ramp(0.003, 0.09, since))
}

#[cfg(test)]
mod tests;
