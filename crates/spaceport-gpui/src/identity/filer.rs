// ABOUTME: Filer's art (Atlas vintageArt i = 13, treatment 49): the 377 × 103 RISC OS 3 stone window, its stipple, warm bevel bar, path header, white directory, bank-2 object, tag and scrolling thumb.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the stipple stream, the bevels, the object bank, the layout and the folded tab.

//! Treatment 49, Filer (PRD §74, issue #2079): a 377 × 103 px plate with square
//! corners (Atlas `.badge.retro { border-radius: 0; overflow: hidden }`), one of
//! the vintage studies the Atlas draws in its own canvas at the plate's own size
//! (`vintageArt`, `vintage[13] = ['Filer', 'RISC OS 3', …, 377, 103]`,
//! `k = treatment − 1 = 48`, so `i = k − 35 = 13`). The treatment's `k` is 48
//! and its CSS class is `t48`; the page carries no `.retro.t48` rule, so the
//! plate takes `.badge.retro` alone (and `.retro.mini` when folded). The Atlas
//! branch and PRD §74 are the design's source of truth.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **stone field** `rect(0, 0, W, H, G)` in `G = #c0c0c0`, and the
//!   **stipple** `for (j = 0; j < W·H / 3; j++) rect(floor(rnd()·W), floor(rnd()
//!   ·H), 1, 1, rnd() > .48 ? '#888888' : '#e3e3e3')`: one 1 px dot per three
//!   surface pixels, 12944 of them on the standard plate, each placed by three
//!   Park-Miller draws — its x, its y and the dark-or-pale pick — from the
//!   stream `D` seeds (PRD §74: "Use D for one fixed dither sample per three
//!   surface pixels");
//! - the **plate edge** `edge(0, 0, W, H, K)` in the dark `K = #101010`;
//! - the **warm title bar** `bevel(2, 2, W − 4, 24, '#eece97')`: the Atlas
//!   `bevel`'s fill, its 1 px white/black outer rail and its 1 px `#dfdfdf`/
//!   `#808080` inner rail;
//! - the **four bevel buttons** `for (x of [2, 25, W − 50, W − 26]) { bevel(x,
//!   2, 23, 24, G); … }` — the two leading squares at x = 2 and x = 25, the
//!   close square at x = 25 carrying the Atlas `xmark(32, 10)` and the other
//!   three carrying `edge(x + 5, 8, 12, 11, K)` with the pale `rect(x + 6, 9,
//!   8, 2, L)` bar inside — and the two trailing depth squares at x = 327 and
//!   x = 351;
//! - the **path header** `ctr('ADFS::' + host + '.$', W / 2, 19, 15, K, 'UI',
//!   236)`: the session's host in the Atlas's path-like directory line,
//!   centred on x = 188.5 at 15 px with a 236-unit maximum;
//! - the **white directory** `rect(3, 27, W − 28, H − 30, L)` in `L = #ffffff`
//!   with its **1 px black edge** `edge(3, 27, W − 28, H − 30, K)` — the
//!   "deeply recessed white directory" of PRD §74, its interior lighter than
//!   its inset edge;
//! - the **desktop object** `program(46, 64, 2.6)`: the Atlas `desktopIcon`
//!   bank `B = 2` (`kind = (2 + C) % 4`, `who = F`) at 2.6× — **C** selects the
//!   class (`0` the program, `1` the pale square with the palm, `2` the
//!   computer, `3` the diskette) and **F** the object within it;
//! - the **project** `txt(project, 91, 68, 26, K, 'UI', 400)`: the model's own
//!   project at 26 px, left-aligned at x = 91;
//! - the **tag** `txt(tag, 284, 68, 20, K)`: the session's `#n` ordinal at
//!   20 px at x = 284, on the same baseline;
//! - the **scroll column**: the up bevel `bevel(W − 23, 30, 21, 20, G)` with
//!   its `arrow(W − 13, 36, true)`, the down bevel `bevel(W − 23, 78, 21, 21,
//!   G)` with its `arrow(W − 13, 91, false)`, and the thumb `bevel(W − 23, 54 +
//!   round(3·sin(1.65·t)), 21, 18, G)`.
//!
//! The Atlas `arrow(x, y, dir, K, 4)` is `sz + 1` one-unit rows widening from
//! its apex: an up arrow's rows run from `y` down and its width from 1 to
//! `2·sz + 1 = 9`, a down arrow's the same above `y`. The Atlas `xmark(x, y,
//! K)` is eight `2 × 1` rows, each two dashes at `x + q` and `x + 7 − q`.
//!
//! **F** (`styleOf`) picks the object inside the class **C** (`cutOf`) selects;
//! **D** places the stipple; **E** is not read, since the bank is addressed
//! through `F` and `C` directly. The Atlas's `id` is the session's form `F`.
//!
//! Motion: only the thumb in its track moves, and only on the expanded plate.
//! It rides `bevel(W − 23, 54 + round(3·sin(1.65·t)), 21, 18, G)`: 1.65 rad/s
//! round a ±3-unit swing, resting at y = 54 and never leaving the 21 × 18 box.
//! The rest frame `t = 0` is `y = 54`, the static thumb a plate that may not
//! animate (ID-05, MT-02) still draws; the folded tab draws no thumb and never
//! reads a clock. No other shape moves.
//!
//! The folded tab follows the Atlas's 172 × 32 mini strip: the stone field
//! `rect(0, 0, 172, 32, G)` under the stipple `1835` dots, the plate edge
//! `edge(0, 0, 172, 32, K)`, the warm bar `bevel(2, 2, 168, 28, '#eece97')`,
//! the two bevel buttons `bevel(2, 2, 23, 28, G)` and `bevel(W − 24, 2, 23, 28,
//! G)` — the leading one repainted bare and carrying `program(13, 16, .91)`,
//! the trailing one the depth control `edge(x + 5, 11, 12, 11, K)` with `rect(x
//! + 6, 12, 8, 2, L)` — and the centred compact key `ctr(key, W / 2, 21, 13,
//! K, 'UI', 117)`. PRD §74 asks to seat the object in a 23 × 28 bevel at 0.91×,
//! replace the full path with the compact key and preserve a square depth
//! control on the right. The app's folded tab is the shared 148 × 32 geometry
//! (112..240 wide) whose mark box always leads on the physical left (D3.36,
//! LY-01), so the study is mapped like Ready's and Green Desk's: the leading
//! 23 px bevel at the tab's inset is the mark box and holds the same object at
//! 0.91×, stretched to the measured tab height; the warm bar fills the tab
//! behind it; the Atlas mini's clearing becomes the measured title column, so
//! the shared line (initials, host, ordinal and code) always stands on the warm
//! bar in the configured mono face drawn at the role inks; and the trailing
//! depth bevel is anchored at the tab's trailing inset while the tab keeps its
//! preferred 148 px width. A pane that squeezes the tab narrower drops the
//! depth control first: the line takes the whole title column, so the badge
//! never hides a control. The tab keeps square corners (`.badge.retro`).
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 13`, which is in
//! neither special list (`#ffffff` is dyed white only for `i = 0, 2, 12, 14`;
//! `#000080` is remapped only for `i = 1, 5, 15`), so every colour takes the
//! generic `enamel`:
//!
//! - **Full colour**: `mix(x, body, strength > 38 ? .84 : .42)` (`i = 13` is
//!   below the `i >= 20` `.56` branch) toward the tone body `v < .5 ? mix(black,
//!   dye, 2v) : mix(dye, white, 2v − 1)` where `v = (.28R + .55G + .17B) / 255`
//!   and `strength = max − min`. The warm title `#eece97` (tone 0.806, strength
//!   87) takes the `.84` share and dyes toward the session; the stone `G =
//!   #c0c0c0`, the two stipple inks, the bevel's `#dfdfdf` and `#808080`, the
//!   dark `K = #101010` and the pure black `Z = #000000` all take the `.42`
//!   share; `L = #ffffff` has strength 0 and a white tone body, so it stays
//!   white in every dye;
//! - **Mono** and **Tinted**: every stop takes the shared VS-06 ramp
//!   ([`filer::inks::mode_stop`](inks::mode_stop)), so a monochrome plate
//!   carries no hue and a tinted one stays on its hue.
//!
//! The plate is a pale study: [`Field::Pale`](super::palette::Field::Pale) on
//! the white directory, which maps to white in every mode, dye and tint, so it
//! is light in every one. [`stock`] makes that paper the wash's own ground, so
//! [`Reading`](super::palette::Reading) applies AX-02's backdrop-first floors to
//! the surface every word stands on, and the project and the tag hold
//! [`inks::word_ink`] over it. The path header stands on the warm title bar
//! rather than on the paper, so it is held over the bar's own mapped colour
//! ([`inks::bar_ink`]). The stone field, the stipple and the bevels are
//! decoration mapped through the branch ([`inks::paint_ink`]); the black `Z`
//! resolves to black in every mode, so the plate edge, the button glyphs and
//! the arrows clear the paper with no hold of their own. The folded tab's
//! shared line takes the shared role inks held over the warm bar
//! ([`inks::line_ink`]).
//!
//! Recorded deviations from the Atlas canvas, all for review:
//!
//! - **Field and contrast floors.** The Atlas paints the stone field as the
//!   plate's ground and the white directory over it. The app makes the white
//!   directory the plate's ground, because that is the surface the project and
//!   the tag are painted on, and holds the stone field and the stipple to the
//!   branch's mapping (decoration) rather than to the reading's ground. The
//!   dark ink `K` — the plate edge, the button glyphs, the arrows, the
//!   directory's edge, the project and the tag — is held to
//!   [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the paper, and the object
//!   bank's frame and rail strokes hold to
//!   [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over it. Where the
//!   workspace holds every slot and no dye draws the plate (H-06) the words
//!   take the reading's own `text` and `muted` over the theme's plate, as
//!   every treatment's fallback does, and no canvas is painted.
//! - **Shared role inks.** The Atlas sets the header path, the project and the
//!   tag in `K`. The app keeps that one branch ink — the held dark ink — so
//!   every word clears AX-02's contrast floors in every mode, tint and theme;
//!   the header path is held over the warm bar it stands on, and the folded
//!   line takes the shared role map held over the bar.
//! - **Centred columns and fitting.** The Atlas centres the path on `W / 2`
//!   with a 236-unit maximum, sets the project at x = 91 with a 400-unit
//!   maximum that runs past the plate and the tag at x = 284 with the helper's
//!   default 340. The app keeps every Atlas lead: the path is centred in the
//!   warm bar and elided to the 236 units the Atlas allows, less its `ADFS::`
//!   prefix and `.$` suffix; the project is elided to the 193 units clear of
//!   the tag's lead at x = 284; and the tag is measured whole in its 70-unit
//!   box between x = 284 and the scroll column at x = 354, scaled down as far
//!   as it needs to fit rather than clipped (AX-02, as Interchange scales its
//!   ordinal), so a long ordinal never reaches the scroll column.
//! - **Model ordinal.** The Atlas prints the tag `'#' + n`, the session's tab
//!   number, and the mini prints `key` = `abbr host #n`. The app prints the
//!   model's literal `#n` ordinal (`Role::Ordinal`) in the tag, as Green Desk
//!   prints `#n` on its `DISK ` line. The expanded plate prints no
//!   `Role::Code`; the folded tab prints the whole shared line including the
//!   code.
//! - **Plate growth (AX-02).** At 200% text the plate grows through
//!   [`plate_height`]: the warm bar grows to hold the path header, the directory
//!   follows it down, the object keeps its Atlas 2.6× cells at its computed
//!   centre, the project and the tag stand on the words' foot, and every x lead
//!   stays the Atlas's own (`2, 3, 25, 46, 91, 284, 327, 351, 354, 364`). The
//!   scroll column — the two arrow bevels and the thumb's track — stays at its
//!   Atlas coordinates as the plate grows: it is decoration, and the thumb's
//!   54 ± 3 swing stays between the two bevels at every height.
//! - **The stipple's covered dots.** The Atlas scatters its `W·H / 3` dots over
//!   the whole plate and then covers most of them with the opaque warm bar and
//!   the white directory. The bar and the directory cover 34,429 of the plate's
//!   38,831 pixels, so the app skips the dots they hide: the painted image is
//!   the same and the plate paints 1,458 of the 12,944 dots — about a ninth of
//!   them rather than a third. The sample itself is cached by plate size and `D`
//!   (PRD §74: "Cache stipple by size and D. Reject any speckle changes on
//!   idle repaint"), and only the static rectangles are skipped, so the painted
//!   stipple is identical on every frame of the thumb's travel.
//! - **Tab mapping.** The Atlas mini is 172 × 32; the app's tab is the shared
//!   148 × 32 geometry (112..240 wide) whose mark box leads on the physical
//!   left. The leading bevel, the object at 0.91×, the warm bar and the
//!   trailing depth bevel take the Atlas mini's own 23 × 28 boxes on a 32 px
//!   tab, inset [`TAB_BEVEL_INSET`] from the plate's edges — 4 px rather than
//!   the Atlas mini's 2 px leading (its trailing button runs from `W − 24`, one
//!   pixel from the right edge), so the shared measure's `body_height + 2 ·
//!   inset` growth holds the 200% body line inside the tab (AX-02). The depth
//!   control's 23 px are reserved in [`TAB_TRAIL`] while the tab keeps its
//!   preferred width, and the shared measure step fits the line in the column
//!   the painter actually draws. PRD §74's "preserving a
//!   square depth control on the right" is honored by [`tab_keeps_depth`]: a
//!   pane that squeezes the tab narrower drops the depth control and gives the
//!   line the whole column rather than hiding the badge. The mini's key text is
//!   the shared mono line.
//! - **Tab growth (AX-02).** The shared measure grows the folded tab taller
//!   than its 32 px Atlas strip when the body line does (`body_height + 2 ·
//!   inset`: 32 px at the 14 px body, 44 px at 200% text). The strip paints the
//!   stone field, the stipple, the plate edge and the warm bar over the whole
//!   height; the leading bevel and the depth control stretch to the bar's
//!   height, and the object and the depth glyph centre on the actual height, so
//!   at the 32 px strip every one of those lands on the Atlas mini's own
//!   coordinate.
//! - **Plate outline and shadow.** The Atlas's `.badge.retro` carries
//!   `box-shadow: 0 4px 10px #12131d33` and the branch paints the plate's own
//!   1 px `K` edge; as with the other vintage studies that drop shadow is not
//!   painted, and the plate's outer 1 px outline is the shared `Reading::edge`
//!   through `badge.border_1()` rather than a branch colour. The branch paints
//!   no gradients and no alpha suffixes.
//! - **The object bank's shift.** The Atlas `program(x, y, z)` is
//!   `desktopIcon(2, x, y, z)`, whose class is `kind = (2 + C) % 4`. That is
//!   the same bank `(1 + (C + 1)) % 4`, so the study shares Workbench's
//!   transcription of the bank rather than writing the twenty objects twice:
//!   [`shapes::object_shapes`] calls it with the class index advanced by one.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the stone field, stipple, plate edge, warm bar, bevel
/// buttons, directory, object, scroll column and folded strip — lives beside
/// this file in `paint.rs`, the branch's inks in `inks.rs` and its plain
/// geometry in `shapes.rs`, so the model here holds no GPUI type.
mod inks;
mod paint;
mod shapes;

pub(crate) use inks::*;
pub(crate) use paint::body;
pub(crate) use shapes::*;

/// The treatment ID Filer draws (PRD §74, issue #2079).
pub(crate) const TREATMENT: u8 = 49;

/// The size the Atlas's basic line is drawn at: the path header's 15 px, which
/// is the body's `text_size` at the standard plate. The project, the tag and
/// the header are all stated against it.
pub(crate) const LINE_SIZE: f32 = 15.;

/// The Atlas path header `ctr('ADFS::' + host + '.$', W / 2, 19, 15, …)` at
/// the basic line: [`HOST_SCALE`] times the body.
pub(crate) const HOST_SIZE: f32 = 15.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The Atlas project `txt(project, 91, 68, 26, K, 'UI', 400)` at 26 px:
/// [`PROJECT_SCALE`] times the body.
pub(crate) const PROJECT_SIZE: f32 = 26.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas tag `txt(tag, 284, 68, 20, K)` at 20 px: [`ORDINAL_SCALE`] times
/// the body.
pub(crate) const ORDINAL_SIZE: f32 = 20.;
pub(crate) const ORDINAL_SCALE: f32 = ORDINAL_SIZE / LINE_SIZE;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Filer's expanded plate: 377 × 103, square corners
/// (`.badge.retro { border-radius: 0 }`), with the path header centred in the
/// warm bar and the project and tag inside the white directory. The width is
/// fixed, so the narrowest and widest plates are one.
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

/// Filer's folded tab: 32 px tall, square corners (`.badge.retro`), with the
/// 23 px object bevel at the leading 4 px inset, the reserved trailing depth
/// bevel and the shared line in the title column between them.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 4.,
    height: 32.,
    inset: 4.,
    mark: 23.,
    mark_gap: 4.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the vintage art draws in: the canvas is the plate's own size
/// (`vintage[13]` has `[377, 103]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 377.;
pub(crate) const PLATE_HEIGHT: f32 = 103.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas `vintageArt` fixed inks for `i = 13`, before the branch's `enamel`
/// or mode mapping: the stone field `G = #c0c0c0`, its two stipple inks
/// `#888888` and `#e3e3e3`, the warm title `#eece97`, the dark ink
/// `K = #101010`, the pale directory `L = #ffffff`, the pure black `Z =
/// #000000`, the `bevel`'s inner rails `#dfdfdf` and `#808080`, and the object
/// bank's own stops.
pub(crate) const STONE: u32 = 0x00C0_C0C0;
pub(crate) const STIP_DARK: u32 = 0x0088_8888;
pub(crate) const STIP_PALE: u32 = 0x00E3_E3E3;
pub(crate) const TITLE: u32 = 0x00EE_CE97;
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const PAPER: u32 = 0x00FF_FFFF;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const BEVEL_LIGHT: u32 = 0x00DF_DFDF;
pub(crate) const GREY: u32 = 0x0080_8080;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;

/// How far the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 13`
/// is below the `i >= 20` `.56` branch). `i = 13` has no dyed-white special, so
/// `L = #ffffff` keeps its own white.
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_THRESHOLD: u32 = 38;

/// The warm title bar `bevel(2, 2, W − 4, 24, '#eece97')`: its lead, its top,
/// its height at the standard plate and the 9-unit padding it carries around a
/// basic-line header (`24 − 15`).
pub(crate) const BAR_LEFT: f32 = 2.;
pub(crate) const BAR_TOP: f32 = 2.;
pub(crate) const BAR_HEIGHT: f32 = 24.;
pub(crate) const BAR_PAD: f32 = BAR_HEIGHT - HOST_SIZE;

/// The four bevel buttons `for (x of [2, 25, W − 50, W − 26]) { bevel(x, 2, 23,
/// 24, G); … }`: the two leading leads, the two trailing leads' insets from the
/// plate's right edge, their 23-unit width and their height at the standard bar.
pub(crate) const BUTTON_LEAD: f32 = 2.;
pub(crate) const BUTTON_CLOSE: f32 = 25.;
pub(crate) const BUTTON_THIRD_INSET: f32 = 50.;
pub(crate) const BUTTON_TRAILING_INSET: f32 = 26.;
pub(crate) const BUTTON_WIDTH: f32 = 23.;
pub(crate) const BUTTON_HEIGHT: f32 = BAR_HEIGHT;

/// The button glyph `edge(x + 5, 8, 12, 11, K)` and the pale bar `rect(x + 6,
/// 9, 8, 2, L)` inside it: the glyph's 5-unit inset, its 12 × 11 box, the bar's
/// 1-unit inset and its 8 × 2 size.
pub(crate) const GLYPH_INSET: f32 = 5.;
pub(crate) const GLYPH_WIDTH: f32 = 12.;
pub(crate) const GLYPH_HEIGHT: f32 = 11.;
pub(crate) const GLYPH_BAR_DROP: f32 = 1.;
pub(crate) const GLYPH_BAR_WIDTH: f32 = 8.;
pub(crate) const GLYPH_BAR_HEIGHT: f32 = 2.;
/// The glyph's own top on the standard 24-unit bar (`8`), which the grown bar
/// carries down by half its growth.
pub(crate) const GLYPH_TOP: f32 = 8.;

/// The close button's `xmark(32, 10)`: its lead (`32 = 25 + 7`), its top on the
/// standard 24-unit bar (`10`), its eight rows and its two-unit dashes.
pub(crate) const XMARK_INSET: f32 = 7.;
pub(crate) const XMARK_TOP: f32 = 10.;
pub(crate) const XMARK_ROWS: u32 = 8;
pub(crate) const XMARK_ARM: f32 = 2.;

/// The Atlas header `ctr('ADFS::' + host + '.$', W / 2, 19, 15, K, 'UI', 236)`:
/// the static prefix and suffix around the model's host, the plate's centre the
/// path is centred on, the 236-unit maximum the Atlas passes `ctr`, and the
/// baseline the Atlas sets it on.
pub(crate) const PATH_PREFIX: &str = "ADFS::";
pub(crate) const PATH_SUFFIX: &str = ".$";
#[cfg(test)]
pub(crate) const HEADER_CENTRE: f32 = PLATE_WIDTH / 2.;
pub(crate) const HEADER_MAX_WIDTH: f32 = 236.;
#[cfg(test)]
pub(crate) const HEADER_BASELINE: f32 = 19.;

/// The white directory `rect(3, 27, W − 28, H − 30, L)` and its 1 px edge: its
/// lead, the 28 units it keeps from the plate's right edge, its top and height
/// at the standard plate, the 1-unit drop below the warm bar (`27 = 2 + 24 +
/// 1`), the 32 units it keeps below the words' foot (`100 − 68`) and the 3-unit
/// plate band below it (`103 − 100`).
pub(crate) const PANEL_LEFT: f32 = 3.;
pub(crate) const PANEL_RIGHT_PAD: f32 = 28.;
pub(crate) const PANEL_TOP: f32 = 27.;
pub(crate) const PANEL_HEIGHT: f32 = 73.;
pub(crate) const PANEL_DROP: f32 = 1.;
pub(crate) const PANEL_PAD: f32 = 32.;
pub(crate) const PLATE_FOOT_PAD: f32 = 3.;

/// The baseline the project and the tag stand on: `68` in the Atlas branch,
/// which the app draws as the foot of their line boxes.
pub(crate) const WORDS_FOOT: f32 = 68.;

/// The desktop object `program(46, 64, 2.6)`: its centre on the standard plate,
/// its 2.6× scale, the 10-unit radius the bank's silhouettes keep — the
/// tallest being the clock's 12z crown (31.2 px) and the widest the 22z boxes
/// (57.2 px), both inside the directory at the standard plate — and the 37
/// units its centre stands below the directory's top (`64 − 27`).
pub(crate) const OBJECT_X: f32 = 46.;
pub(crate) const OBJECT_Y: f32 = 64.;
pub(crate) const OBJECT_SCALE: f32 = 2.6;
#[cfg(test)]
pub(crate) const OBJECT_RADIUS: f32 = 10.;
#[cfg(test)]
pub(crate) const OBJECT_HALF: f32 = OBJECT_RADIUS * OBJECT_SCALE;
pub(crate) const OBJECT_TOP_PAD: f32 = OBJECT_Y - PANEL_TOP;

/// The project `txt(project, 91, 68, 26, K, 'UI', 400)`: its lead and the 193
/// units it keeps clear of the tag's lead at x = 284 (`284 − 91`, the Atlas
/// sets no maximum inside the plate).
pub(crate) const TEXT_LEAD: f32 = 91.;
pub(crate) const PROJECT_MAX_WIDTH: f32 = TAG_LEAD - TEXT_LEAD;

/// The tag `txt(tag, 284, 68, 20, K)`: its lead and the 70 units it keeps
/// clear of the scroll column at x = 354 (`354 − 284`).
pub(crate) const TAG_LEAD: f32 = 284.;
pub(crate) const TAG_MAX_WIDTH: f32 = SCROLL_LEFT - TAG_LEAD;

/// The scroll column `bevel(W − 23, …)`: its lead (`W − 23 = 354`), its width,
/// the 23-unit room it takes from the plate's right edge, and the room the
/// expanded plate keeps between its text and that edge.
pub(crate) const SCROLL_RIGHT_PAD: f32 = 23.;
pub(crate) const SCROLL_LEFT: f32 = PLATE_WIDTH - SCROLL_RIGHT_PAD;
pub(crate) const SCROLL_WIDTH: f32 = 21.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - SCROLL_LEFT;

/// The scroll column's bevels and arrows: the up bevel `bevel(354, 30, 21, 20,
/// G)` with `arrow(364, 36, true)`, the down bevel `bevel(354, 78, 21, 21, G)`
/// with `arrow(364, 91, false)`, and the thumb `bevel(354, 54 +
/// round(3·sin(1.65·t)), 21, 18, G)`.
pub(crate) const UP_TOP: f32 = 30.;
pub(crate) const UP_HEIGHT: f32 = 20.;
pub(crate) const UP_ARROW_TOP: f32 = 36.;
pub(crate) const DOWN_TOP: f32 = 78.;
pub(crate) const DOWN_HEIGHT: f32 = 21.;
pub(crate) const DOWN_ARROW_TOP: f32 = 91.;
/// The `arrow(x, y, dir, v = K, sz = 4)`: its centre line, `sz`, and the 4-unit
/// span above and below that line its rows fill.
pub(crate) const ARROW_CENTRE: f32 = PLATE_WIDTH - 13.;
pub(crate) const ARROW_SPAN: u32 = 4;

/// The thumb `bevel(W − 23, 54 + round(3·sin(1.65·t)), 21, 18, G)`: its rest
/// top, its height, its ±3-unit swing and the 1.65 rad/s the swing rides.
pub(crate) const THUMB_TOP: f32 = 54.;
pub(crate) const THUMB_HEIGHT: f32 = 18.;
pub(crate) const THUMB_SWING: f32 = 3.;
pub(crate) const THUMB_RATE: f64 = 1.65;

/// The 3-unit plate band the expanded plate keeps below its directory: the
/// padding `Style::pad` states and the growth AX-02 adds below a grown one.
pub(crate) const V_PAD: f32 = PLATE_FOOT_PAD;

/// The Atlas's 172 × 32 rolled-up mini strip, its 1835-dot stipple and its
/// compact key's 117-unit centred maximum.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
#[cfg(test)]
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
#[cfg(test)]
pub(crate) const MINI_KEY_MAX_WIDTH: f32 = 117.;
#[cfg(test)]
pub(crate) const MINI_KEY_BASELINE: f32 = 21.;
#[cfg(test)]
pub(crate) const MINI_KEY_SIZE: f32 = 13.;

/// The mini's two bevel buttons `bevel(x, 2, 23, 28, G)`: their inset from the
/// tab's leading and trailing edges (the Atlas mini sets the leading one 2 px in
/// and the trailing one 1 px in, from `W − 24`; both take the shared tab's 4 px
/// inset so the grown tab holds the 200% body line), their top, their width and
/// their height on the 32 px strip.
pub(crate) const TAB_BEVEL_INSET: f32 = TAB.inset;
pub(crate) const TAB_BEVEL_TOP: f32 = 2.;
pub(crate) const TAB_BEVEL_WIDTH: f32 = 23.;
pub(crate) const TAB_BEVEL_HEIGHT: f32 = 28.;

/// The mini's glyph `edge(x + 5, 11, 12, 11, K)` and its pale bar `rect(x + 6,
/// 12, 8, 2, L)`: the glyph's own top on the 28-unit bevel, which the grown
/// bevel carries down by half its growth.
pub(crate) const TAB_GLYPH_TOP: f32 = 11.;

/// The mini's object `program(13, 16, .91)`: its centre on the 32 px strip, the
/// 0.91× scale and the 13-unit centre of the 23 × 28 bevel it sits in.
#[cfg(test)]
pub(crate) const MINI_OBJECT: (f32, f32) = (13., 16.);
pub(crate) const MINI_OBJECT_SCALE: f32 = 0.91;

/// The folded tab's title column: it starts after the 23 px object bevel and
/// the 4 px mark gap at x = 31; the trailing depth bevel takes the column's
/// last 23 px.
pub(crate) const TAB_TITLE_LEAD: f32 = TAB.inset + TAB.mark + TAB.mark_gap;
pub(crate) const TAB_TRAIL: f32 = TAB_BEVEL_WIDTH;

/// The title line's shaped size: `26 / 15` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The path header's shaped size: `15 / 15` times the body, the Atlas's basic
/// line.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The tag's shaped size: `20 / 15` times the body.
pub(crate) fn ordinal_size(text_size: f32) -> f32 {
    text_size * ORDINAL_SCALE
}

/// The warm title bar's height at `text_size`: the Atlas 24, or the header
/// line plus its 9-unit padding when larger text outgrows it (AX-02).
pub(crate) fn title_height(text_size: f32) -> f32 {
    BAR_HEIGHT.max(host_size(text_size) + BAR_PAD)
}

/// The white directory's top at `text_size`: the bar's foot plus the branch's
/// 1-unit drop (`27` at the standard plate).
pub(crate) fn panel_top(text_size: f32) -> f32 {
    BAR_TOP + title_height(text_size) + PANEL_DROP
}

/// The height of the taller of the two words in the directory at `text_size`:
/// the project at 26 units on the standard plate.
pub(crate) fn words_height(text_size: f32) -> f32 {
    project_size(text_size).max(ordinal_size(text_size))
}

/// The foot the project and the tag stand on at `text_size`: the Atlas 68, or
/// the directory's top plus the words' own height when larger text outgrows
/// the directory (AX-02).
pub(crate) fn words_foot(text_size: f32) -> f32 {
    WORDS_FOOT.max(panel_top(text_size) + words_height(text_size))
}

/// The white directory's height at `text_size`: the Atlas 73, or the words'
/// foot plus the 32 units the branch keeps below it (AX-02).
pub(crate) fn panel_height(text_size: f32) -> f32 {
    PANEL_HEIGHT.max(words_foot(text_size) + PANEL_PAD - panel_top(text_size))
}

/// The expanded plate's height at `text_size`: the 103-unit Atlas plate, or the
/// directory's foot plus its 3-unit plate band when larger text outgrows it
/// (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    PLATE_HEIGHT.max(panel_top(text_size) + panel_height(text_size) + PLATE_FOOT_PAD)
}

/// The directory's rectangle on a `width`-wide, `text_size`-tall plate: the
/// branch's 3-unit lead, 28-unit right pad, computed top and height.
pub(crate) fn panel_rect(width: f32, text_size: f32) -> (f32, f32, f32, f32) {
    (
        PANEL_LEFT,
        panel_top(text_size),
        width - PANEL_RIGHT_PAD,
        panel_height(text_size),
    )
}

/// The warm title bar's rectangle on a `width`-wide, `text_size`-tall plate.
pub(crate) fn bar_rect(width: f32, text_size: f32) -> (f32, f32, f32, f32) {
    (
        BAR_LEFT,
        BAR_TOP,
        width - 2. * BAR_LEFT,
        title_height(text_size),
    )
}

/// The path header's box: the warm title bar, its line centred across and down
/// with the Atlas's 236-unit maximum about the plate's centre.
pub(crate) fn header_box(width: f32, text_size: f32) -> (f32, f32, f32, f32) {
    bar_rect(width, text_size)
}

/// The room the header path leaves its host: the Atlas's 236-unit maximum less
/// the `ADFS::` prefix and `.$` suffix measured at the header's size, never
/// less than zero.
pub(crate) fn host_room(decoration: f32) -> f32 {
    (HEADER_MAX_WIDTH - decoration).max(0.)
}

/// The Atlas header `'ADFS::' + host + '.$'` the app prints: the static path
/// prefix and suffix around the session's host.
pub(crate) fn path_string(host: &str) -> String {
    format!("{PATH_PREFIX}{host}{PATH_SUFFIX}")
}

/// The desktop object's centre at `text_size`: the directory's top plus the
/// branch's 37 units (`64` at the standard plate). The object keeps its Atlas
/// 2.6× cells at every text size.
pub(crate) fn object_centre_y(text_size: f32) -> f32 {
    panel_top(text_size) + OBJECT_TOP_PAD
}

/// The project's box at `text_size`: the Atlas lead at x = 91, the words' foot
/// and the 193 units clear of the tag.
pub(crate) fn project_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        TEXT_LEAD,
        words_foot(text_size) - project_size(text_size),
        PROJECT_MAX_WIDTH,
        project_size(text_size),
    )
}

/// The tag's box at `text_size`: the Atlas lead at x = 284, the words' foot and
/// the 70 units clear of the scroll column.
pub(crate) fn tag_box(text_size: f32) -> (f32, f32, f32, f32) {
    (
        TAG_LEAD,
        words_foot(text_size) - ordinal_size(text_size),
        TAG_MAX_WIDTH,
        ordinal_size(text_size),
    )
}

/// The largest scale in `0..=1` at which a tag shaped `width` wide fits its
/// [`TAG_MAX_WIDTH`] box, as the Atlas `fillText` maximum width fits it (AX-02:
/// a wide glyph or long ordinal scales rather than clipping).
pub(crate) fn tag_fit(width: f32) -> f32 {
    if width <= 0. || TAG_MAX_WIDTH <= 0. {
        return 0.;
    }
    (TAG_MAX_WIDTH / width).min(1.)
}

/// The button glyphs' top inside a `height`-tall bevel: the Atlas 8 on the
/// 24-unit bar, carried down by half the bar's growth (AX-02).
pub(crate) fn button_glyph_top(height: f32) -> f32 {
    GLYPH_TOP + ((height - BUTTON_HEIGHT) / 2.).floor()
}

/// The close button's xmark top inside a `height`-tall bevel: the Atlas 10 on
/// the 24-unit bar, carried down by half the bar's growth (AX-02).
pub(crate) fn xmark_top(height: f32) -> f32 {
    XMARK_TOP + ((height - BUTTON_HEIGHT) / 2.).floor()
}

/// The four bevel buttons' left edges on a `width`-wide plate:
/// `[2, 25, W − 50, W − 26]`.
pub(crate) fn button_lefts(width: f32) -> [f32; 4] {
    [
        BUTTON_LEAD,
        BUTTON_CLOSE,
        width - BUTTON_THIRD_INSET,
        width - BUTTON_TRAILING_INSET,
    ]
}

/// The thumb's top at `elapsed` seconds: `54 + round(3·sin(1.65·t))`, so the
/// thumb rides ±3 units and rests at `54`.
pub(crate) fn thumb_top(elapsed: f64) -> f32 {
    let swing = (f64::from(THUMB_SWING) * (THUMB_RATE * elapsed).sin()).round() as f32;
    THUMB_TOP + swing
}

/// The two arrow bevels' rectangles on a `width`-wide plate: the up bevel at
/// `(354, 30, 21, 20)` and the down one at `(354, 78, 21, 21)`.
pub(crate) fn arrow_bevels(width: f32) -> [(f32, f32, f32, f32); 2] {
    [
        (width - SCROLL_RIGHT_PAD, UP_TOP, SCROLL_WIDTH, UP_HEIGHT),
        (
            width - SCROLL_RIGHT_PAD,
            DOWN_TOP,
            SCROLL_WIDTH,
            DOWN_HEIGHT,
        ),
    ]
}

/// The thumb's rectangle at `elapsed`: `bevel(354, 54 + round(3·sin(1.65·t)),
/// 21, 18)` on a `width`-wide plate.
pub(crate) fn thumb_rect(width: f32, elapsed: f64) -> (f32, f32, f32, f32) {
    (
        width - SCROLL_RIGHT_PAD,
        thumb_top(elapsed),
        SCROLL_WIDTH,
        THUMB_HEIGHT,
    )
}

/// The PRD §74 dither density: one 1 px sample per three surface pixels.
pub(crate) const STIPPLE_DIVISOR: f32 = 3.;

/// How many entries the stipple cache keeps before it is cleared: a handful of
/// plate sizes at the standard body, two densities and a few text sizes.
pub(crate) const STIPPLE_ENTRIES: usize = 16;

/// One stipple dot of the Atlas `for (j = 0; j < W·H / 3; j++)` loop: a 1 px
/// square at a whole plate pixel in one of the branch's two stipple inks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Speckle {
    /// Whether the dot takes the dark `#888888` rather than the pale `#e3e3e3`.
    pub(crate) dark: bool,
    /// The column across the plate, a whole plate pixel.
    pub(crate) x: f32,
    /// The row down the plate, a whole plate pixel.
    pub(crate) y: f32,
}

/// What the stipple cache is keyed by: the plate's width and height in bits,
/// and the seed `D`.
type StippleKey = (u32, u32, u32);

thread_local! {
    /// The stipple samples this thread has already drawn, keyed by the plate's
    /// size and the seed `D` (PRD §74: "Cache stipple by size and D").
    static STIPPLE: RefCell<HashMap<StippleKey, Rc<[Speckle]>>> = RefCell::new(HashMap::new());
}

/// The Park-Miller generator the Atlas `seed(n)` runs: `n × 16807 mod 2^31 − 1`
/// and `(n − 1) / (2^31 − 2)`.
pub(crate) const GENERATOR_MULTIPLIER: u64 = 16_807;
pub(crate) const GENERATOR_MODULUS: u64 = 2_147_483_647;
pub(crate) const GENERATOR_SPAN: f64 = 2_147_483_646.;

/// The share of the Atlas's stream that takes the dark stipple: `rnd() > .48`.
pub(crate) const STIPPLE_DARK_ABOVE: f64 = 0.48;

/// One Park-Miller sample from the running state, as the Atlas `seed()` draws
/// it: `n = n × 16807 mod 2^31 − 1`, `(n − 1) / (2^31 − 2)`. The clamp keeps a
/// seed that lands the stream on zero inside the unit interval.
fn sample(state: &mut u64) -> f64 {
    *state = (*state * GENERATOR_MULTIPLIER) % GENERATOR_MODULUS;
    ((*state as f64 - 1.) / GENERATOR_SPAN).clamp(0., 1.)
}

/// How many dots the branch scatters over a `width × height` surface:
/// `ceil(W·H / 3)`, one fixed dither sample per three surface pixels.
pub(crate) fn stipple_count(width: f32, height: f32) -> usize {
    (width * height / STIPPLE_DIVISOR).ceil().max(0.) as usize
}

/// The stipple `D` scatters over a `width × height` surface, cached by the
/// surface's size and `D` (PRD §74): for each dot the stream draws its x, then
/// its y, then the dark-or-pale pick, in that order — the Atlas `rect(floor(rnd()
/// ·W), floor(rnd()·H), 1, 1, rnd() > .48 ? '#888888' : '#e3e3e3')`.
pub(crate) fn stipple(width: f32, height: f32, detail: u32) -> Rc<[Speckle]> {
    let key = (width.to_bits(), height.to_bits(), detail);
    let cached = STIPPLE.with(|cache| cache.borrow().get(&key).cloned());
    if let Some(found) = cached {
        return found;
    }
    let sampled: Rc<[Speckle]> = Rc::from(draw_stipple(width, height, detail));
    STIPPLE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= STIPPLE_ENTRIES {
            cache.clear();
        }
        cache.insert(key, Rc::clone(&sampled));
    });
    sampled
}

/// How many samples the stipple cache holds right now: a test-only window onto
/// the bounded cache.
#[cfg(test)]
pub(crate) fn stipple_cache_len() -> usize {
    STIPPLE.with(|cache| cache.borrow().len())
}

/// The stipple `detail` scatters over a `width × height` surface drawn from a
/// fresh stream, never the cache: the test-only reference [`stipple`] answers
/// from.
#[cfg(test)]
pub(crate) fn sample_stipple(width: f32, height: f32, detail: u32) -> Vec<Speckle> {
    draw_stipple(width, height, detail)
}

/// The stipple `detail` scatters over a `width × height` surface, drawn from a
/// fresh stream: the sample [`stipple`] caches.
fn draw_stipple(width: f32, height: f32, detail: u32) -> Vec<Speckle> {
    let mut state = u64::from(detail);
    let mut dots = Vec::with_capacity(stipple_count(width, height));
    for _ in 0..stipple_count(width, height) {
        let x = (sample(&mut state) * f64::from(width)).floor() as f32;
        let y = (sample(&mut state) * f64::from(height)).floor() as f32;
        let dark = sample(&mut state) > STIPPLE_DARK_ABOVE;
        dots.push(Speckle { dark, x, y });
    }
    dots
}

/// Whether the folded tab keeps its trailing depth control: the Atlas trims the
/// middle decoration first, so the control is kept while the tab keeps its
/// preferred 148 px width and dropped when the pane squeezes it narrower, where
/// the line takes the whole title column.
pub(crate) fn tab_keeps_depth(width: f32) -> bool {
    width >= TAB.width
}

/// The folded tab's line column for a `width`-wide tab: returns `(x, width)` in
/// tab pixels, from the 4 px gap after the object bevel to the 4 px trailing
/// inset, less the depth control's [`TAB_TRAIL`] while the tab keeps it.
pub(crate) fn tab_column_box(width: f32) -> (f32, f32) {
    let trail = if tab_keeps_depth(width) {
        TAB_TRAIL
    } else {
        0.
    };
    let right = width - TAB.inset - trail;
    (TAB_TITLE_LEAD, (right - TAB_TITLE_LEAD).max(0.))
}

/// The folded tab's depth control box: the 23 px bevel anchored at the trailing
/// inset and stretched to the warm bar's height (`28` on the 32 px strip).
pub(crate) fn tab_depth_box(width: f32, height: f32) -> (f32, f32, f32, f32) {
    (
        width - TAB.inset - TAB_BEVEL_WIDTH,
        TAB_BEVEL_TOP,
        TAB_BEVEL_WIDTH,
        tab_bevel_height(height),
    )
}

/// The bevel height on a `height`-tall strip: the warm bar's own height, `28` on
/// the 32 px Atlas mini and `32` on the 36 px grown one.
pub(crate) fn tab_bevel_height(height: f32) -> f32 {
    (height - 2. * TAB_BEVEL_TOP).max(0.)
}

/// The depth glyph's top inside a `height`-tall strip: the Atlas mini's 11 on
/// the 28-unit bevel, carried down by half the bevel's growth (AX-02).
pub(crate) fn tab_glyph_top(height: f32) -> f32 {
    TAB_GLYPH_TOP + ((tab_bevel_height(height) - TAB_BEVEL_HEIGHT) / 2.).floor()
}

/// The folded tab's leading bevel box: the 23 px mark box at the leading inset,
/// stretched to the warm bar's height and centred on `height` as Ready's and
/// Border Load's boxes are.
pub(crate) fn tab_mark_box(height: f32) -> (f32, f32, f32, f32) {
    (
        TAB_BEVEL_INSET,
        TAB_BEVEL_TOP,
        TAB_BEVEL_WIDTH,
        tab_bevel_height(height),
    )
}

/// The mini object's centre in the leading bevel's own coordinates at `height`:
/// the bevel's own centre across and down — `(11.5, 14)` on the 32 px strip,
/// which is the Atlas mini's `program(13, 16, .91)` at window y = 2 + 14 = 16,
/// and `(11.5, 20)` on the 44 px grown one. The icon canvas starts at the
/// bevel's top, so the centre is bevel-local: `height / 2` would put the object
/// [`TAB_BEVEL_TOP`] below the bevel's centre.
pub(crate) fn tab_object_centre(height: f32) -> (f32, f32) {
    (TAB_BEVEL_WIDTH / 2., tab_bevel_height(height) / 2.)
}

/// When this process first drew a Filer plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The thumb's clock in seconds: zero where the plate may not animate (ID-05,
/// MT-02) or on the folded tab, which draws no thumb, and the elapsed seconds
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
    /// The expanded plate's frame: the plate's own 377 × 103 sheet at one unit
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

/// The art box in the folded tab: the 23 px object bevel at the leading inset,
/// stretched to the measured height, on the physical left in every locale
/// (D3.36).
pub(crate) fn tab_box(rect: Rect, _metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + TAB_BEVEL_INSET,
        rect.top + TAB_BEVEL_TOP,
        TAB_BEVEL_WIDTH,
        tab_bevel_height(rect.height()),
    )
}

/// The hero reading the production painter hands the plate: the white
/// directory's mapped paper, after the shared contrast pass.
#[cfg(test)]
pub(crate) fn reading_of(
    dye: u8,
    mode: spaceport_settings::ColorMode,
    tint: spaceport_settings::Tint,
    theme: &spaceport_settings::Theme,
) -> Reading {
    let field = Field::Pale;
    let stocked = Wash::of(dye, mode, field, tint, theme.primary())
        .map(|wash| stock(wash, mode, hue(tint, theme)));
    Reading::of(stocked, field, theme)
}
