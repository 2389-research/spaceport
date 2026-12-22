//! Resonance: a bed of magnetic fluid under a row of ferrite pole pieces, with
//! the fleet driving its surface into peaks beneath the loudest actuators.
//!
//! No microphone is read and nothing is measured: the surface is the census. A
//! quiet field flattens, its high-order cosine kernel sinking to the bed, and the
//! shallow-angle reflections under it survive even in a panel drawn in a single
//! ink. Height adds beds down the gap and width adds pole pieces, surface samples
//! and the marks standing under them.

use crate::ambient::bench::{
    Bench, TURN, count, dot, fill, line, path, peak, plate, sample, seed, ticks, turn,
};
use crate::ambient::draw::{G, Ink, Part};
use core::f64::consts::PI;

/// The pole pieces each bed is given, fewest and most, whatever its width.
const FINGERS: [usize; 2] = [5, 16];
/// The surface samples each bed's profile is taken at, fewest and most.
const SAMPLES: [usize; 2] = [88, 156];
/// The reflections the surface throws under itself.
const REFLECTIONS: usize = 9;
/// The motes lifted off the surface at most.
const MOTES: i32 = 28;
/// The hatching lines under each pole piece.
const HATCHES: i32 = 3;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down, q) = (bench.across(), bench.down(), turn(g));
    let load = bench.load();
    let beds = count(down / 103. + 0.44, 1, 9);
    let pitch = 2. * down / beds as f64;
    for j in 0..beds {
        let bed = Bed {
            across,
            y: -down + (j as f64 + 0.70) * pitch,
            pitch,
        };
        let y = bed.y;
        let rail = bed.rail();
        g.part(Part::Plate, |g| {
            line(
                g,
                bench,
                (-across * 0.94, rail),
                (across * 0.94, rail),
                0.48,
                1.45,
                Ink::Muted,
            );
        });
        fingers(g, bench, bed, j, q);
        let samples = count(across / 1.15, SAMPLES[0], SAMPLES[1]);
        let poles = count(across / 19., FINGERS[0], FINGERS[1]);
        // The surface: the high-order cosine kernel under each pole piece, its
        // peaks rising as the fleet's own load drives the fluid.
        let amp = 0.29 + 0.66 * load;
        let top = sample(samples, |t, _| {
            let u = t * TURN;
            let shape = (0.5
                + 0.5 * (poles as f64 * u + j as f64 + 0.49 * bench.sway(q, j as f64, 2)).cos())
            .powi(4);
            let peaks = 0.16
                + 0.72 * shape * (0.56 + 0.44 * peak(u * 2. + q * 2. + j as f64))
                + 0.1 * (u * 3. - q).sin() * load;
            (across * (t * 1.84 - 0.92), y - pitch * 0.68 * amp * peaks)
        });
        let mut surface = Vec::with_capacity(top.len() + 2);
        surface.extend_from_slice(&top);
        surface.push((across * 0.92, y));
        surface.push((-across * 0.92, y));
        fill(g, bench, &surface, 0.13, Ink::Primary);
        path(g, bench, &top, 0.6, 1.7, Ink::Muted);
        // The reflections: the surface again, each one squashed a little nearer
        // the bed, so the fluid reads as a body rather than as a line.
        for r in 0..REFLECTIONS {
            let fallen = top
                .iter()
                .map(|&(x, z)| (x, y + (z - y) * (0.86 - 0.087 * r as f64) + r as f64 * 0.96))
                .collect::<Vec<_>>();
            path(
                g,
                bench,
                &fallen,
                0.19 + 0.022 * r as f64,
                0.93,
                Ink::Primary,
            );
        }
        // The motes the field lifts: one for each phase, thrown off the surface
        // where its own kernel has peaked.
        for k in 0..MOTES {
            let on = (samples as f64 * seed(k, j as i32 + 17)).floor() as usize;
            let (x, z) = top[on];
            let a = 4. * q + k as f64 * 3.7;
            dot(
                g,
                bench,
                (x, z - 5. - 15. * a.sin().abs()),
                2.1,
                0.55 * load * peak(a),
                Ink::Muted,
            );
        }
        line(
            g,
            bench,
            (-across * 0.94, y + 13.),
            (across * 0.94, y + 13.),
            0.6,
            2.33,
            Ink::Primary,
        );
        ticks(g, bench, bench.partition(j, beds), 2.56, |_, _, t, i| {
            (across * (1.76 * t - 0.88), y + 24. + (i % 2) as f64 * 9.)
        });
    }
}

/// One bed of the fluid: how wide the gap is, where the bed's own surface lies,
/// and how far apart the beds are.
#[derive(Clone, Copy)]
struct Bed {
    across: f64,
    y: f64,
    pitch: f64,
}

impl Bed {
    /// The rail the bed's pole pieces stand on: the opposite magnetic pole,
    /// above the surface the fleet drives.
    fn rail(self) -> f64 {
        self.y - 0.634 * self.pitch
    }
}

/// The pole pieces of one bed: a tapered ferrite finger per width the panel
/// earned, each with its hatching, its lip and the field line it drives up into
/// the fluid.
fn fingers(g: &mut G, bench: Bench, bed: Bed, j: usize, q: f64) {
    let (across, y, pitch) = (bed.across, bed.y, bed.pitch);
    let rail = bed.rail();
    let teeth = count(across / 19., FINGERS[0], FINGERS[1]);
    for k in 0..teeth {
        let x = across * 1.84 * ((k as f64 + 0.5) / teeth as f64 - 0.5);
        let r = across * 0.51 / teeth as f64;
        // The opposite pole: the finger reaches into the fluid as its own share
        // of the sway opens the gap under it.
        let d = rail + pitch * (0.1 + 0.08 * bench.sway(q, (k + j) as f64, 2).abs());
        plate(
            g,
            bench,
            &[
                (x - r, rail),
                (x + r, rail),
                (x + 0.59 * r, d),
                (x - 0.59 * r, d),
            ],
            0.12,
            0.44,
            Ink::Muted,
            1.22,
        );
        g.part(Part::Hud, |g| {
            for l in 0..HATCHES {
                let at = rail + 5. + l as f64 * 3.;
                line(
                    g,
                    bench,
                    (x - 0.83 * r, at),
                    (x + 0.83 * r, at),
                    0.44,
                    0.88,
                    Ink::Primary,
                );
            }
        });
        line(
            g,
            bench,
            (x - r * 0.56, d),
            (x + r * 0.56, d),
            0.59,
            2.2,
            Ink::Primary,
        );
        let field = sample(10, |t, _| (x + 3. * (PI * t).sin(), d + (y - d) * t * 0.65));
        path(g, bench, &field, 0.18, 0.8, Ink::Muted);
    }
}

#[cfg(test)]
mod tests;
