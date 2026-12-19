//! Caduceus: a Syla orderly warming a culture — a twisted specimen between two
//! rails, and a collar that travels its length.
//!
//! The two chains share one depth coordinate, so the rungs cross the specimen as
//! the heater passes and each chain's apparent gauge changes with it. The collar
//! expands the cross section, and the combs either side show the separation.

use super::super::{
    draw::{G, Ink, Part, Sweep, arc_points},
    stage::{TAU, sample},
};
use super::{Bench, peak};

/// The rungs across the specimen, and the combs the specimen's field is read by.
const RUNGS: i32 = 32;
const COMBS: i32 = 16;

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let q = g.q;
    let heater = 61. * q.sin();
    let twist = move |y: f32| y * 0.075 + q * 2.;
    let point = move |y: f32, s: f32| {
        let swell = 29. + 7. * (-((y - heater).powi(2)) / 470.).exp();
        (s * swell * twist(y).cos(), y + s * 7. * twist(y).sin())
    };
    for s in [-1., 1.] {
        g.part(Part::Plate, |g| {
            let rail = [
                (s * 27., -91.),
                (s * 46., -80.),
                (s * 46., 80.),
                (s * 27., 91.),
            ];
            g.path(&rail, 0.37, 1.15, Ink::Primary);
            let stay = [
                (s * 58., -76.),
                (s * 58., -51.),
                (s * 53., -44.),
                (s * 53., 44.),
                (s * 58., 51.),
                (s * 58., 76.),
            ];
            g.path(&stay, 0.25, 0.85, Ink::Primary);
        });
        for j in 0..29 {
            let y = j as f32 * 6. - 84.;
            let (tall, a) = if j % 4 == 0 {
                (5., 0.56)
            } else {
                (2., 0.28 * g.fine)
            };
            g.part(Part::Hud, |g| {
                g.rect((s * 65., y), (tall, 1.2), a, Ink::Muted);
            });
            let collar = peak(twist(y));
            g.rect(
                (s * 85. - 4., y),
                (3. + 10. * collar, 2.),
                0.17 + 0.34 * collar,
                Ink::Primary,
            );
        }
        g.part(Part::Plate, |g| {
            let bowl = Sweep::ring().squashed(0.24);
            g.arc((0., 88. * s), 29., bowl, 0.46, 1.25, Ink::Primary);
            g.arc((0., 92. * s), 20., bowl, 0.5, 1., Ink::Muted);
            g.line((-11., s * 98.), (11., s * 98.), 0.55, 2., Ink::Primary);
        });
    }
    for i in 0..=RUNGS {
        let y = i as f32 * 5. - 80.;
        let (u, v) = (point(y, -1.), point(y, 1.));
        let warm = (-((y - heater).powi(2)) / 380.).exp();
        let fine = if i % 2 == 1 { g.fine } else { 1. };
        g.line(u, v, fine * (0.21 + 0.37 * warm), 1.3, Ink::Muted);
        for s in [-1., 1.] {
            let (x, z) = point(y, s);
            let nail = 2.8 + s * twist(y).sin();
            let c = if s > 0. { Ink::Primary } else { Ink::Muted };
            g.dot((x, z), nail, 0.58, c);
        }
    }
    for s in [-1., 1.] {
        for j in 0..COMBS {
            let y = j as f32 * 10. - 80.;
            let front = 0.5 + 0.5 * twist(y + 5.).sin() * s;
            let comb = sample(5, |t, _| point(y + 10. * t, s));
            let c = if s > 0. { Ink::Primary } else { Ink::Muted };
            g.path(&comb, 0.28 + 0.32 * front, 1.35 + 1.5 * front, c);
        }
    }
    let lens = Sweep::ring().squashed(0.22);
    g.arc((0., heater), 53., lens, 0.084, 0., Ink::Muted);
    let band = arc_points(0., heater, 53., 0., TAU, 48, 0.22);
    g.ray(&band, 0.54, 1.45, Ink::Muted);
    for s in [-1., 1.] {
        g.light((53. * s, heater), 7., 0.6, Ink::Muted);
        g.line((s * 54., heater), (s * 76., heater), 0.58, 1.7, Ink::Muted);
    }
}
