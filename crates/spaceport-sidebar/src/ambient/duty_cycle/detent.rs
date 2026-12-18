//! Detent: a Keth airlock technician's three greased shoes — three offset steel
//! leaves riding on concentric bearing races.
//!
//! Aperture opens with the loop, so the shoes lift and turn about the rings while
//! the cyan index traverses the bronze bearing. The short bright arcs mark the
//! travel each shoe has left.

use super::super::{
    draw::{G, Ink, Part, Sweep, arc_points, polar},
    stage::{TAU, sample},
};
use super::Bench;
use core::f32::consts::PI;

/// The steel leaves round the aperture, one every third of a turn.
const LEAVES: usize = 3;

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let lift = 0.5 + 0.5 * g.q.sin();
    let pivot = 17. + lift * 17.;
    let rot = 0.48 * g.q.sin();
    g.part(Part::Plate, |g| {
        for radius in [43., 68., 74., 95.] {
            let a = if radius == 74. { 0.41 } else { 0.2 };
            let race = arc_points(0., 0., radius, 0., TAU, 72, 1.);
            g.path(&race, a, 0.8, Ink::Primary);
        }
    });
    g.part(Part::Hud, |g| {
        for j in 0..90 {
            let angle = j as f32 * TAU / 90.;
            let long = j % 5 == 0;
            let (a, width, c) = if long {
                (0.53, 1.7, Ink::Muted)
            } else {
                (0.32 * g.fine, 0.9, Ink::Primary)
            };
            let rim = if long { 86. } else { 81. };
            g.line(
                polar(0., 0., 78., angle),
                polar(0., 0., rim, angle),
                a,
                width,
                c,
            );
        }
    });
    for i in 0..LEAVES {
        let bearing = TAU * i as f32 / LEAVES as f32 - PI / 2.;
        let shoe = arc_points(0., 0., 91., bearing - 0.78, 1.56, 32, 1.);
        g.path(&shoe, 0.55, 3., Ink::Primary);
        let travel = arc_points(0., 0., 88., bearing - 0.78, 0.14 + 1.4 * lift, 24, 1.);
        g.path(&travel, 0.55, 1., Ink::Muted);
        g.light(
            polar(0., 0., 88., bearing - 0.64 + 1.4 * lift),
            6.,
            0.57,
            Ink::Muted,
        );
        let at = |r: f32, t: f32| polar(0., 0., r, t + bearing + rot);
        let mut leaf = vec![at(pivot, -0.62), at(48., -1.12), at(65., -0.75)];
        leaf.extend(sample(12, |t, _| at(65., -0.75 + t * 1.18)));
        leaf.push(at(56., 0.59));
        leaf.push(at(47., 0.44));
        leaf.push(at(pivot, 0.94));
        g.fill(&leaf, 0.14, Ink::Primary);
        let mut closed = leaf.clone();
        closed.push(leaf[0]);
        g.path(&closed, 0.56, 1.3, Ink::Primary);
        let shoulder = [
            at(48., -1.12),
            at(65., -0.75),
            at(56., 0.12),
            at(pivot, -0.62),
        ];
        g.fill(&shoulder, 0.15, Ink::Primary);
        g.part(Part::Hud, |g| {
            for j in 0..7 {
                let f = j as f32;
                let comb = [
                    at(48. + f * 1.8, -0.8 + f * 0.046),
                    at(39. + f * 2., -0.37 + f * 0.055),
                ];
                g.path(&comb, 0.34 * g.fine, 0.85, Ink::Primary);
            }
        });
        let (x, y) = at(54., 0.17);
        let boss = arc_points(x, y, 5., 0., TAU, 16, 1.);
        g.path(&boss, 0.54, 1., Ink::Muted);
        g.dot((x, y), 2.8, 0.6, Ink::Muted);
        g.ray(&[at(pivot, 0.94), at(pivot, -0.62)], 0.6, 1.9, Ink::Muted);
        g.part(Part::Hud, |g| {
            let index = [at(99., 0.88 - rot), at(89., 1.04 - rot), at(99., 1.2 - rot)];
            g.path(&index, 0.52, 1.4, Ink::Primary);
        });
    }
    g.part(Part::Plate, |g| {
        g.arc((0., 0.), 8., Sweep::ring(), 0.43, 1., Ink::Muted);
    });
    g.light((0., 0.), 6. + 3. * lift, 0.6, Ink::Muted);
}
