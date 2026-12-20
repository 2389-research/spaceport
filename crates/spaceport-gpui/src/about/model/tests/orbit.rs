//! The one receiving geometry B1 has: the ring-gap remapping, the fade weights
//! and the interpolation `spec/geometry.json` and `tests/geometry.py` measure.
//!
//! The kit computes its own probes with analytic sine and cosine; the renderer
//! reads its phase tables instead, so every value here is held to the kit's own
//! within the half logical unit the review allows rather than to the bit.

use super::*;
use crate::about::model::{orbit, residue};
use crate::about::render::vector::Pos;

/// One probe of the kit's goldens: a point of the art and the age it is measured
/// at, with the band, the orbit and the position the kit's analytic geometry puts
/// there.
struct Probe {
    age: f64,
    band: i32,
    channel: u8,
    position: (f32, f32),
    target: (f32, f32),
    x: f32,
    y: f32,
}

/// `spec/geometry.json`'s `proposed_B1.probes`, verbatim: four points of the art
/// at five ages each, from the frame they were saved to the second they are
/// retired.
const PROBES: [Probe; 20] = [
    Probe {
        age: 0.,
        band: 0,
        channel: 0,
        position: (0., 0.),
        target: (575.57, 167.56),
        x: 0.,
        y: 0.,
    },
    Probe {
        age: 0.4,
        band: 0,
        channel: 0,
        position: (288., 86.09),
        target: (575.99, 172.17),
        x: 0.,
        y: 0.,
    },
    Probe {
        age: 0.8,
        band: 0,
        channel: 0,
        position: (575.05, 177.08),
        target: (575.05, 177.08),
        x: 0.,
        y: 0.,
    },
    Probe {
        age: 3.,
        band: 0,
        channel: 0,
        position: (546.37, 207.68),
        target: (546.37, 207.68),
        x: 0.,
        y: 0.,
    },
    Probe {
        age: 6.,
        band: 0,
        channel: 0,
        position: (455.69, 249.2),
        target: (455.69, 249.2),
        x: 0.,
        y: 0.,
    },
    Probe {
        age: 0.,
        band: 14,
        channel: 1,
        position: (120., 306.82),
        target: (558.9, 232.56),
        x: 0.15,
        y: 0.681_818,
    },
    Probe {
        age: 0.4,
        band: 14,
        channel: 1,
        position: (329.42, 274.26),
        target: (538.84, 241.71),
        x: 0.15,
        y: 0.681_818,
    },
    Probe {
        age: 0.8,
        band: 14,
        channel: 1,
        position: (517.34, 250.54),
        target: (517.34, 250.54),
        x: 0.15,
        y: 0.681_818,
    },
    Probe {
        age: 3.,
        band: 14,
        channel: 1,
        position: (383.83, 289.54),
        target: (383.83, 289.54),
        x: 0.15,
        y: 0.681_818,
    },
    Probe {
        age: 6.,
        band: 14,
        channel: 1,
        position: (217.78, 302.76),
        target: (217.78, 302.76),
        x: 0.15,
        y: 0.681_818,
    },
    Probe {
        age: 0.,
        band: 18,
        channel: 2,
        position: (200., 327.27),
        target: (418.98, 287.71),
        x: 0.25,
        y: 0.727_273,
    },
    Probe {
        age: 0.4,
        band: 18,
        channel: 2,
        position: (294.01, 311.05),
        target: (388.02, 294.82),
        x: 0.25,
        y: 0.727_273,
    },
    Probe {
        age: 0.8,
        band: 18,
        channel: 2,
        position: (357.23, 300.81),
        target: (357.23, 300.81),
        x: 0.25,
        y: 0.727_273,
    },
    Probe {
        age: 3.,
        band: 18,
        channel: 2,
        position: (208.65, 310.84),
        target: (208.65, 310.84),
        x: 0.25,
        y: 0.727_273,
    },
    Probe {
        age: 6.,
        band: 18,
        channel: 2,
        position: (134.25, 263.04),
        target: (134.25, 263.04),
        x: 0.25,
        y: 0.727_273,
    },
    Probe {
        age: 0.,
        band: 18,
        channel: 3,
        position: (640., 347.73),
        target: (464.26, 117.68),
        x: 0.8,
        y: 0.772_727,
    },
    Probe {
        age: 0.4,
        band: 18,
        channel: 3,
        position: (568.66, 230.57),
        target: (497.32, 113.41),
        x: 0.8,
        y: 0.772_727,
    },
    Probe {
        age: 0.8,
        band: 18,
        channel: 3,
        position: (528.73, 110.79),
        target: (528.73, 110.79),
        x: 0.8,
        y: 0.772_727,
    },
    Probe {
        age: 3.,
        band: 18,
        channel: 3,
        position: (650.59, 126.37),
        target: (650.59, 126.37),
        x: 0.8,
        y: 0.772_727,
    },
    Probe {
        age: 6.,
        band: 18,
        channel: 3,
        position: (616.99, 209.34),
        target: (616.99, 209.34),
        x: 0.8,
        y: 0.772_727,
    },
];

/// Every probe lands where the kit's analytic geometry puts it, within the half
/// logical unit the review allows, in the band the kit names.
#[test]
fn the_probes_land_where_the_kits_geometry_puts_them() {
    for probe in &PROBES {
        let at = Point {
            x: probe.x,
            y: probe.y,
        };
        let landed = orbit::orbit(at, probe.channel, probe.age);
        assert_eq!(
            landed.band, probe.band,
            "channel {} at {} s: band",
            probe.channel, probe.age
        );
        for (what, found, want) in [
            ("target", landed.target, probe.target),
            ("position", landed.position, probe.position),
        ] {
            assert!(
                (found.x - want.0).abs() < 0.5 && (found.y - want.1).abs() < 0.5,
                "channel {} at {} s: {what} is {found:?}, not {want:?}",
                probe.channel,
                probe.age
            );
        }
    }
}

/// The kit's synthetic probe: a point at the art's own top left, on the first
/// channel, at age zero, targets (575.57, 167.56) before any interpolation — and
/// the position it is drawn at is still the point it was saved from, because it
/// has not started to travel.
#[test]
fn the_synthetic_probe_targets_the_kits_own_point() {
    let landed = orbit::orbit(Point { x: 0., y: 0. }, 0, 0.);
    assert!((landed.target.x - 575.57).abs() < 0.5, "target x");
    assert!((landed.target.y - 167.56).abs() < 0.5, "target y");
    assert_eq!(landed.position, Pos { x: 0., y: 0. });
}

/// The rows the ring plane leaves out fold into the band on the point's own side
/// of the gap: the kit's four anchors give bands 0, 14, 18 and 18, and no height
/// of the art answers with an omitted row.
#[test]
fn the_omitted_rows_fold_into_their_neighbours() {
    assert_eq!(orbit::band(0.), 0);
    assert_eq!(orbit::band(15. / 22.), 14);
    assert_eq!(orbit::band(16. / 22.), 18);
    assert_eq!(orbit::band(17. / 22.), 18);
    for step in 0..=1000 {
        let y = step as f32 / 1000.;
        let band = orbit::band(y);
        assert!(
            !(15..=17).contains(&band),
            "y {y} fell into the ring plane's gap at band {band}"
        );
        assert!((0..=22).contains(&band), "y {y} left the plane at {band}");
    }
}

/// The decay the PRD sets: the newest batch peaks at .24, the one behind it at
/// .12 and the third at .06; the newest is .06 at three seconds; and all three
/// are gone at six.
#[test]
fn the_fade_weights_are_the_kits() {
    assert_eq!(
        [
            residue::fade(0, 0.),
            residue::fade(1, 0.),
            residue::fade(2, 0.),
        ],
        [0.24, 0.12, 0.06]
    );
    for (rank, want) in [(0, 0.06), (1, 0.03), (2, 0.015)] {
        let fade = residue::fade(rank, 3.);
        assert!((fade - want).abs() < 1e-6, "rank {rank} at 3 s: {fade}");
    }
    assert_eq!(residue::fade(0, 6.), 0.);
    assert_eq!(residue::fade(1, 6.), 0.);
    assert_eq!(residue::fade(2, 6.), 0.);
}

/// Between the point it was saved from and its orbit a residue travels along
/// `u²(3 − 2u)`: half way at half the arrival, on its orbit at the arrival, and
/// still turning with the ring after it.
#[test]
fn a_point_eases_from_where_it_was_saved_onto_its_orbit() {
    let at = Point { x: 0.15, y: 0.68 };
    let saved = Pos {
        x: 800. * at.x,
        y: 450. * at.y,
    };
    let half = orbit::orbit(at, 1, 0.4);
    assert!((half.position.x - (saved.x + half.target.x) / 2.).abs() < 1e-3);
    assert!((half.position.y - (saved.y + half.target.y) / 2.).abs() < 1e-3);
    let arrived = orbit::orbit(at, 1, 0.8);
    assert!((arrived.position.x - arrived.target.x).abs() < 1e-3);
    assert!((arrived.position.y - arrived.target.y).abs() < 1e-3);
    let later = orbit::orbit(at, 1, 5.);
    assert_ne!(later.target, arrived.target, "the orbit stopped turning");
}
