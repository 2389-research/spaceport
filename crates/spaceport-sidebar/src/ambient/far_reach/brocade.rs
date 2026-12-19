//! Brocade: a loom whose every warp thread carries a job, the shed opening
//! wider as the fleet takes up work and a shuttle drawing the next bright course
//! across the growing weave.
//!
//! The warp ends are added across the panel and the woven courses down it, each
//! added independently: a wider panel earns more ends and a taller one more
//! courses, while the course's own density is held so the weave does not thin
//! into a grid as the loom widens. The fleet's marks stand along the top rail,
//! one per counted agent, and the fell the weave has reached rides on the sway.

use super::bench::{Bench, count, line, path, plate, rect, ticks, turn};
use crate::ambient::draw::{G, Ink, Part};

/// The local units the loom is inset from the gap's own edges: the room its
/// rails and the marks along them take.
const MARGIN: f64 = 10.;
/// The courses one panel can show whatever the warp's number: a wider loom
/// keeps its courses dense rather than drawing the whole fell at once.
const COURSES: f64 = 1250.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down, q) = (bench.across(), bench.down(), turn(g));
    let warps = count(across / 6., 18, 68);
    let courses = count(down / 5., 24, 93);
    let pitch = (2. * across - 2. * MARGIN) / warps as f64;
    // The fell: the line the weave has reached, which the shed's own sway rides.
    let fell = -down * 0.14 + down * 0.14 * bench.sway(q, 0.5, 2);
    for j in 0..warps {
        let x = -across + MARGIN + pitch * (j as f64 + 0.5);
        // The alternating shed: every other end leans by its own share of a
        // thread, so the open shed follows the fleet rather than a fixed comb.
        let shed =
            if j % 2 != 0 { 1. } else { -1. } * pitch * 0.33 * bench.sway(q, j as f64 * 0.18, 3);
        let warp = [
            (x, -down + MARGIN),
            (x + shed, fell - 37.),
            (x, fell),
            (x, down - 12.),
        ];
        path(
            g,
            bench,
            &warp,
            0.43,
            1.16,
            if j % 4 != 0 { Ink::Primary } else { Ink::Muted },
        );
        line(
            g,
            bench,
            (x - 2., -down + 8.),
            (x + 2., -down + 8.),
            0.55,
            3.,
            Ink::Primary,
        );
        line(
            g,
            bench,
            (x, fell),
            (x + 4., down - 5.),
            0.19,
            2.2,
            Ink::Primary,
        );
    }
    let rows = (COURSES / warps as f64).floor().min(courses as f64) as usize;
    for r in 0..rows {
        let y = fell + (down - MARGIN - fell) * (r as f64 + 0.5) / rows as f64;
        line(
            g,
            bench,
            (-across + 9., y),
            (across - 9., y),
            0.19,
            1.06,
            Ink::Primary,
        );
        // The weft: a bright course where the shuttle has just passed, and the
        // settled courses either side of it.
        for j in (r % 2..warps).step_by(2) {
            let x = -across + MARGIN + pitch * (j as f64 + 0.5);
            let hot = (((j % 12) as f64) - 6.).abs() + r as f64;
            let passed = hot % 9. < 4.;
            rect(
                g,
                bench,
                (x - pitch * 0.46, y - 1.),
                (pitch * 0.91, 2.7),
                if passed { 0.54 } else { 0.22 },
                if passed { Ink::Muted } else { Ink::Primary },
            );
        }
    }
    let shuttle = across * 0.63 * bench.sway(q, 0.25, 2);
    plate(
        g,
        bench,
        &[
            (shuttle - 27., fell - 10.),
            (shuttle - 10., fell - 18.),
            (shuttle + 14., fell - 18.),
            (shuttle + 27., fell - 10.),
            (shuttle + 12., fell - 4.),
            (shuttle - 14., fell - 4.),
        ],
        0.2,
        0.6,
        Ink::Muted,
        1.22,
    );
    g.part(Part::Hud, |g| {
        ray(
            g,
            bench,
            &[(shuttle - 11., fell - 11.), (shuttle + 11., fell - 11.)],
            0.57,
            1.42,
        );
    });
    ticks(g, bench, bench.marks(), 2.9, |_, _, t, j| {
        (
            across * (1.75 * t - 0.875),
            -down + 20. + 11. * (j % 2) as f64,
        )
    });
}

/// A stroke drawn as a passage of light: the wide faint halo, the tighter glow
/// inside it, and the stroke itself.
fn ray(g: &mut G, bench: Bench, points: &[(f64, f64)], a: f64, width: f64) {
    path(g, bench, points, a * 0.09, width * 8., Ink::Primary);
    path(g, bench, points, a * 0.23, width * 3., Ink::Primary);
    path(g, bench, points, a, width, Ink::Primary);
}

#[cfg(test)]
mod tests;
