//! Regatta: a spread of foil sails catching the stellar wind, with the fleet's
//! marks up the mast.
//!
//! A gap is given as many vessels as its long axis holds, and each takes every
//! nth mark: a mast carries its own share of the crew rather than repeating a
//! neighbour's. The three sails share one tack, and more work bows their battens
//! further outward and tugs harder on their leeches, so a busy watch shows in
//! every seam of the rig at once.

use super::support::bays;
use crate::ambient::bench::{
    Bench, SIGN, Slice, dust, light, line, path, plate, sample, ticks, turn,
};
use crate::ambient::draw::{G, Ink};
use core::f64::consts::PI;

/// The local units a vessel is composed in: a bay narrower than this draws the
/// whole vessel smaller rather than cropping it.
const STATION: f64 = 207.;
/// The sails a spread is drawn as: the mainsail, the jib on the other side of
/// the mast, and the top sail above the tack.
const SAILS: usize = 3;
/// The battens across each sail, drawn at every step past the luff.
const BATTENS: usize = 10;
/// The seams down each sail, drawn at every step past the foot.
const SEAMS: usize = 8;
/// The fleet's marks the mast carries, in local units, from its foot to its head.
const MAST: f64 = 165.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    dust(g, bench, 120, 7);
    for bay in bays(bench, 237., 8) {
        let scale = 1f64.min((bay.step - 2.) / STATION);
        vessel(g, bench.inset((bay.x, bay.y), scale), bay.i, bay.marks);
    }
}

/// The stance one vessel is drawn in: the bay it belongs to and how far its
/// whole rig leans on that bay's own sway.
#[derive(Clone, Copy)]
struct Rig {
    /// The bay the vessel stands in.
    i: usize,
    /// The rig's lean in radians: every point of the vessel turns about the
    /// tack it is drawn on.
    lean: f64,
}

impl Rig {
    /// A local `at` carried into the vessel's own frame.
    fn at(self, at: (f64, f64)) -> (f64, f64) {
        let (sin, cos) = self.lean.sin_cos();
        (at.0 * cos - at.1 * sin, at.0 * sin + at.1 * cos)
    }
}

/// One vessel: its sails, the mast they hang from, the hull below it and the
/// bay's own marks up the mast.
fn vessel(g: &mut G, bench: Bench, i: usize, marks: Slice<'_>) {
    let (q, load) = (turn(g), bench.load());
    // Neighbouring vessels lean apart, so a flotilla never swings in step.
    let rig = Rig {
        i,
        lean: 0.12 * bench.sway(q, i as f64, 2),
    };
    for k in 0..SAILS {
        sail(g, bench, rig, k, q, load);
    }
    line(
        g,
        bench,
        rig.at((0., -97.)),
        rig.at((0., 91.)),
        0.6,
        1.89,
        Ink::Muted,
    );
    plate(
        g,
        bench,
        &[
            rig.at((-48., 66.)),
            rig.at((-17., 78.)),
            rig.at((26., 78.)),
            rig.at((49., 66.)),
        ],
        0.17,
        0.58,
        Ink::Primary,
        1.22,
    );
    for s in SIGN {
        path(
            g,
            bench,
            &[
                rig.at((s * 13., 74.)),
                rig.at((s * 7., 88.)),
                rig.at((s * 21., 84.)),
            ],
            0.47,
            1.,
            Ink::Muted,
        );
    }
    ticks(g, bench, marks, 2.3, |_, _, t, j| {
        rig.at((if j % 2 != 0 { 4. } else { -4. }, MAST * t - 89.))
    });
}

/// One sail: a triangular panel sharing the vessel's tack, its belly bowing out
/// with the wind in it.
fn sail(g: &mut G, bench: Bench, rig: Rig, k: usize, q: f64, load: f64) {
    // The jib hangs on the other side of the mast, and the top sail sits above
    // the tack rather than on it.
    let side = if k == 1 { -1. } else { 1. };
    let (x, y) = if k == 2 {
        (14., 16.)
    } else {
        (0., -88. + k as f64 * 22.)
    };
    let (height, width) = match k {
        0 => (134., 74.),
        1 => (121., 86.),
        _ => (55., 69.),
    };
    let ink = if k == 1 { Ink::Muted } else { Ink::Primary };
    // The sail's surface: `u` across it and `t` from the tack out to the leech.
    // The belly grows with the fleet's own load, and the leech carries the bay's
    // sway as it is pulled taut.
    let at = |u: f64, t: f64| {
        rig.at((
            x + side * (5. + width * t * u + width * 0.16 * load * (t * PI).sin() * (u * PI).sin()),
            y + height * t - (16. + 17. * load) * u * t
                + (u * PI).sin() * t * (6. + 6. * bench.sway(q, rig.i as f64 + k as f64, 2)),
        ))
    };
    let leech = sample(20, |t, _| at(t, 1.));
    let mut panel = vec![at(0., 0.), at(0., 1.)];
    panel.extend_from_slice(&leech[1..]);
    panel.push(at(1., 0.));
    plate(g, bench, &panel, 0.105, 0.6, ink, 1.22);
    for j in 1..BATTENS {
        path(
            g,
            bench,
            &sample(13, |t, _| at(j as f64 / 10., t)),
            0.31,
            1.,
            ink,
        );
    }
    for j in 1..SEAMS {
        path(
            g,
            bench,
            &sample(12, |u, _| at(u, j as f64 / 8.)),
            0.32,
            1.01,
            ink,
        );
    }
    line(
        g,
        bench,
        at(1., 1.),
        rig.at((0., 71.)),
        0.54,
        1.1,
        Ink::Primary,
    );
    light(g, bench, at(1., 1.), 5., 0.6, Ink::Muted);
}

#[cfg(test)]
mod tests;
