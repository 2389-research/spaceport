// ABOUTME: Photon's inks (Atlas vintageArt i = 7): the dye-remapped enamel, VS-06 mode ramps, pale field and held header, control, map and meter stops.
// ABOUTME: Pure colour arithmetic over the shared Reading: no window, palette owner or clock.

use spaceport_settings::contrast::{ink as contrast_ink, ink_on_chrome};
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

/// The Atlas `enamel(x)` for `i = 7` in Full colour: `#ffffff` is **not** in
/// the dyed-white special list `[0, 2, 12, 14]`, so it stays `#ffffff`; every
/// other colour is mixed `strength > 38 ? .84 : .42` toward the tone body
/// `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)`, where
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

/// The plate's raw field before `Reading`'s contrast pass: the Atlas
/// `#d6d8de` enamel-mapped (Full) or on the mode's ramp (Mono/Tinted).
pub(crate) fn field_ink(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(FIELD, dye, mode, hue)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `#d6d8de` field enamel-mapped in Full colour, and the mapped dye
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

/// `colour` held to `target` over the plate `reading` paints: AX-02 moves a
/// stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The Atlas `K` ink: the inner bevel rails and dark outlines, held to the
/// graphic floor over the field so a high-contrast outline survives every
/// mode and tint.
pub(crate) fn outline_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(INK, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The Atlas `Z` ink: the raised bevels' shadows, held to the graphic floor
/// over the field.
pub(crate) fn shadow_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(BLACK, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The project's Atlas `L` ink through the branch: `#ffffff` stays white in
/// every colour mode (`i = 7` has no dyed white).
pub(crate) fn header_text_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(WHITE, reading.mark, mode, hue)
}

/// The three header gradient stops, each held to [`TEXT_CONTRAST`] over the
/// project's white ink so the Atlas `L` title reads across the whole header.
pub(crate) fn header_stops(reading: Reading, mode: ColorMode, hue: u32) -> [u32; 3] {
    let text = header_text_ink(reading, mode, hue);
    [HEADER_TOP, HEADER_MID, HEADER_BOTTOM].map(|raw| {
        ink_on_chrome(
            paint_raw(raw, reading.mark, mode, hue),
            [text; 3],
            palette::TEXT_CONTRAST,
        )
    })
}

/// The header's outline ink: the control edges and the shade bar, held to the
/// graphic floor over the header stops rather than the field.
pub(crate) fn header_outline_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink_on_chrome(
        paint_raw(CONTROL_EDGE, reading.mark, mode, hue),
        header_stops(reading, mode, hue),
        palette::GRAPHIC_CONTRAST,
    )
}

/// The title control's `#82aac9` gradient foot, held to the graphic floor over
/// the header stops.
pub(crate) fn control_bottom_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink_on_chrome(
        paint_raw(CONTROL_BOTTOM, reading.mark, mode, hue),
        header_stops(reading, mode, hue),
        palette::GRAPHIC_CONTRAST,
    )
}

/// The recessed host field's `#ebf0f3` fill through the branch.
pub(crate) fn host_field_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(HOST_FILL, reading.mark, mode, hue)
}

/// A word inside the recessed host field, held to [`TEXT_CONTRAST`] over the
/// field's own fill.
pub(crate) fn host_text_ink(colour: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink_on_chrome(
        colour,
        [host_field_ink(reading, mode, hue); 3],
        palette::TEXT_CONTRAST,
    )
}

/// The QNX `#296c98` blue: the World View header, its label's backing, the
/// active Workplace cells and the base meter bars, held to [`TEXT_CONTRAST`]
/// over white, the host field and the ground so white insets and ink read
/// over it in every mode and tint.
pub(crate) fn blue_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let host = host_field_ink(reading, mode, hue);
    contrast_ink(
        paint_raw(BLUE, reading.mark, mode, hue),
        &[WHITE, host, reading.ground],
        palette::TEXT_CONTRAST,
    )
}

/// The white World View heading, held to [`TEXT_CONTRAST`] over the blue
/// header it sits on.
pub(crate) fn world_view_text_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let header = blue_ink(reading, mode, hue);
    contrast_ink(
        header_text_ink(reading, mode, hue),
        &[header, header, header],
        palette::TEXT_CONTRAST,
    )
}

/// The one meter bar drawn in `tagColor[F]`, held to the graphic floor over
/// the ground and host field.
pub(crate) fn tag_ink(index: usize, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let host = host_field_ink(reading, mode, hue);
    contrast_ink(
        paint_raw(
            TAG_COLORS[index % TAG_COLORS.len()],
            reading.mark,
            mode,
            hue,
        ),
        &[reading.ground, host, reading.ground],
        palette::GRAPHIC_CONTRAST,
    )
}

/// A folded tab word held to [`TEXT_CONTRAST`] over every header gradient
/// stop, because the tab's title sits on the gradient itself.
pub(crate) fn tab_text_ink(colour: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    contrast_ink(
        colour,
        &header_stops(reading, mode, hue),
        palette::TEXT_CONTRAST,
    )
}

/// The index of `raw` in the Atlas `tagColor` table, when it is one.
pub(crate) fn tag_index(raw: u32) -> Option<usize> {
    TAG_COLORS.iter().position(|colour| *colour == raw)
}

/// The final painted colour of one branch raw stop: the field resolves to the
/// reading's ground, the held outlines and header inks take their floors, the
/// tag inks resolve per bar index, and every other colour takes the branch's
/// `enamel` or mode mapping over the reading's dye.
pub(crate) fn paint_ink(raw: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if raw == FIELD {
        return reading.ground;
    }
    if let Some(index) = tag_index(raw) {
        return tag_ink(index, reading, mode, hue);
    }
    match raw {
        INK => outline_ink(reading, mode, hue),
        BLACK => shadow_ink(reading, mode, hue),
        WHITE => paint_raw(WHITE, reading.mark, mode, hue),
        BLUE => blue_ink(reading, mode, hue),
        CONTROL_BOTTOM => control_bottom_ink(reading, mode, hue),
        CONTROL_EDGE => header_outline_ink(reading, mode, hue),
        HOST_FILL => host_field_ink(reading, mode, hue),
        _ => paint_raw(raw, reading.mark, mode, hue),
    }
}
