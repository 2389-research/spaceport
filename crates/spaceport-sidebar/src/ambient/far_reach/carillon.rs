//! Carillon: suspended watch bells rocking on a shared frame, a working shift
//! driving their clappers out of phase and the bright arcs of a strike showing
//! without a sound.
//!
//! The gap's long axis fills with a hanging rank of bells, each drawn in a bay
//! of its own and each with its own phase, so a single bell becomes a rank as
//! the panel grows rather than the same bell drawn larger. Every counted agent
//! is a mark along the row under the rank, spread evenly and never naming a
//! pane, and a blocked agent's mark carries the keyline every Far Reach mark
//! does.

use super::support::{Bay, bays};
use crate::ambient::bench::{
    Arc, Bench, SIGN, arc, dot, light, line, path, peak, plate, rect, sample, ticks, turn,
};
use crate::ambient::draw::{G, Ink, Part};
use core::f64::consts::PI;

/// How far a bell's frame leans either side of upright, as a share of the sway.
const LEAN: f64 = 0.28;
/// The pivot the bell swings about, in local units above its crown.
const PIVOT: f64 = -66.;
/// The bright arcs one strike is drawn as.
const STRIKES: usize = 4;
/// The steps a strike's arc is cut into: a rim seen across the rank is cut
/// coarser than a lit body.
const STRIKE_STEPS: usize = 13;
/// The ticks cut down each strap.
const STRAP_TICKS: usize = 10;
/// The ribs drawn inside the bell's body, either side of its axis.
const RIBS: i32 = 4;
/// The stations along the bell's body its waist bands are cut at.
const BANDS: [i32; 6] = [28, 34, 91, 97, 105, 111];

pub(super) fn plot(g: &mut G, bench: Bench) {
    for bay in bays(bench, 220., 8) {
        bell(g, bench, bay);
    }
}

/// One bell of the rank: its frame, the straps it hangs from, the body, the
/// clapper that swings out of it and the marks along the row beneath.
fn bell(g: &mut G, bench: Bench, bay: Bay) {
    let (q, load) = (turn(g), bench.load());
    // The bell is drawn in its own bay's frame, so the same numbers read the
    // same way whichever way the rank is laid out.
    let body = bench.inset((bay.x, bay.y), ((bay.step - 2.) / 207.).min(1.));
    let lean = LEAN * body.sway(q, bay.i as f64, 2);
    let (sin, cos) = lean.sin_cos();
    // A point of the bell, swung about the frame it hangs from: the rank rocks
    // together, and each bell's own phase pulls its clapper out of step.
    let hung = move |x: f64, y: f64| (x * cos - y * sin, PIVOT + x * sin + y * cos);
    line(g, body, (-96., -87.), (96., -87.), 0.54, 2.32, Ink::Primary);
    for s in SIGN {
        let strap = [
            (s * 89., 91.),
            (s * 89., -74.),
            (s * 72., -87.),
            (s * 47., -87.),
            (s * 12., -67.),
        ];
        path(g, body, &strap, 0.46, 1.38, Ink::Primary);
        g.part(Part::Hud, |g| {
            for j in 0..STRAP_TICKS {
                rect(
                    g,
                    body,
                    (s * 92., j as f64 * 16. - 69.),
                    (2., 7.),
                    0.37,
                    Ink::Muted,
                );
            }
        });
        // The strike: four arcs out from the bell's shoulder, their brightness
        // the fleet's, each cut on its own share of the loop.
        for k in 0..STRIKES {
            let a = load * (0.11 + 0.43 * peak(4. * q + k as f64 * 0.42 + bay.i as f64));
            let start = if s > 0. { -0.8 } else { PI - 0.8 };
            arc(
                g,
                body,
                Arc::of((s * 53., 47.), 20. + k as f64 * 8., start, 1.6).steps(STRIKE_STEPS),
                a,
                1.21,
                Ink::Muted,
            );
        }
    }
    // The bell's own profile: the lip widens away from the crown, so the body
    // reads as one cast shape rather than a barrel.
    let side = |s: f64, t: f64| hung(s * (10. + 25. * t.sqrt() + 26. * t.powi(6)), 19. + t * 96.);
    let mut outline = sample(20, |t, _| side(1., t));
    outline.extend(sample(20, |t, _| side(-1., 1. - t)));
    plate(g, body, &outline, 0.148, 0.6, Ink::Muted, 1.72);
    for j in 0..=2 * RIBS {
        let e = (j - RIBS) as f64 / RIBS as f64;
        let rib = sample(14, |t, _| side(e, t));
        path(g, body, &rib, 0.29, 0.93, Ink::Muted);
    }
    // The bands round the waist: six courses across the bell, each following the
    // body's own lean.
    for j in BANDS {
        let t = (j as f64 - 19.) / 96.;
        let band = sample(14, |z, _| {
            let p = side(2. * z - 1., t);
            (p.0, p.1 + 4. * (z * PI).sin())
        });
        path(g, body, &band, 0.52, 1.42, Ink::Primary);
    }
    let frame = [hung(-9., 19.), hung(-9., 0.), hung(9., 0.), hung(9., 19.)];
    path(g, body, &frame, 0.57, 2., Ink::Primary);
    stud(g, body, hung(0., 0.), 7.);
    let clapper = hung(24. * body.sway(q, bay.i as f64 + 0.82, 3), 126.);
    line(g, body, hung(0., 111.), clapper, 0.6, 2., Ink::Muted);
    stud(g, body, clapper, 8.);
    light(g, body, clapper, 6., 0.6, Ink::Muted);
    // The row: one mark per counted agent, alternating heights so a full rank
    // still reads as a row of marks rather than a bar.
    ticks(g, body, bay.marks, 2.53, |_, _, t, j| {
        (164. * t - 82., 82. + 10. * (j % 2) as f64)
    });
}

/// A ring in the muted ink with a stud at its eye: the pin a bell's frame and
/// its clapper swing from.
fn stud(g: &mut G, bench: Bench, at: (f64, f64), r: f64) {
    arc(g, bench, Arc::ring(at, r).steps(10), 0.54, 1., Ink::Muted);
    dot(g, bench, at, 1.55, 0.6, Ink::Muted);
}

#[cfg(test)]
mod tests;
