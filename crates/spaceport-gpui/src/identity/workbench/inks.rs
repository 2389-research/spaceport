// ABOUTME: Workbench's inks (Atlas vintageArt i = 2): the dye-remapped enamel, the VS-06 mode ramps, the dark drawer field and the held inks.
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

/// The Atlas `vintageArt` colour prelude's `enamel(x)` in Full colour for
/// `i = 2`: `#ffffff` becomes the dyed white `mix(dye, white, .83)`, and every
/// other colour is mixed `strength > 38 ? .84 : .42` toward the tone body
/// `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)`, where
/// `v = (.28R + .55G + .17B) / 255` and `strength = max − min`.
pub(crate) fn enamel(colour: u32, dye: u32) -> u32 {
    if colour == WHITE {
        return palette::blend(dye, WHITE, WHITE_DYE_SHARE);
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

/// The plate's raw drawer field (`a = #0055aa`) before `Reading`'s contrast
/// pass: the branch's enamel mapping in Full colour and the mode ramp in Mono
/// and Tinted.
pub(crate) fn field_ink(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(DRAWER_BLUE, dye, mode, hue)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `#0055aa` drawer enamel-mapped or on the mode's ramp. The pale title
/// rail is painted on top of it, so the reading's ground is the dark drawer.
pub(crate) fn stock(wash: Wash, mode: ColorMode, hue: u32) -> Wash {
    let ground = field_ink(wash.mark, mode, hue);
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The pale title rail and thick white frame (`L`) on the drawer, mapped
/// through the branch: the dyed white in Full colour and white in Mono and
/// Tinted.
pub(crate) fn rail_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    paint_raw(WHITE, reading.mark, mode, hue)
}

/// `colour` held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// plate `reading` paints: AX-02 moves a stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// `colour` held over the pale rail rather than the dark drawer: the project
/// label and the orange scroller thumb stand on `L`.
pub(crate) fn held_on_rail(
    colour: u32,
    reading: Reading,
    mode: ColorMode,
    hue: u32,
    target: f32,
) -> u32 {
    ink_on_chrome(colour, [rail_ink(reading, mode, hue); 3], target)
}

/// The project label's ink on the pale title rail.
pub(crate) fn project_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    paint_ink(Ink::TextOnRail(DRAWER_BLUE), reading, mode, hue)
}

/// The oversized host's ink on the dark drawer.
pub(crate) fn host_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    paint_ink(Ink::TextOnDrawer(WHITE), reading, mode, hue)
}

/// The small UNIT line's ink on the dark drawer.
pub(crate) fn ordinal_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    paint_ink(Ink::TextOnDrawer(ORANGE), reading, mode, hue)
}

/// A branch stop's paint context: the backdrop it stands on and the AX-02
/// floor it keeps there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Ink {
    /// A mapped fixed stop; the plate field `a` resolves to the reading's
    /// ground.
    Raw(u32),
    /// A mapped stop held to the graphic floor over the dark drawer.
    Outline(u32),
    /// A mapped stop held to the graphic floor over the pale rail.
    OnRail(u32),
    /// A mapped stop held to the text floor over the dark drawer.
    TextOnDrawer(u32),
    /// A mapped stop held to the text floor over the pale rail.
    TextOnRail(u32),
}

/// The final painted colour of one branch ink token: the mapping through
/// [`paint_raw`], then the AX-02 floor its backdrop needs.
pub(crate) fn paint_ink(ink: Ink, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    match ink {
        Ink::Raw(raw) => {
            if raw == DRAWER_BLUE {
                reading.ground
            } else {
                paint_raw(raw, reading.mark, mode, hue)
            }
        }
        Ink::Outline(raw) => held(
            paint_raw(raw, reading.mark, mode, hue),
            reading,
            palette::GRAPHIC_CONTRAST,
        ),
        Ink::OnRail(raw) => held_on_rail(
            paint_raw(raw, reading.mark, mode, hue),
            reading,
            mode,
            hue,
            palette::GRAPHIC_CONTRAST,
        ),
        Ink::TextOnDrawer(raw) => held(
            paint_raw(raw, reading.mark, mode, hue),
            reading,
            palette::TEXT_CONTRAST,
        ),
        Ink::TextOnRail(raw) => held_on_rail(
            paint_raw(raw, reading.mark, mode, hue),
            reading,
            mode,
            hue,
            palette::TEXT_CONTRAST,
        ),
    }
}
