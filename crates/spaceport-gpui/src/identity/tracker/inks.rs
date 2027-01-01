// ABOUTME: Tracker's inks (Atlas vintageArt i = 3): the dye-remapped enamel, the VS-06 mode ramps, the pale field and the held outlines.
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

/// The Atlas `enamel(x)` for `i = 3` in Full colour: `i = 3` is in neither of
/// the prelude's special cases (`#ffffff` is rewritten only for `i` in
/// `[0, 2, 12, 14]` and `#000080` only for `i` in `[1, 5, 15]`), so every
/// colour — white included — is mixed `strength > 38 ? .84 : .42` toward the
/// tone body `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)`, where
/// `v = (.28R + .55G + .17B) / 255`.
pub(crate) fn enamel(colour: u32, dye: u32) -> u32 {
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

/// The plate's raw field before `Reading`'s contrast pass: the Atlas document
/// `#d8d8d8` enamel-mapped (Full) or on the mode's ramp (Mono/Tinted).
pub(crate) fn field_ink(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(DOCUMENT, dye, mode, hue)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `#d8d8d8` document enamel-mapped in Full colour, and the mapped dye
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

/// The Atlas `K` ink: the tab's trailing edge, the document's top edge, the
/// two depth gadgets and the icon's frame outlines, held to the graphic floor
/// over the field so a high-contrast outline survives every mode and tint.
pub(crate) fn outline_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(INK, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The Atlas `#644507` ink: the beveled depth square's edge, held to the
/// graphic floor over the field.
pub(crate) fn depth_edge_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(DEPTH_EDGE, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The final painted colour of one branch raw stop: the plate field resolves to
/// the reading's own ground, the two dark outline inks take their held values,
/// and every other colour takes the branch's `enamel` or mode mapping over the
/// reading's dye.
pub(crate) fn paint_ink(raw: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if raw == DOCUMENT {
        return reading.ground;
    }
    match raw {
        INK => outline_ink(reading, mode, hue),
        DEPTH_EDGE => depth_edge_ink(reading, mode, hue),
        _ => paint_raw(raw, reading.mark, mode, hue),
    }
}

/// The activity meter's painted ink: the `#1666b6` lit bar and the `#dceaf3`
/// unlit ones, both mapped through the branch (so the lit bar stays
/// distinguishable on the document in every mode and tint).
#[cfg(test)]
pub(crate) fn bar_ink(lit: bool, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    paint_ink(if lit { BAR_LIT } else { BAR_IDLE }, reading, mode, hue)
}
