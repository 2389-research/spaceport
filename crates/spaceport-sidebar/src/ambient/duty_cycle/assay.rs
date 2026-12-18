//! Assay: a Zai clerk's salt crystal — two counter-tilted hexagonal sections whose
//! real vertices are projected, and one sheet of light crossing them.
//!
//! The facets are drawn in the order the model gives them, never sorted by depth:
//! a facet turning edge-on is a line, and reordering the faces would break the
//! lattice the sheet is read through. Each facet sends a sample to the receiving
//! comb outboard of the figure.

use super::super::{
    draw::{G, Ink, Part},
    stage::TAU,
};
use super::{Bench, peak};

/// The facets between the two sections, and the samples each one sends outboard.
const FACETS: i32 = 6;
const SAMPLES: i32 = 4;

/// The serrations along each receiving comb.
const TEETH: i32 = 6;

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let q = g.q;
    let model = move |x: f32, y: f32, z: f32| (x * 0.92 + y * 0.22, z * 0.46 + y * 0.97 - x * 0.12);
    let ring = move |s: f32, i: i32| {
        let a = TAU * i as f32 / 6. + q + s * 0.16;
        model(42. * a.cos(), s * 49., 42. * a.sin())
    };
    let tips = [model(0., -90., 0.), model(0., 90., 0.)];
    for i in 0..FACETS {
        let (p0, p1) = (ring(-1., i), ring(-1., i + 1));
        let (p2, p3) = (ring(1., i + 1), ring(1., i));
        let v = 0.5 + 0.5 * (TAU * (i as f32 + 0.5) / 6. + q).sin();
        g.fill(&[p0, p1, p2, p3], 0.025 + 0.13 * v, Ink::Primary);
        g.fill(&[tips[0], p0, p1], 0.05 + 0.16 * (1. - v), Ink::Muted);
        g.fill(&[tips[1], p2, p3], 0.04 + 0.13 * v, Ink::Primary);
        g.path(
            &[tips[0], p0, p3, tips[1]],
            0.23 + 0.37 * v,
            1.34,
            Ink::Primary,
        );
        g.path(&[p0, p1, p2, p3, p0], 0.16 + 0.27 * v, 1.05, Ink::Primary);
        for j in 1..=SAMPLES {
            let f = j as f32 / 5.;
            let along = |from: (f32, f32), to: (f32, f32)| {
                (from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f)
            };
            let a = g.fine * (0.04 + 0.18 * v);
            g.line(along(p0, p1), along(p3, p2), a, 0.66, Ink::Primary);
        }
        g.dot(p0, 2.3, 0.51, Ink::Muted);
        g.dot(p2, 2.6, 0.52, Ink::Primary);
    }
    let y = 40. * (2. * q).sin();
    let x = y * 0.22;
    for j in -8..=8 {
        let f = j as f32;
        let v = peak(f * 0.48 - q * 2.);
        let receiver = (88., y * 0.28 + 7. * f);
        let width = if j % 4 == 0 { 1.65 } else { 1. };
        let c = if j % 3 == 0 { Ink::Primary } else { Ink::Muted };
        g.line((x + 20., y), receiver, 0.18 + 0.4 * v, width, c);
        g.rect((92., receiver.1 - 1.), (2. + 8. * v, 2.), 0.56, Ink::Muted);
    }
    let sheet = [(-96., y - 8.), (x - 29., y - 8.), (x + 20., y)];
    g.ray(&sheet, 0.58, 1.7, Ink::Muted);
    g.light((x + 20., y), 8., 0.59, Ink::Muted);
    g.light((x - 29., y - 8.), 5., 0.59, Ink::Muted);
    g.part(Part::Hud, |g| {
        for j in -9..=9 {
            let tall = if j % 3 == 0 { 7. } else { 3. };
            g.rect((-98., 7. * j as f32), (tall, 1.4), 0.42, Ink::Primary);
        }
    });
    g.part(Part::Plate, |g| {
        for s in [-1., 1.] {
            let comb = [(s * 27., s * 98.), (s * 54., s * 98.), (s * 72., s * 80.)];
            g.path(&comb, 0.5, 1.1, Ink::Primary);
            for j in 0..TEETH {
                let f = j as f32;
                let tooth = [(s * (30. + 4. * f), s * 93.), (s * (33. + 4. * f), s * 89.)];
                g.path(&tooth, 0.48, 1., Ink::Muted);
            }
        }
    });
}
