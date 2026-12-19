//! Shipwright: an exploded plan drawing of a survey craft. The hull holds the
//! centreline while the paired structures slide out along their guides, so the
//! separation reads as an inspection of the interfaces between them.
//!
//! The control sets how far the parts travel. The loop rocks them in and out
//! around that setting, and every part keeps its registration marks on the
//! guide it left.

use super::super::draw::{G, Ink, Part, Sweep};

/// How far the parts are pulled apart with the control at its middle, before
/// the loop's own travel is added.
const SEPARATION: f32 = 7.;

/// The travel the loop gives the parts, in local pixels, and the share the
/// control adds on top.
const SWING: f32 = 12.;
const REACH: f32 = 6.;

/// The plan grid's rules: the long horizontals and the closer verticals.
const RULES: f32 = 19.;
const STAVES: f32 = 13.;

/// The hull's outline, from the nose down the flank to the tail, in the local
/// units of the craft's own plan.
const HULL: [(f32, f32); 7] = [
    (0., -126.),
    (8., -85.),
    (12., -25.),
    (18., 7.),
    (14., 73.),
    (6., 93.),
    (0., 90.),
];

/// The inner spine, which stays with the hull and carries the muted ink.
const SPINE: [(f32, f32); 4] = [(0., -94.), (5., -52.), (4., -28.), (0., -23.)];

/// The thruster bank between the hull and the outermost surfaces, and the
/// register of plates down its flank.
const BANK: [(f32, f32); 5] = [(16., -50.), (22., -36.), (27., 55.), (24., 79.), (17., 79.)];

/// The swept fin, the tail plane behind it and the strut that braces the bank.
const FIN: [(f32, f32); 4] = [(27., -26.), (61., 48.), (62., 68.), (28., 41.)];
const TAIL: [(f32, f32); 4] = [(28., 53.), (51., 76.), (37., 76.), (27., 66.)];
const STRUT: [(f32, f32); 3] = [(29., -15.), (52., 42.), (30., 26.)];

pub(super) fn plot(g: &mut G) {
    let separation = SEPARATION + SWING * (1. + g.q.sin()) + REACH * g.m;
    g.part(Part::Plate, guides);
    for side in [-1., 1.] {
        parts(g, side, separation);
    }
    // The seal at the middle of the drawing, squashed to the plan's own
    // foreshortening, and the frame every sheet is drawn inside.
    g.arc(
        (0., 22.),
        9.,
        Sweep::ring().squashed(0.91),
        0.51,
        1.,
        Ink::Muted,
    );
    g.part(Part::Plate, |g| {
        g.corners((0., 0.), (200., 268.), 11., 0.45, Ink::Primary);
    });
}

/// The drafting grid the plan is laid out on: horizontals the length of the
/// sheet and verticals between them, so each part can be read against its own
/// offset.
fn guides(g: &mut G) {
    for j in -6..=6 {
        let y = j as f32 * RULES;
        g.line((-91., y), (91., y), 0.109, 0.71, Ink::Primary);
    }
    for i in -7..=7 {
        let x = i as f32 * STAVES;
        g.line((x, -117.), (x, 117.), 0.093, 0.73, Ink::Primary);
    }
}

/// One side of the craft: the parts at their offsets, then the marks that
/// follow them out — the plate register, the braces, the tie lines to the hull,
/// the serial glyph and the thruster's lamp.
fn parts(g: &mut G, side: f32, separation: f32) {
    let bank = separation * 0.39;
    part(g, side, 0., &HULL, Ink::Primary);
    part(g, side, 0., &SPINE, Ink::Muted);
    part(g, side, bank, &BANK, Ink::Primary);
    part(g, side, separation, &FIN, Ink::Primary);
    part(g, side, separation, &TAIL, Ink::Muted);
    part(g, side, separation, &STRUT, Ink::Primary);
    for tick in 0..13 {
        let shift = tick as f32 * 6.;
        let ink = if tick % 3 == 0 {
            Ink::Muted
        } else {
            Ink::Primary
        };
        g.line(
            (3. * side, -18. + shift),
            (11. * side, -12. + shift),
            0.36,
            0.92,
            ink,
        );
    }
    for plate in 0..7 {
        g.part(Part::Hud, |g| {
            g.rect(
                (side * (21. + bank) - 2., 46. + plate as f32 * 4.),
                (4.4, 1.82),
                0.57,
                Ink::Muted,
            );
        });
    }
    for brace in 0..5 {
        let step = brace as f32;
        g.part(Part::Hud, |g| {
            g.line(
                (side * (separation + 29.), step * 5. + 25.),
                (side * (separation + 37. + step * 3.), step * 6. + 33.),
                0.47,
                0.91,
                Ink::Primary,
            );
        });
    }
    g.part(Part::Hud, |g| {
        for at in [-19., 30., 67.] {
            g.line(
                (13. * side, at),
                ((28. + separation) * side, at),
                0.57,
                0.82,
                Ink::Muted,
            );
        }
    });
    g.part(Part::Hud, |g| {
        g.path(
            &[
                (side * (separation + 44.), 15.),
                (side * 81., -34.),
                (side * 81., -77.),
                (side * 57., -77.),
            ],
            0.44,
            0.9,
            Ink::Muted,
        );
        g.rune(
            (side * 50., -77.),
            5.4,
            7 + side as i32,
            0.53,
            Ink::Muted,
            0.,
        );
    });
    let lamp = side * (21. + bank);
    g.ray(
        &[(lamp, 82.), (lamp, 92. + 10. * (2. * g.q).sin())],
        0.54,
        1.72,
        Ink::Muted,
    );
    g.light((lamp, 82.), 5., 0.5, Ink::Muted);
}

/// One part of the drawing, `offset` out from the centreline on `side`: a
/// faint fill so its face reads as a panel, then the closed outline over it.
fn part(g: &mut G, side: f32, offset: f32, shape: &[(f32, f32)], ink: Ink) {
    let mut outline: Vec<(f32, f32)> = shape
        .iter()
        .map(|&(x, y)| ((offset + x) * side, y))
        .collect();
    g.path(&outline, 0.105, 0., ink);
    outline.push(outline[0]);
    g.path(&outline, 0.57, 1.23, ink);
}

#[cfg(test)]
mod tests;
