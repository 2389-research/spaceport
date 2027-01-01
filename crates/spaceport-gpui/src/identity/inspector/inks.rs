// ABOUTME: Inspector's inks (Atlas vintageArt i = 8): the dye-remapped enamel, the VS-06 mode ramps, the deep field and the held inks.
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

/// The Atlas `enamel(x)` for `i = 8` in Full colour: the general formula with
/// neither the `i ∈ {0, 2, 12, 14}` white special nor the `i ∈ {1, 5, 15}`
/// navy special. Every colour is mixed `strength > 38 ? .84 : .42` toward the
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

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `#101010` field enamel-mapped in Full colour, and the mapped dye mixed
/// 86% toward black in Mono and Tinted as Bower maps its dark stock.
/// [`Reading`] then applies its backdrop-first floors to the ground.
pub(crate) fn stock(wash: Wash, mode: ColorMode, hue: u32) -> Wash {
    let ground = match mode {
        ColorMode::Full => paint_raw(INK, wash.mark, mode, hue),
        ColorMode::Monochrome | ColorMode::Tinted => {
            palette::blend(wash.mark, 0x000000, MODE_STOCK_SHARE)
        }
    };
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

/// The Atlas `Z` ink: the bevels' shadow and the icon frames' outlines, held
/// to the graphic floor over the deep field so a high-contrast outline survives
/// every mode and tint.
pub(crate) fn shadow_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(BLACK, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The final painted colour of one branch raw stop: the inspector `K` resolves
/// to the reading's own ground (the black panel), the `Z` shadow takes its held
/// value, and every other colour takes the branch's `enamel` or mode mapping
/// over the reading's dye.
pub(crate) fn paint_ink(raw: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if raw == INK {
        return reading.ground;
    }
    match raw {
        BLACK => shadow_ink(reading, mode, hue),
        _ => paint_raw(raw, reading.mark, mode, hue),
    }
}

/// The project line's ink: the Atlas white `L` held to [`TEXT_CONTRAST`] over
/// the black inspector panel.
pub(crate) fn title_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink_on_chrome(
        paint_ink(WHITE, reading, mode, hue),
        [reading.ground; 3],
        palette::TEXT_CONTRAST,
    )
}

/// The host's ink: the Atlas `K` held to [`TEXT_CONTRAST`] over the white host
/// plate it stands on, or the host's own ground ink where no art is drawn
/// (H-06).
pub(crate) fn host_ink(drawn: bool, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if !drawn {
        return role_colour(Role::Host, reading);
    }
    ink_on_chrome(
        paint_ink(INK, reading, mode, hue),
        [paint_ink(WHITE, reading, mode, hue); 3],
        palette::TEXT_CONTRAST,
    )
}

/// The ordinal's ink: the Atlas `K` held to [`TEXT_CONTRAST`] over the grey
/// recess it stands on, or the ordinal's own ground ink where no art is drawn
/// (H-06).
pub(crate) fn ordinal_ink(drawn: bool, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if !drawn {
        return role_colour(Role::Ordinal, reading);
    }
    ink_on_chrome(
        paint_ink(INK, reading, mode, hue),
        [paint_ink(TILE, reading, mode, hue); 3],
        palette::TEXT_CONTRAST,
    )
}

/// One part of the folded tab's line: the display's role colour held to
/// [`TEXT_CONTRAST`] over the black panel the folded strip paints — or over
/// the reading's ground when the workspace holds every slot and the strip is
/// not drawn (H-06).
pub(crate) fn line_ink(role: Role, reading: Reading) -> u32 {
    ink_on_chrome(
        role_colour(role, reading),
        [reading.ground; 3],
        palette::TEXT_CONTRAST,
    )
}
