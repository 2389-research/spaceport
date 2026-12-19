//! Facsimile: a biometric scanner reconstructs a long, unfamiliar face out of
//! stacked sections that turn with the loop. The scan line lights the section
//! it crosses, the two sockets read as depth at the brow and the chin, and the
//! paired lens outlines close round the lamps inside them.
//!
//! The face is analytic: [`surface`] maps a coordinate on it to a point and a
//! depth, so every section, meridian and eyelid is the same surface seen from
//! another angle. Nothing here reads the clock; the turn is the phase alone.

use super::super::{
    draw::{G, Ink, Part, Sweep},
    stage::{TAU, pulse, sample},
};
use core::f32::consts::PI;

/// The horizontal sections the face is cut into, and the samples across each.
const SECTIONS: usize = 63;
const SECTION_STEPS: usize = 40;
/// The meridians down the face, laid `(i - 7) * 0.21` radians across it, and
/// the samples along each.
const MERIDIANS: usize = 15;
const MERIDIAN_STEPS: usize = 44;
/// The samples round one eyelid, and along a brow or a chin.
const EYE_STEPS: usize = 28;
const BROW_STEPS: usize = 20;
/// The registration pins down each side of the scanner, and their spacing.
const PINS: usize = 18;
const PIN_STEP: f32 = 12.;
/// Where the scan's own band sits when the loop opens.
const SCAN_PHASE: f32 = 0.38;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    // The face turns about its own mid-line; the scan runs down it.
    let yaw = 0.48 * q.sin() + 0.48 * m;
    let scan = 97. * (q - SCAN_PHASE).sin();
    sections(g, yaw, scan);
    meridians(g, yaw);
    eyelids(g, yaw);
    scanner(g, scan);
}

/// A point on the face before the turn: across and down its own plane, how far
/// it stands toward the viewer, and how strongly the eye socket reads there.
struct Surface {
    x: f32,
    y: f32,
    depth: f32,
    socket: f32,
}

/// The face's surface at `u` radians across and `v` from chin (-1) to crown
/// (1).
fn surface(u: f32, v: f32) -> Surface {
    // The head narrows toward the jaw, so its half-width falls off faster below
    // the brow than a circle's would.
    let half = 67. * (1. - v * v).max(0.).sqrt() * (1. - 0.32 * v);
    let (x, y) = (half * u.sin(), v * 120.);
    let socket = pulse((x.abs() - 25.) / 16.) * pulse((y + 10. + 0.39 * (x.abs() - 25.)) / 9.);
    // The cheek stands proud of the socket, the brow above it, and the chin
    // below: the two recesses are what the turn opens up.
    let depth = (half * 0.78 + 13.) * u.cos() + 13. * pulse(x / 10.) * pulse((y - 22.) / 26.)
        - 18. * socket
        - 6. * pulse(x / 18.) * pulse((y - 59.) / 5.);
    Surface {
        x,
        y,
        depth,
        socket,
    }
}

/// [`surface`] turned `yaw` radians about the face's own axis and projected
/// onto the panel: the point a section or a meridian draws.
fn skull(u: f32, v: f32, yaw: f32) -> (f32, f32) {
    let face = surface(u, v);
    (
        face.x * yaw.cos() + face.depth * yaw.sin(),
        face.y + 0.245 * face.depth - 9.,
    )
}

/// How strongly the eye socket reads at `u` across and `v` down the face.
fn socket(u: f32, v: f32) -> f32 {
    surface(u, v).socket
}

/// The sections across the face, lit where the scan crosses them, each carrying
/// a stud on every socket reading it passes.
fn sections(g: &mut G, yaw: f32, scan: f32) {
    for j in 0..SECTIONS {
        let v = 2. * j as f32 / (SECTIONS - 1) as f32 - 1.;
        let lit = pulse((v * 120. - scan) / 15.);
        let section = sample(SECTION_STEPS, |f, _| skull((f - 0.5) * PI, v, yaw));
        let ink = if lit > 0.8 { Ink::Muted } else { Ink::Primary };
        g.path(&section, 0.25 + 0.31 * lit, 0.88 + 0.4 * lit, ink);
        for (k, &at) in section.iter().enumerate() {
            let reading = socket((k as f32 / SECTION_STEPS as f32 - 0.5) * PI, v);
            if reading > 0.32 {
                g.dot(at, 1.23 + reading, 0.55 * reading, Ink::Muted);
            }
        }
    }
}

/// The meridians from the chin to the crown: long lines whose spacing apart is
/// the only thing the turn changes.
fn meridians(g: &mut G, yaw: f32) {
    for i in 0..MERIDIANS {
        let u = (i as f32 - 7.) * 0.21;
        let line = sample(MERIDIAN_STEPS, |f, _| skull(u, f * 2. - 1., yaw));
        g.path(&line, 0.26, 0.77, Ink::Primary);
    }
}

/// The paired eyelids, the lamps inside them, and the brow and cheek lines that
/// carry the projected depth on each side.
fn eyelids(g: &mut G, yaw: f32) {
    for side in [-1., 1.] {
        let eye = |f: f32, edge: f32| {
            let v = (-10. - 16. * (f - 0.5) + edge * 11. * (f * PI).sin()) / 120.;
            skull(side * (0.105 + f * 0.67), v, yaw)
        };
        // One lid is walked out and the other back, so the two make one closed
        // outline round the socket.
        let mut lens = sample(EYE_STEPS, |f, _| eye(f, -1.));
        lens.extend(sample(EYE_STEPS, |f, _| eye(1. - f, 1.)));
        g.path(&lens, 0.19, 0., Ink::Muted);
        g.path(&lens, 0.58, 1.42, Ink::Muted);
        let at = eye(0.5, 0.);
        g.arc(
            at,
            5.,
            Sweep::of(0., TAU).squashed(1.29),
            0.59,
            1.54,
            Ink::Muted,
        );
        g.light(at, 4., 0.58, Ink::Muted);
        let brow = sample(BROW_STEPS, |f, _| {
            let v = (-30. - 19. * f - 4. * (f * PI).sin()) / 120.;
            skull(side * (0.06 + f * 0.82), v, yaw)
        });
        g.path(&brow, 0.5, 1.03, Ink::Primary);
        let chin = sample(BROW_STEPS, |f, _| {
            let v = (62. - 4. * f + 2. * (f * PI).sin()) / 120.;
            skull(side * (0.04 + f * 0.32), v, yaw)
        });
        g.path(&chin, 0.56, 1.61, Ink::Primary);
    }
}

/// The scanner round the face: the beam, the frame the corners mark, the pins
/// down each side and the lamps that ride the beam.
fn scanner(g: &mut G, scan: f32) {
    g.ray(&[(-88., scan), (88., scan)], 0.48, 1., Ink::Muted);
    g.part(Part::Plate, |g| {
        g.corners((0., 0.), (181., 265.), 13., 0.55, Ink::Primary);
    });
    for side in [-1., 1.] {
        let x = 89. * side;
        g.part(Part::Hud, |g| {
            for i in 0..PINS {
                g.dot((x, i as f32 * PIN_STEP - 102.), 1.5, 0.39, Ink::Primary);
            }
        });
        g.light((x, scan), 6., 0.55, Ink::Muted);
    }
}

#[cfg(test)]
mod tests;
