//! The palettes a scene is drawn in: the ten families, the reduction to Mono
//! and Tint, the dark tint lift and the Pixel recolour. Every expected colour
//! is the one the dev kit's own C resolves for the same scene and flags.

use super::*;
use crate::about::session::Palette;

/// A tint dark enough to be lifted on a dark stage: `0x9a3f6d` is .36 by the
/// kit's own luminance.
const DARK: u32 = 0x9a3f6d;

fn packed(colour: Rgba) -> u32 {
    (u32::from(colour[0]) << 16) | (u32::from(colour[1]) << 8) | u32::from(colour[2])
}

#[test]
fn full_colour_on_a_dark_stage_is_the_family_itself() {
    let ink = palette::Ink::resolve(0, Palette::FullColor, false, false, DARK);
    assert_eq!(packed(ink.ground), 0x1e242b);
    assert_eq!(packed(ink.front), 0xe8eee9);
    assert_eq!(packed(ink.primary), 0x76dfd5);
    assert_eq!(packed(ink.hot), 0xffbe73);
    assert_eq!(packed(ink.third), 0xfa8584);
    assert_eq!(packed(ink.tint), DARK);
}

/// Each scene draws on its own ground, and an id past the table reads the
/// first family rather than running off it.
#[test]
fn every_scene_has_its_own_family() {
    let grounds: Vec<u32> = (0..10)
        .map(|scene| {
            packed(palette::Ink::resolve(scene, Palette::FullColor, false, false, DARK).ground)
        })
        .collect();
    assert_eq!(grounds[0], 0x1e242b);
    assert_eq!(grounds[4], 0x2a2322);
    assert_eq!(grounds[9], 0x192628);
    let mut sorted = grounds.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 10, "{grounds:02x?}");
    let past = palette::Ink::resolve(10, Palette::FullColor, false, false, DARK);
    let first = palette::Ink::resolve(0, Palette::FullColor, false, false, DARK);
    assert_eq!(past, first);
}

/// A light stage has its own ground and ink, and dims what it draws so the
/// family's own colours do not shout off a near-white panel.
#[test]
fn a_light_stage_has_its_own_ground_and_dims_its_inks() {
    let ink = palette::Ink::resolve(0, Palette::FullColor, true, false, DARK);
    assert_eq!(packed(ink.ground), 0xf2f2ee);
    assert_eq!(packed(ink.front), 0x191c22);
    assert_eq!(packed(ink.primary), 0x457a77);
    assert_eq!(packed(ink.hot), 0x8b6945);
    assert_eq!(packed(ink.third), 0x884c4e);
}

/// Mono and Tint take the night ground and blend the front or the tint over it
/// by the ink's own luminance. Two inks of the same brightness reduce to the
/// same grey, which is what `0.25R + 0.62G + 0.13B` is for.
#[test]
fn a_reduced_palette_blends_by_the_ink_s_luminance() {
    let mono = palette::Ink::resolve(0, Palette::Mono, false, false, DARK);
    assert_eq!(packed(mono.ground), 0x202127);
    assert_eq!(packed(mono.primary), 0xc7cdc9);
    assert_eq!(packed(mono.hot), 0xc7cdc9);
    assert_eq!(packed(mono.third), 0xb6bbb9);
    let tint = palette::Ink::resolve(0, Palette::Tint, false, false, DARK);
    assert_eq!(packed(tint.primary), 0x9d6783);
    assert_eq!(packed(tint.third), 0x906079);
}

/// The lift is .54 of the kit's luminance: a tint below it is mixed toward
/// white on a dark stage so the marks stay visible on charcoal, and one above
/// it is left as the reader picked it.
#[test]
fn a_dark_tint_is_lifted_and_a_bright_one_is_left() {
    // A step either side of .54: 0x888888 is .533, 0x8a8a8a is .541.
    let below = palette::Ink::resolve(0, Palette::Tint, false, false, 0x888888);
    assert_eq!(packed(below.tint), 0x898989);
    let above = palette::Ink::resolve(0, Palette::Tint, false, false, 0x8a8a8a);
    assert_eq!(packed(above.tint), 0x8a8a8a);
    let dark = palette::Ink::resolve(0, Palette::Tint, false, false, DARK);
    assert_eq!(packed(dark.tint), 0xb57595);
    // A light stage is near white already, so its tint is not lifted...
    let on_light = palette::Ink::resolve(0, Palette::Tint, true, false, DARK);
    assert_eq!(packed(on_light.tint), DARK);
    // ...unless the drawing is the Pixel raster, which sits on charcoal
    // whatever the panel behind it.
    let on_pixel = palette::Ink::resolve(0, Palette::Tint, true, true, DARK);
    assert_eq!(packed(on_pixel.tint), 0xb57595);
}

/// Mono is the app's own greys, not the reader's colour: two tints resolve to
/// the same three inks.
#[test]
fn mono_ignores_the_reader_s_tint() {
    let cool = palette::Ink::resolve(0, Palette::Mono, false, false, 0x102030);
    let warm = palette::Ink::resolve(0, Palette::Mono, false, false, 0xf0f0f0);
    assert_eq!(cool.primary, warm.primary);
    assert_eq!(cool.hot, warm.hot);
    assert_eq!(cool.third, warm.third);
    assert_eq!(packed(cool.primary), 0xc7cdc9);
}

/// The Pixel raster keeps its night ground and recolours the finished picture
/// after the logo: the ground at the picture's own luminance, lifted 1.37
/// times and clamped. Full colour leaves the picture as it is.
#[test]
fn a_pixel_picture_is_recoloured_after_the_logo() {
    let tint = palette::Ink::resolve(0, Palette::Tint, false, true, DARK);
    let night = [0x18, 0x14, 0x17, 0xff];
    let white = [0xff, 0xff, 0xff, 0xff];
    assert_eq!(packed(tint.recolour(white)), 0xb57595, "the lifted tint");
    assert_eq!(packed(tint.recolour([0, 0, 0, 0xff])), packed(night));
    assert_eq!(packed(tint.recolour([0x80, 0x80, 0x80, 0xff])), 0x83566d);
    let mono = palette::Ink::resolve(0, Palette::Mono, false, true, DARK);
    assert_eq!(packed(mono.recolour(white)), 0xf7f7f7);
    let full = palette::Ink::resolve(0, Palette::FullColor, false, true, DARK);
    assert_eq!(
        full.recolour([0x12, 0x34, 0x56, 0xff]),
        [0x12, 0x34, 0x56, 0xff]
    );
}

/// The inks a scene draws with are opaque, whatever the stage.
#[test]
fn every_ink_is_opaque() {
    for scene in 0..10 {
        for mode in [Palette::FullColor, Palette::Mono, Palette::Tint] {
            for light in [false, true] {
                let ink = palette::Ink::resolve(scene, mode, light, false, DARK);
                for colour in [
                    ink.front,
                    ink.ground,
                    ink.hot,
                    ink.primary,
                    ink.third,
                    ink.tint,
                ] {
                    assert_eq!(colour[3], 0xff, "{scene} {mode:?} {light}");
                }
            }
        }
    }
}

/// The dark lift is a blend toward `#f8f8f8` by how far below .54 the tint is,
/// so a darker pick is lifted further and the whole pick stays in hue.
#[test]
fn the_lift_moves_a_darker_tint_further() {
    let darker = palette::Ink::resolve(0, Palette::Tint, false, false, 0x102030);
    let middling = palette::Ink::resolve(0, Palette::Tint, false, false, DARK);
    assert_eq!(packed(darker.tint), 0x828a92);
    assert_eq!(packed(middling.tint), 0xb57595);
    // A tint already lifted toward white is no darker than it was, and the
    // pick keeps its own channel order.
    assert!(packed(darker.tint) > 0x10_20_30);
}
