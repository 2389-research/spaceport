//! Buoyancy: gas bags rising over the gondolas they tow, with the fleet's marks
//! riding a pair of external stays clear of the silk.
//!
//! A gap's long axis is given as many bags as it holds, and each takes every nth
//! mark: each bag's crew is its own share of the fleet. The bags rise, roll and
//! lean apart on their bay's own sway, work heats the burner under each bag, and
//! a blocked crew keeps its ballast suspended below the gondola.

use super::support::bays;
use crate::ambient::bench::{
    Arc, Bench, SIGN, Slice, arc, dot, light, line, path, plate, rect, sample, seed, ticks, turn,
    under,
};
use crate::ambient::draw::{G, Ink, Part};
use core::f64::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The debris a bag drifts through at most: the narrowest and the widest gap
/// both draw a handful of it rather than a field.
const DEBRIS: f64 = 36.;
/// The seams down the silk, either side of the bag's axis.
const SEAMS: i32 = 6;
/// The girth hoops about the bag.
const HOOPS: usize = 6;
/// The stays each side of the bag that carry the crew's marks, and the marks
/// each one holds.
const STAYS: i32 = 3;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down, q) = (bench.across(), bench.down(), turn(g));
    let load = bench.load();
    // The debris the bags are drawn through: the handoff's own haze, laid down
    // before the bags and dropped whole when the ornamentals are off.
    g.part(Part::Atmosphere, |g| {
        for j in 0..under((6. + down / 48. + across / 42.).min(DEBRIS)) {
            let x = (2. * seed(j as i32, 7) - 1.) * across + 18. * bench.sway(q, j as f64, 2);
            let y = down * (2. * seed(j as i32, 13) - 1.);
            let streak = sample(24, |t, _| {
                (
                    x + 113. * t - 56.,
                    y - 17. * (t * PI).sin() * (0.5 + 0.4 * (t * 13. + j as f64).cos()),
                )
            });
            path(g, bench, &streak, 0.25, 1.08, Ink::Primary);
            line(
                g,
                bench,
                (x - 43., y + 3.),
                (x + 39., y + 3.),
                0.31,
                0.92,
                Ink::Muted,
            );
        }
    });
    let vertical = down >= across;
    let racks = bays(bench, 237., 8);
    // Each bay's own share of the fleet is split again between its two stays:
    // core.js partitions a partition, so one stay of a bay holds every other
    // mark of that bay rather than every other mark of the gap.
    let bay_count = racks.len();
    for bay in racks {
        // A bag rolls across the gap as it rises, and leans out of its own bay
        // on the fleet's sway.
        let roll = if vertical {
            30. * (bay.i as f64 * 2. + q).sin() * 0.63
        } else {
            0.
        };
        let at = (bay.x + roll, bay.y + 12. * bench.sway(q, bay.i as f64, 2));
        let scale = (1. - 0.14 * seed(bay.i as i32, 3)) * 1f64.min(bay.step / 205.);
        let frame = bench.inset(at, scale);
        envelope(g, frame);
        gondola(g, frame, bay.i, q, load);
        crew(g, bench, frame, bay.i, bay_count, bay.marks, q);
    }
}

/// The bag's own silk: its shell, the seams down it and the girth hoops about
/// it, each riding the surface it is drawn on.
fn envelope(g: &mut G, bench: Bench) {
    let mut shell = sample(28, |t, _| bulb(t, 1.));
    shell.extend(sample(28, |t, _| bulb(1. - t, -1.)));
    plate(g, bench, &shell, 0.125, 0.59, Ink::Primary, 1.22);
    // The seams down the silk, one in every three in the muted ink.
    for j in -SEAMS..=SEAMS {
        let seam = sample(22, |t, _| bulb(t, j as f64 / 7.));
        path(
            g,
            bench,
            &seam,
            0.45,
            1.1,
            if j % 3 != 0 { Ink::Primary } else { Ink::Muted },
        );
    }
    for j in 0..HOOPS {
        let t = 0.49 + j as f64 * 0.044;
        let hoop = sample(27, |u, _| {
            let (x, y) = bulb(t, u * 2. - 1.);
            let ripple = if j % 2 != 0 {
                2. * (8. * PI * u).cos()
            } else {
                0.
            };
            (x, y + 6. * (u * PI).sin() + ripple)
        });
        path(
            g,
            bench,
            &hoop,
            0.49,
            if j == 0 { 2.1 } else { 0.98 },
            Ink::Muted,
        );
    }
}

/// The envelope's own profile: how far out from its axis the silk stands `t` up
/// the bag, `s` telling the near side from the far one.
fn bulb(t: f64, s: f64) -> (f64, f64) {
    (
        60. * s * (PI * t).sin().max(0.).powf(0.55) * (1.19 - 0.54 * t),
        117. * t - 89.,
    )
}

/// The gondola slung under the bag: its stays, the burner heating above it and
/// its own trim readout.
fn gondola(g: &mut G, bench: Bench, i: usize, q: f64, load: f64) {
    let sway = sway_of(bench, i, q);
    for s in SIGN {
        for j in 0..STAYS {
            line(
                g,
                bench,
                bulb(0.72, s * (0.53 + 0.21 * j as f64)),
                (s * 15. + sway, 57.),
                0.49,
                1.,
                Ink::Primary,
            );
        }
    }
    plate(
        g,
        bench,
        &[
            (-17. + sway, 56.),
            (17. + sway, 56.),
            (12. + sway, 72.),
            (-12. + sway, 72.),
        ],
        0.2,
        0.56,
        Ink::Muted,
        1.22,
    );
    // The burner, hotter the harder the fleet works.
    light(g, bench, (sway, 42.), 6. + 6. * load, 0.59, Ink::Muted);
    line(g, bench, (-16., 28.), (16., 28.), 0.58, 2.75, Ink::Primary);
    g.part(Part::Hud, |g| {
        for j in -2..=2 {
            rect(
                g,
                bench,
                (sway + j as f64 * 5. - 1., 59.),
                (2., 7.),
                0.48,
                Ink::Primary,
            );
        }
    });
}

/// How far the gondola hangs out from the bag's axis, on the bag's own slow
/// phase.
fn sway_of(bench: Bench, i: usize, q: f64) -> f64 {
    7. * bench.sway(q, i as f64 - 0.67, 2)
}

/// The crew's own stays outside the envelope, each carrying its side of the
/// bay's marks, and the ballast a blocked crew keeps suspended.
fn crew(g: &mut G, whole: Bench, bench: Bench, i: usize, bays: usize, marks: Slice<'_>, q: f64) {
    let sway = sway_of(bench, i, q);
    for s in SIGN {
        let side = whole.partition(i + if s > 0. { bays } else { 0 }, bays * 2);
        let stay = |t: f64| (s * (55. + 19. * (PI * t).sin()), t * 158. - 87.);
        path(
            g,
            bench,
            &sample(32, |t, _| stay(t)),
            0.41,
            1.22,
            Ink::Muted,
        );
        line(g, bench, stay(0.), (0., -89.), 0.29, 0.8, Ink::Primary);
        line(
            g,
            bench,
            stay(1.),
            (s * 12. + sway, 72.),
            0.29,
            0.8,
            Ink::Primary,
        );
        ticks(g, bench, side, 3.1, |_, _, t, _| stay(t));
    }
    if marks.count(AgentStatus::Blocked) > 0 {
        line(g, bench, (sway, 71.), (sway, 89.), 0.54, 1., Ink::Primary);
        stud(g, bench, (sway, 89.), 4., Ink::Blocked);
    }
}

/// The handoff's `stud`: a ring about `at` with a bead at its eye.
fn stud(g: &mut G, bench: Bench, at: (f64, f64), r: f64, ink: Ink) {
    arc(g, bench, Arc::ring(at, r).steps(10), 0.54, 1., ink);
    dot(g, bench, at, 1.55, 0.6, ink);
}

#[cfg(test)]
mod tests;
