//! Occultation: a dark transit cuts a sharp crescent out of the illuminated
//! disc, and a comb below records how much light remains.
//!
//! The disc is built from its own scan lines rather than a filled circle, so
//! the occluder can take its bite out of each one: the scan lines inside the
//! transit are cut where its edge crosses them, and the ones it covers whole
//! disappear. The control moves the transit from a central eclipse to a grazing
//! one, and the comb below measures what each line leaves.

use super::super::{
    draw::{G, Ink, Part, Sweep, polar},
    stage::{TAU, hash, ramp, sample},
};

/// The disc's radius, and the transit's: the crescent is what the smaller one
/// takes out of the larger.
const DISC: f32 = 72.;
const TRANSIT: f32 = 59.;
/// The scan lines the disc is built from, and the marks round its rim.
const SCANS: i32 = 115;
const RIM: i32 = 96;
/// The comb's bars, either side of its middle.
const COMB: i32 = 22;

pub(super) fn plot(g: &mut G) {
    let q = g.q;
    let swing = q - 0.47;
    let x = 77. * swing.sin();
    let y = 24. * g.m + 17. * swing.cos() - 11.;
    scans(g, x, y);
    ticks(g, x, y, q);
    rims(g, x, y, q);
    comb(g, swing, g.m);
    trace(g, q, g.m);
}

/// The disc's scan lines, each shortened where the occluder crosses it: a line
/// the transit covers whole is dropped rather than drawn as nothing, and one it
/// cuts is drawn either side of the bite.
fn scans(g: &mut G, x: f32, y: f32) {
    for i in 0..SCANS {
        // The lines run from the disc's foot to its crown, so the first and
        // last of them sit on its own edge.
        let v = i as f32 * 144. / 114. - 72.;
        let half = (DISC * DISC - v * v).max(0.).sqrt();
        let bite = (TRANSIT * TRANSIT - (v - y) * (v - y)).max(0.).sqrt();
        let c = if i % 11 == 0 {
            Ink::Muted
        } else {
            Ink::Primary
        };
        if bite <= 0. {
            g.line((-half, v), (half, v), 0.48, 0.96, c);
            continue;
        }
        if x - bite > -half {
            g.line((-half, v), (half.min(x - bite), v), 0.51, 0.98, c);
        }
        if x + bite < half {
            g.line(((-half).max(x + bite), v), (half, v), 0.51, 0.98, c);
        }
    }
}

/// The marks round the rim, each a tick whose reach follows the loop, except
/// those the transit is covering.
fn ticks(g: &mut G, x: f32, y: f32, q: f32) {
    g.part(Part::Plate, |g| {
        for j in 0..RIM {
            let angle = TAU * j as f32 / RIM as f32;
            let (u, v) = polar(0., 0., DISC + 2., angle);
            if (u - x).hypot(v - y) <= TRANSIT {
                continue;
            }
            let reach = 78. + 9. * hash(j, 43) + 3. * (q * 2. + angle * 4.).sin();
            g.path(
                &[(u, v), polar(0., 0., reach, angle)],
                0.28,
                0.89,
                Ink::Primary,
            );
        }
    });
}

/// The disc and its occluder: the disc's own rim, the transit's, the transit's
/// edge turned by the loop, the lamp that reads where it crosses, and the cross
/// at its centre.
fn rims(g: &mut G, x: f32, y: f32, q: f32) {
    g.arc((0., 0.), DISC, Sweep::ring(), 0.4, 1.05, Ink::Primary);
    g.arc((x, y), TRANSIT, Sweep::ring(), 0.56, 1.29, Ink::Muted);
    g.arc(
        (x, y),
        TRANSIT + 4.,
        Sweep::of(-q, 0.71),
        0.56,
        2.,
        Ink::Muted,
    );
    let (rim_x, rim_y) = polar(x, y, TRANSIT, -q);
    g.light((rim_x, rim_y), 8., 0.55, Ink::Muted);
    g.cross((x, y), 4., 0.51, Ink::Muted);
}

/// The comb under the disc: one bar per column, its height measuring how far
/// the transit has moved from that column, so a grazing one lifts a single end.
fn comb(g: &mut G, along: f32, m: f32) {
    g.part(Part::Hud, |g| {
        for i in -COMB..=COMB {
            let at = along + i as f32 * 0.054;
            let reach = 77. * at.sin();
            let depth = 24. * m + 17. * at.cos() - 11.;
            let tall = 3. + 18. * ramp(0., 97., reach.hypot(depth));
            let c = if i == 0 { Ink::Muted } else { Ink::Primary };
            g.rect((4.1 * i as f32, 125. - tall), (2.9, tall), 0.42, c);
        }
    });
}

/// The trace below the comb: one wave whose phase follows the loop and whose
/// height the control lifts.
fn trace(g: &mut G, q: f32, m: f32) {
    let wave = sample(54, |f, _| {
        (186. * f - 93., -106. + 9. * (f * 5. + q).cos() + 12. * m)
    });
    g.path(&wave, 0.51, 1., Ink::Muted);
}

#[cfg(test)]
mod tests;
