//! Umbra: an Esh optics custodian's sunshade — an occulting plate rocked across
//! a lamp, and the diffraction envelope its unclean edge leaves.
//!
//! The shade's lip is an exact eccentric circular silhouette, so the light stops
//! where the plate's own radius says it does rather than where a drawn edge
//! happens to fall. The petals of scattered light carry the envelope, and the
//! frame about the figure is the mount the plate swings in.

use super::super::{
    draw::{G, Ink, Part, Sweep, arc_points, polar},
    stage::TAU,
};
use super::{Bench, peak};
use core::f32::consts::PI;

/// The petals of scattered light round the shade's lip.
const PETALS: i32 = 132;

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let q = g.q;
    let tilt = q + 0.35 * (2. * q).sin();
    let offset = 12. + 6. * (2. * q).sin();
    let (dx, dy) = (offset * tilt.cos(), offset * tilt.sin());
    let lip = move |b: f32| {
        offset * (b - tilt).cos() + (45. * 45. - offset * offset * (b - tilt).sin().powi(2)).sqrt()
    };
    for i in 0..PETALS {
        let b = TAU * i as f32 / PETALS as f32;
        let lit = peak(3. * b - q * 2. + 0.9 * (5. * b + q).sin());
        let reach = 0.5 - 0.5 * (b - tilt).cos();
        let r = lip(b);
        let tip =
            63. + reach * (9. + lit * 18.) + 4. * (19. * b + q * 3.).sin() + 2. * (b * 41.).cos();
        let shade = polar(0., 0., r + 1., b);
        let rim = polar(0., 0., 61., b);
        let petal = polar(0., 0., tip, b + 0.027 * (4. * b + q).sin());
        let wedge = [
            shade,
            polar(0., 0., r + 1., b + 0.05),
            polar(0., 0., 61., b + 0.05),
            rim,
        ];
        g.fill(&wedge, 0.08 + reach * 0.135, Ink::Muted);
        let fine = if i % 2 == 1 { g.fine } else { 1. };
        g.line(shade, rim, fine * (0.22 + reach * 0.37), 1.14, Ink::Muted);
        let waist = polar(0., 0., (61. + tip) / 2., b - 0.04 * lit);
        let width = if i % 6 == 0 { 1.72 } else { 1. };
        g.path(
            &[rim, waist, petal],
            fine * (0.21 + 0.37 * lit),
            width,
            Ink::Primary,
        );
        if i % 3 == 0 {
            g.dot(petal, 1.8, 0.47, Ink::Primary);
        }
    }
    let plate = arc_points(dx, dy, 45., 0., TAU, 72, 1.);
    g.path(&plate, 0.59, 1.6, Ink::Muted);
    let envelope = arc_points(0., 0., 61., tilt + PI - 0.72, 1.44, 39, 1.);
    g.ray(&envelope, 0.56, 1.62, Ink::Muted);
    g.light(polar(0., 0., 61., tilt + PI), 11., 0.59, Ink::Muted);
    for s in [-1., 1.] {
        g.part(Part::Plate, |g| {
            let mount = arc_points(0., 0., 98., s * PI / 2. - 0.59, 1.18, 32, 1.);
            g.path(&mount, 0.45, 1., Ink::Primary);
        });
        g.part(Part::Hud, |g| {
            for j in -7..=7 {
                let f = j as f32;
                let stud = polar(0., 0., 93., s * PI / 2. + f * 0.071);
                let bead = if j % 3 == 0 { 3.1 } else { 1.6 };
                g.dot(stud, bead, 0.46, Ink::Primary);
            }
        });
        g.part(Part::Plate, |g| {
            let trunnion = [(s * 103., -9.), (s * 94., 0.), (s * 103., 9.)];
            g.path(&trunnion, 0.55, 1.5, Ink::Primary);
        });
    }
    for j in 0..3 {
        let iris = Sweep::of(tilt + j as f32, 1.6);
        g.arc((dx, dy), 10. + 8. * j as f32, iris, 0.32, 1., Ink::Primary);
    }
    g.dot((dx, dy), 3., 0.5, Ink::Primary);
}
