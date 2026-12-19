//! Switchyard: packets cross a dense bundle of curved signal paths between two
//! banks of sockets, and the output meters answer each arrival.
//!
//! Both banks stay fixed while the control pulls the bundle's middle sideways,
//! so every path bends the same way and the socket rows still meet it. Each
//! packet rides its own path, its trail shortening as it reaches the far bank.

use super::super::{
    draw::{G, Ink, Part},
    stage::{fract, hash, pulse, sample},
};
use core::f32::consts::PI;

/// The signal paths in the bundle, one row per pair of sockets.
const PATHS: i32 = 27;
/// The stations sampled along a path.
const STATIONS: usize = 38;
/// The segments of a packet's own trail.
const TRAIL: usize = 6;
/// The bracket frames the bundle is read inside.
const FRAMES: i32 = 3;

pub(super) fn plot(g: &mut G) {
    let (q, m, t) = (g.q, g.m, g.t);
    for i in 0..PATHS {
        let y = i as f32 * 8. - 104.;
        let z = ((i * 7) % PATHS) as f32 * 8. - 104.;
        let hot = i % 4 == 0;
        let ink = if hot { Ink::Muted } else { Ink::Primary };
        let at = |f: f32| {
            let rest = 1. - f;
            let cube = rest * rest * rest;
            let near = rest * rest * f;
            let far = f * f * rest;
            (
                -80. * cube
                    + 3. * near * (35. + 35. * m)
                    + 3. * far * (-33. + 35. * m)
                    + 80. * f * f * f,
                y * (cube + 3. * near)
                    + z * (3. * far + f * f * f)
                    + 12. * (q + i as f32).sin() * (PI * f).sin(),
            )
        };
        g.path(
            &sample(STATIONS, |f, _| at(f)),
            if hot { 0.51 } else { 0.33 },
            if hot { 1.39 } else { 0.83 },
            ink,
        );
        let f = fract(t * (1 + i % 2) as f32 + hash(i, 1));
        g.ray(
            &sample(TRAIL, |k, _| at(f * (1. - k * 0.113))),
            0.55 * (PI * f).sin(),
            1.29,
            ink,
        );
        g.dot(at(f), 2.7, 0.58, ink);
        // The meter at each bank: the near one fills with the packet's approach,
        // the far one with what its arrival has lit.
        g.part(Part::Hud, |g| {
            g.rect(
                (-95., y - 1.7),
                (11., 3.4),
                0.23 + 0.32 * pulse(f * 5.),
                ink,
            );
            g.rect(
                (84., z - 1.7),
                (4. + 10. * pulse(5. * (1. - f)), 3.4),
                0.32 + 0.26 * pulse(5. * (1. - f)),
                ink,
            );
        });
    }
    g.part(Part::Plate, |g| {
        for j in 0..FRAMES {
            g.corners(
                (0., 72. * j as f32 - 72.),
                (204., 69.),
                7.,
                0.51,
                if j % 2 == 0 { Ink::Primary } else { Ink::Muted },
            );
        }
    });
}

#[cfg(test)]
mod tests;
