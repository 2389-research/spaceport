// ABOUTME: Professional's inks (Atlas vintageArt i = 5): the dye-remapped enamel with its #000080 re-dye, the VS-06 mode ramps, the pale field, the graduated title and the held outlines.
// ABOUTME: Pure colour arithmetic over the shared Reading: no window, palette owner or clock.

use spaceport_settings::contrast::ink_on_chrome;
use spaceport_settings::{ColorMode, Theme, Tint};

use super::super::palette::{self, Reading, Wash};
use super::*;

/// The tint hue a wash means: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as the palette reads it.
pub(crate) fn hue(tint: Tint, theme: &Theme) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => theme.primary(),
    }
}

/// A raw sRGB colour's three channels.
fn channels(colour: u32) -> [u32; 3] {
    [(colour >> 16) & 255, (colour >> 8) & 255, colour & 255]
}

/// The Atlas `enamel(x)` for `i = 5` in Full colour: `#000080` becomes the dyed
/// dark `mix(dye, black, .52)` and every other colour is mixed
/// `strength > 38 ? .84 : .42` toward the tone body
/// `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)`, where
/// `v = (.28R + .55G + .17B) / 255`. `i = 5` is not in the `#ffffff` dyed-white
/// list `[0, 2, 12, 14]`, so white maps to itself and the document stays white.
pub(crate) fn enamel(colour: u32, dye: u32) -> u32 {
    if colour == NAVY {
        return palette::blend(dye, BLACK, NAVY_DYE_SHARE);
    }
    let [r, g, b] = channels(colour);
    let v = palette::tone(colour);
    let strength = r.max(g).max(b) - r.min(g).min(b);
    let body = if v < 0.5 {
        palette::blend(BLACK, dye, v * 2.)
    } else {
        palette::blend(dye, WHITE, v * 2. - 1.)
    };
    let share = if strength > STRONG_STRENGTH {
        STRONG_SHARE
    } else {
        WEAK_SHARE
    };
    palette::blend(colour, body, share)
}

/// The Atlas colour prelude's `C(x)` for Mono and Tinted: the fixed colour's
/// tonal value on the shared VS-06 ramp — neutral in Monochrome and the tint's
/// ramp in Tinted — rather than the Atlas's own tint pivot.
pub(crate) fn mode_stop(colour: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => colour,
        ColorMode::Monochrome => palette::neutral(colour),
        ColorMode::Tinted => palette::tinted(colour, hue),
    }
}

/// A raw branch colour mapped into `mode`: the dyed enamel in Full colour and
/// the shared VS-06 ramp in Mono and Tinted, where the dye is not read.
pub(crate) fn paint_raw(raw: u32, dye: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => enamel(raw, dye),
        ColorMode::Monochrome | ColorMode::Tinted => mode_stop(raw, mode, hue),
    }
}

/// The plate's raw field before `Reading`'s contrast pass: the Atlas chassis
/// `#d4d0c8` enamel-mapped (Full) or on the mode's ramp (Mono/Tinted).
pub(crate) fn field_ink(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(CHASSIS, dye, mode, hue)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `#d4d0c8` chassis enamel-mapped in Full colour, and the mapped dye
/// mixed 86% toward white in Mono and Tinted as the shared pale stock does.
/// [`Reading`] then applies its backdrop-first floors to the ground.
pub(crate) fn stock(wash: Wash, mode: ColorMode, hue: u32) -> Wash {
    let ground = match mode {
        ColorMode::Full => field_ink(wash.mark, mode, hue),
        ColorMode::Monochrome | ColorMode::Tinted => {
            palette::blend(wash.mark, 0xffffff, MODE_STOCK_SHARE)
        }
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// `colour` held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// plate `reading` paints: AX-02 moves a stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The Atlas `K` ink: the bevel rails, the window control bevels' bars, the
/// crosses and the icon families' outlines, held to the graphic floor over the
/// field so a high-contrast control or device outline survives every mode and
/// tint.
pub(crate) fn outline_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(INK, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The Atlas `Z` ink: the chassis bevel's black shadow rail and the computer
/// frames' outlines, held to the graphic floor over the field.
pub(crate) fn shadow_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(BLACK, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The final painted colour of one branch raw stop: the plate field resolves to
/// the reading's own ground, the two dark outline inks take their held values,
/// and every other colour takes the branch's `enamel` or mode mapping over the
/// reading's dye.
pub(crate) fn paint_ink(raw: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if raw == CHASSIS {
        return reading.ground;
    }
    match raw {
        INK => outline_ink(reading, mode, hue),
        BLACK => shadow_ink(reading, mode, hue),
        _ => paint_raw(raw, reading.mark, mode, hue),
    }
}

/// The graduated title rail's two stops and the ink the words on it take: the
/// Atlas `grad(3, 0, W − 3, 0, '#0a246a', '#a6caf0')` in white `L`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Title {
    /// The dark stop at the rail's left edge.
    pub(crate) dark: u32,
    /// The light stop at the rail's right edge, held so white reads on it.
    pub(crate) light: u32,
    /// The title, separator and ordinal ink on the rail.
    pub(crate) ink: u32,
}

/// The title rail's stops and ink: the Atlas white (which maps to itself for
/// `i = 5` in every mode), the branch's dark stop, and the light stop held
/// toward black — PRD §66's "darken the part directly behind white text as
/// needed" — until the white reaches [`TEXT_CONTRAST`](palette::TEXT_CONTRAST)
/// over it (AX-02).
pub(crate) fn title(reading: Reading, mode: ColorMode, hue: u32) -> Title {
    let ink = paint_raw(WHITE, reading.mark, mode, hue);
    let dark = paint_raw(TITLE_DARK, reading.mark, mode, hue);
    let light = palette::nudge(
        ink,
        paint_raw(TITLE_LIGHT, reading.mark, mode, hue),
        BLACK,
        palette::TEXT_CONTRAST,
    );
    Title { dark, ink, light }
}

/// A signal bar's painted ink: the Atlas `#1673d7` when `lit` and `#c3d7f5`
/// when not, both mapped through the branch so the bars stay distinguishable on
/// the white document in every mode and tint.
#[cfg(test)]
pub(crate) fn bar_ink(lit: bool, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    paint_ink(if lit { BAR_LIT } else { BAR_DARK }, reading, mode, hue)
}
