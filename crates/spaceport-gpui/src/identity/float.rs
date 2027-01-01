// ABOUTME: Float's art (Atlas volumeArt ix = 15, PRD §56): the 346 × 92 glass plate, lens, dimples, glint and bubbles.
// ABOUTME: Data and plain geometry: the lens rings, the dimple arrangements, the gradient stops and the volume inks.

//! Treatment 31, Float (PRD §56): the Atlas `volumeArt` branch `ix = 15`
//! (`k = 30`, so the Atlas CSS class is `t30`) drawing in its own 346 × 92
//! canvas (`volume[15]`: `['Float', 'Aqua interfaces', …, 'e6f4ff 102c46 ff5b23
//! 2763f4 65dcfc', 346, 92]`) at one unit per logical pixel.
//!
//! The expanded plate is the Atlas `.folio.t30` pill: `border-radius: 60px`
//! ([`CORNER_RADIUS`]), so the badge's rounded box is the plate's own outline,
//! with the standard 1 px edge. `.folio.t30`'s `box-shadow` (`0 3px 7px
//! #11246244, inset 0 1px white`) is not painted: the app's treatments draw
//! their edge and field alone, with no drop shadow ([`EXPANDED`]).
//!
//! The expanded plate follows the Atlas `if (ix === 15)` branch in order:
//!
//! - the plate field `box(0, 0, W, H, gradient(0, 0, 0, H, L, L+'33', B+'3a',
//!   F+'32', L+'66'))`, five evenly spaced stops over the full height
//!   ([`plate_stops`]);
//! - the clear label plane `bevel(13, 4, 318, 28, L+'a6')`: a 14-unit rounded
//!   rectangle in the light ink at 166/255 alpha behind the words
//!   ([`LABEL_BOX`], [`LABEL_RADIUS`], [`LABEL_ALPHA`]);
//! - the glass lens at `(48, 46)` (PRD §56: "Put a 40-unit glass lens at
//!   (48,46) under a specular ellipse"): the outer 40-unit disc filled by the
//!   vertical gradient `L → A → D → A` over y = 2..87 and stroked in `F` at
//!   108/255 alpha, 1 unit wide; the inner 36-unit disc filled `D → A → A → L`
//!   over y = 10..82; the `C` rim at radius 33 (no rim, a 6-unit dark `D` rim,
//!   a 6-unit light `L` rim or a 15-unit heavy dark `D` rim); and the 21-unit
//!   centre disc, `D` at 113/255 when the Atlas `safe(A)` reads `#ffffff`
//!   (`lum(A) <= .32`) or `L` at 142/255 otherwise ([`centre_ink`]);
//! - the specular ellipse: centre `(48 + 18·cos(1.57C), 46 + 18·sin(1.57C))`,
//!   radii 21 × 12, turned `−0.15` radians, filled with `L` falling from opaque
//!   at y = 11 to transparent at y = 38 ([`glint_centre`], [`glint_outline`]);
//! - `1 + F` dimples, each filled with the vertical gradient `L → B → D` over
//!   y = 27..68 and stroked in `D` 1.2 units wide: one 13-unit dimple at the
//!   lens centre for `F = 0`, and `1 + F` 9-unit dimples on radius 15 for
//!   `F = 1…4` (PRD §56: "F=0 centers one large dimple. F=1…4 places 1+F
//!   dimples on radius 15", [`expanded_dimples`]);
//! - five tiny bubbles, drawn over the static lens and reading the clock.
//!
//! The Atlas branch reads `F` (`id`), `C` (`cut`) and the clock alone: the
//! detail seed `D` places nothing in this treatment. `F` selects the dimple
//! arrangement; `C` selects the rim, rotates the glint by `1.57C` radians and
//! puts the folded tab's dimple fill on the dark lens; `D` is not read.
//!
//! Motion: only the five bubbles rise. Bubble `i` stands at
//! `x = 69 + 3·sin(3i + t)`, `y = 71 − ((8t + 13i) mod 52)` with radius
//! `1.2 + 0.35i` in the light ink at 132/255 alpha ([`bubbles_at`]). Every
//! dimple, the rim, the glint and the lens sit still, so the five dimple
//! arrangements stay stationary and countable. A plate that may not animate
//! (ID-05, MT-02) draws the rest frame `t = 0`, and the folded tab draws no
//! bubbles and never reads a clock ([`rise`]).
//!
//! The folded tab is the Atlas's 28 × 28 mini canvas scaled into the 26 px art
//! box: the lens disc radius 13 at (14, 14) filled `L → A → B` over y = 1..28;
//! `C = 1` the 3-unit dark `D` ring at radius 12, `C = 2` the 3-unit light `L`
//! ring at radius 12 and `C = 3` the dark `D` disc of radius 9; the 3-unit `L`
//! glint on radius 9 at `1.57C`; one centred 5.5-unit dimple for `F = 0` and
//! `1 + F` 3.55-unit dimples on radius 6 otherwise, filled `L` and stroked `D`
//! when `C = 3` and filled `D` and stroked `L` on the other cuts
//! ([`tab_rim`], [`tab_dimples`], [`tab_dimple_fill_light`]). The tab keeps the
//! Atlas `.folio.mini:is(.t21,.t19,.30)` 26 px pill corners and 5 px leading
//! inset; our tab has one inset for both ends, so the trailing inset is 5 too.
//!
//! Inks follow the Atlas `volumeInk` for `k = 30`: the row is `e6f4ff 102c46
//! ff5b23 2763f4 65dcfc` (paper, ink, a, b, y) and `lum(#e6f4ff) > .32`, so
//! `dark` is false and the study is pale: `light = L = P` and `deep = D = F`
//! in both themes. In Full colour `P = mix(#e6f4ff, dye, .18)`, `F =
//! mix(#102c46, dye, .11)`, `A = mix(dye, #ff5b23, .14)`, `B = mix(soft,
//! #2763f4, .22)` and `Y = mix(other, #65dcfc, .45)`, with
//! `soft = mix(dye, white, .52)`. `k = 30` is in the Atlas theme-nudge list
//! `[15, 16, 20, 24, 30]`, so on a dark interface theme the paper is nudged
//! 6.2% toward black ([`paper`], [`stock`]).
//!
//! Deliberate deviations from the Atlas branch, each with its reason:
//!
//! - Mono and Tinted use the shared VS-06 model rather than the Atlas's own
//!   `tone()` ramp: the stock is the mapped dye mixed 86% toward white
//!   ([`stock`], as Primary maps its pale stock), and each study stop is
//!   mapped into the mode's ramp ([`mode_stop`]) before it is mixed, so a
//!   monochrome plate carries no hue and a tinted one stays on its hue.
//! - AX-02 holds every solid painted stop to [`GRAPHIC_CONTRAST`](palette::
//!   GRAPHIC_CONTRAST) over the plate: the deep ink `D`/`F`
//!   ([`deep_ink`]), the dyed accent `A` ([`accent_fill`]) and the companion
//!   `B` ([`companion_fill`]). The Atlas `a`, `b` and `fg` are used raw, as
//!   the source writes them; the painted stops move only as far as the floor
//!   needs, and the gradients blend those held stops.
//! - The words take the reading's own text inks at [`TEXT_CONTRAST`](palette::
//!   TEXT_CONTRAST) over the plate, rather than the Atlas's `F`: the project
//!   line and the ordinal are `reading.text`, the host and the pane's code
//!   `reading.muted`.
//! - The Atlas `type(name, 103, 43, 28, 'UI', F, 202)` scales a run to the
//!   maximum width; the app elides it with the window's own shaping (AX-02).
//!   The project line is drawn in the configured project face at
//!   [`PROJECT_SCALE`] (`28/16`), the host line at the body size where the
//!   Atlas draws `'Data'` at 16 px in `mono(detail, 105, 69, 16)`, and the app
//!   prints the model's ordinal (`#1`, `Role::Ordinal`) where the Atlas prints
//!   `num2` (`01`). The words share one vertically centred column with
//!   [`LINE_GAP`] between the two line boxes, inside the Atlas's
//!   [`TEXT_LEAD`] and [`TEXT_TRAIL`] column (`103` and `41`, the 202-unit
//!   name maximum) and the grown plate's [`V_PAD`] (AX-02).
//! - The folded tab draws the Atlas's 28 × 28 mini canvas inside the app's
//!   26 px art box, one unit being `26 / 28` logical pixels, and the tab's
//!   pill corners are 26 px as `.folio.mini:is(.t21,.t19,.30)` states.
//! - The translucent lens gradients and the glint are painted in stop
//!   segments so each segment's two-stop GPUI gradient interpolates the Atlas
//!   stop pair exactly; the plate's own gradient uses the same segmentation.
//! - `.folio.t30`'s outer drop shadow and 1 px inset white highlight are not
//!   painted, as no treatment's badge paints a CSS box-shadow; the plate's
//!   standard 1 px edge is its outline.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is the Atlas's or PRD §56's, and the pure functions that read them
//! are pinned by `tests/float*.rs` without a window. The plain geometry and
//! stop tables are `float/geometry.rs`; the painter is `float/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::{ink_on_chrome, luminance};
use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::Density;
use super::palette::{self, Field, Reading, Wash};

mod geometry;
mod paint;

pub(crate) use geometry::*;
pub(crate) use paint::body;

/// The treatment ID Float draws (PRD §56).
pub(crate) const TREATMENT: u8 = 31;

/// When this process first drew a Float plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The bubbles' clock in seconds: the rest frame `0` where the plate may not
/// animate (ID-05, MT-02) or on the folded tab, which draws no bubbles, and
/// elapsed seconds since this process's first plate otherwise.
pub(crate) fn rise(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// The tint hue a wash means: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as the palette reads it.
pub(crate) fn hue(tint: Tint, theme: &Theme) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => theme.primary(),
    }
}

/// The pigment `colour` mapped into `mode`'s ramp: unchanged in Full colour,
/// the neutral value in Monochrome and `hue`'s ramp in Tinted (VS-06).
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

/// The study's paper for `dye`: `mix(#e6f4ff, dye, .18)`, nudged 6.2% toward
/// black on a dark interface theme because `k = 30` is in the Atlas nudge list
/// `[15, 16, 20, 24, 30]`.
pub(crate) fn paper(dye: u32, dark_theme: bool) -> u32 {
    let mixed = palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE);
    if dark_theme {
        let nudge = if study_is_dark() { 0xffffff } else { 0x000000 };
        palette::blend(mixed, nudge, THEME_NUDGE)
    } else {
        mixed
    }
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` paper with 18% of the dye in Full colour (nudged on a dark
/// theme), and the mapped dye mixed 86% toward white in Mono and Tinted, as
/// Primary's pale stock does.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field, dark: bool) -> Wash {
    let ground = match (field, mode) {
        (Field::Pale, ColorMode::Full) => paper(wash.mark, dark),
        (Field::Pale, ColorMode::Monochrome | ColorMode::Tinted) => {
            palette::blend(wash.mark, 0xffffff, MODE_STOCK_SHARE)
        }
        (Field::Deep, _) => wash.ground,
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The Atlas ink `F`/`D` for `reading`: `mix(#102c46, dye, .11)`, with the
/// study's stop mapped into `mode`'s ramp first.
pub(crate) fn study_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The Atlas accent `A`: `mix(dye, #ff5b23, .14)`, with the study's stop mapped
/// into `mode`'s ramp first.
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The Atlas companion `B`: `mix(soft, #2763f4, .22)`, with the study's stop
/// mapped into `mode`'s ramp first.
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The Atlas third ink `Y` the volume model derives despite Float painting no
/// `y` stop: `mix(second ink, #65dcfc, .45)`.
#[cfg(test)]
pub(crate) fn accent_y(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// `colour` held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// plate `reading` paints: AX-02 moves a stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The painted deep ink `F`/`D`: the outer lens stroke, the dark rims, the
/// dimple strokes and the dark folded tab ink, held to the graphic floor over
/// the plate.
pub(crate) fn deep_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        study_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The painted accent `A`: the lens and folded tab gradients' warm stop, held
/// to the graphic floor over the plate.
pub(crate) fn accent_fill(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        accent_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The painted companion `B`: the plate background and dimple gradients' blue
/// stop, held to the graphic floor over the plate.
pub(crate) fn companion_fill(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        companion_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// Whether the Atlas `safe(A)` reads `#ffffff` (the accent is dark,
/// `lum(A) <= .32`), so the 21-unit centre disc takes the deep ink `D` at
/// 113/255 rather than the light ink `L` at 142/255.
pub(crate) fn centre_is_deep(reading: Reading, mode: ColorMode, hue: u32) -> bool {
    luminance(accent_ink(reading, mode, hue)) <= SAFE_DARK
}

/// The centre disc's painted colour and alpha: the deep ink `D` at
/// [`CENTRE_ALPHA_DEEP`] when [`centre_is_deep`], and the plate's ground `L` at
/// [`CENTRE_ALPHA_LIGHT`] otherwise.
pub(crate) fn centre_ink(reading: Reading, mode: ColorMode, hue: u32) -> (u32, u32) {
    if centre_is_deep(reading, mode, hue) {
        (deep_ink(reading, mode, hue), CENTRE_ALPHA_DEEP)
    } else {
        (reading.ground, CENTRE_ALPHA_LIGHT)
    }
}
