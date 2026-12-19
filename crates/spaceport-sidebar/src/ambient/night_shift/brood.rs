//! Brood: a hive ferry's incubation trays, each occupied cup counting one agent
//! the fleet lists.
//!
//! Heat passes through each clutch in rings, so a warming cup swells a little on
//! the loop; work adds orbiting marks and every occupied cup carries its agent's
//! own state in the ring the clutch is drawn with. Extra space opens linked
//! incubators with segmented jackets and spreads the cups between them.

use super::super::draw::{self, G, Ink, Part};
use super::super::stage::{TAU, sample};
use super::bench::{Arc, Bench};
use super::support::{bays, connectors, ink, mark, peak, polygon};
use spaceport_client::protocol::AgentStatus;
use std::f32::consts::PI;

/// The height one incubator is composed for, in bench units, and the most of
/// them a roomy gap opens along the spine.
const PITCH: f32 = 206.;
const INCUBATORS: f32 = 10.;

/// The cups an incubator lays out and the spacing between them, by how many
/// incubators the gap holds: a crowded gap divides the clutch between more trays
/// rather than packing one tighter, and a roomy one gives each cup more room.
fn clutch(incubators: usize) -> (usize, f32) {
    match incubators {
        2 => (24, 28.),
        3 => (19, 33.),
        4..=6 => (13, 38.),
        _ => (7, 49.),
    }
}

/// How far from its middle, squared, the tower of cups reaches: the handoff's
/// own bound on the lattice it enumerates, which leaves the comb's outer shell
/// unbuilt rather than clipped.
const TOWER: f64 = 8101.;

/// The sites of the comb's fixed lattice, in bench units, nearest first: the
/// handoff's own enumeration of the tower's cups, which every draw reads in the
/// same order so the nearest forty are the ones a full fleet fills.
#[derive(Clone, Copy)]
struct Cup {
    /// The bearing from the comb's middle, in radians.
    a: f32,
    /// How far the site is from the middle, squared and rounded: the sort's
    /// first key, and what the heat wave is measured from.
    d: f64,
    /// The site's place across the comb, in bench units.
    x: f32,
    /// The site's place down the comb, in bench units.
    y: f32,
}

impl Cup {
    /// The site `i` across the `j`th row of the comb's lattice, or `None` where
    /// the site is off the tower the handoff enumerates: its rows are staggered
    /// half a cup apart, so the lattice is built in axial coordinates.
    fn new(i: i32, j: i32) -> Option<Self> {
        let x = 22. * (f64::from(i) + f64::from(j) * 0.5);
        let y = f64::from(j) * 11. * 3f64.sqrt();
        let far = x * x + y * y;
        (far < TOWER).then(|| Self {
            a: y.atan2(x) as f32,
            d: far.round(),
            x: x as f32,
            y: y as f32,
        })
    }
}

/// The comb's lattice, nearest first and round from the positive x axis within
/// a shell: `core.js`'s own table, built once because every frame reads it.
fn cups() -> &'static [Cup] {
    static CUPS: std::sync::LazyLock<Vec<Cup>> = std::sync::LazyLock::new(|| {
        let mut cups: Vec<Cup> = (-4..=4)
            .flat_map(|j| (-4..=4).filter_map(move |i| Cup::new(i, j)))
            .collect();
        cups.sort_by(|a, b| a.d.total_cmp(&b.d).then(a.a.total_cmp(&b.a)));
        cups
    });
    &CUPS
}

pub(super) fn plot(b: &Bench, g: &mut G) {
    let incubators = bays(b, PITCH, INCUBATORS);
    let Some(first) = incubators.first() else {
        return;
    };
    if incubators.len() == 1 {
        comb(b, g);
        return;
    }
    connectors(b, g, &incubators, 35f32.min(first.step * 0.17));
    for incubator in &incubators {
        rack(b, g, incubator, incubators.len());
    }
}

/// One incubator: the clutch of cups it holds, each a segmented jacket round a
/// warming cell, and the membrane that rings the whole tray.
fn rack(b: &Bench, g: &mut G, incubator: &super::support::Bay, incubators: usize) {
    let (cap, spacing) = clutch(incubators);
    let h = b.within((incubator.x, incubator.y), (incubator.step / 210.).min(1.));
    for j in 0..cap {
        let cup = cups()[j];
        let u = cup.x * spacing / 22.;
        let v = cup.y * spacing / 22.;
        let status = incubator.c.get(j);
        let wave = peak(
            0.07 * (f64::from(u * u + v * v)).sqrt() - 2. * f64::from(b.q) + incubator.i as f64,
        );
        let r = spacing * (0.463 + 0.021 * wave);
        let cell = polygon((u, v), r, 6, PI / 6.);
        h.path(
            g,
            &cell,
            if status.is_some() { 0.5 } else { 0.28 },
            if status.is_some() { 1.35 } else { 1. },
            Ink::Primary,
        );
        let Some(status) = status else {
            h.dot(g, (u, v), 2.5, 0.25, Ink::Primary);
            continue;
        };
        let tint = ink(status);
        h.fill(g, &cell, 0.12 + 0.08 * wave, tint);
        h.path(g, &cell, 0.6, 0.96, tint);
        mark(&h, g, (u, v), 0.43 * r, status, 1.);
        if status == AgentStatus::Working {
            h.arc(
                g,
                (u, v),
                0.88 * r,
                0.58 * b.load,
                1.46,
                Ink::Muted,
                Arc::of(j as f32 * 0.78 + b.q * 3., 1.7, 9),
            );
        }
        for orbit in 0..3 {
            h.arc(
                g,
                (u, v),
                0.75 * r,
                0.56,
                1.2,
                tint,
                Arc::of(
                    TAU * orbit as f32 / 3. + b.sway(incubator.i as f32, 2),
                    1.24,
                    8,
                ),
            );
        }
    }
    membrane(&h, g, incubator.i);
}

/// The living membrane that rings a tray rather than a box round the brood: six
/// arcs whose radius breathes on the loop, with a lamp at each seam and the
/// ticked run of dots the gap admits along it.
fn membrane(b: &Bench, g: &mut G, i: usize) {
    for j in 0..6 {
        let a = TAU * j as f32 / 6.;
        b.path(
            g,
            &sample(15, |t, _| {
                let seam = a + 0.94 * (t - 0.5);
                draw::polar(
                    0.,
                    0.,
                    92. + 3. * (6. * seam + 2. * b.q + i as f32).cos(),
                    seam,
                )
            }),
            0.43,
            1.2,
            Ink::Primary,
        );
        b.light(g, draw::polar(0., 0., 96., a), 4., 0.52, Ink::Muted);
    }
}

/// The comb as it is drawn when the gap holds one incubator: forty sites of the
/// lattice filled from the middle out, and the membrane round them.
fn comb(b: &Bench, g: &mut G) {
    for j in 0..40 {
        let cup = cups()[j];
        let status = b.c.slots().get(j).copied();
        let wave = peak(cup.d.sqrt() * 0.086 - 2. * f64::from(b.q));
        let r = 9.5 + 0.8 * wave * b.load;
        let cell = polygon((cup.x, cup.y), r, 6, PI / 6.);
        b.path(
            g,
            &cell,
            if status.is_some() { 0.55 } else { 0.24 },
            if status.is_some() { 1.24 } else { 0.88 },
            status.map_or(Ink::Primary, ink),
        );
        let Some(status) = status else {
            b.dot(g, (cup.x, cup.y), 1.8, 0.23, Ink::Primary);
            continue;
        };
        let tint = ink(status);
        b.path(g, &cell, 0.46, 0.82, Ink::Primary);
        b.fill(g, &cell, 0.11 + 0.1 * wave, tint);
        mark(b, g, (cup.x, cup.y), 4.7, status, 1.);
        if status == AgentStatus::Working {
            b.arc(
                g,
                (cup.x, cup.y),
                8.4,
                b.load * (0.2 + 0.37 * wave),
                1.6,
                Ink::Muted,
                Arc::of(cup.a + 3. * b.q, 2.2, 8),
            );
        }
        b.arc(
            g,
            (cup.x, cup.y),
            7.,
            0.48 * b.fine,
            1.12,
            tint,
            Arc::of(cup.a + b.sway(0.5, 3) * 1.65, 1.9, 8),
        );
    }
    for j in 0..6 {
        let a = TAU * j as f32 / 6.;
        b.path(
            g,
            &sample(24, |t, _| {
                let seam = a + (t - 0.5) * 0.92;
                draw::polar(
                    0.,
                    0.,
                    91. + 4. * (6. * seam).cos() + 2. * (2. * b.q + 6. * seam).sin(),
                    seam,
                )
            }),
            0.49,
            1.17,
            Ink::Primary,
        );
        b.light(g, draw::polar(0., 0., 96., a), 4., 0.57, Ink::Muted);
        g.part(Part::Hud, |g| {
            for k in -4..=4 {
                let seam = a + k as f32 * 0.062;
                b.dot(
                    g,
                    draw::polar(0., 0., 98. + 4. * (6. * seam).cos(), seam),
                    if k == 0 { 3. } else { 1.7 },
                    b.fine * 0.48,
                    Ink::Muted,
                );
            }
        });
    }
}
