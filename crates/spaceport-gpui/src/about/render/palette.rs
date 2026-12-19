//! The palettes a scene is drawn in: the ten families the kit ships, and the
//! reduction to Mono and Tint that carries the whole drawing with it.
//!
//! Each family is a ground and three inks — the primary, the hot accent and the
//! third — and field.c resolves them per frame rather than per scene, because
//! the reduction and the light stage both change them:
//!
//! - **Full color** draws each ink as it is, and only a light stage dims it.
//! - **Mono** lays the high-contrast foreground over the ground, reaching
//!   further the brighter the ink it replaces.
//! - **Tint** does the same with the reader's own colour, which is lifted
//!   toward white first when its luminance is below .54 and the stage is dark
//!   or Pixel, so the marks stay visible on charcoal.
//!
//! The Pixel raster keeps its night ground and recolours the finished picture
//! after the logo is stamped, at the picture's own luminance.
//!
//! Luminance here is the kit's `0.25R + 0.62G + 0.13B` on normalised channels.
//! It is not [`crate::contrast::luminance`], the perceptual measure the app inks
//! text with; the two are different sums and neither replaces the other.

use super::{Rgba, blend, math};
use crate::about::session::Palette;

/// One scene's family, as field.c's `family[]` carries it: the ground it is
/// drawn on and the three inks it is drawn with.
#[derive(Clone, Copy, Debug)]
struct Family {
    ground: u32,
    hot: u32,
    primary: u32,
    third: u32,
}

/// The ten families, in the kit's creation order, which is the renderer id a
/// scene is drawn by.
const FAMILY: [Family; 10] = [
    Family {
        ground: 0x1e242b,
        hot: 0xffbe73,
        primary: 0x76dfd5,
        third: 0xfa8584,
    },
    Family {
        ground: 0x22232d,
        hot: 0xf1a2c3,
        primary: 0xaab8ff,
        third: 0x69e3dc,
    },
    Family {
        ground: 0x192723,
        hot: 0xf6cb78,
        primary: 0x92e3a5,
        third: 0x6be7d3,
    },
    Family {
        ground: 0x222430,
        hot: 0xf6a2a7,
        primary: 0x96bef8,
        third: 0x8de0e0,
    },
    Family {
        ground: 0x2a2322,
        hot: 0xff746f,
        primary: 0xffaf67,
        third: 0xffdb92,
    },
    Family {
        ground: 0x1c272a,
        hot: 0xef9dce,
        primary: 0x6ae3ce,
        third: 0x9bb6fa,
    },
    Family {
        ground: 0x22252c,
        hot: 0xffb564,
        primary: 0x85d5e6,
        third: 0xf687a1,
    },
    Family {
        ground: 0x20212e,
        hot: 0x69eddd,
        primary: 0xbf9cff,
        third: 0xffb494,
    },
    Family {
        ground: 0x26252d,
        hot: 0x9fc6fb,
        primary: 0xf38487,
        third: 0xffdc96,
    },
    Family {
        ground: 0x192628,
        hot: 0xf6c175,
        primary: 0x5ad7c1,
        third: 0x8acde9,
    },
];

/// The colours one scene draws in, resolved once per frame the way field.c's
/// `field()` resolves them: `ground` is the stage, `front` the high-contrast
/// foreground, and `primary`, `hot` and `third` the scene's own inks — the C's
/// I, J and K. `tint` is the reader's colour after the dark lift, which the
/// Pixel raster recolours with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::about) struct Ink {
    pub front: Rgba,
    pub ground: Rgba,
    pub hot: Rgba,
    mode: Palette,
    pub primary: Rgba,
    pub third: Rgba,
    pub tint: Rgba,
}

impl Ink {
    /// The inks scene `scene` is drawn in. `light` is the kit's light-stage
    /// flag and `pixel` its Pixel flag, which decides whether a dark tint is
    /// lifted: on a Pixel stage the tint sits on charcoal whatever the panel.
    pub(in crate::about) fn resolve(
        scene: usize,
        mode: Palette,
        light: bool,
        pixel: bool,
        tint: u32,
    ) -> Self {
        let family = FAMILY.get(scene).copied().unwrap_or(FAMILY[0]);
        let ground = rgb(match (light, mode) {
            (true, _) => 0xf2f2ee,
            (false, Palette::FullColor) => family.ground,
            (false, Palette::Mono | Palette::Tint) => 0x202127,
        });
        let front = rgb(if light { 0x191c22 } else { 0xe8eee9 });
        let mut tint = rgb(tint);
        let light_of_tint = luma(tint);
        // Preserve the hue of dark tint picks while keeping marks visible on
        // charcoal: field.c's `0xfff8f8f8`, read as channels.
        if mode == Palette::Tint && (!light || pixel) && light_of_tint < 0.54 {
            tint = blend(
                tint,
                [0xf8, 0xf8, 0xf8, 0xff],
                (0.54 - light_of_tint) / (0.97 - light_of_tint),
            );
        }
        let primary = toned(rgb(family.primary), mode, tint, ground, front, light);
        let hot = toned(rgb(family.hot), mode, tint, ground, front, light);
        let third = toned(rgb(family.third), mode, tint, ground, front, light);
        Self {
            front,
            ground,
            hot,
            mode,
            primary,
            third,
            tint,
        }
    }

    /// The Pixel surface colour a reduced palette draws a finished picture in,
    /// recoloured after the logo the way field.c recolours it: the stage's
    /// night ground at the picture's own luminance, lifted 1.37 times and
    /// clamped. Full colour keeps the picture as it is.
    pub(in crate::about) fn recolour(&self, picture: Rgba) -> Rgba {
        if self.mode == Palette::FullColor {
            return picture;
        }
        let towards = if self.mode == Palette::Mono {
            [0xf7, 0xf7, 0xf7, 0xff]
        } else {
            self.tint
        };
        // field.c's `0xff171418`, read as channels.
        blend(
            [0x18, 0x14, 0x17, 0xff],
            towards,
            math::clamp(luma(picture) * 1.37),
        )
    }
}

/// `value` as the stage draws it in `mode`: Full color as itself, Mono and Tint
/// blended over the ground toward the front or the tint by the colour's own
/// luminance, then dimmed toward a dark ink on a light stage.
fn toned(value: Rgba, mode: Palette, tint: Rgba, ground: Rgba, front: Rgba, light: bool) -> Rgba {
    let mut ink = value;
    if mode != Palette::FullColor {
        let towards = if mode == Palette::Mono { front } else { tint };
        ink = blend(ground, towards, 0.35 + 0.64 * luma(value));
    }
    if light {
        // field.c's `0xff171314`, read as channels.
        blend([0x14, 0x13, 0x17, 0xff], ink, 0.51)
    } else {
        ink
    }
}

/// The kit's luminance of `colour`, in 0..1: a plain channel sum, not the
/// perceptual measure.
fn luma(colour: Rgba) -> f32 {
    (f32::from(colour[0]) * 0.25 + f32::from(colour[1]) * 0.62 + f32::from(colour[2]) * 0.13) / 255.
}

/// A packed `0xRRGGBB` colour as a surface holds it. The C swaps the channels
/// of this word because its framebuffer is read as little-endian bytes; naming
/// them is the same colour without the swap.
pub(in crate::about) const fn rgb(packed: u32) -> Rgba {
    [
        ((packed >> 16) & 0xff) as u8,
        ((packed >> 8) & 0xff) as u8,
        (packed & 0xff) as u8,
        0xff,
    ]
}
