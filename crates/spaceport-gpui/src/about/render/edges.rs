//! The frame every Vector scene wears at its end: the two edge scales, the four
//! corner marks, and the score strips along the bottom edge.
//!
//! The band the strips occupy ([`score::BAND_TOP`] down to
//! [`score::BAND_BOTTOM`]) is the drawing's, not the chrome's: no geometry of
//! the scales or the corner marks reaches it, which is what keeps the note rows
//! readable across all ten scenes.

use super::Surface;
use super::palette::Ink;
use super::score::{self, Pitch};
use super::vector;

/// The two edge scales and their corner marks, in the primary ink: a tick every
/// ten units down each edge, longer every fifth, and a mark across each corner.
pub(in crate::about) fn scales(surface: &mut Surface, inks: &Ink) {
    for edge in 0..2 {
        let x = if edge == 1 { 780. } else { 20. };
        let side = if edge == 1 { -1. } else { 1. };
        for tick in 0..31 {
            let y = 61. + tick as f32 * 10.;
            let length = side * if tick % 5 == 0 { 6. } else { 2. };
            let alpha = if tick % 5 == 0 { 0.7 } else { 0.2 };
            vector::ln(surface, x, y, x + length, y, inks.primary, alpha);
        }
        for corner in 0..2 {
            let y = if corner == 1 { 398. } else { 26. };
            let reach = if corner == 1 { -10. } else { 10. };
            vector::ln(surface, x, y, x + side * 17., y, inks.primary, 0.74);
            vector::ln(surface, x, y, x, y + reach, inks.primary, 0.74);
        }
    }
}

/// The whole frame at `beat`: the scales, the corner marks and `scene`'s score
/// strips.
pub(in crate::about) fn edges(
    surface: &mut Surface,
    scene: usize,
    beat: f32,
    inks: &Ink,
    pitch: &Pitch,
) {
    scales(surface, inks);
    score::draw(surface, scene, beat, inks, pitch);
}
