//! Flux Bridge: field lines arc between two opposed magnetic poles, and a
//! charge runs along each line. Where a line leaves the bottle at the pole it
//! narrows, so the charges crowd into the throat and accelerate through it.
//!
//! The control moves the poles apart and the lines stretch with them; the loop
//! breathes the gap, and the charges keep their own progress along the line, so
//! no two arrive together.

use super::super::{
    draw::{G, Ink, Part, Sweep},
    stage::{TAU, fract, sample},
};
use core::f32::consts::PI;

/// The field lines that bridge the poles: each one's own reach out from the
/// axis, and the step between them.
const LINES: usize = 34;
const FIRST_REACH: f32 = 17.;
const REACH_STEP: f32 = 2.34;

/// The points a line is drawn through, and the charges' own path through the
/// throat.
const LINE_STEPS: usize = 52;
const CHARGE_STEPS: usize = 6;

/// How far the poles stand apart at the control's middle, the travel the
/// control gives them, and the breath the loop adds.
const POLES: f32 = 72.;
const THROW: f32 = 15.;
const BREATH: f32 = 6.;

/// The rings each pole is drawn with, and their squash: the bottle is seen
/// almost edge on, so its rings are flat.
const RINGS: usize = 6;
const SQUASH: f32 = 0.24;

/// The scale of the charges' own travel along a line, which keeps a pair from
/// ever arriving together.
const DRIFT: f32 = 0.618;

pub(super) fn plot(g: &mut G) {
    let (q, m, t) = (g.q, g.m, g.t);
    let pole = POLES + THROW * m + BREATH * q.cos();
    lines(g, q, t, pole);
    for side in [-1., 1.] {
        pole_rings(g, side, pole);
        g.light((0., side * pole), 14., 0.59, Ink::Muted);
    }
    // The picket of sockets the left-hand bank takes down the far edge.
    g.part(Part::Hud, |g| {
        for j in -6..=6 {
            let y = j as f32 * 14.;
            g.line((-91., y), (-85., y), 0.43, 0.97, Ink::Primary);
        }
    });
}

/// The lines themselves, the charge each one carries and, on every third line,
/// the streak the charge leaves in the throat.
fn lines(g: &mut G, q: f32, t: f32, pole: f32) {
    for n in 0..LINES {
        let reach = FIRST_REACH + n as f32 * REACH_STEP;
        // The line turns once across the gap, so a pair of lines leaves the
        // same pole at the same place and arrives apart.
        let at = |k: f32| {
            (
                reach * (PI * k).sin() * (n as f32 * 2.4 + q + 3. * k).cos(),
                pole * (2. * k - 1.) - 0.49 * reach * (TAU * k).sin(),
            )
        };
        let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
        g.path(
            &sample(LINE_STEPS, |f, _| at(f)),
            0.26 + n as f32 * 0.005,
            0.81,
            ink,
        );
        let charge = fract(t + n as f32 * DRIFT);
        g.dot(
            at(charge),
            2.31,
            0.6,
            if n % 3 == 0 { Ink::Primary } else { Ink::Muted },
        );
        if n % 3 != 0 {
            continue;
        }
        g.ray(
            &sample(CHARGE_STEPS, |k, _| at(charge * (1. - 0.092 * k))),
            0.58,
            1.04,
            Ink::Muted,
        );
    }
}

/// One pole, seen as the stack of flat rings its field closes into.
fn pole_rings(g: &mut G, side: f32, pole: f32) {
    for i in 0..RINGS {
        let ink = if i % 3 == 0 { Ink::Muted } else { Ink::Primary };
        g.arc(
            (0., side * (pole + 4. * i as f32)),
            21. + i as f32 * 5.2,
            Sweep::ring().squashed(SQUASH),
            0.47,
            1.12,
            ink,
        );
    }
}

#[cfg(test)]
mod tests;
