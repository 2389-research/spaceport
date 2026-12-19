//! Cleavage: a faceted mineral turns inside a scanning frame, and a narrow band
//! of light marks the section plane where it actually crosses the surface.
//!
//! The control raises and lowers the plane. Each facet fills where it turns
//! toward the viewer and only outlines where it turns away, so the crystal reads
//! as solid, and the plane meets it in a lit cut that closes across the whole
//! figure.

use super::super::{
    draw::{G, Ink, Part, Sweep},
    stage::{TAU, hash},
};

/// The crystal's layers, from the base to the tip: each one's height and its
/// reach out from the axis.
const LAYERS: [(f32, f32); 6] = [
    (-120., 0.),
    (-63., 48.),
    (-19., 71.),
    (52., 61.),
    (89., 34.),
    (118., 0.),
];

/// The facets round each layer, and how far the crystal leans as it turns.
const FACETS: usize = 8;
const LEAN: f32 = 0.23;

/// The section plane's height: how far the loop swings it and how far the
/// control moves it, with the loop's own offset into the turn.
const SWING: f32 = 59.;
const THROW: f32 = 36.;
const TILT: f32 = 0.23;

/// The length the cut is drawn across, and how far the lamps sit out on it.
const BEAM: f32 = 95.;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    let cut = SWING * (q + TILT).sin() + THROW * m;
    for layer in 0..LAYERS.len() - 1 {
        for around in 0..FACETS {
            let base = corner(layer, around, q);
            let along = corner(layer, around + 1, q);
            let rise = corner(layer + 1, around, q);
            let onward = corner(layer + 1, around + 1, q);
            facet(g, [base, along, rise], around, layer, cut);
            facet(g, [along, rise, onward], around, layer, cut);
            if layer > 0 {
                g.dot((base[0], base[1]), 2.9, 0.55, Ink::Muted);
            }
        }
    }
    // The plane itself, seen at the same foreshortening as the frame, and the
    // two lamps that read its height on the beam.
    g.part(Part::Hud, |g| {
        g.arc(
            (0., cut),
            BEAM,
            Sweep::ring().squashed(0.135),
            0.56,
            1.02,
            Ink::Muted,
        );
        g.line((-BEAM, cut), (BEAM, cut), 0.46, 0.85, Ink::Muted);
        for side in [-1., 1.] {
            g.light((BEAM * side, cut), 6., 0.59, Ink::Muted);
        }
    });
    g.part(Part::Plate, |g| {
        g.corners((0., 0.), (201., 267.), 12., 0.46, Ink::Primary);
    });
}

/// A corner of the crystal at `layer`, `around` facets round its axis.
fn corner(layer: usize, around: usize, q: f32) -> [f32; 3] {
    let angle = around as f32 * TAU / FACETS as f32 + q + layer as f32 * LEAN;
    let (height, reach) = LAYERS[layer];
    let (sin, cos) = angle.sin_cos();
    let depth = reach * sin;
    [reach * cos + 0.17 * height, height - 0.31 * depth, depth]
}

/// One face of the crystal: filled while it turns toward the viewer and
/// outlined either way, with the lit segment where the plane crosses it.
fn facet(g: &mut G, face: [[f32; 3]; 3], around: usize, layer: usize, cut: f32) {
    let facing = (face[0][2] + face[1][2] + face[2][2]) / 3.;
    let outline: Vec<(f32, f32)> = face.iter().map(|&[x, y, _]| (x, y)).collect();
    if facing > 0. {
        let shade = 0.04 + 0.12 * hash(around as i32, layer as i32);
        g.path(&outline, shade, 0., Ink::Primary);
    }
    let mut closed = outline.clone();
    closed.push(outline[0]);
    g.path(
        &closed,
        if facing > 0. { 0.41 } else { 0.14 },
        0.91,
        Ink::Primary,
    );
    let mut crossed = Vec::with_capacity(2);
    for (k, from) in face.iter().enumerate() {
        let to = face[(k + 1) % 3];
        if (from[1] < cut) == (to[1] < cut) {
            continue;
        }
        let across = from[0] + ((to[0] - from[0]) * (cut - from[1])) / (to[1] - from[1]);
        crossed.push((across, cut));
    }
    if crossed.len() == 2 {
        g.ray(&crossed, 0.58, 1.63, Ink::Muted);
    }
}

#[cfg(test)]
mod tests;
