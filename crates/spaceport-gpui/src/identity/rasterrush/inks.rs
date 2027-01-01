// ABOUTME: Raster Rush's inks (Atlas volumeInk k = 34): the dark study's paper, held sunset, sun, grid and chrome stops, alpha values and contrast floors.
// ABOUTME: Pure colour arithmetic over the shared Reading: no window, palette owner or clock.

use spaceport_settings::contrast::ink_on_chrome;
use spaceport_settings::{ColorMode, Theme, Tint};

use super::super::palette::{self, Field, Reading, Wash};
use super::*;

/// The tint hue a wash means: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as the palette reads it.
pub(crate) fn hue(tint: Tint, theme: &Theme) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => theme.primary(),
    }
}

/// The pigment `colour` mapped into `mode`'s ramp: unchanged in Full colour,
/// the neutral value in Monochrome and `hue`'s ramp in Tinted (VS-06), so the
/// Atlas ink stop leaves no hue in a monochrome plate.
pub(crate) fn mode_stop(colour: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => colour,
        ColorMode::Monochrome => palette::neutral(colour),
        ColorMode::Tinted => palette::tinted(colour, hue),
    }
}

/// The soft ink: the dye mixed 52% toward white, the Atlas `p.b`.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The study's paper for `dye` in Full colour: `mix(#160f37, dye, .28)` (Atlas
/// `volumeInk` on the dark stock; `k = 34` is not in the Atlas theme-nudge
/// list, so no theme nudge applies).
pub(crate) fn paper(dye: u32) -> u32 {
    palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` for `k = 34` stands on its own dark paper in Full colour
/// (`mix(#160f37, dye, .28)`) and keeps the shared model's mapped deep ground
/// in Mono and Tinted. The stock field is the plate itself: the sky, ridge and
/// strips show it around the art.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Deep, ColorMode::Full) => paper(wash.mark),
        (Field::Deep, ColorMode::Monochrome | ColorMode::Tinted) => wash.ground,
        (Field::Pale, _) => wash.ground,
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The study's ink `F`: `mix(#fff8fb, dye, .11)`, with the fixed stop mapped
/// into `mode`'s ramp before mixing.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The dyed accent `A` the sunset's foot and sun's foot take:
/// `mix(soft, #ff4b96, .14)` on the dark stock, with the fixed stop mapped
/// into `mode`'s ramp before mixing.
pub(crate) fn accent_stop(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The companion `B` the sunset's mid stop, grid and chrome take:
/// `mix(dye, #63e6ff, .22)` on the dark stock, with the fixed stop mapped into
/// `mode`'s ramp before mixing.
pub(crate) fn companion_stop(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The third ink `Y` the sun's head and the folded tab's sun take:
/// `mix(second ink, #ffc052, .45)`, with the fixed stop mapped into `mode`'s
/// ramp before mixing.
pub(crate) fn sun_stop(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// `colour` held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// plate `reading` paints: AX-02 moves a stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The painted light ink `F`: the stars, the glint and the chrome host's white
/// bands, held to the graphic floor over the paper.
pub(crate) fn light_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(ink(reading, mode, hue), reading, palette::GRAPHIC_CONTRAST)
}

/// The painted accent `A`: the sunset's foot, the sun's foot, the chrome
/// host's accent band and the folded sun's foot, held to the graphic floor
/// over the paper.
pub(crate) fn dye_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        accent_stop(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The painted companion `B`: the chrome host's blue bands, held to the
/// graphic floor over the paper.
pub(crate) fn companion(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        companion_stop(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The painted third ink `Y`: the sun's head and the folded sun's head, held
/// to the graphic floor over the paper.
pub(crate) fn sun_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        sun_stop(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// A translucent ink `colour` at `alpha` composited over the reading's ground
/// and held to the graphic floor: the grid, scrolling lines and the sunset's
/// companion stop always stand on the paper, so their opaque effective colour
/// is what AX-02 and the painter both read.
pub(crate) fn composite_ink(reading: Reading, mode: ColorMode, hue: u32, alpha: u32) -> u32 {
    let layer = palette::blend(
        reading.ground,
        companion(reading, mode, hue),
        f32::from(alpha as u8) / 255.,
    );
    held(layer, reading, palette::GRAPHIC_CONTRAST)
}

/// The sunset's companion stop at the Atlas's `0x99` alpha over the paper.
pub(crate) fn sky_mid(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    composite_ink(reading, mode, hue, SKY_STOP_ALPHA)
}

/// The four sunset stops in order: paper, paper, composite companion and
/// accent (`gradient(0, 0, 0, 85, P, P, B+'99', A)`).
pub(crate) fn sky_stops(reading: Reading, mode: ColorMode, hue: u32) -> [u32; 4] {
    let ground = reading.ground;
    let mid = sky_mid(reading, mode, hue);
    let accent = dye_ink(reading, mode, hue);
    [ground, ground, mid, accent]
}

/// The static perspective grid's held opaque colour, the Atlas `B` at `0xa4`
/// over the paper.
pub(crate) fn grid_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    composite_ink(reading, mode, hue, GRID_ALPHA)
}

/// The scrolling horizontal lines' held opaque colour, the Atlas `B` at
/// `0xc4` over the paper.
pub(crate) fn scroll_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    composite_ink(reading, mode, hue, SCROLL_ALPHA)
}

/// The seven chrome host stops in order: `B, F, F, B, P, A, F`, every stop
/// held to the graphic floor except the paper ground.
pub(crate) fn chrome_stops(reading: Reading, mode: ColorMode, hue: u32) -> [u32; 7] {
    let companion = companion(reading, mode, hue);
    let light = light_ink(reading, mode, hue);
    let accent = dye_ink(reading, mode, hue);
    let ground = reading.ground;
    [companion, light, light, companion, ground, accent, light]
}

/// `colour` as the `rrggbbaa` value GPUI's `rgba()` paints at `alpha` out of
/// 255, so an Atlas alpha suffix (`F + 'bb'`) is built deliberately rather than
/// mistaken for an opaque palette colour.
pub(crate) fn paint_with_alpha(colour: u32, alpha: u32) -> u32 {
    ((colour & 0x00ff_ffff) << 8) | (alpha & 0xff)
}

/// `colour` as an opaque `rrggbbaa` value.
pub(crate) fn opaque(colour: u32) -> u32 {
    paint_with_alpha(colour, 0xff)
}

/// The star field's ink: the held light ink at the Atlas's `0xbb` alpha.
pub(crate) fn star_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    paint_with_alpha(light_ink(reading, mode, hue), STAR_ALPHA)
}

/// Whether the study stock is the dark branch of `volumeInk`: Raster Rush's
/// `#160f37` is a dark stock (`luminance(#160f37) < .32`), so `dark` is true
/// and the field is [`Field::Deep`] in both themes.
#[cfg(test)]
pub(crate) fn study_is_dark() -> bool {
    spaceport_settings::contrast::luminance(STUDY_PAPER) < 0.32
}
