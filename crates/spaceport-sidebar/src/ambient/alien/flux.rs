//! Flux Stack: an exploded reactor turns around a suspended core, its decks
//! sliding together while the fuel column pulses.
//!
//! Every deck is drawn through one projection of the world axis, so the deck
//! spacing the control sets opens the stack around the core while each deck
//! keeps its own turn and its own radius.

use super::super::{
    draw::{G, Ink, Part, Sweep},
    stage::TAU,
};

/// The decks either side of the core.
const DECKS: i32 = 3;
/// The radius of the core and of each deck out from it, by the deck's index.
const DECK_RADII: [f32; 4] = [0., 68., 59., 41.];
/// The rings under each deck, and the blades round its rim.
const RINGS: usize = 3;
const BLADES: usize = 30;
/// Every fifth blade is the one a deck reads at.
const BLADE_TURN: usize = 5;
/// The fuel column's strands either side of the axis.
const STRANDS: i32 = 6;
/// The core's own rings, and the studs down the panel's edge.
const CORE_RINGS: usize = 10;
const STUDS: i32 = 11;
/// The deck spacing at the control's rest, and the share the loop takes of it.
const SPACING: f32 = 36.;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    let sep = SPACING + 11. * (q + 0.2).sin() + 9. * m;
    // The depth every deck's rings are squashed by: the stack seen from above
    // its own axis.
    let squash = 0.29 + 0.056 * q.cos();
    for j in -DECKS..=DECKS {
        if j != 0 {
            deck(g, q, j, sep, squash);
        }
    }
    strands(g, q, sep);
    core(g, q);
}

/// One deck: the rings beneath it, its blades, the rule out to the panel's edge
/// and the glyph that names it.
fn deck(g: &mut G, q: f32, j: i32, sep: f32, squash: f32) {
    let v = sep * j as f32 * 0.77;
    let r = DECK_RADII[j.unsigned_abs() as usize];
    let turn = if j % 2 != 0 { 1. } else { -1. } * q * 0.5;
    for k in 0..RINGS {
        g.arc(
            (0., v + 5. * k as f32),
            r,
            Sweep::ring().squashed(squash),
            if k > 0 { 0.24 } else { 0.46 },
            0.94,
            Ink::Primary,
        );
    }
    g.arc(
        (0., v),
        r * 0.68,
        Sweep::ring().squashed(squash),
        0.51,
        1.28,
        Ink::Muted,
    );
    // A point on the deck's rim, `d` out from the axis and `lift` above it.
    let point = |a: f32, d: f32, lift: f32| (d * a.cos(), v + d * squash * a.sin() + lift);
    for i in 0..BLADES {
        let a = TAU * i as f32 / BLADES as f32 + turn;
        let hot = i % BLADE_TURN == 0;
        g.path(
            &[
                point(a, r, 0.),
                point(a + 0.16, r, 0.),
                point(a + 0.16, r, 8.),
                point(a, r, 8.),
            ],
            if hot { 0.23 } else { 0.11 },
            0.,
            if hot { Ink::Muted } else { Ink::Primary },
        );
        g.path(
            &[point(a, r, 9.), point(a, r, 0.), point(a, r * 0.7, 0.)],
            0.46,
            0.88,
            Ink::Primary,
        );
        if hot {
            g.path(
                &[point(a, r, 0.), point(a + 0.16, r, 0.)],
                0.59,
                2.,
                Ink::Muted,
            );
            g.dot(point(a, r, 9.), 2.34, 0.59, Ink::Muted);
        }
    }
    g.part(Part::Plate, |g| {
        g.line((r + 1., v), (87., v), 0.38, 0.87, Ink::Primary);
    });
    g.part(Part::Hud, |g| {
        g.rune((92., v), 4.6, 8 + j, 0.51, Ink::Primary, 0.);
    });
}

/// The fuel column: the strands hanging through the stack between the deck
/// spacing and the core.
fn strands(g: &mut G, q: f32, sep: f32) {
    for i in -STRANDS..=STRANDS {
        let x = 14. * (i as f32 + q).sin();
        g.line(
            (x, -sep * 2.2),
            (x, sep * 2.2),
            0.24 + 0.1 * (q * 2. + i as f32).cos(),
            0.88,
            if i % 3 != 0 { Ink::Primary } else { Ink::Muted },
        );
    }
}

/// The suspended core, turning through its own rings, with the beam across it,
/// the lamp on it and the studs down the panel's edge.
fn core(g: &mut G, q: f32) {
    for i in 0..CORE_RINGS {
        let i = i as f32;
        g.arc(
            (0., 2.),
            22.,
            Sweep::of(i * 0.34, TAU).squashed((i * 0.62 + q).cos()),
            0.29,
            1.,
            Ink::Muted,
        );
    }
    g.ray(&[(-87., 2.), (87., 2.)], 0.53, 1.25, Ink::Primary);
    g.light((0., 2.), 25., 0.59, Ink::Primary);
    g.part(Part::Hud, |g| {
        for j in 0..STUDS {
            g.dot((-89., -92. + 18. * j as f32), 2.2, 0.41, Ink::Primary);
        }
    });
}

#[cfg(test)]
mod tests;
