// ABOUTME: Pinstripe's inks (Atlas vintageArt i = 4): the dye-remapped enamel, the VS-06 mode ramps, the pale field and the held outlines.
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

/// The three sRGB channels of a raw `rrggbb` colour.
fn channels(colour: u32) -> [u32; 3] {
    [(colour >> 16) & 255, (colour >> 8) & 255, colour & 255]
}

/// The Atlas `enamel(x)` for `i = 4` in Full colour: every colour is mixed
/// `strength > 38 ? .84 : .42` toward the tone body
/// `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)`, where
/// `v = (.28R + .55G + .17B) / 255` and `strength = max − min`. The branch has
/// no `#ffffff` special case (`i = 4` is not in the Atlas's `[0, 2, 12, 14]`
/// list) and needs none: white's tone body is white, so its enamel answers
/// white for every dye.
pub(crate) fn enamel(colour: u32, dye: u32) -> u32 {
    let [r, g, b] = channels(colour);
    let v = palette::tone(colour);
    let strength = r.max(g).max(b) - r.min(g).min(b);
    let body = if v < 0.5 {
        palette::blend(BLACK >> 8, dye, v * 2.)
    } else {
        palette::blend(dye, WHITE >> 8, v * 2. - 1.)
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

/// The plate's raw field before `Reading`'s contrast pass: the Atlas
/// `#e7eef5` sheet mid stop enamel-mapped (Full) or on the mode's ramp
/// (Mono/Tinted), without its alpha byte.
pub(crate) fn field_ink(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(FIELD_MID >> 8, dye, mode, hue)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `#e7eef5` field enamel-mapped in Full colour, and the mapped dye mixed
/// 86% toward white in Mono and Tinted as the shared pale stock does.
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

/// One raw `rrggbb` outline ink held to the graphic floor over the field: the
/// colour is mapped into `mode` first, so Mono and Tinted hold the ramp's own
/// value rather than the dye's.
fn hold(rgb: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(rgb, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The Atlas `K` ink: the bead housing's dark disc, the metal tile's outline
/// and the double outline's outer ring, held to the graphic floor over the
/// field so a housing survives every mode and tint.
pub(crate) fn outline_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    hold(INK >> 8, reading, mode, hue)
}

/// The Atlas `V` ink as an outline: the double outline's inner ring
/// (`disk(x, y, 9 * u, L, V)`), held to the graphic floor over the field.
pub(crate) fn ring_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    hold(RING >> 8, reading, mode, hue)
}

/// The Atlas `#6d7279` ink: the glass tab button's outline, held to the graphic
/// floor over the field.
pub(crate) fn glass_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    hold(GLASS_STROKE >> 8, reading, mode, hue)
}

/// The Atlas `#3f74ab` ink: the glass capsule's outline, held to the graphic
/// floor over the field.
pub(crate) fn capsule_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    hold(CAPSULE_STROKE >> 8, reading, mode, hue)
}

/// The Atlas `#416f91` ink: the barber pole's outline, held to the graphic
/// floor over the field.
pub(crate) fn pole_edge_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    hold(POLE_STROKE >> 8, reading, mode, hue)
}

/// The final painted colour of one branch raw stop: the plate field resolves to
/// the reading's own ground, the five outline inks take their held values, and
/// every other stop takes the branch's `enamel` or mode mapping over the
/// reading's dye. The raw stop is the `rrggbbaa` value GPUI paints, so the
/// branch's alpha suffixes (`#acbec637`, `#ffffff79`, `#ffffffbb` and the pole's
/// gloss) survive the mapping as the Atlas's own `C(x)` keeps them.
pub(crate) fn paint_ink(raw: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let rgb = raw >> 8;
    let alpha = raw & 0xFF;
    let painted = if rgb == (FIELD_MID >> 8) {
        reading.ground
    } else if rgb == INK >> 8 {
        outline_ink(reading, mode, hue)
    } else if rgb == RING >> 8 {
        ring_ink(reading, mode, hue)
    } else if rgb == GLASS_STROKE >> 8 {
        glass_ink(reading, mode, hue)
    } else if rgb == CAPSULE_STROKE >> 8 {
        capsule_ink(reading, mode, hue)
    } else if rgb == POLE_STROKE >> 8 {
        pole_edge_ink(reading, mode, hue)
    } else {
        paint_raw(rgb, reading.mark, mode, hue)
    };
    (painted << 8) | alpha
}
