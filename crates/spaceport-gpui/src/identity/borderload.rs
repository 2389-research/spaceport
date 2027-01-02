// ABOUTME: Border Load's art (Atlas vintageArt i = 11, treatment 47): the 366 × 104 ZX Spectrum plate, its loading border, rainbow corner, PET glyph and pixel lettering.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the border scanlines, the pixel faces, the layout and the folded tab.

//! Treatment 47, Border Load (PRD §72, issue #2075): a 366 × 104 px plate with
//! square corners (Atlas `.badge.retro { border-radius: 0; overflow: hidden }`),
//! one of the vintage studies the Atlas draws in its own canvas at the plate's
//! own size (`vintageArt`, `vintage[11] = ['Border Load', 'ZX Spectrum', …,
//! 366, 104]`, `k = treatment − 1 = 46`, so `i = k − 35 = 11`). The treatment's
//! `k` is 46 and its CSS class is `t46`; the page carries no `.retro.t46` rule,
//! so the plate takes `.badge.retro` alone (and `.retro.mini` when folded). The
//! Atlas branch and PRD §72 are the design's source of truth.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **black ground** `rect(0, 0, W, H, Z)` in `Z = #000000`, which the
//!   loading border and the display paper cover;
//! - the **white display paper** `rect(9, 10, W − 18, H − 20, L)` in
//!   `L = #ffffff`, a 9 px side and 10 px top and bottom inset — the room the
//!   PRD §72 reserves for the loading border;
//! - the **black project header** `rect(9, 10, W − 18, 23, K)` in
//!   `K = #101010`, 23 units tall across the paper;
//! - the **project** `pix(project, 19, 14, 2, L)`: the model's own project, in
//!   its own case (the branch's `pix` is handed `project`, never `prj`), at
//!   2 × 2 pixel cells in white on the header;
//! - the **diagonal rainbow corner** `rainbow(W − 80, 11, 10)`: the first four
//!   of `stripes = ['#e10016', '#f1e900', '#00c74f', '#00c4e0', '#164fbc']` as
//!   four slanted parallelograms `shape([[a, y + 2v], [a + 2v, y], [a + 3v, y],
//!   [a + v, y + 2v]], s)` at `a = x + jv`, `x = W − 80 = 286`, `y = 11`,
//!   `v = 10` (60 × 20 units, ending 11 px short of the header's right edge);
//! - the **pet glyph** `pet(22, 47, 4, K, (id + 3) % 5)`: eight mask rows of
//!   eight bits rendered as 4 × 4 cells at `(22, 47)` (32 × 32 px) in the dark
//!   ink `K`. The mask row is `(F + 3) mod 5` in every bank, as PRD §72 states
//!   ("column (F + 3) mod 5 in every bank"): the Atlas's `id` is the session's
//!   form `F`, and `C` still chooses the family — the five original figures
//!   for `C = 0` and `rom[5(C − 1) + row]` otherwise. The glyph is never
//!   synthesised from a name, and the shared tables are
//!   [`pixfont`](super::pixfont)'s;
//! - the **oversized host** `pix(upper, 67, 48, 4, K, 3, 1)`: the uppercased
//!   host at 4 px rows, 3 px columns and 1 px heavy weight (19 px a character,
//!   28 px tall);
//! - the **`TAB ` line** `pix('TAB ' + code, 241, 55, 2, K, 2, 1)`: the static
//!   `TAB ` label and the session ordinal at 2 px rows, 2 px columns and a
//!   1 px heavy weight, on the host band to the right of the pet;
//! - the **loading border**, painted last and over everything: every 2-unit row
//!   `j` of the plate in turn, `u = j + floor(15t) + id·7`, the colour
//!   `#00ffff` while `u % 13 < 4`, else `#ed1825` while `u % 9 < 4`, else
//!   `#1318b5`. Rows in the 10 px top and bottom bands (`j < 10 || j >= H − 10`)
//!   paint the full width; every row between them paints the 9 px left and
//!   right strips the paper leaves open.
//!
//! **F** (`styleOf`) places the pet mask through `(F + 3) mod 5` and phases the
//! border through `F·7`; **C** (`cutOf`) selects the mask family; the detail
//! seed **D** places nothing, because the branch draws nothing from the Atlas
//! Park-Miller stream; **E** is not read either, since the two tables are
//! addressed through `F` and `C` directly.
//!
//! Motion: only the loading border moves, and only on the expanded plate. The
//! rest frame `t = 0` is the static border a plate that may not animate (ID-05,
//! MT-02) still draws; the folded tab draws no border at all and never reads a
//! clock. No whole-field flash: a scanline only shifts by one band at a time
//! (`floor(15t)`, fifteen bands a second) and the paper, header, corner, pet
//! and words never move.
//!
//! The folded tab follows the Atlas's 172 × 32 mini strip: the black ground
//! `rect(0, 0, 172, 32, Z)`, the reverse-polarity key `pix(key, 7, 9, 2, L, 1,
//! 1)`, the spectrum corner `rainbow(103, 9, 6)` and the same eight pet bytes
//! in light pixels on black `pet(148, 8, 2, L, (id + 3) % 5)`. PRD §72 asks to
//! move the bitmap to the right, reverse the polarity, keep the corner between
//! the key and the glyph and trim the middle decoration first. The app's folded
//! tab is the shared 148 × 32 geometry (112..240 wide), whose mark box always
//! leads on the physical left (D3.36, LY-01), so the study is mapped like
//! Ready's: the black strip fills the tab, the 26 px art box at the 8 px inset
//! carries the same 16 × 16 pet reversed to light pixels on black (local
//! `(5, 5)` in the box, centred and on the Atlas's own `y = 8` of the strip),
//! the spectrum corner paints at the Atlas mini's own size (`v = 6`, 36 × 12 at
//! `y = 9`) at the leading edge of the title column between the glyph and the
//! words, and the shared line (initials, host, ordinal and code) is painted in
//! the configured mono face in the remaining title column. A pane that squeezes
//! the tab below its 148 px preferred width trims the corner first: the line
//! takes the whole title column and the corner is not drawn. The mini's
//! condensed pixel key text is not drawn as pixels: the app's shared line must
//! be measured by the configured faces (AX-02), as Ready, Workbench and Sprite
//! draw their folded lines. The tab keeps square corners (`.badge.retro`).
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 11`:
//!
//! - **Full colour**: `i = 11` is not in the `#ffffff` dyed-white list
//!   `[0, 2, 12, 14]` and not in the `#000080` list `{1, 5, 15}`, so `enamel`
//!   is the generic formula — every raw colour is mixed `strength > 38 ? .84 :
//!   .42` (below `i >= 20`, so `.42` for a flat colour) toward the tone body
//!   `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)` where
//!   `v = (.28R + .55G + .17B) / 255` and `strength = max − min`. Every stripe,
//!   every scanline colour and the dark ink `K` clear strength 38 and take the
//!   `.84` share; the black ground `Z` and the white paper `L` have strength 0
//!   and stay the black and white the tone body mixes toward;
//! - **Mono** and **Tinted**: the Atlas maps each fixed colour's tonal value
//!   through its pivot ramp; this module uses the shared VS-06 ramps
//!   ([`borderload::inks::mode_stop`](inks::mode_stop)) for every stop, so a
//!   monochrome plate carries no hue and a tinted one stays on its hue.
//!
//! The plate is a deep study in both themes: [`Field::Deep`](super::palette::Field::Deep)
//! on the black ground `Z`, whose mapped luminance is below 0.5 for all twenty
//! dyes in every mode and tint (it is black), so [`stock`] makes that ground the
//! wash's own and [`Reading`](super::palette::Reading) applies AX-02's
//! backdrop-first floors to it. The words do not stand on that ground, though:
//! the project stands on the black header and the host and `TAB ` line on the
//! white paper, so each word is held to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST)
//! over the surface it is actually painted on ([`inks::project_ink`],
//! [`inks::word_ink`]), and the white paper itself is held to
//! [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the ground
//! ([`inks::paper_ink`]). The folded tab's shared line takes the shared role
//! inks held over the black strip ([`inks::line_ink`]).
//!
//! Recorded deviations from the Atlas canvas, all for review:
//!
//! - **Pixel lettering and the text path.** The Atlas sets the project, host
//!   and `TAB ` line in its 5 × 7 bitmap `pix` face. This module draws a run as
//!   pixels when every character is in the transcribed
//!   [`GLYPHS`](super::pixfont::GLYPHS) table, as Ready and Sprite draw theirs,
//!   and keeps native shaping as a whole run in the configured faces when it is
//!   not, so a CJK, emoji or elided run is never dropped. The branch uppercases
//!   the host alone (`pix(upper, …)`) and hands `pix` the project and the key
//!   as they are, so the bitmap host path uppercases ASCII and the project path
//!   does not; the native fallbacks draw the model's own case. The fitted
//!   strings stay in the display list for measure, accessibility and elision;
//!   the bitmap layer draws exactly the fitted string the measure step
//!   returned.
//! - **Shared role inks and held word inks.** The Atlas draws the project,
//!   the pet and the folded key in white `L` and the host, header and `TAB `
//!   line in the dark `K`. The app holds the white to the text floor over the
//!   plate's ground, the dark to the text floor over the white paper, and the
//!   folded line to the shared role map held over the black strip; where the
//!   workspace holds every slot and no dye draws the paper or the header (H-06)
//!   the words take the reading's own `text` and `muted` over the ground, as
//!   every treatment's fallback does. The scanlines, stripes and corner stay
//!   the branch's mapped stops (decoration).
//! - **Model ordinal.** The Atlas prints `'TAB ' + code`, where `code` is the
//!   two-digit zero-padded ordinal (`01`), and the mini prints `key` =
//!   `abbr host #n`. The app prints the static `TAB ` label and the model's
//!   literal `#n` ordinal (`Role::Ordinal`), as Ready prints `TAB ` and `#n`.
//!   The expanded plate prints no `Role::Code`; the folded tab prints the whole
//!   shared line including the code.
//! - **Centred columns and fitting.** The Atlas sets the project at x = 19 with
//!   no maximum and the host at x = 67 with none either. The app keeps the
//!   Atlas's leads and left-aligns both runs. The project is elided to the 267
//!   units between its lead at x = 19 and the rainbow corner's left edge at
//!   x = 286, so a long title never reaches the corner; the host is elided to
//!   the 174 units between its lead at x = 67 and the `TAB ` lead at x = 241
//!   (241 − 67, the same room Ready keeps clear of its `TAB ` line); the
//!   `TAB ` line's room is the 112 units between x = 241 and 4 px inside the
//!   paper's right edge (357 − 4 − 241), and the ordinal is measured whole and
//!   never cut. When larger text scales the pixel cells past that room the line
//!   keeps its lead and draws in the configured mono face at the body size
//!   instead of overrunning the paper.
//! - **Plate growth (AX-02).** At 200% text the plate grows through
//!   [`plate_height`]: the paper and the header grow in height, the project,
//!   pet and host band and the `TAB ` band follow their own computed tops, the
//!   loading border follows the new plate height, and every x lead stays the
//!   Atlas's own (`9, 19, 22, 67, 241, 286`). The pet keeps its Atlas 4 × 4
//!   cells (32 px) and the rainbow corner its Atlas 10-unit bands at every text
//!   size; the words scale their pixel cells with the body, and the paper,
//!   header and ground fill the grown plate.
//! - **Folded-tab mapping.** The Atlas mini is 172 × 32; the app's tab is the
//!   shared 148 × 32 geometry (112..240 wide) whose 26 px mark box leads on the
//!   physical left. The strip, pet box, rainbow corner and shared line sit as
//!   the module doc records above, and the corner's full 36 px plus its 4 px
//!   gap are reserved in [`TAB_TRAIL`] while the tab keeps its preferred
//!   width, so the shared measure step fits the line in the column the painter
//!   actually draws. PRD §72's "trim the middle decoration first" is honored by
//!   [`tab_keeps_corner`]: a pane that squeezes the tab narrower drops the
//!   corner and gives the line the whole column rather than hiding the badge.
//!   The corner is never overdrawn, and the line's initials and then its host
//!   still elide beside it as every other folded tab's do. The mini's pixel key
//!   text is the shared mono line (see above).
//! - **Plate outline and shadow.** The Atlas's `.badge.retro` carries
//!   `box-shadow: 0 4px 10px #12131d33`; as with the other vintage studies that
//!   drop shadow is not painted, and the plate's outer 1 px outline is the
//!   shared `Reading::edge` through `badge.border_1()` rather than a branch
//!   colour. The branch paints no gradients and no alpha suffixes.
//! - **The Atlas detail stream.** `D` seeds the Atlas's Park-Miller stream but
//!   `i = 11` draws nothing from it; no seeded shape is painted, exactly as for
//!   Ready (`i = 10`) and Workbench (`i = 2`).

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};
/// The Atlas pixel face and the PET tables Border Load draws in, shared with
/// Ready: re-exported here so the study reads them as its own.
pub(crate) use super::pixfont::*;

/// The painted plate — the ground, paper, header, rainbow corner, pet, pixel
/// words, loading border and folded strip — lives beside this file in
/// `paint.rs`, the branch's inks in `inks.rs` and its plain geometry in
/// `shapes.rs`, so the model here holds no GPUI type.
mod inks;
mod paint;
mod shapes;

pub(crate) use inks::*;
pub(crate) use paint::body;
pub(crate) use shapes::*;

/// The treatment ID Border Load draws (PRD §72, issue #2075).
pub(crate) const TREATMENT: u8 = 47;

/// The size every body word is shaped at, against the body's `text_size`: the
/// Atlas draws the project and the `TAB ` line at 2 × 2 pixel cells (7 rows =
/// 14 px) and the host at 4 × 3 cells (28 px), so the body's 14 px line is the
/// basic line and the project is `14 / 14 = 1×`.
pub(crate) const LINE_SIZE: f32 = 14.;
pub(crate) const PROJECT_SIZE: f32 = 14.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 28 px against the 14 px basic line, [`HOST_SCALE`] times
/// the body: `pix(upper, 67, 48, 4, K, 3, 1)`.
pub(crate) const HOST_SIZE: f32 = 28.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Border Load's expanded plate: 366 × 104, square corners
/// (`.badge.retro { border-radius: 0 }`), with the display paper's 9 px side
/// insets as the text lead and trail and no mark beside the text, because the
/// whole canvas is the plate's own art. The width is fixed, so the narrowest
/// and widest plates are one.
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

/// Border Load's folded tab: 32 px tall, square corners (`.badge.retro`), with
/// the 26 px pet box at the leading 8 px inset, the reserved rainbow corner and
/// the shared line in the title column between the box and the trailing 8 px
/// inset.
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
/// (`vintage[11]` has `[366, 104]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 366.;
pub(crate) const PLATE_HEIGHT: f32 = 104.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas `vintageArt` fixed inks for `i = 11`, before the branch's
/// `enamel` or mode mapping: the black ground `Z = #000000`, the white display
/// paper `L = #ffffff`, the dark ink `K = #101010`, the five loading stripes
/// (the rainbow corner paints the first four) and the three scanline colours.
pub(crate) const GROUND: u32 = 0x0000_0000;
pub(crate) const PAPER: u32 = 0x00FF_FFFF;
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const STRIPES: [u32; 5] = [
    0x00E1_0016,
    0x00F1_E900,
    0x0000_C74F,
    0x0000_C4E0,
    0x0016_4FBC,
];
pub(crate) const SCAN_CYAN: u32 = 0x0000_FFFF;
pub(crate) const SCAN_RED: u32 = 0x00ED_1825;
pub(crate) const SCAN_BLUE: u32 = 0x0013_18B5;
/// The black and the white the generic `enamel` mixes into its tone body, the
/// same two the palette blends toward.
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;

/// How far the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 11` is
/// below the `i >= 20` `.56` branch).
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_THRESHOLD: u32 = 38;

/// The loading border `rect(9, 10, W − 18, H − 20, L)`: the 9 px strips the
/// border keeps at the sides and the 10 px bands it keeps at the top and the
/// bottom, which are the display paper's own insets.
pub(crate) const LOAD_SIDE: f32 = 9.;
pub(crate) const LOAD_BAND: f32 = 10.;
pub(crate) const PAPER_SIDE: f32 = LOAD_SIDE;
pub(crate) const PAPER_TOP: f32 = LOAD_BAND;
pub(crate) const PAPER_BOTTOM: f32 = LOAD_BAND;

/// The vertical padding the plate carries above and below its paper: the 10 px
/// loading border.
pub(crate) const V_PAD: f32 = PAPER_TOP;

/// The display paper's column: 348 units from x = 9 to x = 357, the room the
/// measure step fits the project line to.
pub(crate) const TEXT_LEAD: f32 = PAPER_SIDE;
pub(crate) const TEXT_TRAIL: f32 = PAPER_SIDE;

/// The black project header `rect(9, 10, W − 18, 23, K)`: its height and the
/// padding it keeps above the project at `y = 14` and below its 14 px line
/// (`23 − 4 − 14`).
pub(crate) const HEADER_HEIGHT: f32 = 23.;
pub(crate) const HEADER_PAD_TOP: f32 = 4.;
pub(crate) const HEADER_PAD_BOTTOM: f32 = 5.;

/// The project `pix(project, 19, 14, 2, L)`: its lead and top, and the 267
/// units it keeps clear of the rainbow corner's left edge at x = 286
/// (`286 − 19`, the Atlas sets no maximum).
pub(crate) const PROJECT_LEAD: f32 = 19.;
pub(crate) const PROJECT_TOP: f32 = 14.;
pub(crate) const RAINBOW_RIGHT: f32 = 80.;
pub(crate) const RAINBOW_LEFT: f32 = PLATE_WIDTH - RAINBOW_RIGHT;
pub(crate) const PROJECT_MAX_WIDTH: f32 = RAINBOW_LEFT - PROJECT_LEAD;

/// The rainbow corner `rainbow(W − 80, 11, 10)`: its top, its unit `v`, the
/// number of bands `stripes.slice(0, 4)` paints, and the block's own footprint
/// — `6v` across (`a + 3v` at the last band's top right, `a = x + 3v`) and `2v`
/// down.
pub(crate) const RAINBOW_TOP: f32 = 11.;
pub(crate) const RAINBOW_UNIT: f32 = 10.;
pub(crate) const RAINBOW_BANDS: usize = 4;

/// The pet glyph `pet(22, 47, 4, K, (F + 3) % 5)`: its lead and top on the
/// standard plate, and the 4 px cell it renders each mask bit as (32 × 32 px
/// for the eight-by-eight mask). The pet keeps its Atlas cells at every text
/// size.
pub(crate) const PET_LEFT: f32 = 22.;
pub(crate) const PET_TOP: f32 = 47.;
pub(crate) const PET_SCALE: f32 = 4.;

/// The oversized host `pix(upper, 67, 48, 4, K, 3, 1)`: its lead, its 1 px
/// offset down from the pet band's top (`48 = 47 + 1`) and the 174 units it
/// keeps clear of the `TAB ` lead at x = 241 (`241 − 67`).
pub(crate) const HOST_LEAD: f32 = 67.;
pub(crate) const HOST_TOP_PAD: f32 = 1.;
pub(crate) const HOST_MAX_WIDTH: f32 = TAB_LEAD - HOST_LEAD;

/// The `TAB ` line `pix('TAB ' + code, 241, 55, 2, K, 2, 1)`: its lead, its
/// 8 px offset down from the pet band's top (`55 = 47 + 8`) and the 112-unit
/// room from x = 241 to 4 px inside the paper's right edge (`357 − 4 − 241`).
pub(crate) const TAB_LEAD: f32 = 241.;
pub(crate) const TAB_TOP_PAD: f32 = 8.;
pub(crate) const TAB_TRAIL_PAD: f32 = 4.;
pub(crate) const TAB_MAX_WIDTH: f32 = PLATE_WIDTH - PAPER_SIDE - TAB_TRAIL_PAD - TAB_LEAD;

/// The 14-unit gap between the header's foot (`10 + 23`) and the pet/host
/// band (`47 − 33`) and the 15 px pad under that band to the paper's foot
/// (`94 − (47 + 32)`).
pub(crate) const BAND_GAP: f32 = 14.;
pub(crate) const PAPER_BOTTOM_PAD: f32 = 15.;

/// The loading border's scan: the 2-unit row step, `floor(15t)` bands a second,
/// the 7-band phase `F` adds, and the two colour cycles — `#00ffff` while
/// `u % 13 < 4`, else `#ed1825` while `u % 9 < 4`, else `#1318b5`.
pub(crate) const SCAN_STEP: f32 = 2.;
pub(crate) const SCAN_RATE: f64 = 15.;
pub(crate) const SCAN_PHASE: u32 = 7;
pub(crate) const SCAN_CYCLE_CYAN: u32 = 13;
pub(crate) const SCAN_LIMIT_CYAN: u32 = 4;
pub(crate) const SCAN_CYCLE_RED: u32 = 9;
pub(crate) const SCAN_LIMIT_RED: u32 = 4;

/// The Atlas's 172 × 32 rolled-up mini strip.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
#[cfg(test)]
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;

/// The mini's key `pix(key, 7, 9, 2, L, 1, 1)` and the corner and pet beside
/// it: `rainbow(103, 9, 6)` and `pet(148, 8, 2, L, (id + 3) % 5)`. The Atlas's
/// condensed pixel key text is mapped to the app's shared line in the
/// configured mono face, so these mini coordinates are recorded for the tests.
#[cfg(test)]
pub(crate) const MINI_KEY_LEAD: f32 = 7.;
#[cfg(test)]
pub(crate) const MINI_KEY_TOP: f32 = 9.;
#[cfg(test)]
pub(crate) const MINI_KEY_HEIGHT: f32 = 2.;
#[cfg(test)]
pub(crate) const MINI_KEY_WIDTH: f32 = 1.;
#[cfg(test)]
pub(crate) const MINI_KEY_HEAVY: f32 = 1.;
#[cfg(test)]
pub(crate) const MINI_RAINBOW_LEAD: f32 = 103.;
pub(crate) const MINI_RAINBOW_TOP: f32 = 9.;
pub(crate) const MINI_RAINBOW_UNIT: f32 = 6.;
#[cfg(test)]
pub(crate) const MINI_PET: (f32, f32) = (148., 8.);
pub(crate) const MINI_PET_SCALE: f32 = 2.;

/// The mini pet's local origin inside the app's 26 px art box at the 8 px
/// leading inset: the box sits at `(8, 3)` on the 32 px tab, so the Atlas's own
/// `y = 8` of the strip is the box's `(5, 5)` — centred in the box and at the
/// strip's own height.
pub(crate) const TAB_PET: (f32, f32) = (5., 5.);

/// The folded tab's title column starts after the 26 px art box and the 4 px
/// mark gap at x = 38; the rainbow corner takes the column's leading 36 px and
/// a 4 px gap, and the shared line takes the rest.
pub(crate) const TAB_TITLE_LEAD: f32 = TAB.inset + TAB.mark + TAB.mark_gap;
pub(crate) const TAB_RAINBOW_LEAD: f32 = TAB_TITLE_LEAD;
pub(crate) const TAB_RAINBOW_TOP: f32 = MINI_RAINBOW_TOP;
pub(crate) const TAB_RAINBOW_UNIT: f32 = MINI_RAINBOW_UNIT;
/// The corner's footprint at unit `v`: `6v` across and `2v` down.
pub(crate) const TAB_RAINBOW_WIDTH: f32 = 6. * TAB_RAINBOW_UNIT;
pub(crate) const TAB_RAINBOW_GAP: f32 = 4.;
/// The room the corner and its gap reserve at the title column's lead, which
/// the measure step takes off the line's room and adds to the tab's width.
pub(crate) const TAB_TRAIL: f32 = TAB_RAINBOW_WIDTH + TAB_RAINBOW_GAP;

/// The pet mask row Border Load reads: the Atlas `(id + 3) % 5`, which PRD §72
/// states as the column `(F + 3) mod 5` in every bank. `C` still selects the
/// family through [`pet_mask_row`].
pub(crate) fn pet_row(form: u8) -> u8 {
    (clamped_form(form) + 3) % 5
}

/// The pet mask bytes for `form` and `cut`: the shared `figures` and `rom`
/// tables read at [`pet_row`], never synthesised from a name.
pub(crate) fn pet_mask_row(form: u8, cut: u8) -> &'static [u8; 8] {
    pet_mask(pet_row(form), cut)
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

/// The drawn height of the project at `text_size`.
pub(crate) fn project_row_height(text_size: f32) -> f32 {
    project_size(text_size).max(row_height(text_size))
}

/// The drawn height of the host at `text_size`.
pub(crate) fn host_row_height(text_size: f32) -> f32 {
    host_size(text_size).max(2. * row_height(text_size))
}

/// The header's height at `text_size`: the Atlas 23, or the project's grown
/// line with its 4 px pad above and 5 px below when larger text outgrows it
/// (AX-02).
pub(crate) fn header_height(text_size: f32) -> f32 {
    HEADER_HEIGHT.max(HEADER_PAD_TOP + project_row_height(text_size) + HEADER_PAD_BOTTOM)
}

/// The pet band's top at `text_size`: the Atlas 47, or the header's foot plus
/// the 14-unit band gap when larger text pushes the band down (AX-02).
pub(crate) fn band_top(text_size: f32) -> f32 {
    PET_TOP.max(PAPER_TOP + header_height(text_size) + BAND_GAP)
}

/// The host's top at `text_size`: the pet band's top plus the Atlas 1 px.
pub(crate) fn host_top(text_size: f32) -> f32 {
    band_top(text_size) + HOST_TOP_PAD
}

/// The `TAB ` line's top at `text_size`: the pet band's top plus the Atlas
/// 8 px.
pub(crate) fn tab_top(text_size: f32) -> f32 {
    band_top(text_size) + TAB_TOP_PAD
}

/// The pet and host band's height at `text_size`: the 32 px pet, the host and
/// its 1 px offset, or the `TAB ` line and its 8 px offset, whichever is
/// tallest.
pub(crate) fn band_height(text_size: f32) -> f32 {
    let pet = PET_SCALE * 8.;
    pet.max(HOST_TOP_PAD + host_row_height(text_size))
        .max(TAB_TOP_PAD + body_row_height(text_size))
}

/// The display paper's foot at `text_size`: the band's foot plus the Atlas
/// 15 px pad (`94` at the standard plate).
pub(crate) fn paper_bottom(text_size: f32) -> f32 {
    band_top(text_size) + band_height(text_size) + PAPER_BOTTOM_PAD
}

/// The display paper's height at `text_size`: the Atlas 84 at the standard
/// plate, growing with the band it holds (AX-02).
pub(crate) fn paper_height(text_size: f32) -> f32 {
    paper_bottom(text_size) - PAPER_TOP
}

/// The expanded plate's height at `text_size`: the 104-unit Atlas plate, or the
/// grown paper with its 10 px loading border above and below when larger text
/// outgrows it (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    PLATE_HEIGHT.max(PAPER_TOP + paper_height(text_size) + PAPER_BOTTOM)
}

/// The display paper's rectangle on a `width × height` plate: the 9 × 10 inset
/// the loading border reserves, growing only in height as the plate grows.
pub(crate) fn paper_rect(width: f32, height: f32) -> (f32, f32, f32, f32) {
    (
        PAPER_SIDE,
        PAPER_TOP,
        width - 2. * PAPER_SIDE,
        height - PAPER_TOP - PAPER_BOTTOM,
    )
}

/// The project header's rectangle on a `width`-wide plate at `text_size`: the
/// paper's own width, from the paper's top down [`header_height`].
pub(crate) fn header_rect(width: f32, text_size: f32) -> (f32, f32, f32, f32) {
    (
        PAPER_SIDE,
        PAPER_TOP,
        width - 2. * PAPER_SIDE,
        header_height(text_size),
    )
}

/// The rainbow corner's four bands at `(x, y)` with unit `v`: band `j` is the
/// Atlas's `shape([[a, y + 2v], [a + 2v, y], [a + 3v, y], [a + v, y + 2v]], s)`
/// at `a = x + jv`, in `stripes[j]`.
pub(crate) fn rainbow_bands(x: f32, y: f32, v: f32) -> [([(f32, f32); 4], u32); RAINBOW_BANDS] {
    let top = y + 2. * v;
    let band = |j: f32| {
        let a = x + j * v;
        [(a, top), (a + 2. * v, y), (a + 3. * v, y), (a + v, top)]
    };
    [
        (band(0.), STRIPES[0]),
        (band(1.), STRIPES[1]),
        (band(2.), STRIPES[2]),
        (band(3.), STRIPES[3]),
    ]
}

/// The scanline band `j` of the loading border paints at `elapsed` seconds for
/// `form`: `u = j + floor(15t) + F·7`, the colour `#00ffff` while `u % 13 < 4`,
/// else `#ed1825` while `u % 9 < 4`, else `#1318b5`.
pub(crate) fn scan_colour(j: f32, form: u8, elapsed: f64) -> u32 {
    let shift = (SCAN_RATE * elapsed).floor() as u32 + u32::from(form) * SCAN_PHASE;
    let u = j as u32 + shift;
    if u % SCAN_CYCLE_CYAN < SCAN_LIMIT_CYAN {
        SCAN_CYAN
    } else if u % SCAN_CYCLE_RED < SCAN_LIMIT_RED {
        SCAN_RED
    } else {
        SCAN_BLUE
    }
}

/// The bitmap project's ink on the header: whether the model's own project is
/// in the pixel table, so the run draws as pixels.
pub(crate) fn project_bitmap_supports(project: &str) -> bool {
    pix_supported(project)
}

/// The pixel advance of `project` at `text_size`, when the run is in the
/// table; `None` when it needs native shaping (AX-02).
pub(crate) fn project_bitmap_advance(project: &str, text_size: f32) -> Option<f32> {
    if !project_bitmap_supports(project) {
        return None;
    }
    let face = title_face(project_size(text_size));
    Some(pix_advance(project, face))
}

/// The bitmap project's box: the Atlas project lead and top, sized to the drawn
/// ink and one seven-row title line tall.
pub(crate) fn project_box(project: &str, text_size: f32) -> (f32, f32, f32, f32) {
    let face = title_face(project_size(text_size));
    (
        PROJECT_LEAD,
        PROJECT_TOP,
        pix_ink_width(project, face),
        7. * face.h,
    )
}

/// The native project fallback's box: the project lead and top, the 267-unit
/// room clear of the rainbow corner and the project's grown height.
pub(crate) fn project_fallback_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        PROJECT_LEAD,
        PROJECT_TOP,
        PROJECT_MAX_WIDTH,
        project_row_height(text_size),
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
/// room clear of the `TAB ` line and the host's grown height.
pub(crate) fn host_fallback_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        HOST_LEAD,
        host_top(text_size),
        HOST_MAX_WIDTH,
        host_row_height(text_size),
    )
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

/// Whether the `TAB ` line draws as pixels inside its 112-unit room: the run is
/// in the table and the scaled pixel cells fit between the Atlas lead at
/// x = 241 and 4 px inside the paper's right edge. A larger text size whose
/// pixels would overrun the paper keeps the lead and falls back to the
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

/// The native `TAB ` fallback's box: the Atlas lead and top, the 112-unit room
/// inside the paper and one grown body line.
pub(crate) fn tab_line_fallback_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        TAB_LEAD,
        tab_top(text_size),
        TAB_MAX_WIDTH,
        body_row_height(text_size),
    )
}

/// The rainbow corner's box in the expanded plate: its Atlas lead and top and
/// its `6v × 2v` footprint.
#[cfg(test)]
pub(crate) fn rainbow_box() -> (f32, f32, f32, f32) {
    (
        RAINBOW_LEFT,
        RAINBOW_TOP,
        6. * RAINBOW_UNIT,
        2. * RAINBOW_UNIT,
    )
}

/// The rainbow corner's box in the folded tab's title column.
pub(crate) fn tab_rainbow_box() -> (f32, f32, f32, f32) {
    (
        TAB_RAINBOW_LEAD,
        TAB_RAINBOW_TOP,
        TAB_RAINBOW_WIDTH,
        2. * TAB_RAINBOW_UNIT,
    )
}

/// Whether the folded tab keeps its rainbow corner: the Atlas trims the middle
/// decoration first, so the corner is kept while the tab keeps its preferred
/// 148 px width and dropped when the pane squeezes it narrower, where the line
/// takes the whole title column.
pub(crate) fn tab_keeps_corner(width: f32) -> bool {
    width >= TAB.width
}

/// The folded tab's line column for a `width`-wide tab: returns `(x, width)` in
/// tab pixels, from the 4 px gap after the rainbow corner — or from the art
/// box's own gap where the tab is too narrow to keep it — to the 8 px trailing
/// inset.
pub(crate) fn tab_column_box(width: f32) -> (f32, f32) {
    let lead = TAB_TITLE_LEAD
        + if tab_keeps_corner(width) {
            TAB_TRAIL
        } else {
            0.
        };
    (lead, (width - lead - TAB.inset).max(0.))
}

/// When this process first drew a Border Load plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The border's clock in seconds: zero where the plate may not animate (ID-05,
/// MT-02) or on the folded tab, which draws no border, and the elapsed seconds
/// otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// Where one plate's sheet stands, in the plate's own pixels: the canvas origin
/// and one sheet unit across and down.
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
    /// The expanded plate's frame: the plate's own 366 × 104 sheet at one unit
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

/// The art canvas in the expanded plate: the whole plate inside its 1 px border
/// (D3.36).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px pet box at the tab's leading inset,
/// on the physical left in every locale (D3.36).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The hero reading the production painter hands the plate: the black ground's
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
