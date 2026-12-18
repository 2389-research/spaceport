//! Sounding: a Nacre engineer's silt survey — a displaced mesh of depth runs,
//! read along one illuminated transect.
//!
//! The stylus samples the same displaced surface the cross section is drawn from,
//! so the reading and the bed always agree. The plots outboard of the figure
//! separate the two banks, and a roomy panel earns the cross-lines between the
//! runs.

use super::super::{
    draw::{G, Ink, Part},
    stage::sample,
};
use super::{Bench, peak};

/// The depth runs across the bed, and the banks the cross-lines join them along.
const RUNS: i32 = 28;
const BANKS: i32 = 18;

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let q = g.q;
    let (cx, cy) = (0.29 * q.cos(), 0.24 * q.sin());
    let water = move |x: f32, y: f32| {
        let h = 37.
            * (-3.1 * ((x - cx).powi(2) + (y + cy).powi(2))).exp()
            * (0.76 + 0.24 * (5. * x + 4. * y + q * 2.).cos())
            + 10. * (5. * x - 3. * y + 2. * q).sin() * (3. * y + q).cos()
            + 5. * (10. * y + q + x * 3.).cos();
        (65. * x - 36. * y, 19. * x + 48. * y - h + 14.)
    };
    let scan = 0.82 * q.sin();
    let mut mesh: Vec<Vec<(f32, f32)>> = Vec::with_capacity(RUNS as usize + 1);
    for j in 0..=RUNS {
        let y = j as f32 / 14. - 1.;
        mesh.push(sample(36, |t, _| water(2. * t - 1., y)));
        let v = (-70. * (y - scan).powi(2)).exp();
        let fine = if j % 2 == 1 { g.fine } else { 1. };
        let width = if j % 4 == 0 { 1.55 } else { 1. };
        g.path(
            &mesh[j as usize],
            fine * (0.27 + 0.33 * v),
            width,
            Ink::Primary,
        );
        if j % 4 == 0 {
            g.dot(mesh[j as usize][0], 2.6, 0.57, Ink::Muted);
        }
        if j == RUNS {
            let mut silt = mesh[j as usize].clone();
            silt.push((29., 92.));
            silt.push((-101., 54.));
            g.fill(&silt, 0.094, Ink::Primary);
        }
    }
    for j in 0..=BANKS {
        let x = j as f32 / 9. - 1.;
        let bank: Vec<(f32, f32)> = mesh.iter().map(|run| run[j as usize * 2]).collect();
        let a = g.fine * if j % 3 == 0 { 0.32 } else { 0.16 };
        g.path(&bank, a, 0.73, Ink::Primary);
        let at = mesh[RUNS as usize][j as usize * 2];
        g.part(Part::Hud, |g| {
            g.line(at, (at.0, x * 19. + 73.), 0.31, 0.94, Ink::Primary);
        });
    }
    let u = 0.67 * (2. * q).cos();
    let (x, y) = water(u, scan);
    let transect = sample(40, |t, _| water(t * 2. - 1., scan));
    g.ray(&transect, 0.6, 1.65, Ink::Muted);
    g.line((x, y), (x, -81.), 0.58, 1.1, Ink::Muted);
    g.light((x, y), 8., 0.6, Ink::Muted);
    let stylus = [(x - 5., -88.), (x, -81.), (x + 5., -88.)];
    g.path(&stylus, 0.56, 2., Ink::Muted);
    g.part(Part::Hud, |g| {
        for j in -12..=12 {
            let f = j as f32;
            let (tall, a) = if j % 4 == 0 { (7., 0.54) } else { (3., 0.28) };
            g.line((f * 7., -92.), (f * 7., -92. + tall), a, 1.05, Ink::Primary);
        }
    });
    for j in 0..14 {
        let f = j as f32;
        let x = 46. + 4. * f;
        let reach = 64. - 14. * peak(f * 0.53 + q * 2.);
        g.line((x, 69.), (x, reach), 0.48, 1.8, Ink::Muted);
    }
}
