// ABOUTME: Ready's inks (Atlas vintageArt i = 10): the generic dye enamel, the VS-06 mode ramps, the dark screen field and the held bright phosphor.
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

/// The Atlas `enamel(x)` for `i = 10` in Full colour. `i = 10` is neither in the
/// dyed-white list `[0, 2, 12, 14]` nor in the `#000080` list `{1, 5, 15}`, so
/// every colour takes the generic formula: mixed `strength > 38 ? .84 : .42`
/// (`.42` because `i < 20`) toward the tone body `v < .5 ? mix(black, dye, 2v) :
/// mix(dye, white, 2v − 1)`, where `v = (.28R + .55G + .17B) / 255` and
/// `strength = max − min`.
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
/// ramp in Tinted — rather than the Atlas's own pivot ramp.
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

/// The plate's raw dark screen `a = #3933a5` before `Reading`'s contrast pass:
/// the branch's enamel mapping in Full colour and the mode ramp in Mono and
/// Tinted.
pub(crate) fn field_ink(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(SCREEN, dye, mode, hue)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `#3933a5` dark screen enamel-mapped or on the mode's ramp. Every word
/// on the plate stands on that screen, so the reading's ground is the screen.
pub(crate) fn stock(wash: Wash, mode: ColorMode, hue: u32) -> Wash {
    let ground = field_ink(wash.mark, mode, hue);
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// `colour` held to `target` over the plate `reading` paints: AX-02 moves a
/// stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The Atlas bright `b = #b6b3ff` mapped through the branch and held to
/// [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the dark screen. It paints
/// the surround, the pet glyph and the block cursor; the words take the shared
/// role inks over the same screen.
pub(crate) fn phosphor_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(PHOSPHOR, reading.mark, mode, hue),
        reading,
        palette::TEXT_CONTRAST,
    )
}

/// The final painted colour of one branch raw stop: the dark screen resolves to
/// the reading's own ground and the bright phosphor takes its held value.
pub(crate) fn paint_ink(raw: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    match raw {
        SCREEN => reading.ground,
        PHOSPHOR => phosphor_ink(reading, mode, hue),
        _ => paint_raw(raw, reading.mark, mode, hue),
    }
}
