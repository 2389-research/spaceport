//! Hotwork: an articulated welding arm following a bead across a ribbed hull,
//! with the fleet heating the seam and throwing sparks.
//!
//! A station is a hull, its ribs, and an arm of two equal links whose elbow is
//! where the shoulder and the torch circles meet, so the torch stays normal to
//! the seam however the sway moves it. The gap is given as many stations as its
//! long axis holds, and each one takes every nth mark of the fleet: a blockage
//! engages the station's retaining clamps in the blocked ink, and the seam
//! throws more sparks the harder the fleet works.

use super::support::bays;
use crate::ambient::bench::{
    Arc, Bench, SIGN, Slice, arc, dot, light, line, path, plate, rect, sample, seed, ticks, turn,
};
use crate::ambient::draw::{G, Ink, Part};
use core::f64::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The length of each link of the arm, in local units: equal links are what let
/// the elbow be found by the two circles they share.
const LINK: f64 = 92.;
/// The ribs of the hull either side of the seam: `j = -4 ..= 4`.
const RIBS: i32 = 4;
/// The hatching lines the arm's links are drawn with.
const HATCHES: i32 = 7;
/// The marks along the floor of the station: blank capacity, never an agent.
const BLOCKS: i32 = 11;
/// The passes the seam is welded in, the lit bead on the outermost.
const PASSES: usize = 3;
/// The sparks the seam throws at its busiest.
const SPARKS: i32 = 36;
/// The local units a station is composed in: a bay narrower than this draws the
/// whole station smaller rather than cropping it.
const STATION: f64 = 207.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let q = turn(g);
    for bay in bays(bench, 228., 8) {
        // One station per bay: the arm's links keep the length they were drawn
        // at, so the torch stays on the seam wherever the bay lands.
        let scale = 1f64.min((bay.step - 2.) / STATION);
        station(g, bench.inset((bay.x, bay.y), scale), q, bay.i, bay.marks);
    }
}

/// One work station: the hull the arm works on, the two links and their joints,
/// the seam, and the bay's own agents standing along the floor.
fn station(g: &mut G, bench: Bench, q: f64, i: usize, marks: Slice<'_>) {
    let load = bench.load();
    // The torch's own place: the arm sways about the station's middle and the
    // seam is drawn where the torch has reached.
    let x = 53. * bench.sway(q, i as f64, 2);
    let y = 45. + 6. * (x * 0.048).sin();
    let (dx, dy) = (x + 51., y + 70.);
    let reach = (dx * dx + dy * dy).sqrt();
    // The elbow: both links are `LINK` long, so the joint is where the shoulder
    // circle and the torch circle cross.
    let shoulder = dy.atan2(dx) - (reach / (2. * LINK)).min(1.).acos();
    let elbow = (-51. + LINK * shoulder.cos(), -70. + LINK * shoulder.sin());
    let tip = (x, y - 10.);
    g.part(Part::Plate, |g| {
        for j in -RIBS..=RIBS {
            let rib = j as f64 * 23.;
            let hull = [(rib, -95.), (rib, -78.), (rib + 7., -71.), (rib + 7., 92.)];
            path(g, bench, &hull, 0.13, 0.75, Ink::Primary);
        }
    });
    g.part(Part::Plate, |g| {
        plate(
            g,
            bench,
            &[(-94., -91.), (4., -91.), (-9., -75.), (-85., -75.)],
            0.17,
            0.54,
            Ink::Primary,
            1.22,
        );
    });
    link(g, bench, (-51., -70.), elbow, 14.);
    link(g, bench, elbow, tip, 10.);
    for (u, v) in [(-51., -70.), elbow, tip] {
        arc(g, bench, Arc::ring((u, v), 12.), 0.56, 1.6, Ink::Muted);
        arc(g, bench, Arc::ring((u, v), 8.), 0.51, 1.15, Ink::Primary);
        stud(g, bench, (u, v), 4.);
    }
    // The seam the torch follows: three passes down it, the lit bead on the
    // outer one.
    let seam = |t: f64| {
        let across = 174. * t - 87.;
        (across, 45. + 6. * (across * 0.048).sin())
    };
    for j in 0..PASSES {
        let pass = sample(30, |t, _| {
            let (across, down) = seam(t);
            (across, down + j as f64 * 5.)
        });
        path(
            g,
            bench,
            &pass,
            if j != 0 { 0.26 } else { 0.6 },
            if j != 0 { 1. } else { 1.65 },
            Ink::Muted,
        );
    }
    g.part(Part::Hud, |g| {
        for j in 0..BLOCKS {
            rect(
                g,
                bench,
                (j as f64 * 16. - 84., 69.),
                (9., 20.),
                0.11,
                Ink::Primary,
            );
        }
    });
    ticks(g, bench, marks, 2.6, |_, _, t, j| {
        (t * 171. - 85., 72. + 11. * (j % 2) as f64)
    });
    light(g, bench, (x, y), 10. + 5. * load, 0.6, Ink::Muted);
    // A blockage engages the station's retaining clamps, either side of the arm.
    if marks.count(AgentStatus::Blocked) > 0 {
        for s in SIGN {
            rect(g, bench, (79. * s - 3., 30.), (6., 31.), 0.56, Ink::Blocked);
        }
    }
    sparks(g, bench, (x, y), q, load);
}

/// One link of the arm, drawn `r` wide about its own axis: a plate with its
/// hatching, the stroke down its middle and the ridge along its outer edge.
fn link(g: &mut G, bench: Bench, from: (f64, f64), to: (f64, f64), r: f64) {
    let (u, v) = from;
    let (w, z) = to;
    let lean = (z - v).atan2(w - u);
    let at = |t: f64, s: f64| {
        (
            u + (w - u) * t - s * r * lean.sin(),
            v + (z - v) * t + s * r * lean.cos(),
        )
    };
    plate(
        g,
        bench,
        &[
            at(0., -1.),
            at(0.8, -0.8),
            at(1., -0.55),
            at(1., 0.55),
            at(0.7, 0.89),
            at(0., 1.),
        ],
        0.18,
        0.6,
        Ink::Primary,
        1.5,
    );
    line(
        g,
        bench,
        at(0.2, 0.33),
        at(0.84, 0.25),
        0.53,
        2.6,
        Ink::Muted,
    );
    g.part(Part::Hud, |g| {
        for j in 0..HATCHES {
            let t = j as f64 * 0.06;
            line(
                g,
                bench,
                at(0.26 + t, -0.62),
                at(0.22 + t, -0.12),
                0.41,
                0.92,
                Ink::Primary,
            );
        }
    });
    path(
        g,
        bench,
        &[at(0., 1.3), at(0.55, 1.58), at(0.88, 1.25), at(1., 1.)],
        0.52,
        1.03,
        Ink::Primary,
    );
}

/// A joint of the arm: a ring in the muted ink about a smaller one in the
/// primary, with a stud at its eye.
fn stud(g: &mut G, bench: Bench, at: (f64, f64), r: f64) {
    arc(g, bench, Arc::ring(at, r).steps(10), 0.54, 1., Ink::Muted);
    dot(g, bench, at, 1.55, 0.6, Ink::Muted);
}

/// The sparks the seam throws: one streak for each phase of the loop, thrown
/// further and brighter the harder the fleet works, and only where its own
/// angle has swung them out of the seam.
fn sparks(g: &mut G, bench: Bench, torch: (f64, f64), q: f64, load: f64) {
    for j in 0..SPARKS {
        let f = q * (3. + (j % 3) as f64) + j as f64 * 2.41;
        let r = 0.5 + 0.48 * f.sin();
        let tilt = seed(j, 3) * PI;
        let at = |v: f64| {
            (
                torch.0 + v * 43. * tilt.cos(),
                torch.1 - v * 51. * tilt.sin() + 22. * v * v,
            )
        };
        let a = 0.57 * load * (2. * f.cos()).clamp(0., 1.);
        let ink = if j % 3 != 0 { Ink::Muted } else { Ink::Primary };
        line(g, bench, at(r), at(r + 0.11), a, 1.23, ink);
    }
}

#[cfg(test)]
mod tests;
