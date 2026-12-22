//! Roost: a flock on suspended wires, and the fleet as the flock.
//!
//! Every counted agent is a bird, its flight mark beneath its wings counting the
//! room: a working bird leaves the perch, banks and spreads out, a done one
//! drifts a little, an idle one stays put, and a blocked bird holds close to the
//! wire it sits on. The wires themselves are added with the population and the
//! gap's height, and the wing tips keep more air between them on a wide panel.

use crate::ambient::bench::{
    Bench, SIGN, count, line, mark, path, plate, sample, seed, status_ink, turn,
};
use crate::ambient::draw::{G, Ink, Part};
use core::f64::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The steps each wire is sampled in.
const STEPS: usize = 24;
/// The bands the flock's air is drawn as.
const BANDS: usize = 4;
/// The hooks under each wire's ends.
const HOOKS: usize = 4;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down) = (bench.across(), bench.down());
    let marks = bench.mark_count();
    // A wire holds as many birds as its own length has room for, and the gap is
    // given as many wires as its population and height ask for.
    let room = (across / 8.).floor().max(9.);
    let wires = ((marks as f64 / room).ceil()).max(count(down / 78. + 0.55, 1, 12) as f64) as usize;
    for i in 0..wires {
        wire(g, bench, i, wires);
    }
    let q = turn(g);
    g.part(Part::Plate, |g| {
        for j in 0..BANDS {
            let height = -down * 0.57 + j as f64 * 9.;
            let band = sample(25, |t, _| {
                (
                    2. * t * across - across,
                    height
                        + 17. * (4. * t).sin()
                        + 6. * (13. * t + q).sin()
                        + j as f64 * (t * 8.).sin(),
                )
            });
            path(g, bench, &band, 0.29, 1.01, Ink::Muted);
        }
    });
    flock(g, bench, wires);
}

/// One wire of the roost, and the darker line that runs under it: the perch the
/// flock settles on, with a pair of hooks at each end.
fn wire(g: &mut G, bench: Bench, i: usize, wires: usize) {
    let (across, down) = (bench.across(), bench.down());
    let base = -down + 2. * down * (i as f64 + 0.82) / wires as f64;
    let strung = |t: f64| (across * (t * 2. - 1.), base + 8. * (PI * t).sin() - 12. * t);
    let span = sample(STEPS, |t, _| strung(t));
    path(g, bench, &span, 0.49, 1.2, Ink::Primary);
    let under = sample(STEPS, |t, _| (strung(t).0, strung(t).1 + 6.));
    path(g, bench, &under, 0.2, 1., Ink::Primary);
    g.part(Part::Plate, |g| {
        for j in 0..HOOKS {
            let x = across * (j as f64 / 2. - 0.76);
            line(
                g,
                bench,
                (x, base + 9.),
                (x + 6., base + 21.),
                0.26,
                0.99,
                Ink::Primary,
            );
        }
    });
}

/// The flock: one bird per counted agent, its wings spread by its state and its
/// flight mark laid beneath it.
fn flock(g: &mut G, bench: Bench, wires: usize) {
    let (across, down, q) = (bench.across(), bench.down(), turn(g));
    let marks = bench.mark_count();
    if marks == 0 {
        return;
    }
    let cols = (marks as f64 / wires as f64).ceil() as usize;
    for j in 0..marks {
        let Some(status) = bench.slot(j) else {
            continue;
        };
        let i = j % wires;
        let t = ((j / wires) as f64 + 0.5) / cols as f64;
        let beat_at = j as f64 * 2.4;
        // A working bird is out over the field, a done one a little way off its
        // perch, and a blocked one stays on the wire.
        let flight = match status {
            AgentStatus::Working => 1.,
            AgentStatus::Done => 0.59,
            AgentStatus::Idle => 0.13,
            _ => 0.,
        };
        let base = -down + 2. * down * (i as f64 + 0.82) / wires as f64;
        let x = across * (1.84 * t - 0.92)
            + flight * 22f64.min(0.65 * across / cols as f64) * (q + beat_at).sin();
        let y = base + 8. * (PI * t).sin()
            - 12. * t
            - 7.
            - flight
                * (down / wires as f64)
                * (0.57 + 0.46 * (5. * t + q + i as f64).sin() + 0.31 * (beat_at + q).cos());
        let size = 18f64.min(1.08 * across / cols as f64 + 3.) * (0.72 + 0.26 * seed(j as i32, 3));
        let beat = bench.sway(q, beat_at, 4) * flight;
        for s in SIGN {
            let wing = [
                (x, y),
                (x + s * 0.4 * size, y - size * (0.26 + beat * 0.39)),
                (
                    x + s * size * (0.47 + 0.6 * flight),
                    y - size * (0.46 + beat * 0.69),
                ),
                (x + s * 0.47 * size, y + size * (0.06 - beat * 0.31)),
            ];
            plate(g, bench, &wing, 0.185, 0.55, status_ink(status), 1.18);
        }
        mark(g, bench, (x, y + 2.), 2.25, status, 1.);
    }
}

#[cfg(test)]
mod tests;
