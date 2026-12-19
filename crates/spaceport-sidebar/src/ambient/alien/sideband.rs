//! Sideband: two carrier waves beat against each other, and their interference
//! pattern appears in the spectrum beneath them.
//!
//! Both carriers and the spectrum read the one signal function, so detuning the
//! second oscillator moves the nodes in the water and the peaks under it
//! together.

use super::super::{
    draw::{G, Ink, Part, Sweep},
    stage::{TAU, pulse, ramp, sample},
};

/// The carrier traces across the panel, and the stations sampled along each.
const TRACES: usize = 37;
const STATIONS: usize = 88;
/// The trace the beam is laid over, and the traces drawn in the muted ink.
const BEAMED: usize = 18;
const MUTED_TRACES: usize = 16;
/// The spectrum's columns, and the cells stacked in each.
const COLUMNS: i32 = 65;
const CELLS: usize = 7;
/// The phase plots above the spectrum, and the stations along each wave.
const PLOTS: usize = 3;
const RING: usize = 64;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    carriers(g, q, m);
    spectrum(g, q, m);
    plots(g, q, m);
    g.part(Part::Plate, |g| {
        g.corners((0., -4.), (193., 124.), 8., 0.47, Ink::Primary);
    });
}

/// The beat of the two carriers at `x` along the panel, `lag` after the first
/// one: the product of the two oscillators, plus the sideband they run off.
fn signal(x: f32, lag: f32, q: f32, m: f32) -> f32 {
    (13. * x + 2. * q - lag).sin() * (4. * x - q + lag + m * 2.).cos()
        + 0.27 * (23. * x + q + m).sin()
}

/// The carriers: one trace per lag between them, swept across the panel under
/// an envelope that fades the pair out at its ends.
fn carriers(g: &mut G, q: f32, m: f32) {
    for n in 0..TRACES {
        let f = n as f32 / (TRACES - 1) as f32;
        let lag = f * 2.;
        let trace: Vec<(f32, f32)> = sample(STATIONS, |across, _| {
            let x = 2. * across - 1.;
            let envelope = (1. - x * x).max(0.).powf(2.);
            (
                x * 94.,
                -36. + f * 60. + 55. * signal(x, lag, q, m) * envelope,
            )
        });
        let (a, width) = if n % 6 == 0 {
            (0.51, 1.16)
        } else {
            (0.22, 0.81)
        };
        let ink = if n < MUTED_TRACES {
            Ink::Muted
        } else {
            Ink::Primary
        };
        g.path(&trace, a, width, ink);
        if n == BEAMED {
            g.ray(&trace, 0.59, 1.35, Ink::Muted);
        }
    }
}

/// The frozen-time spectrum under the carriers: a column per sample of the
/// signal, its energy read as a stack of cells.
fn spectrum(g: &mut G, q: f32, m: f32) {
    for j in 0..COLUMNS {
        let x = j as f32 / 32. - 1.;
        let energy = 25.
            * (0.06
                + 0.86 * pulse((x - 0.45 * (q + m).sin()) * 4.)
                + 0.27 * (q * 2. + x * 21.).sin().abs());
        for i in 0..CELLS {
            let a = ramp(0., 4., energy - 4. * i as f32);
            g.rect(
                (x * 91. - 1., 102. - i as f32 * 3.5),
                (1.97, 2.35),
                0.065 + 0.52 * a,
                if i > 4 { Ink::Muted } else { Ink::Primary },
            );
        }
    }
}

/// The phase plots over the spectrum, each ring broken open at its own angle
/// by the wave it carries.
fn plots(g: &mut G, q: f32, m: f32) {
    for j in 0..PLOTS {
        let step = j as f32;
        let x = (step - 1.) * 64.;
        g.arc((x, -89.), 17., Sweep::ring(), 0.24, 0.9, Ink::Primary);
        let wave: Vec<(f32, f32)> = sample(RING, |f, _| {
            (
                x + 14. * (f * TAU * (step + 2.) + q + m).sin(),
                -89. + 14. * (3. * f * TAU).sin(),
            )
        });
        g.path(
            &wave,
            0.55,
            1.,
            if j % 2 == 0 { Ink::Primary } else { Ink::Muted },
        );
    }
}

#[cfg(test)]
mod tests;
