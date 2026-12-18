//! Selvage: a Taan rigging mechanic tuning sail lines — a double bank of stays
//! with one shuttle crossing between them.
//!
//! Each filament's bend and its carriage are read from the same expression, so the
//! shuttle always rides the brightest line. The combs resolve a different standing
//! wave either side, and the teeth along each rail are the rack the stays run in.

use super::super::{
    draw::{G, Ink, Part},
    stage::sample,
};
use super::{Bench, peak};
use core::f32::consts::PI;

/// The filaments across the two banks, and the steps each one is sampled in.
const FILAMENTS: i32 = 38;
const STEPS: usize = 30;

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let q = g.q;
    let at = move |t: f32, u: f32, bend: f32| {
        let k = PI * u;
        let y = 155. * (u - 0.5) + 13. * t * k.cos();
        let across = t * 76. * k.cos() + k.sin() * (bend + 12. * (2. * k - q * 2. + t * 5.).sin());
        (across, y)
    };
    for j in 0..=FILAMENTS {
        let t = j as f32 / 19. - 1.;
        let v = peak(t * 3.1 - q);
        let bend = 34. * (3. * t + q).sin();
        let filament = sample(STEPS, |u, _| at(t, u, bend));
        let fine = if j % 2 == 1 { g.fine } else { 1. };
        let (width, c) = if j % 5 == 0 {
            (1.65, Ink::Muted)
        } else {
            (1., Ink::Primary)
        };
        g.path(&filament, fine * (0.21 + 0.39 * v), width, c);
        let bead = if j % 5 == 0 { 4. } else { 2. };
        g.dot(filament[0], bead, 0.56, Ink::Primary);
        g.dot(filament[STEPS], bead, 0.56, Ink::Muted);
        let u = 0.5 + 0.37 * (2. * q + t * 2.).sin();
        g.dot(at(t, u, bend), 1.7 + v * 2.2, 0.58, Ink::Muted);
    }
    let shuttle = 0.5 + 0.45 * q.sin();
    let track = shuttle * 2. - 1.;
    let bend = 34. * (3. * track + q).sin();
    let carriage = sample(36, |u, _| at(track, u, bend));
    g.ray(&carriage, 0.58, 1.9, Ink::Muted);
    let grip = 0.5 + 0.37 * (2. * q + track * 2.).sin();
    g.light(at(track, grip, bend), 8., 0.59, Ink::Muted);
    for s in [-1., 1.] {
        let rail = [
            (-82., s * 97.),
            (82., s * 69.),
            (82., s * 76.),
            (-82., s * 104.),
        ];
        g.fill(&rail, 0.14, Ink::Primary);
        g.path(&rail, 0.54, 1.3, Ink::Primary);
        g.part(Part::Plate, |g| {
            for j in -8..=8 {
                let f = j as f32;
                let tooth = [(f * 9., s * (97. - f * 1.5)), (f * 9., s * (99. - f * 1.5))];
                g.path(&tooth, 0.53, 1.25, Ink::Primary);
            }
        });
        g.part(Part::Plate, |g| {
            let clamp = [
                (s * 93., -52.),
                (s * 93., -13.),
                (s * 87., -7.),
                (s * 87., 7.),
                (s * 93., 13.),
                (s * 93., 52.),
            ];
            g.path(&clamp, 0.44, 1., Ink::Primary);
        });
        g.part(Part::Hud, |g| {
            for j in -6..=6 {
                let f = j as f32;
                let seat = (s * 99., 7. * f);
                g.dot(seat, 2. + 1.4 * (f * 0.55 + g.q).cos(), 0.36, Ink::Primary);
            }
        });
    }
}
