//! The pixels a styled icon draws.
//!
//! The system cannot style an alternate: it reaches the Dock as one flat
//! image. These functions make the approximation the style asks for from the
//! artwork's own lightness — one silhouette in the system accent over the
//! style's plate — so the shading survives while the hues do not. The styles
//! themselves come from [`super::appearance`]; nothing here reads the system.

use super::appearance::{Appearance, Style, Tone};
use image::{Rgba, RgbaImage};

/// The plate macOS 26 draws a dark-tone icon on.
const DARK_PLATE: [u8; 3] = [0x1c, 0x1c, 0x1e];
/// The plate a light-tone icon is drawn on.
const LIGHT_PLATE: [u8; 3] = [0xf2, 0xf2, 0xf7];
/// How far the dark tone pulls the artwork's colours toward its plate.
const DIMMED: f32 = 0.45;
/// How much of the accent a Clear icon shows: it reads as glass, so the plate
/// shows through the silhouette.
const THROUGH: f32 = 0.55;

/// The plate `appearance`'s tone draws on.
fn plate(tone: Tone) -> [u8; 3] {
    match tone {
        Tone::Light => LIGHT_PLATE,
        Tone::Dark => DARK_PLATE,
    }
}

/// `source` drawn for `appearance`, in the size and alpha it came in.
pub(super) fn styled(source: &RgbaImage, appearance: Appearance, accent: [u8; 3]) -> RgbaImage {
    if !appearance.recolours() {
        return source.clone();
    }
    let plate = plate(appearance.tone);
    let mut styled = source.clone();
    for pixel in styled.pixels_mut() {
        let Rgba([red, green, blue, alpha]) = *pixel;
        let colour = [red, green, blue];
        let drawn = match appearance.style {
            // The dark tone dims the artwork onto the plate it sits on.
            Style::Regular => towards(colour, plate, DIMMED),
            Style::Tinted => towards(plate, accent, lightness(colour)),
            Style::Clear => towards(plate, accent, lightness(colour) * THROUGH),
        };
        *pixel = Rgba([drawn[0], drawn[1], drawn[2], alpha]);
    }
    styled
}

/// `from` moved `part` of the way to `to`, channel by channel.
fn towards(from: [u8; 3], to: [u8; 3], part: f32) -> [u8; 3] {
    let channel = |from: u8, to: u8| {
        let moved = f32::from(from) + (f32::from(to) - f32::from(from)) * part;
        moved.clamp(0., 255.).round() as u8
    };
    [
        channel(from[0], to[0]),
        channel(from[1], to[1]),
        channel(from[2], to[2]),
    ]
}

/// How light `colour` reads, from 0 for black to 1 for white, weighted as the
/// sRGB primaries contribute to it.
fn lightness(colour: [u8; 3]) -> f32 {
    (0.2126 * f32::from(colour[0]) + 0.7152 * f32::from(colour[1]) + 0.0722 * f32::from(colour[2]))
        / 255.
}
