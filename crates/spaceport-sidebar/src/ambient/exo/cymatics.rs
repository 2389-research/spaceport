//! Cymatics: a rosette of standing waves splits into lobes and recombines,
//! while a second trace shows the counter-rotating harmonic.
//!
//! Each envelope samples the same two coupled waves at its own overtone, so the
//! rosette's petals stand still while the envelopes breathe through them. The
//! control raises the second wave's share, which pulls new petals out of the
//! envelope.

use super::super::{
    draw::{G, Ink, Part, Sweep, polar},
    stage::{TAU, sample},
};

/// The radial envelopes laid over the rosette.
const ENVELOPES: usize = 30;
/// The stations sampled along one envelope.
const STATIONS: usize = 168;
/// The ticks of the scale the rosette sits in.
const TICKS: usize = 110;
/// The lamps on the envelope the control opens.
const LAMPS: usize = 5;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    for j in 0..ENVELOPES {
        let overtone = j as f32 / (ENVELOPES - 1) as f32;
        let envelope = sample(STATIONS, |f, _| wave(TAU * f, overtone, q, m));
        let bright = j % 7 == 0;
        g.path(
            &envelope,
            if bright { 0.55 } else { 0.19 },
            if bright { 1.17 } else { 0.75 },
            if j < 11 { Ink::Muted } else { Ink::Primary },
        );
    }
    // The scale: one tick per station round the rosette, its length following
    // the same wave the envelopes sample.
    g.part(Part::Plate, |g| {
        for i in 0..TICKS {
            let p = i as f32 * TAU / TICKS as f32;
            g.line(
                polar(0., 0., 100., p),
                polar(0., 0., 102. + 6. * (5. * p + q).sin().powi(2), p),
                0.43,
                0.87,
                if i % 5 == 0 { Ink::Muted } else { Ink::Primary },
            );
        }
    });
    for i in 0..LAMPS {
        g.light(
            wave(q + i as f32 * TAU / LAMPS as f32, 0.54, q, m),
            5.,
            0.58,
            Ink::Muted,
        );
    }
    g.arc((0., 0.), 13., Sweep::ring(), 0.51, 1.3, Ink::Primary);
    g.arc((0., 0.), 9., Sweep::ring(), 0.3, 1., Ink::Primary);
}

/// The point on the envelope `overtone` of the way through the rosette at
/// `angle`, at `phase` into the loop and `control` open: the two coupled waves
/// the study's original names.
fn wave(angle: f32, overtone: f32, phase: f32, control: f32) -> (f32, f32) {
    let first = (5. * angle + phase + overtone * 3.).sin();
    let second = (9. * angle - phase * 2. - overtone * 4.).cos();
    let r = 54. + 25. * first + (0.56 + 0.42 * control) * 21. * second + overtone * 5.;
    polar(0., 0., r, angle)
}

#[cfg(test)]
mod tests;
