//! Galley: a line of stockpots on a foundry tender's range, one dumpling in the
//! broth for each agent the fleet lists.
//!
//! Working agents heat the vats, so the boil rises and the bubbles multiply; a
//! blocked order lifts the lid off its pot. More space puts extra kettles on the
//! line and spreads the occupants between them, so each pot holds bigger
//! portions in smaller batches.

use super::super::draw::{self, G, Ink, Part};
use super::super::stage::{self, TAU, sample};
use super::bench::{Arc, Bench};
use super::support::{SIDES, bays, connectors, count, ink, mark, peak};
use spaceport_client::protocol::AgentStatus;

/// The most pots a line is given, and the pitch one is drawn at, in local units:
/// a roomier range buys another kettle rather than a bigger one.
const POTS: f32 = 9.;
const PITCH: f32 = 216.;

/// The narrowest a pot is drawn at its own scale: narrower than this it is
/// crowded, and its fittings would run into its neighbour's.
const FITTING: f32 = 199.;

/// The bubbles a still pot shows, before the boil adds the rest.
const BUBBLES: f32 = 12.;

pub(super) fn plot(b: &Bench, g: &mut G) {
    let pots = bays(b, PITCH, POTS);
    let span = (pots[0].step * 0.14).min(29.);
    connectors(b, g, &pots, span);
    for pot in &pots {
        let bench = b.within((pot.x, pot.y), (pot.step / FITTING).min(1.));
        kettle(&bench, g, pot);
    }
}

/// One stockpot: its tub, the handles and feet on it, the gauge and the vent, its
/// lid and the broth under it, and the dumplings its own agents are drawn as.
fn kettle(b: &Bench, g: &mut G, pot: &super::support::Bay) {
    let boil = b.load * 0.83 + 0.16;
    let tub = [
        (-76., -29.),
        (-76., 24.),
        (-68., 51.),
        (-49., 68.),
        (49., 68.),
        (68., 51.),
        (76., 24.),
        (76., -29.),
    ];
    b.fill(g, &tub, 0.072, Ink::Primary);
    b.path(g, &tub, 0.6, 1.76, Ink::Primary);
    fittings(b, g);
    b.line(g, (-56., 59.), (56., 59.), 0.37, 1.36, Ink::Primary);
    for k in -8..=8 {
        b.rect(
            g,
            (k as f32 * 6. - 1., 62.),
            (2., 3.),
            0.18 + b.load * 0.37 * peak(0.73 * f64::from(k) - 3. * f64::from(b.q)),
            Ink::Muted,
        );
    }
    let lid = lid(b, g, pot, boil);
    let _ = lid;
    broth(b, g, &tub, (pot, boil));
    for k in -7..=7 {
        let height = (4. + 13. * b.load) * (0.65 + 0.33 * (3. * b.q + 0.82 * k as f32).sin());
        b.rect(
            g,
            (6. * k as f32 - 1.5, 75.),
            (3., height),
            0.42,
            Ink::Muted,
        );
    }
    g.part(Part::Plate, |g| {
        b.line(g, (-64., 94.), (64., 94.), 0.46, 1.4, Ink::Primary);
    });
}

/// The handles, the feet, the gauge and the vent along one side of a pot.
fn fittings(b: &Bench, g: &mut G) {
    for s in SIDES {
        b.path(
            g,
            &[
                (s * 76., -21.),
                (s * 96., -21.),
                (s * 99., -15.),
                (s * 96., -9.),
                (s * 77., -9.),
            ],
            0.56,
            1.74,
            Ink::Muted,
        );
        b.path(
            g,
            &[
                (s * 65., 56.),
                (s * 82., 69.),
                (s * 82., 77.),
                (s * 54., 77.),
                (s * 54., 66.),
            ],
            0.39,
            1.24,
            Ink::Primary,
        );
        g.part(Part::Hud, |g| {
            for m in 0..6 {
                b.rect(
                    g,
                    (s * 70. - 1., m as f32 * 8. - 18.),
                    (if m % 2 == 1 { 2. } else { 4. }, 1.3),
                    0.44,
                    Ink::Primary,
                );
            }
        });
    }
    for s in SIDES {
        b.path(
            g,
            &[
                (s * 75., -6.),
                (s * 86., -6.),
                (s * 86., 31.),
                (s * 73., 47.),
            ],
            0.41,
            1.12,
            Ink::Primary,
        );
        g.part(Part::Hud, |g| {
            for z in 0..7 {
                b.line(
                    g,
                    (s * 79., z as f32 * 5.),
                    (s * 83., z as f32 * 5.),
                    0.45,
                    1.47,
                    Ink::Muted,
                );
            }
        });
        b.path(
            g,
            &[
                (s * 58., 59.),
                (s * 64., 58.),
                (s * 79., 38.),
                (s * 79., 9.),
            ],
            0.35,
            1.22,
            Ink::Primary,
        );
        b.dot(g, (s * 86., 30.), 3., 0.51, Ink::Muted);
    }
}

/// The pot's lid: the dome over the broth, the pressure valve that lifts off a
/// blocked order and the steam that escapes it.
fn lid(b: &Bench, g: &mut G, pot: &super::support::Bay, boil: f32) -> f32 {
    let blocked = pot.c.blocked() > 0;
    let lid = -34. - if blocked { 11. } else { 0. } - boil * (1. + (4. * b.q + pot.i as f32).sin());
    let dome = sample(26, |t, _| {
        (
            (t - 0.5) * 166.,
            lid - 18. * (t * core::f32::consts::PI).sin(),
        )
    });
    b.fill(g, &dome, 0.16, Ink::Primary);
    b.path(g, &dome, 0.57, 1.45, Ink::Primary);
    let inner: Vec<(f32, f32)> = dome.iter().map(|&(x, y)| (x * 0.82, y + 4.)).collect();
    b.path(g, &inner, 0.39, 0.84, Ink::Primary);
    for j in -4..=4 {
        b.rect(g, (j as f32 * 9., lid - 7.), (4., 2.), 0.45, Ink::Muted);
    }
    b.line(g, (-83., lid), (83., lid), 0.55, 2.35, Ink::Muted);
    b.path(
        g,
        &[
            (-14., lid - 18.),
            (-14., lid - 26.),
            (14., lid - 26.),
            (14., lid - 18.),
        ],
        0.57,
        1.52,
        Ink::Primary,
    );
    b.arc(
        g,
        (48., lid - 23.),
        8.,
        0.56,
        1.38,
        if blocked { Ink::Blocked } else { Ink::Primary },
        Arc::ring(36),
    );
    let needle = -2.5 + b.load * 2. + 0.16 * (3. * b.q).sin();
    b.line(
        g,
        (48., lid - 23.),
        draw::polar(48., lid - 23., 6., needle),
        0.6,
        1.55,
        Ink::Muted,
    );
    b.line(
        g,
        (48., lid - 14.),
        (48., lid - 11.),
        0.56,
        2.4,
        Ink::Primary,
    );
    for k in 0..4 {
        let steam = sample(18, |t, _| {
            (
                -45. + k as f32 * 7.
                    + (7. * t - 2. * b.q + k as f32).sin() * t * (4. + 6. * b.load),
                lid - 14. - 29. * t,
            )
        });
        b.path(g, &steam, 0.14 + b.load * 0.31, 1.24, Ink::Primary);
    }
    lid
}

/// The broth: the water line, the wash it fills the tub with, the bubbles the
/// boil raises and the dumplings the pot's own agents are drawn as.
fn broth(b: &Bench, g: &mut G, tub: &[(f32, f32)], (pot, boil): (&super::support::Bay, f32)) {
    let water = sample(32, |t, _| {
        (
            (t - 0.5) * 146.,
            -19. + boil
                * (3.6 * (t * 13. - 2. * b.q + pot.i as f32).sin()
                    + 2. * (23. * t + 3. * b.q).cos()),
        )
    });
    b.path(g, &water, 0.54, 1.3, Ink::Muted);
    let mut wash = water.clone();
    wash.extend(tub[1..tub.len() - 1].iter().rev().copied());
    b.fill(g, &wash, 0.084, Ink::Muted);
    for j in 0..BUBBLES as usize + (b.load * 26.).floor() as usize {
        let j = j as f32;
        let a = 2. * b.q + j * 2.42;
        let xx = (stage::hash(j as i32, 8) - 0.5) * 110.;
        let yy = 20. - 35. * a.sin();
        b.arc(
            g,
            (xx, yy),
            1.2 + 2. * stage::hash(j as i32, 13),
            stage::clamp(a.cos() * 2.) * 0.39 * boil,
            0.88,
            Ink::Muted,
            Arc::ring(9),
        );
    }
    dumplings(b, g, pot);
}

/// The dumplings in one pot: one for each of its own agents, laid out in rows
/// that reflow between the kettles as the room gives them space.
fn dumplings(b: &Bench, g: &mut G, pot: &super::support::Bay) {
    let total = pot.c.total();
    let cols = count(((total.max(1) as f32) * 1.74).sqrt() + 0.75, 1., 9.);
    let rows = (total as f32 / cols).ceil();
    for j in 0..total {
        let status = pot.c.get(j);
        let row = (j as f32 / cols).floor();
        let cx = ((j % cols as usize) as f32 - (cols.min(total as f32 - row * cols) - 1.) * 0.5)
            * 116.
            / cols;
        let beat = if status == Some(AgentStatus::Working) {
            3.
        } else {
            1.
        };
        let cy = -15. + (row + 0.5) * 71. / rows + (b.q * beat + j as f32).sin() * boil(b) * 2.5;
        let r = (50. / cols).min(31. / rows).min(11.);
        let round = draw::arc_points(cx, cy, r, 0., TAU, 14, 0.86);
        let Some(status) = status else { continue };
        b.fill(g, &round, 0.16, ink(status));
        b.path(g, &round, 0.35, 2., Ink::Primary);
        b.path(g, &round, 0.56, 1.26, ink(status));
        mark(b, g, (cx, cy), r * 0.52, status, 1.);
    }
}

/// The boil one pot is drawn at, in 0..1: a still range simmers rather than
/// standing cold.
fn boil(b: &Bench) -> f32 {
    b.load * 0.83 + 0.16
}
