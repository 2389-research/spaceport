// ABOUTME: Workplace's inks (Atlas vintageArt i = 6): the dye-remapped enamel, the VS-06 mode ramps, the pale field and the held outlines.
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

/// The Atlas general `enamel(x)` for `i = 6` in Full colour: every colour is
/// mixed `strength > 38 ? .84 : .42` toward the tone body
/// `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)`, where
/// `v = (.28R + .55G + .17B) / 255`. The `#ffffff` and `#000080` specials
/// belong to other vintage rows, so neither is read here.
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

/// The plate's raw field before `Reading`'s contrast pass: the Atlas
/// `#cccccc` chassis enamel-mapped (Full) or on the mode's ramp (Mono/Tinted).
pub(crate) fn field_ink(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(CHASSIS, dye, mode, hue)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `#cccccc` chassis enamel-mapped in Full colour, and the mapped dye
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

/// The Atlas `K` ink: the system-button glyph bar, the title buttons' close
/// edge and square, and the punched binding holes, held to the graphic floor
/// over the field so they survive every mode and tint.
pub(crate) fn outline_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(INK, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The Atlas `Z` ink: the chassis and bevel shadows and the computer frames'
/// outlines, held to the graphic floor over the field.
pub(crate) fn shadow_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(BLACK, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The final painted colour of one branch raw stop: the plate chassis resolves
/// to the reading's own ground, the two dark outline inks take their held
/// values, and every other colour takes the branch's `enamel` or mode mapping
/// over the reading's dye.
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

/// The Atlas `L` ink held over the violet title bar: the project line in the
/// expanded title bar, or the reading's own text where no art is drawn (H-06).
pub(crate) fn title_ink(drawn: bool, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if !drawn {
        return reading.text;
    }
    let bar = paint_ink(VIOLET, reading, mode, hue);
    ink_on_chrome(
        paint_ink(WHITE, reading, mode, hue),
        [bar; 3],
        palette::TEXT_CONTRAST,
    )
}

/// The quieter host ink held over the paper, or the reading's own muted ink
/// where no art is drawn (H-06).
pub(crate) fn paper_ink(drawn: bool, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if !drawn {
        return reading.muted;
    }
    let paper = paint_ink(PAPER, reading, mode, hue);
    ink_on_chrome(reading.muted, [paper; 3], palette::TEXT_CONTRAST)
}

/// The host's ordinal ink held over the paper, or the reading's own text where
/// no art is drawn (H-06).
pub(crate) fn ordinal_ink(drawn: bool, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if !drawn {
        return reading.text;
    }
    let paper = paint_ink(PAPER, reading, mode, hue);
    ink_on_chrome(reading.text, [paper; 3], palette::TEXT_CONTRAST)
}

/// One index-tab label's ink held over its own tab stock (`INDEX[index]`), or
/// the reading's own text where no art is drawn (H-06).
pub(crate) fn index_ink(
    drawn: bool,
    index: usize,
    reading: Reading,
    mode: ColorMode,
    hue: u32,
) -> u32 {
    if !drawn {
        return reading.text;
    }
    let raw = INDEX.get(index).copied().unwrap_or(INDEX[0]);
    let stock = paint_ink(raw, reading, mode, hue);
    ink_on_chrome(reading.text, [stock; 3], palette::TEXT_CONTRAST)
}

/// One folded-line part's ink held over the violet title bar: the shared role
/// map (`Host`/`Code` quieter than `Ordinal`/`Initials`) lifted to
/// `TEXT_CONTRAST` on the bar, or that role's own ground ink where no art is
/// drawn (H-06).
pub(crate) fn line_ink(
    drawn: bool,
    role: Role,
    reading: Reading,
    mode: ColorMode,
    hue: u32,
) -> u32 {
    if !drawn {
        return role_colour(role, reading);
    }
    let bar = paint_ink(VIOLET, reading, mode, hue);
    ink_on_chrome(role_colour(role, reading), [bar; 3], palette::TEXT_CONTRAST)
}
