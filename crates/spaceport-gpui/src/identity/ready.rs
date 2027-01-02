// ABOUTME: Ready's art (Atlas vintageArt i = 10, treatment 46): the 355 × 110 Commodore 64 BASIC plate, its PET glyph, pixel lettering and blinking cursor.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the pet ROM and masks, the pixel glyphs, the layout and the folded tab.

//! Treatment 46, Ready (PRD §71, issue #2058): a 355 × 110 px plate with square
//! corners (Atlas `.badge.retro { border-radius: 0; overflow: hidden }`), one
//! of the vintage studies the Atlas draws in its own canvas at the plate's own
//! size (`vintageArt`, `vintage[10] = ['Ready', 'Commodore 64', …, 355, 110]`,
//! `k = treatment − 1 = 45`, so `i = k − 35 = 10`). The treatment's `k` is 45
//! and its CSS class is `t45` (the page carries no `.retro.t45` rule). The
//! Atlas branch and PRD §71 are the design's source of truth.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **light surround** `rect(0, 0, W, H, b)` in `b = #b6b3ff`;
//! - the **dark BASIC screen** `rect(12, 9, W − 24, H − 18, a)` in
//!   `a = #3933a5`, a 12 × 9 inset on all sides at the standard plate;
//! - the **centred title** `pix('****  ' + prj + '  ****', W / 2, 17, 2, b, 2,
//!   0, true)`: the uppercased project between two six-character asterisk runs
//!   at 2 × 2 pixel cells, centred on the screen;
//! - the **pet glyph** `pet(22, 41, 4, b, F)`: eight mask rows of eight bits
//!   rendered as 4 × 4 cells at `(22, 41)` (32 × 32 px). For `C = 0` the mask is
//!   the Atlas `figures[F]` table (the five original pet masks); for `C > 0` it
//!   is `rom[5(C − 1) + F]`, one of the fifteen 8 × 8 ROM glyphs. The glyph is
//!   never synthesised from a name;
//! - the **oversized host** `pix(upper, 65, 43, 4, b, 3, 1)`: the uppercased
//!   host at 4 px rows, 3 px columns and 1 px heavy weight (19 px a character,
//!   28 px tall);
//! - the **TAB line** `pix('TAB ' + code, 239, 51, 2, b, 2, 1)`: the static
//!   `TAB ` label and the session ordinal at 2 px rows, 2 px columns and a 1 px
//!   heavy weight, on the host band to the right of the pet;
//! - the **READY prompt** `pix('READY.', 28, 80, 2, b)` and the **block
//!   cursor** `rect(108, 79, 12, 16, b)`, painted only while `t % 1 < .58`.
//!
//! **F** (`styleOf`) selects the pet mask inside the session's `C` (`cutOf`)
//! row, and **C** selects the mask family; the detail seed **D** places nothing
//! in this branch. The Atlas declares the Park-Miller stream `rnd = seed(D)` for
//! every vintage study but `i = 10` draws nothing from it; the plate is a pure
//! function of `F` and `C`. **E** is not read here either: the two tables are
//! addressed by `F` and `C` directly.
//!
//! Motion: only the block cursor blinks, at `t % 1 < .58`, and only on the
//! expanded plate. The rest frame `t = 0` shows the cursor, so a plate that may
//! not animate (ID-05, MT-02) still shows the prompt as the Atlas draws it, and
//! the folded tab draws no cursor and never reads a clock.
//!
//! The folded tab follows the Atlas's 172 × 32 mini strip: the light strip
//! `rect(0, 0, 172, 32, b)`, the dark inset `rect(4, 4, 164, 24, a)`, the same
//! eight pet bytes at 2 × 2 starting `(9, 8)` (16 × 16 px, never filtered or
//! synthesised) and the condensed uppercase key text `pix(key.toUpperCase(),
//! 32, 9, 2, b, 1.45, 1)`. The app's folded tab is the shared 148 × 32
//! geometry (112..240 wide): the strip fills the tab, the dark screen insets
//! 4 px, the 26 px art box at the 8 px inset carries the same 16 × 16 pet at
//! `(9, 8)` on the strip (local `(1, 5)` in the box), and the shared line is
//! painted in the configured mono face in the title column between the art box
//! and the trailing inset. The tab keeps square corners (`.badge.retro`). The
//! mini's condensed pixel key text is not drawn as pixels: the app's shared
//! line must be measured by the configured faces (AX-02), as Workbench and
//! Sprite draw their folded lines.
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 10`:
//!
//! - **Full colour**: `i = 10` is not in the `#ffffff` dyed-white list
//!   `[0, 2, 12, 14]` and not in the `#000080` list `{1, 5, 15}`, so `enamel`
//!   is the generic formula — every raw colour is mixed `strength > 38 ? .84 :
//!   .42` (below `i >= 20`, so `.42`) toward the tone body `v < .5 ? mix(black,
//!   dye, 2v) : mix(dye, white, 2v − 1)` where `v = (.28R + .55G + .17B) / 255`
//!   and `strength = max − min`. Both `a` (`#3933a5`, tone 0.2826, strength
//!   114) and `b` (`#b6b3ff`, tone 0.7559, strength 76) exceed strength 38, so
//!   both take the `.84` share: the dark screen comes from the low tone body
//!   and the bright surround and phosphor from the high one;
//! - **Mono** and **Tinted**: the Atlas maps each fixed colour's tonal value
//!   through its pivot ramp; this module uses the shared VS-06 ramps
//!   ([`ready::inks::mode_stop`](inks::mode_stop)) for `a` and `b`, so a
//!   monochrome plate carries no hue and a tinted one stays on its hue.
//!
//! The plate's field is [`Field::Deep`](super::palette::Field::Deep): the dark
//! screen `a` is what every word sits on, and its mapped luminance stays below
//! 0.5 for all twenty dyes in every mode and tint (0.060 for fixture 01 in
//! Full, 0.065 in Mono, at most 0.305 on a white tint). [`stock`] makes the
//! mapped screen the wash's ground, so [`Reading`](super::palette::Reading)
//! applies AX-02's backdrop-first floors to the ground every word stands on.
//! The bright `b` is held to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the
//! ground for the surround, the pet and the cursor, and the screen `a` resolves
//! to the reading's own ground.
//!
//! The words take the shared role inks over the reading's dark screen: the
//! project and ordinal `reading.text`, the host and the static `TAB ` and
//! `READY.` labels `reading.muted`, as every other treatment's display list
//! does. The shared [`Reading`] holds both to AX-02's text floor.
//!
//! Recorded deviations from the Atlas canvas, all for review:
//!
//! - **Pixel lettering and the text path.** The Atlas sets the title, host,
//!   `TAB ` and `READY.` in its 5 × 7 bitmap `pix` face. This module
//!   transcribes the **whole** Atlas `inkfont` table (all 75 glyph rows,
//!   including the five lowercase descenders) and draws a run as pixels when
//!   every character is in the table, as Sprite draws its bitmap project line;
//!   a run with any character the table lacks keeps native shaping as a whole
//!   in the configured faces, so a CJK, emoji or unsupported run is never
//!   dropped. The Atlas uppercases the project, the host and the key before
//!   `pix`; the bitmap path does the same ASCII uppercasing, while the native
//!   fallback draws the model's own case. The fitted strings stay in the
//!   display list for measure, accessibility and elision; the bitmap layer
//!   draws exactly the fitted string the measure step returned.
//! - **Shared role inks.** The Atlas draws the bright `b` on the surround, the
//!   pet, the cursor and every word. The app keeps `b` for the surround, the
//!   pet and the cursor (held to the text floor over the screen) and draws the
//!   words in the shared role map — `reading.text` for the project and the
//!   ordinal, `reading.muted` for the host and static labels — so every word
//!   clears AX-02's contrast floors in every mode, tint and theme.
//! - **Model ordinal.** The Atlas prints `'TAB ' + code`, where `code` is the
//!   two-digit zero-padded ordinal (`01`). The app prints the static `TAB `
//!   label and the model's literal `#n` ordinal (`Role::Ordinal`), as
//!   Workbench prints `UNIT ` and `#n`. The expanded plate prints no
//!   `Role::Code`; the folded tab prints the whole shared line including the
//!   code.
//! - **Centred title and fitting.** The Atlas centres
//!   `'****  ' + prj + '  ****'` at `W / 2`. The app centres the fitted
//!   decorated title in the 331-unit title column (the plate less the 12 px
//!   screen inset on both sides) and reserves both six-character asterisk runs
//!   at the pixel advance in the project's room, so the centred row never
//!   touches the screen edges. The project and the host are elided with whole
//!   grapheme clusters by the shared measure step: the project to the title
//!   column, the host to the 174 units between its lead at x = 65 and the TAB
//!   lead at x = 239 (the Atlas sets no maximum). The `TAB ` line's room is the
//!   100 units between x = 239 and 4 px inside the screen's right edge; the
//!   ordinal is measured whole and never cut. When larger text scales the pixel
//!   cells past that room, the line keeps the lead and draws in the configured
//!   mono face at the body size instead of overrunning the screen.
//! - **Plate growth (AX-02).** At 200% text the plate grows through
//!   [`plate_height`]: the dark screen grows in height, the title, the pet and
//!   host band, and the READY and cursor band follow their own computed tops,
//!   while the x leads stay the Atlas's own (`12, 22, 65, 239, 28, 108`). The
//!   pet keeps its Atlas 4 × 4 cells (32 px) at every text size; the cursor
//!   scales with the pixel unit (6 × 8 cells) and the words scale their pixel
//!   cells with the body. The surround and screen fill the grown plate.
//! - **Tab mini-canvas units.** The Atlas mini is 172 × 32; the app's tab is
//!   the shared 148 × 32 geometry (112..240 wide). The strip is drawn in the
//!   tab's own pixels with its 4 px dark inset; the 26 px art box at the 8 px
//!   leading inset holds the Atlas mini's 16 × 16 pet at the strip's `(9, 8)`
//!   (local `(1, 5)` in the box), and the title column runs from x = 38 to the
//!   8 px trailing inset. The mini's left-hand shapes behind the art box are
//!   the same light strip and dark screen already painted, so the tab draws
//!   them once.
//! - **Plate outline and shadow.** The Atlas's `.badge.retro` carries
//!   `box-shadow: 0 4px 10px #12131d33`; as with the other vintage studies that
//!   drop shadow is not painted, and the plate's outer 1 px outline is the
//!   shared `Reading::edge` through `badge.border_1()` rather than the Atlas
//!   surround's own edge. The branch paints no gradients and no alpha suffixes.
//! - **The Atlas detail stream.** `D` seeds the Atlas's Park-Miller stream but
//!   `i = 10` draws nothing from it; no seeded shape is painted, exactly as for
//!   Workbench (`i = 2`).

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the surround, screen, pet, pixel words, cursor and
/// folded strip — lives beside this file in `paint.rs`, the branch's inks in
/// `inks.rs` and its plain geometry in `shapes.rs`, so the model here holds no
/// GPUI type.
mod inks;
mod paint;
mod shapes;

pub(crate) use inks::*;
pub(crate) use paint::body;
pub(crate) use shapes::*;

/// The treatment ID Ready draws (PRD §71, issue #2058).
pub(crate) const TREATMENT: u8 = 46;

/// The size every body word is shaped at, against the body's `text_size`: the
/// Atlas draws the title, `TAB ` line and `READY.` at 2 × 2 pixel cells
/// (7 rows = 14 px) and the host at 4 × 4 cells (28 px), so the body's 14 px
/// line is the basic line and the project is `14 / 14 = 1×`.
pub(crate) const LINE_SIZE: f32 = 14.;
pub(crate) const PROJECT_SIZE: f32 = 14.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 28 px against the 14 px basic line, [`HOST_SCALE`] times
/// the body: `pix(upper, 65, 43, 4, b, 3, 1)`.
pub(crate) const HOST_SIZE: f32 = 28.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Ready's expanded plate: 355 × 110, square corners
/// (`.badge.retro { border-radius: 0 }`), with the centred title column inside
/// the 12 px dark-screen inset and no mark beside the text, because the whole
/// canvas is the plate's own art. The width is fixed, so the narrowest and
/// widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 4.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Ready's folded tab: 32 px tall, square corners (`.badge.retro`), with the
/// 26 px pet box at the leading 8 px inset and the shared line in the title
/// column between the box and the trailing 8 px inset.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 4.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 4.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the vintage art draws in: the canvas is the plate's own size
/// (`vintage[10]` has `[355, 110]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 355.;
pub(crate) const PLATE_HEIGHT: f32 = 110.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas `vintageArt` fixed inks for `i = 10`, before the branch's `enamel`
/// or mode mapping: the dark BASIC screen `a = #3933a5` and the light surround,
/// pet and phosphor `b = #b6b3ff`, and the black and white the generic
/// `enamel` mixes into its tone body.
pub(crate) const SCREEN: u32 = 0x0039_33A5;
pub(crate) const PHOSPHOR: u32 = 0x00B6_B3FF;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;

/// How far the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 10` is
/// below the `i >= 20` `.56` branch). Both `a` and `b` exceed 38.
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_STRENGTH: u32 = 38;

/// The dark BASIC screen `rect(12, 9, W − 24, H − 18, a)`: its left and top
/// insets, its 12 px sides and its 9 px bottom inset from the plate's edges.
pub(crate) const SCREEN_LEFT: f32 = 12.;
pub(crate) const SCREEN_TOP: f32 = 9.;
pub(crate) const SCREEN_SIDE: f32 = 12.;
pub(crate) const SCREEN_BOTTOM: f32 = 9.;

/// The vertical padding the plate's screen carries above and below its
/// content: the 9 px inset of the surround.
pub(crate) const V_PAD: f32 = SCREEN_TOP;

/// The title column inside the screen and the Atlas title top: `pix('****  ' +
/// prj + '  ****', W / 2, 17, …)`. The column is the screen itself, 331 units
/// from x = 12 to x = 343, centred at `W / 2 = 177.5`.
pub(crate) const TEXT_LEAD: f32 = 12.;
pub(crate) const TEXT_TRAIL: f32 = 12.;
pub(crate) const TITLE_COLUMN: f32 = PLATE_WIDTH - TEXT_LEAD - TEXT_TRAIL;
pub(crate) const TITLE_TOP: f32 = 17.;
/// The two six-character asterisk runs around the project: `'****  '` and
/// `'  ****'`.
pub(crate) const TITLE_LEAD_DECOR: &str = "****  ";
pub(crate) const TITLE_TRAIL_DECOR: &str = "  ****";

/// The pet glyph `pet(22, 41, 4, b, F)`: its lead and top on the standard
/// plate, and the 4 px cell it renders each mask bit as (32 × 32 px for the
/// eight-by-eight mask). The pet keeps its Atlas cells at every text size.
pub(crate) const PET_LEFT: f32 = 22.;
pub(crate) const PET_TOP: f32 = 41.;
pub(crate) const PET_SCALE: f32 = 4.;

/// The oversized host `pix(upper, 65, 43, 4, b, 3, 1)`: its lead, its 2 px
/// offset down from the pet band's top (`43 = 41 + 2`) and the 174 units it
/// keeps clear of the TAB line's lead at x = 239 (`239 − 65`).
pub(crate) const HOST_LEAD: f32 = 65.;
pub(crate) const HOST_TOP_PAD: f32 = 2.;
pub(crate) const HOST_MAX_WIDTH: f32 = 174.;

/// The 10-unit gap between the title row and the pet/host band
/// (`41 − (17 + 14)`).
pub(crate) const BAND_GAP: f32 = 10.;

/// The TAB line `pix('TAB ' + code, 239, 51, 2, b, 2, 1)`: its lead, its 10 px
/// offset down from the pet band's top (`51 = 41 + 10`) and the 100-unit room
/// from x = 239 to 4 px inside the screen's right edge (`343 − 4 − 239`).
pub(crate) const TAB_LEAD: f32 = 239.;
pub(crate) const TAB_TOP_PAD: f32 = 10.;
pub(crate) const TAB_MAX_WIDTH: f32 = 100.;

/// The READY prompt `pix('READY.', 28, 80, 2, b)` and the block cursor
/// `rect(108, 79, 12, 16, b)` on the standard plate: the prompt's lead and
/// top, the 7-unit gap under the pet/host band (`80 − 73`), the cursor's
/// 12 × 16 cells, the 1 px it sits above the prompt, the 4 px gap after the
/// prompt's 36-unit advance, and the 6 px pad under the cursor to the screen's
/// foot (`101 − 95`).
pub(crate) const READY_LEAD: f32 = 28.;
pub(crate) const READY_TOP: f32 = 80.;
pub(crate) const READY_GAP: f32 = 7.;
pub(crate) const READY_BOTTOM_PAD: f32 = 6.;
#[cfg(test)]
pub(crate) const CURSOR_WIDTH: f32 = 12.;
#[cfg(test)]
pub(crate) const CURSOR_HEIGHT: f32 = 16.;
#[cfg(test)]
pub(crate) const CURSOR_LEFT: f32 = 108.;
#[cfg(test)]
pub(crate) const CURSOR_TOP: f32 = 79.;
pub(crate) const CURSOR_VISIBLE: f64 = 0.58;
pub(crate) const CURSOR_PERIOD: f64 = 1.;

/// The Atlas's 172 × 32 rolled-up mini strip and its 4 px dark inset.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
#[cfg(test)]
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
pub(crate) const TAB_SCREEN_INSET: f32 = 4.;

/// The mini's pet `pet(9, 8, 2, b, F)` at 2 × 2 cells, and the pet's local
/// origin inside the app's 26 px art box at the 8 px leading inset: the box
/// sits at `(8, 3)` on the 32 px tab, so the strip's `(9, 8)` is the box's
/// `(1, 5)`.
#[cfg(test)]
pub(crate) const MINI_PET: (f32, f32) = (9., 8.);
pub(crate) const MINI_PET_SCALE: f32 = 2.;
pub(crate) const TAB_PET: (f32, f32) = (1., 5.);

/// The Atlas's condensed mini key text `pix(key.toUpperCase(), 32, 9, 2, b,
/// 1.45, 1)` is mapped to the app's shared line in the configured mono face:
/// its 172 × 32 strip geometry is recorded for the tests, and the tab title
/// column starts after the 26 px art box and the 4 px mark gap at x = 38.
#[cfg(test)]
pub(crate) const MINI_KEY_LEAD: f32 = 32.;
#[cfg(test)]
pub(crate) const MINI_KEY_TOP: f32 = 9.;
#[cfg(test)]
pub(crate) const MINI_KEY_HEIGHT: f32 = 2.;
#[cfg(test)]
pub(crate) const MINI_KEY_WIDTH: f32 = 1.45;
#[cfg(test)]
pub(crate) const MINI_KEY_HEAVY: f32 = 1.;
pub(crate) const TAB_TITLE_LEAD: f32 = TAB.inset + TAB.mark + TAB.mark_gap;

/// The Atlas `pix` glyph face at `text_size`: the pixel unit (a 7-row glyph is
/// seven units tall), the column width and the heavy width. The Atlas draws the
/// title at `w = h = 2, heavy = 0`, the host at `h = 4, w = 3, heavy = 1` and
/// the `TAB ` line at `w = h = 2, heavy = 1`, which are these faces at the
/// body's 14 px (`unit = 2`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PixFace {
    /// One pixel cell down.
    pub(crate) h: f32,
    /// One column across.
    pub(crate) w: f32,
    /// Extra width for the bold `heavy` weight.
    pub(crate) heavy: f32,
}

/// The whole pixel unit at `text_size`: one glyph row, rounded to whole pixels
/// so the bitmap stays crisp, never less than one.
pub(crate) fn bitmap_unit(text_size: f32) -> f32 {
    (text_size / 7.).round().max(1.)
}

/// One 7-row line's height at `text_size`, in whole pixel cells.
pub(crate) fn row_height(text_size: f32) -> f32 {
    7. * bitmap_unit(text_size)
}

/// The title's face (`h = w = unit, heavy = 0`): `pix(…, 17, 2, b, 2, 0, …)`.
pub(crate) fn title_face(text_size: f32) -> PixFace {
    let unit = bitmap_unit(text_size);
    PixFace {
        h: unit,
        w: unit,
        heavy: 0.,
    }
}

/// The body face (`h = w = unit, heavy = unit / 2`): `pix('TAB ' + code, 239,
/// 51, 2, b, 2, 1)`; the same face with `heavy = 0` draws the READY prompt.
pub(crate) fn body_face(text_size: f32) -> PixFace {
    let unit = bitmap_unit(text_size);
    PixFace {
        h: unit,
        w: unit,
        heavy: (unit / 2.).floor(),
    }
}

/// The prompt's face (`h = w = unit, heavy = 0`): `pix('READY.', 28, 80, 2,
/// b)`.
pub(crate) fn prompt_face(text_size: f32) -> PixFace {
    PixFace {
        heavy: 0.,
        ..title_face(text_size)
    }
}

/// The host's face (`h = 2 · unit, w = 1.5 · unit, heavy = unit / 2`):
/// `pix(upper, 65, 43, 4, b, 3, 1)`.
pub(crate) fn host_face(text_size: f32) -> PixFace {
    let unit = bitmap_unit(text_size);
    PixFace {
        h: 2. * unit,
        w: 1.5 * unit,
        heavy: (unit / 2.).floor(),
    }
}

/// The title line's shaped size: `14 / 14` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The oversized host's shaped size: `28 / 14` times the body, the Atlas's
/// double-height host.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The drawn height of the body words at `text_size`: the shaped size or one
/// whole seven-row pixel line, whichever is taller (AX-02).
pub(crate) fn body_row_height(text_size: f32) -> f32 {
    text_size.max(row_height(text_size))
}

/// The drawn height of the title at `text_size`.
pub(crate) fn title_row_height(text_size: f32) -> f32 {
    project_size(text_size).max(row_height(text_size))
}

/// The drawn height of the host at `text_size`.
pub(crate) fn host_row_height(text_size: f32) -> f32 {
    host_size(text_size).max(2. * row_height(text_size))
}

/// The pet band's top at `text_size`: the Atlas 41, or the title's foot plus
/// the 10-unit band gap when larger text pushes the band down (AX-02).
pub(crate) fn band_top(text_size: f32) -> f32 {
    PET_TOP.max(TITLE_TOP + title_row_height(text_size) + BAND_GAP)
}

/// The host's top at `text_size`: the pet band's top plus the Atlas 2 px.
pub(crate) fn host_top(text_size: f32) -> f32 {
    band_top(text_size) + HOST_TOP_PAD
}

/// The pet and host band's height at `text_size`: the 32 px pet, the host and
/// its 2 px offset, or the `TAB ` line and its 10 px offset, whichever is
/// tallest.
pub(crate) fn band_height(text_size: f32) -> f32 {
    let pet = PET_SCALE * 8.;
    pet.max(HOST_TOP_PAD + host_size(text_size))
        .max(HOST_TOP_PAD + 2. * row_height(text_size))
        .max(TAB_TOP_PAD + body_row_height(text_size))
}

/// The `TAB ` line's top at `text_size`: the pet band's top plus the Atlas
/// 10 px.
pub(crate) fn tab_top(text_size: f32) -> f32 {
    band_top(text_size) + TAB_TOP_PAD
}

/// The READY prompt's top at `text_size`: the Atlas 80, or the pet band's foot
/// plus the 7-unit gap when larger text pushes the band down (AX-02).
pub(crate) fn ready_top(text_size: f32) -> f32 {
    READY_TOP.max(band_top(text_size) + band_height(text_size) + READY_GAP)
}

/// The block cursor's box at `text_size`: `READY_LEAD + 36 · unit + 4 · unit`
/// across (the READY advance plus its 4-cell gap, `108` at the body), `ready_top
/// − unit / 2` down (`79` at the body), and `6 × 8` cells wide and tall (12 ×
/// 16 at the body).
pub(crate) fn cursor_rect(text_size: f32) -> (f32, f32, f32, f32) {
    let unit = bitmap_unit(text_size);
    (
        READY_LEAD + 40. * unit,
        ready_top(text_size) - unit / 2.,
        6. * unit,
        8. * unit,
    )
}

/// The dark screen's height at `text_size`: from its top to the READY band's
/// foot plus the 6 px bottom pad.
pub(crate) fn screen_height(text_size: f32) -> f32 {
    let (_, cursor_top, _, cursor_height) = cursor_rect(text_size);
    let foot = (ready_top(text_size) + body_row_height(text_size)).max(cursor_top + cursor_height);
    foot + READY_BOTTOM_PAD - SCREEN_TOP
}

/// The expanded plate's height at `text_size`: the 110-unit Atlas plate, or
/// the grown screen with its 9 px surround top and bottom when larger text
/// outgrows it (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    let grown = SCREEN_TOP + screen_height(text_size) + SCREEN_BOTTOM;
    PLATE_HEIGHT.max(grown)
}

/// The dark screen's rectangle on a `width × height` plate: the 12 × 9 inset
/// at the standard plate, growing only in height as the plate grows.
pub(crate) fn screen_rect(width: f32, height: f32) -> (f32, f32, f32, f32) {
    (
        SCREEN_LEFT,
        SCREEN_TOP,
        width - 2. * SCREEN_SIDE,
        height - SCREEN_TOP - SCREEN_BOTTOM,
    )
}

/// The Atlas title string around `project`: the two six-character asterisk
/// runs with the ASCII-uppercased project between them.
pub(crate) fn title_string(project: &str) -> String {
    format!(
        "{TITLE_LEAD_DECOR}{}{TITLE_TRAIL_DECOR}",
        project.to_ascii_uppercase()
    )
}

/// Whether the whole decorated title is in the pixel table and draws as
/// pixels; a run the table lacks keeps native shaping as a whole.
pub(crate) fn title_bitmap_supports(project: &str) -> bool {
    pix_supported(&title_string(project))
}

/// The pixel advance of the two asterisk runs at `project_size(text_size)`,
/// when the decorated title draws as pixels (AX-02 reserves it in the project's
/// room).
pub(crate) fn title_decor_advance(project: &str, text_size: f32) -> Option<f32> {
    if !title_bitmap_supports(project) {
        return None;
    }
    let face = title_face(project_size(text_size));
    Some(2. * 6. * pix_step(face))
}

/// The pixel advance of the uppercased `project` alone at
/// `project_size(text_size)`, when the decorated title draws as pixels.
pub(crate) fn title_project_advance(project: &str, text_size: f32) -> Option<f32> {
    if !title_bitmap_supports(project) {
        return None;
    }
    let face = title_face(project_size(text_size));
    Some(pix_advance(&project.to_ascii_uppercase(), face))
}

/// The bitmap title's box on the plate: centred at `width / 2` exactly as the
/// Atlas `center` flag centres it, sized to the drawn ink and one seven-row
/// pixel line tall. Returns `(left, top, width, height)`.
pub(crate) fn title_box(project: &str, text_size: f32, width: f32) -> (f32, f32, f32, f32) {
    let face = title_face(project_size(text_size));
    let text = title_string(project);
    let ink = pix_ink_width(&text, face);
    let offset = ((text.chars().count() as f32 * pix_step(face) - face.w) / 2.).floor();
    (width / 2. - offset, TITLE_TOP, ink, 7. * face.h)
}

/// The native title fallback's box: the whole 331-unit title column at the
/// Atlas title top.
pub(crate) fn title_fallback_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        TEXT_LEAD,
        TITLE_TOP,
        TITLE_COLUMN,
        title_row_height(text_size),
    )
}

/// Whether the uppercased host is in the pixel table.
pub(crate) fn host_bitmap_supports(host: &str) -> bool {
    let stripped = strip_isolates(host);
    !stripped.is_empty() && pix_supported(&stripped.to_ascii_uppercase())
}

/// The pixel advance of the uppercased `host` at `text_size`, when it draws as
/// pixels; `None` when the run needs native shaping (AX-02).
pub(crate) fn host_bitmap_advance(host: &str, text_size: f32) -> Option<f32> {
    let stripped = strip_isolates(host);
    if stripped.is_empty() || !pix_supported(&stripped.to_ascii_uppercase()) {
        return None;
    }
    let face = host_face(text_size);
    Some(pix_advance(&stripped.to_ascii_uppercase(), face))
}

/// The bitmap host's box: the Atlas host lead and top, sized to the drawn ink
/// and one seven-row host line tall.
pub(crate) fn host_box(host: &str, text_size: f32) -> (f32, f32, f32, f32) {
    let face = host_face(text_size);
    let text = strip_isolates(host).to_ascii_uppercase();
    (
        HOST_LEAD,
        host_top(text_size),
        pix_ink_width(&text, face),
        7. * face.h,
    )
}

/// The native host fallback's box: the host lead, the host top, the 174-unit
/// room clear of the TAB line and the host's grown height.
pub(crate) fn host_fallback_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        HOST_LEAD,
        host_top(text_size),
        HOST_MAX_WIDTH,
        host_row_height(text_size),
    )
}

/// Strip the bidi isolates the display list wraps a host in: the pixel path
/// draws the glyphs themselves, and no pixel glyph exists for U+2068 or
/// U+2069, so the run's support and advance read the bare text.
pub(crate) fn strip_isolates(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .collect()
}

/// The Atlas `'TAB ' + code` line the app prints: the static `TAB ` label and
/// the model's literal `#n` ordinal.
pub(crate) fn tab_line_string(ordinal: &str) -> String {
    format!("TAB {ordinal}")
}

/// Whether the `TAB ` line and its ordinal are in the pixel table.
pub(crate) fn tab_line_bitmap_supports(ordinal: &str) -> bool {
    pix_supported(&tab_line_string(ordinal))
}

/// Whether the `TAB ` line draws as pixels inside its 100-unit room: the run
/// is in the table and the scaled pixel cells fit between the Atlas lead at
/// x = 239 and 4 px inside the screen's right edge. A larger text size whose
/// pixels would overrun the screen keeps the lead and falls back to the
/// configured mono face instead.
pub(crate) fn tab_line_bitmap_fits(ordinal: &str, text_size: f32) -> bool {
    tab_line_bitmap_supports(ordinal) && tab_line_box(ordinal, text_size).2 <= TAB_MAX_WIDTH + 0.01
}

/// The bitmap `TAB ` line's box: the Atlas lead and top, the static label's
/// four-character advance plus the ordinal's ink width, and one seven-row body
/// line tall.
pub(crate) fn tab_line_box(ordinal: &str, text_size: f32) -> (f32, f32, f32, f32) {
    let face = body_face(text_size);
    let step = pix_step(face);
    let ordinal = ordinal.to_ascii_uppercase();
    let width = 4. * step + pix_ink_width(&ordinal, face);
    (TAB_LEAD, tab_top(text_size), width, 7. * face.h)
}

/// The native `TAB ` fallback's box: the Atlas lead and top, the 100-unit
/// room inside the screen and one grown body line.
pub(crate) fn tab_line_fallback_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        TAB_LEAD,
        tab_top(text_size),
        TAB_MAX_WIDTH,
        body_row_height(text_size),
    )
}

/// The bitmap READY prompt's box: the Atlas lead and top, the prompt's ink
/// width and one seven-row body line tall.
pub(crate) fn prompt_box(text_size: f32) -> (f32, f32, f32, f32) {
    let face = prompt_face(text_size);
    (
        READY_LEAD,
        ready_top(text_size),
        pix_ink_width("READY.", face),
        7. * face.h,
    )
}

/// The folded tab's title column for a `width`-wide tab: returns `(x, width)`
/// in tab pixels, from the 4 px gap after the 26 px art box at x = 38 to the
/// 8 px trailing inset.
pub(crate) fn tab_title_box(width: f32) -> (f32, f32) {
    (TAB_TITLE_LEAD, (width - TAB_TITLE_LEAD - TAB.inset).max(0.))
}

/// `form` clamped to the five pet masks, as Professional and Workbench clamp
/// their study's finite tables: past the fifth, the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `cut` clamped to the four mask families: `0` the five original figures and
/// `1..=3` the ROM rows; past the fourth, the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// When this process first drew a Ready plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The cursor's clock in seconds: zero where the plate may not animate (ID-05,
/// MT-02) or on the folded tab, which draws no cursor, and the elapsed seconds
/// otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// Whether the block cursor is visible at `elapsed` seconds: `t % 1 < .58`, so
/// the rest frame `t = 0` and the first 58% of every second show it.
pub(crate) fn cursor_visible(elapsed: f64) -> bool {
    elapsed.rem_euclid(CURSOR_PERIOD) < CURSOR_VISIBLE
}

/// Where one plate's sheet stands, in the plate's own pixels: the canvas
/// origin and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The canvas origin across the plate.
    pub(crate) x: f32,
    /// The canvas origin down the plate.
    pub(crate) y: f32,
    /// One sheet unit across, in logical pixels.
    pub(crate) ux: f32,
    /// One sheet unit down, in logical pixels.
    pub(crate) uy: f32,
}

impl Frame {
    /// The expanded plate's frame: the plate's own 355 × 110 sheet at one unit
    /// per plate pixel, with the plate's dynamic height when it has grown for
    /// larger text (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: 1.,
            uy: 1.,
        }
    }

    /// The folded tab's frame: the tab's own pixels at one unit per pixel.
    pub(crate) fn tab(_metrics: Metrics) -> Self {
        Self {
            x: 0.,
            y: 0.,
            ux: 1.,
            uy: 1.,
        }
    }

    /// This frame moved to the canvas origin `(ox, oy)`.
    pub(crate) fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    /// A point of the sheet's canvas in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.ux, self.y + y * self.uy)
    }
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (D3.36).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px pet box at the tab's leading
/// inset, on the physical left in every locale (D3.36).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The hero reading the production painter hands the plate: the dark screen's
/// mapped stock, after the shared contrast pass.
#[cfg(test)]
pub(crate) fn reading_of(
    dye: u8,
    mode: spaceport_settings::ColorMode,
    tint: spaceport_settings::Tint,
    theme: &spaceport_settings::Theme,
) -> Reading {
    let field = Field::Deep;
    let stocked = Wash::of(dye, mode, field, tint, theme.primary())
        .map(|wash| stock(wash, mode, hue(tint, theme)));
    Reading::of(stocked, field, theme)
}
