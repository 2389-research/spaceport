//! Xenotype: a scan plane moves through a translucent four-winged specimen, and
//! each membrane lights where it intersects the plane.
//!
//! Every membrane point comes through one projection, so a change of span
//! widens both wings around their common spine and the scan's excitation stays
//! on the surface it is cutting.

use super::super::{
    draw::{G, Ink, Part, Sweep},
    stage::{TAU, pulse, sample},
};
use core::f32::consts::PI;

/// The rules the specimen is measured against, either side of the spine.
const RULES: i32 = 5;
/// The membranes a side carries: the long outer pair and the short inner pair.
const MEMBRANES: usize = 2;
/// The ribs across a membrane, and the stations sampled along one.
const RIBS: usize = 22;
const STATIONS: usize = 26;
/// The stations across a rib, where its nodes sit.
const NODES: usize = 10;
/// The nodes carried on each rib.
const NODES_PER_RIB: usize = 4;
/// The rings up the spine.
const RINGS: i32 = 23;
/// The tendons from the spine out to each wing's tip.
const TENDONS: usize = 5;
/// The trailing ribbons hanging under each wing.
const RIBBONS: usize = 4;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    // The scan plane's height through the specimen, and the spread of a wing.
    let scan = 106. * (q + 0.34).sin();
    let spread = 0.89 + 0.12 * m;
    g.part(Part::Plate, rules);
    membranes(g, q, spread, scan);
    rings(g, scan);
    scan_plane(g, scan);
}

/// The measurement rules: the rows across the specimen and the columns down
/// it, both faint enough to sit under the figure.
fn rules(g: &mut G) {
    for k in -RULES..=RULES {
        let k = k as f32;
        g.line((-89., 24. * k), (89., 24. * k), 0.125, 0.61, Ink::Primary);
        g.line((16. * k, -132.), (16. * k, 132.), 0.085, 0.62, Ink::Primary);
    }
}

/// Both sides of the specimen: the ribs across each membrane, the stations
/// along them and the nodes where the scan excites the surface, then the
/// tendons, the crest and the trailing ribbons that give each wing its length.
fn membranes(g: &mut G, q: f32, spread: f32, scan: f32) {
    for side in [-1f32, 1.] {
        for pair in 0..MEMBRANES {
            for n in 0..RIBS {
                let rib = n as f32 / RIBS as f32;
                let across: Vec<(f32, f32)> =
                    sample(STATIONS, |f, _| membrane(side, spread, q, pair, f, rib));
                g.path(
                    &across,
                    0.17 + 0.19 * (5. * rib).cos().powf(4.),
                    if n % 5 == 0 { 1.18 } else { 0.64 },
                    Ink::Primary,
                );
            }
            for n in 1..RIBS {
                let rib = n as f32 / RIBS as f32;
                let along: Vec<(f32, f32)> =
                    sample(NODES, |f, _| membrane(side, spread, q, pair, rib, f));
                g.path(&along, 0.21, 0.65, Ink::Primary);
                for l in 0..NODES_PER_RIB {
                    let at = membrane(side, spread, q, pair, rib, (l as f32 + 0.5) / 4.);
                    // How near the scan plane this node sits.
                    let near = pulse((at.1 - scan) / 14.);
                    g.dot(
                        at,
                        1.31 + 1.64 * near,
                        0.25 + 0.35 * near,
                        if n % 6 == 0 { Ink::Muted } else { Ink::Primary },
                    );
                }
            }
        }

        for i in 0..TENDONS {
            let j = i as f32 - 2.;
            g.path(
                &[
                    project(side, spread, q, 6., 10. * j),
                    project(side, spread, q, 26. + 4. * j, 17. * j),
                    project(side, spread, q, 47. + 9. * j, 24. * j + 9.),
                    project(
                        side,
                        spread,
                        q,
                        66. + 3. * j,
                        28. * j + 30. + 7. * (q + i as f32).sin(),
                    ),
                ],
                0.45,
                0.97,
                Ink::Primary,
            );
        }

        let crest: Vec<(f32, f32)> = sample(27, |f, _| {
            project(
                side,
                spread,
                q,
                3. + 32. * f + 10. * (4. * f).sin(),
                -46. - 87. * f + 6. * (q * 2. + f * 3.).sin(),
            )
        });
        g.path(&crest, 0.51, 0.99, Ink::Primary);

        for j in 0..RIBBONS {
            let j = j as f32;
            let ribbon: Vec<(f32, f32)> = sample(28, |f, _| {
                project(
                    side,
                    spread,
                    q,
                    2. + f * (14. + j * 5. + 7. * (q * 2. + f * 6. + j).sin()),
                    30. + f * (111. - j * 6.),
                )
            });
            g.path(&ribbon, 0.5 - j * 0.067, 0.9, Ink::Primary);
        }
    }
}

/// The rings up the spine, each one brighter where it meets the scan plane.
fn rings(g: &mut G, scan: f32) {
    for j in 0..RINGS {
        let v = j as f32 * 5. - 53.;
        let b = 2. + 11. * pulse((v + 13.) / 30.) + 5. * pulse((v - 30.) / 26.);
        g.arc(
            (0., v),
            b,
            Sweep::of(0., TAU).squashed(0.47),
            0.31 + 0.25 * pulse((v - scan) / 23.),
            1.,
            if j % 4 == 0 { Ink::Muted } else { Ink::Primary },
        );
    }
}

/// The scan plane itself: the beam across the specimen, the two lamps on its
/// edge, the brackets at each corner and the glyphs beside them.
fn scan_plane(g: &mut G, scan: f32) {
    g.ray(&[(-92., scan), (92., scan)], 0.6, 1.1, Ink::Muted);

    for side in [-1f32, 1.] {
        g.light((87. * side, scan), 7., 0.58, Ink::Muted);
        g.light((7. * side, -37.), 5., 0.55, Ink::Muted);
        g.part(Part::Plate, |g| {
            g.corners((67. * side, 110.), (30., 28.), 5., 0.45, Ink::Primary);
        });
        g.part(Part::Hud, |g| {
            g.rune(
                (67. * side, 110.),
                8.,
                side as i32 + 4,
                0.55,
                Ink::Primary,
                0.,
            );
        });
    }
    g.part(Part::Plate, |g| {
        g.corners((0., 0.), (186., 262.), 12., 0.45, Ink::Primary);
    });
}

/// A point on membrane `pair` (`0` the long outer one, `1` the short inner one)
/// at `f` along the specimen and `l` across the wing, projected into the panel.
fn membrane(side: f32, spread: f32, q: f32, pair: usize, f: f32, l: f32) -> (f32, f32) {
    let swell = (f * PI).sin().max(0.).powf(0.72);
    let x = 5.
        + f * (if pair == 1 { 48. } else { 85. })
        + swell * (l - 0.5) * (if pair == 1 { 47. } else { 43. });
    let v = (if pair == 1 { 6. } else { -21. })
        + f * (if pair == 1 { 77. } else { -65. })
        + swell * (l - 0.43) * (if pair == 1 { 19. } else { 72. })
        + f * 11. * (q * 2. + pair as f32 + 0.4 * l).sin();
    project(side, spread, q, x, v)
}

/// A point `x` along the specimen and `v` across it, spread by `spread` and
/// mirrored by `side`, with both wings swaying on the loop's clock.
fn project(side: f32, spread: f32, q: f32, x: f32, v: f32) -> (f32, f32) {
    (
        side * x * spread * (0.98 + 0.055 * (q * 2. + v * 0.013).cos()),
        v + 3. * (q + v * 0.02).sin(),
    )
}

#[cfg(test)]
mod tests;
