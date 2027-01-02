// ABOUTME: Border Load's inks (Atlas vintageArt i = 11): the generic dye enamel, the VS-06 mode ramps, the black ground and the held word inks.
// ABOUTME: Pure colour arithmetic over the shared Reading: no window, palette owner or clock.

use spaceport_settings::contrast::ink_on_chrome;
use spaceport_settings::{ColorMode, Theme, Tint};

use super::super::display::Role;
use super::super::paint::role_colour;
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

/// The Atlas `enamel(x)` for `i = 11` in Full colour. `i = 11` is neither in the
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
    let share = if strength > STRONG_THRESHOLD {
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

/// The plate's raw black ground `Z = #000000` before `Reading`'s contrast
/// pass: the branch's enamel mapping in Full colour and the mode ramp in Mono
/// and Tinted.
pub(crate) fn field_ink(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(GROUND, dye, mode, hue)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `#000000` ground enamel-mapped or on the mode's ramp. The paper and
/// the header are drawn over it, so the reading's ground is the border's own.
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
fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The white display paper `L = #ffffff`, held to the graphic floor over the
/// black ground so the paper always separates from the loading border. It is
/// the backing the host and the `TAB ` line are held over.
pub(crate) fn paper_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(PAPER, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The dark ink `K = #101010` on the white paper — the black project header,
/// the pet, the host and the `TAB ` line — held to [`TEXT_CONTRAST`] over the
/// paper it is actually painted on.
pub(crate) fn word_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink_on_chrome(
        paint_raw(INK, reading.mark, mode, hue),
        [paper_ink(reading, mode, hue); 3],
        palette::TEXT_CONTRAST,
    )
}

/// The white project `L = #ffffff` on the black header, held to
/// [`TEXT_CONTRAST`] over that header; the header is the dark ink itself, so
/// the project clears the surface it stands on in every mode, tint and theme.
pub(crate) fn project_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink_on_chrome(
        paint_raw(PAPER, reading.mark, mode, hue),
        [word_ink(reading, mode, hue); 3],
        palette::TEXT_CONTRAST,
    )
}

/// The final painted colour of one branch raw stop: the black ground resolves
/// to the reading's own ground, the white paper and the dark ink to their held
/// values, and every stripe and scanline to the branch's own mapping over the
/// reading's dye.
pub(crate) fn paint_ink(raw: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    match raw {
        GROUND => reading.ground,
        PAPER => paper_ink(reading, mode, hue),
        INK => word_ink(reading, mode, hue),
        _ => paint_raw(raw, reading.mark, mode, hue),
    }
}

/// One part of the folded tab's line: the display's role colour held to
/// [`TEXT_CONTRAST`] over the black strip the folded tab paints.
pub(crate) fn line_ink(role: Role, reading: Reading) -> u32 {
    ink_on_chrome(
        role_colour(role, reading),
        [reading.ground; 3],
        palette::TEXT_CONTRAST,
    )
}
