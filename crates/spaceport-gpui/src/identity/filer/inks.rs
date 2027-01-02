// ABOUTME: Filer's inks (Atlas vintageArt i = 13): the generic enamel with no dyed-white special, the VS-06 mode ramps, the pale directory ground and the held inks.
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

/// The Atlas `enamel(x)` for `i = 13` in Full colour. `i = 13` is in neither
/// special list: `#ffffff` is dyed white only for `i = 0, 2, 12, 14` and
/// `#000080` is remapped only for `i = 1, 5, 15`, so every colour takes the
/// generic formula — mixed `strength > 38 ? .84 : .42` (`.42` because `i < 20`)
/// toward the tone body `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)`,
/// where `v = (.28R + .55G + .17B) / 255` and `strength = max − min`. The white
/// `L` therefore keeps its own white in every dye.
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

/// The plate's raw directory paper `L = #ffffff` before `Reading`'s contrast
/// pass: white in every mode, dye and tint, because `i = 13` has no dyed-white
/// special and the mode ramps map white to white.
pub(crate) fn field_ink(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(PAPER, dye, mode, hue)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `#ffffff` directory enamel-mapped or on the mode's ramp. The project
/// and the tag stand on that paper, so the reading's ground is the directory's
/// own.
pub(crate) fn stock(wash: Wash, mode: ColorMode, hue: u32) -> Wash {
    let ground = field_ink(wash.mark, mode, hue);
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// `colour` held to `target` over `backing`: AX-02 moves a stop only as far as
/// the floor needs.
fn on(colour: u32, backing: [u32; 3], target: f32) -> u32 {
    ink_on_chrome(colour, backing, target)
}

/// `colour` held to `target` over the plate `reading` paints.
fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    on(colour, [reading.ground; 3], target)
}

/// The warm title bar's own colour `#eece97`, mapped through the branch: the
/// surface the path header and the folded line stand on.
pub(crate) fn bar_fill(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(TITLE, reading.mark, mode, hue)
}

/// The dark ink `K = #101010` — the project, the tag, the directory's edge, the
/// plate edge, the button glyphs and the arrows — mapped and held to
/// [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the white paper.
pub(crate) fn word_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(INK, reading.mark, mode, hue),
        reading,
        palette::TEXT_CONTRAST,
    )
}

/// The path header's ink: the branch's dark `K`, held to
/// [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the warm title bar it stands
/// on rather than over the paper.
pub(crate) fn bar_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    on(
        paint_raw(INK, reading.mark, mode, hue),
        [bar_fill(reading, mode, hue); 3],
        palette::TEXT_CONTRAST,
    )
}

/// A branch stop held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over
/// the white paper: the object bank's frame and rail strokes, which stand on the
/// directory (`Tone::Held`).
pub(crate) fn held_ink(raw: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        paint_raw(raw, reading.mark, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The final painted colour of one branch raw stop: the white paper resolves to
/// the reading's own ground, the black `Z` to its mapped black, the dark ink `K`
/// to its held value, and the stone field, the stipple, the warm bar and every
/// object colour to the branch's own mapping.
pub(crate) fn paint_ink(raw: u32, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    match raw {
        PAPER => reading.ground,
        BLACK => paint_raw(BLACK, reading.mark, mode, hue),
        INK => word_ink(reading, mode, hue),
        _ => paint_raw(raw, reading.mark, mode, hue),
    }
}

/// One part of the folded tab's line: the display's role colour held to
/// [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the warm bar the folded tab
/// paints.
pub(crate) fn line_ink(role: Role, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    on(
        role_colour(role, reading),
        [bar_fill(reading, mode, hue); 3],
        palette::TEXT_CONTRAST,
    )
}
