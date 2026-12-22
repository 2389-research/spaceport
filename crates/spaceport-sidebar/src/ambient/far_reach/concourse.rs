//! Concourse: passenger marks climbing alternating banks of moving stairs, the
//! step lights chasing faster at rush hour and blocked passengers holding still
//! and lighting the gates.
//!
//! Height buys landings and width parallel banks with opposing runs, so the same
//! stairs read as one flight in a slim gap and as a hall of them across a wide
//! panel. Every counted agent is a mark under one bank, and the gates at the head
//! and foot of a bank light while any agent of that bank is blocked.

use crate::ambient::bench::{
    Bench, count, dot, line, path, peak, plate, rect, sample, ticks, turn,
};
use crate::ambient::draw::{G, Ink};
use spaceport_client::protocol::AgentStatus;

/// The treads one bank's run is cut into.
const TREADS: usize = 16;
/// The steps the stair's sawtooth edge is sampled in: two either side of each
/// tread, so every tread is drawn up and back.
const EDGE_STEPS: usize = 30;
/// The lift of a bank's handrail above its run, in local units.
const RAIL: f64 = 11.;
/// The most a step light is drawn across.
const LIGHT: f64 = 2.7;
/// The head and foot of a bank the gates sit at.
const GATES: [f64; 2] = [0., 1.];

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down, q) = (bench.across(), bench.down(), turn(g));
    let load = bench.load();
    let decks = count(down / 60. + 0.64, 2, 14);
    let cols = count(across / 180. + 0.58, 1, 6);
    let pitch = (down * 2. - 25.) / decks as f64;
    let w = across * 2. / cols as f64;
    for deck in 0..decks {
        for col in 0..cols {
            let bank = Bank {
                // Alternating banks run opposite ways, so a hall of stairs never
                // reads as one comb.
                climb: if (deck + col) % 2 == 0 { 1. } else { -1. },
                x: -across + w * (col as f64 + 0.5),
                base: -down + deck as f64 * pitch + 13.,
                w,
                pitch,
            };
            let marks = bench.partition(deck * cols + col, decks * cols);
            stair(g, bench, bank);
            line(
                g,
                bench,
                bank.at(0., -RAIL),
                bank.at(1., -RAIL),
                0.55,
                1.21,
                Ink::Muted,
            );
            treads(g, bench, bank, load, q);
            gates(g, bench, bank, marks.count(AgentStatus::Blocked) > 0);
            // The passengers: one mark under each bank, walking its own share of
            // the run and holding still where the bank is blocked.
            ticks(g, bench, marks, LIGHT, |_, _, t, i| {
                let walk = 0.04
                    + 0.92 * t
                    + if marks.get(i) == AgentStatus::Blocked {
                        0.
                    } else {
                        0.03 * bench.sway(q, i as f64, 2)
                    };
                bank.at(walk, -17. - (i % 2) as f64 * 7.)
            });
        }
    }
}

/// One bank of moving stairs: where its foot stands, how wide its run is, and
/// which way it climbs.
#[derive(Clone, Copy)]
struct Bank {
    /// Which way the run climbs across the gap: one bank up, the next down.
    climb: f64,
    /// The foot of the bank's own column across the gap.
    x: f64,
    /// The height the bank's run stands on.
    base: f64,
    /// The bank's own width across.
    w: f64,
    /// The pitch between one landing and the next.
    pitch: f64,
}

impl Bank {
    /// The point `t` along the run, from the foot at 0 to the head at 1, `k` up
    /// off the run.
    fn at(self, t: f64, k: f64) -> (f64, f64) {
        (
            self.x + self.climb * self.w * 0.37 * (2. * t - 1.),
            self.base + self.pitch * (0.1 + 0.8 * t) + k,
        )
    }
}

/// The stair's own edge: a sawtooth cut from the run, so the flight reads as
/// treads rather than a ramp, over the plate the run is set in.
fn stair(g: &mut G, bench: Bench, bank: Bank) {
    let edge = sample(EDGE_STEPS, |_, i| {
        bank.at(
            (i as f64 / 2.).ceil() / (EDGE_STEPS / 2) as f64,
            -((i % 2) as f64) * bank.pitch * 0.8 / (EDGE_STEPS / 2) as f64,
        )
    });
    path(g, bench, &edge, 0.55, 1.55, Ink::Primary);
    let run = [
        bank.at(0., 0.),
        bank.at(1., 0.),
        bank.at(1., 10.),
        bank.at(0., 10.),
    ];
    plate(g, bench, &run, 0.09, 0.34, Ink::Primary, 1.22);
}

/// The treads of one bank and the step lights chasing them, brighter the harder
/// the fleet is working.
fn treads(g: &mut G, bench: Bench, bank: Bank, load: f64, q: f64) {
    for k in 0..TREADS {
        let t = k as f64 / (TREADS - 1) as f64;
        line(
            g,
            bench,
            bank.at(t, -10.),
            bank.at(t, 0.),
            0.26,
            0.89,
            Ink::Primary,
        );
        dot(
            g,
            bench,
            bank.at(t, 6.),
            LIGHT,
            0.13 + 0.47 * load * peak(k as f64 * 0.7 + q * 3.),
            Ink::Muted,
        );
    }
}

/// The gates at the head and foot of a bank: each lit while any passenger of the
/// bank is blocked, and muted while the flight runs free.
fn gates(g: &mut G, bench: Bench, bank: Bank, blocked: bool) {
    let ink = if blocked { Ink::Blocked } else { Ink::Muted };
    for gate in GATES {
        let (u, v) = bank.at(gate, 0.);
        line(
            g,
            bench,
            (u, v),
            (bank.x + bank.climb * (gate - 0.5) * bank.w * 0.98, v),
            0.55,
            1.64,
            Ink::Primary,
        );
        rect(g, bench, (u - 3., v - 16.), (6., 4.), 0.57, ink);
    }
}

#[cfg(test)]
mod tests;
