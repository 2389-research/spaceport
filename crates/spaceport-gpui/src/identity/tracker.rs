// ABOUTME: Tracker's art (Atlas vintageArt i = 3, treatment 39): the 326 × 100 BeOS plate, its dyed tab, depth squares, desktop icon and three-bar meter.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the tab stop, the icon families, the shapes and the clock.

//! Treatment 39, Tracker (PRD §64): a 326 × 100 px plate with square corners
//! (Atlas `.badge.retro { border-radius: 0 }`), drawn in the Atlas's own canvas
//! at the plate's own size (`vintageArt`, `vintage[3] = ['Tracker', 'BeOS', …,
//! 326, 100]`, the treatment's `k = 38`, so the canvas is 326 × 100 with no
//! stretch). The Atlas dispatches `k >= 35` to its vintage studies, so
//! treatment 39 is `vintage[3]` (`i = k − 35 = 3`) and its CSS class is
//! `.retro.t38`.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **asymmetric tab**: `rect(0, 0, stop, 27)` in the vertical gradient
//!   `#ffec7b → #ffcb04` over `stop = Math.min(234, 93 + host.length · 9)`
//!   units, its 1 px `K` outline and its `#ffffc1`/`#b1780a` rail;
//! - the **beveled depth square** built into the tab: `rect(6, 6, 15, 15)` in
//!   the diagonal gradient `#fff69f → #dc9d05` under a `#644507` edge;
//! - the **stepped depth gadget** at the tab's trailing end:
//!   `edge(stop − 23, 8, 13, 11, K)` and `rect(stop − 17, 6, 9, 7, yellow)`
//!   under its own `K` edge;
//! - the **host** `txt(host, 28, 20, 17, K, 'UI', 700, 150)`;
//! - the **wider recessed document**: `rect(0, 26, W, H − 26, #d8d8d8)`, its
//!   `K` outline, its `L`/`V` inner rail `rail(1, 27, W − 2, H − 28, L, V)`
//!   and the raised sheet `bevel(5, 31, W − 10, H − 36, L, true)`;
//! - the **desktop icon** `program(40, 62, 2.12)` (Atlas `desktopIcon`, the
//!   fixed bank `B = 2` the PRD names): **C** selects the object class —
//!   `kind = (2 + C) % 4`, `0` the computer, `1` the diskette, `2` the
//!   program, `3` the white square with the palm — and **F** selects the
//!   object among that class's five;
//! - the **project** `txt(project, 81, 71, 24, K, 'UI', 700, 165)` and the
//!   **ordinal** `txt(tag, 258, 71, 22, K)` on the document;
//! - the **corner rules** `rule(W − 9 − 4j, H − 7, W − 7, H − 9 − 4j, V)` for
//!   `j = 0..3` at the lower right;
//! - the **three-bar activity meter** at `(289 + 6j, 58)`, three 4 × 13 bars.
//!
//! **F** (`styleOf`) selects the icon object and **C** (`cutOf`) its class; the
//! detail seed **D** places nothing in this branch.
//!
//! Motion: only the expanded plate's three 4 × 13 bars move, with
//! `f = Math.floor(t · 4) % 3`: bar `f` is `#1666b6` and the other two are
//! `#dceaf3`, so the same rest frame `t = 0` lights the first bar that a plate
//! which may not animate (ID-05, MT-02) shows. The tab, the document, the icon
//! and the depth squares never move, and the folded tab draws no bars and reads
//! no clock.
//!
//! The folded tab is the Atlas's 172 × 32 mini strip: the gradient across the
//! strip, its 1 px outline and light/shade rail, the 23 × 26 `yellow` well at
//! (3, 3) holding `program(14, 16, .94)`, the key `txt(key, 28, 21, 13, K,
//! 'UI', 700, 121)`, and the stepped depth gadget at the trailing end
//! (`edge(stop − 23, 11, 13, 11, K)`, `rect(stop − 17, 9, 9, 7, yellow)` and
//! its `K` edge). The app's folded tab is the shared 148 × 32 geometry (112..240
//! wide), so the strip's units are mapped into the app's tab: the well becomes
//! the 26 px art box at the tab's 8 px inset with the icon drawn through the
//! 23 × 26 well frame centred in it, the trailing 23 units are reserved for the
//! depth gadget, the title column is capped at the Atlas 121 units, and the
//! shared line (initials, host, ordinal and code) is painted there where the
//! Atlas prints `key`. In the Atlas the mini draws the beveled depth square at
//! (6, 9) and then covers it with the well; the app paints the well over the
//! art box and omits the covered square. The tab keeps square corners
//! (`.badge.retro`).
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 3`:
//!
//! - in **Full colour** every fixed colour is remapped by `enamel`: `i = 3` is
//!   in neither special case (`#ffffff` is rewritten only for `i` in
//!   `[0, 2, 12, 14]` and `#000080` only for `i` in `[1, 5, 15]`), so every
//!   colour is mixed `strength > 38 ? .84 : .42` toward the tone body
//!   `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)` where
//!   `v = (.28R + .55G + .17B) / 255` and `strength = max − min`. That is the
//!   "dye the tab with a light-to-saturated vertical gradient" of PRD §64: the
//!   tab's two stops, the depth squares, the document and the icon are all
//!   dyed from the session's own hue;
//! - in **Mono** and **Tinted** each fixed stop goes through the shared VS-06
//!   ramps ([`tracker::inks::mode_stop`](inks::mode_stop)) and the pale stock
//!   is the mapped dye mixed 86% toward white ([`MODE_STOCK_SHARE`]), as Float
//!   and Primary map their pale stock, so a monochrome plate carries no hue and
//!   a tinted one stays on its hue.
//!
//! The plate is a pale study in both themes (`Field::Pale`): the raw field is
//! the document's [`DOCUMENT`] mapped through the branch, and the shared
//! [`Reading`] applies AX-02's backdrop-first floors to it and to the words,
//! edge, dye and contour.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **Text path.** The Atlas sets the host, the project and the tag all in its
//!   `'UI'` face in `K`. The app draws the project in the configured project
//!   face at [`PROJECT_SCALE`] (`24 / 13` times the body, semibold), the
//!   oversized host in the configured mono face at [`HOST_SCALE`] (`17 / 13`
//!   times the body) and the ordinal in the configured mono face at
//!   [`ORDINAL_SCALE`] (`22 / 13` times the body) in its own canvas layer
//!   fitted to its room, as Interchange, Broadside, Cut & Paste and
//!   International draw an ordinal whose Atlas size is not the body. The
//!   model's `#n` ordinal replaces `'#' + num`, the expanded plate prints no
//!   `Role::Code` (as Afterimage, Palace and WindowShade do), the folded tab
//!   prints the whole shared line instead of the Atlas `key`, and every word
//!   takes the shared role inks rather than the Atlas `K`.
//! - **The body is the 13 px folded key.** WindowShade takes its body from the
//!   13 px line its ordinal and its folded key share; Tracker's folded `key` is
//!   the same 13 px Atlas line, so the body is 13 and the expanded plate's
//!   24 px project, 17 px host and 22 px ordinal are all scaled from it
//!   (`24 / 13`, `17 / 13`, `22 / 13`). Reading the body from the 22 px ordinal
//!   instead would shrink the whole plate's text by a third against the Atlas.
//! - **The tab stop.** The Atlas sizes the tab from the host's character count,
//!   `stop = Math.min(234, 93 + host.length · 9)`, where `.length` counts
//!   UTF-16 code units of the configured host. The app counts the Unicode
//!   scalars of the host the display list prints and scales the 9-unit
//!   per-character term with the `17 / 13` host face (one when the body is the
//!   Atlas 13 px), so a 200% plate widens its tab with its host instead of
//!   running the host under the depth gadget (AX-02). The stop is still capped
//!   at the Atlas 234.
//! - **Text room.** The host is fitted to the Atlas 150-unit maximum
//!   ([`HOST_MAX_WIDTH`]); the project is fitted to the Atlas 165-unit maximum
//!   ([`PROJECT_MAX_WIDTH`], the `TEXT_LEAD` 81 and `TEXT_TRAIL` 80 column);
//!   the ordinal is fitted to the 31 units between its origin at x = 258 and
//!   the motion bars at x = 289 ([`TAG_MAX_WIDTH`]), where the Atlas
//!   `txt(tag, 258, 71, 22, K)` leaves the canvas's 340-unit default to overrun
//!   the plate.
//! - **Vertical growth.** At 200% text the tab band grows with the host
//!   ([`tab_height`]), the document behind it moves down by the same unit, and
//!   the plate grows to hold the project and ordinal row with its
//!   [`ROW_PAD_TOP`] and [`ROW_PAD_BOTTOM`] inside the raised sheet (AX-02).
//!   The project and the ordinal sit on the Atlas 71-unit baseline read as the
//!   common bottom of their line boxes one unit lower (`ROW_BOTTOM`, 72), and
//!   the icon keeps its Atlas 36-unit offset below the document's top edge
//!   rather than its fixed plate coordinate, so a grown document never leaves
//!   the icon crossing into the tab.
//! - **Outer outline and shadow.** The Atlas's `.retro.t38` carries
//!   `filter: drop-shadow(1px 3px 3px #151a2444)`; like Float's identical
//!   `.folio.t30` note and WindowShade's `.retro.t35` one, that drop shadow is
//!   not painted. The plate's outer 1 px outline is the shared `Reading::edge`
//!   (VS-05 second ink) through `badge.border_1()` rather than the Atlas
//!   `edge(0, 0, stop, y, K)` and `edge(0, 26, W, H − 26, K)`, so the canvas
//!   draws only the tab's trailing edge and the document's top edge.
//! - **AX-02 contrast floors.** The Atlas's dark `K` and `#644507` outlines can
//!   fall below the shared 3:1 graphic floor under a dark tint or mono ramp, so
//!   [`inks::outline_ink`] and [`inks::depth_edge_ink`] hold the tab's outline,
//!   the depth square's edge, the two depth gadgets and the icon's `K`
//!   details to [`GRAPHIC_CONTRAST`](super::palette::GRAPHIC_CONTRAST) over the
//!   reading's ground before painting. The rails, gradients, the document, the
//!   well and the icon interior are the branch's own mapped stops, as Confetti
//!   paints its pastel stops and WindowShade its platinum ones; the three
//!   activity bars stay mapped too, so the lit bar is told from the unlit ones
//!   by its ink rather than by a floor (as WindowShade's light is). Text,
//!   muted, edge and dye floors come from the shared [`Reading`], and the
//!   painted field is the reading's ground after its backdrop-first pass rather
//!   than the raw `#d8d8d8` enamel: that paper shows beside the tab in the
//!   plate's top-right corner, where the Atlas leaves the theme's own base
//!   behind the canvas.
//! - **Alpha and gradients.** The branch's two gradients are the tab's
//!   vertical `#ffec7b → #ffcb04` and the depth square's diagonal
//!   `#fff69f → #dc9d05`; GPUI paints them as 180° and 135° two-stop linear
//!   gradients on their bounds. The branch uses no alpha suffixes.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the tab, the document, the icon, the meter and the
/// depth gadgets — lives beside this file in `paint.rs`, and the branch's inks
/// in `inks.rs`, so the model here holds no GPUI type.
mod inks;
mod paint;

pub(crate) use inks::*;
pub(crate) use paint::body;

mod shapes;
pub(crate) use shapes::*;

/// The treatment ID Tracker draws (PRD §64).
pub(crate) const TREATMENT: u8 = 39;

/// The plate the vintage art draws in: the canvas is the plate's own size
/// (`vintage[3]` has `[326, 100]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 326.;
pub(crate) const PLATE_HEIGHT: f32 = 100.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The size the body is shaped at, against the Atlas: the folded tab's key
/// `txt(key, 28, 21, 13, …)`, the smallest line the branch draws, so the body
/// is the Atlas 13 px line and every other line scales from it.
pub(crate) const LINE_SIZE: f32 = 13.;

/// The Atlas project's 24 px against the 13 px body
/// (`txt(project, 81, 71, 24, K, 'UI', 700, 165)`), [`PROJECT_SCALE`] times the
/// body.
pub(crate) const PROJECT_SIZE: f32 = 24.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 17 px against the 13 px body
/// (`txt(host, 28, 20, 17, K, 'UI', 700, 150)`), [`HOST_SCALE`] times the body.
pub(crate) const HOST_SIZE: f32 = 17.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The Atlas ordinal's 22 px against the 13 px body
/// (`txt(tag, 258, 71, 22, K)`), [`ORDINAL_SCALE`] times the body.
pub(crate) const ORDINAL_SIZE: f32 = 22.;
pub(crate) const ORDINAL_SCALE: f32 = ORDINAL_SIZE / LINE_SIZE;

/// The tab band's height at the body, `y = 27` (`rect(0, 0, stop, y, …)`), the
/// document's top edge at 26 (`rect(0, 26, W, H − 26, …)`) and the one unit
/// by which the document overlaps the tab, and the pad the band keeps above
/// and below its host: 27 = 17 + 2 · 5.
pub(crate) const TAB_HEIGHT: f32 = 27.;
pub(crate) const DOCUMENT_TOP: f32 = 26.;
pub(crate) const TAB_OVERLAP: f32 = TAB_HEIGHT - DOCUMENT_TOP;
pub(crate) const TAB_PAD: f32 = 5.;

/// The Atlas tab stop `stop = min(234, 93 + host.length · 9)`: the 93-unit base
/// (the depth square and the tab's inner lead), the 9 units each host character
/// adds and the 234-unit cap.
pub(crate) const STOP_BASE: f32 = 93.;
pub(crate) const STOP_PER_CHAR: f32 = 9.;
pub(crate) const STOP_MAX: f32 = 234.;

/// The host's Atlas origin and 17 px maximum
/// (`txt(host, 28, 20, 17, K, 'UI', 700, 150)`).
pub(crate) const HOST_LEAD: f32 = 28.;
#[cfg(test)]
pub(crate) const HOST_BASELINE: f32 = 20.;
pub(crate) const HOST_MAX_WIDTH: f32 = 150.;

/// The project's Atlas origin, 24 px maximum and the column margins it leaves
/// on the 326-unit plate (`txt(project, 81, 71, 24, K, 'UI', 700, 165)`).
#[cfg(test)]
pub(crate) const PROJECT_BASELINE: f32 = 71.;
pub(crate) const TEXT_LEAD: f32 = 81.;
pub(crate) const PROJECT_MAX_WIDTH: f32 = 165.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - PROJECT_MAX_WIDTH;

/// The ordinal's Atlas origin (`txt(tag, 258, 71, 22, K)`), the 12-unit gap
/// the project's column leaves it, and the 31 units it has before the motion
/// bars at x = 289.
pub(crate) const TAG_LEAD: f32 = 258.;
pub(crate) const TAG_GAP: f32 = TAG_LEAD - TEXT_LEAD - PROJECT_MAX_WIDTH;
pub(crate) const TAG_MAX_WIDTH: f32 = MOTION_X - TAG_LEAD;

/// The depth squares, both 15 units: the beveled square inside the tab at
/// `(6, l)` (`l = 6` on the expanded plate, 9 in the mini strip) and the
/// stepped gadget's `edge(stop − 23, l + 2, 13, 11, K)` with its 9 × 7
/// `yellow` body at `(stop − 17, l)`, which keeps the trailing 23 units of the
/// tab and the strip.
pub(crate) const DEPTH_X: f32 = 6.;
pub(crate) const DEPTH_Y: f32 = 6.;
pub(crate) const DEPTH_SIZE: f32 = 15.;
pub(crate) const MINI_DEPTH_Y: f32 = 9.;
pub(crate) const GADGET_TRAIL: f32 = 23.;
pub(crate) const GADGET_DROP: f32 = 2.;
pub(crate) const GADGET_WIDTH: f32 = 13.;
pub(crate) const GADGET_HEIGHT: f32 = 11.;
pub(crate) const GADGET_INSET: f32 = 6.;
pub(crate) const GADGET_BODY_WIDTH: f32 = 9.;
pub(crate) const GADGET_BODY_HEIGHT: f32 = 7.;

/// The raised sheet `bevel(5, 31, W − 10, H − 36, L, true)`: its 5-unit inset
/// from the document's edge and the 2-unit bevel.
pub(crate) const BEVEL_INSET: f32 = 5.;
#[cfg(test)]
pub(crate) const SHEET_BEVEL: f32 = 2.;

/// The document's pad above and below the project and ordinal row: 17 units
/// from the sheet's top at 31 to the row's top at 48, and 23 from the row's
/// bottom at 72 to the sheet's bottom at 95. [`V_PAD`] is the pad the shared
/// model reads for this treatment.
pub(crate) const ROW_PAD_TOP: f32 = 17.;
pub(crate) const ROW_PAD_BOTTOM: f32 = 23.;
pub(crate) const V_PAD: f32 = ROW_PAD_TOP;

/// The row's bottom: the Atlas 71-unit baseline read as the common bottom of
/// the project and ordinal line boxes one unit lower, as WindowShade reads its
/// two baselines.
#[cfg(test)]
pub(crate) const BASELINE_LIFT: f32 = 1.;
#[cfg(test)]
pub(crate) const ROW_BOTTOM: f32 = PROJECT_BASELINE + BASELINE_LIFT;

/// The desktop icon's Atlas centre `program(40, 62, 2.12)` and its 36-unit
/// offset below the document's top edge, which is the same coordinate at the
/// body and keeps the icon inside the document when the plate grows.
pub(crate) const ICON_ORIGIN: (f32, f32) = (40., 62.);
pub(crate) const ICON_SCALE: f32 = 2.12;
pub(crate) const ICON_DROP: f32 = ICON_ORIGIN.1 - DOCUMENT_TOP;

/// The three corner rules `rule(W − 9 − 4j, H − 7, W − 7, H − 9 − 4j, V)`: each
/// runs from `(CORNER_LEFT − 4j, H − CORNER_FOOT)` to `(W − CORNER_RIGHT,
/// H − CORNER_HEAD − 4j)`, so they climb the lower-right corner four units
/// apart.
pub(crate) const CORNER_RULES: usize = 3;
pub(crate) const CORNER_PITCH: f32 = 4.;
pub(crate) const CORNER_FOOT: f32 = 7.;
pub(crate) const CORNER_HEAD: f32 = 9.;
pub(crate) const CORNER_RIGHT: f32 = 7.;
pub(crate) const CORNER_LEFT: f32 = PLATE_WIDTH - 9.;

/// The three-bar activity meter `rect(289 + 6j, 58, 4, 13, …)`: the bars'
/// origin, pitch and size, and the rate `Math.floor(t · 4) % 3` steps them at.
pub(crate) const MOTION_X: f32 = 289.;
pub(crate) const MOTION_Y: f32 = 58.;
pub(crate) const MOTION_PITCH: f32 = 6.;
pub(crate) const MOTION_BAR_WIDTH: f32 = 4.;
pub(crate) const MOTION_BAR_HEIGHT: f32 = 13.;
pub(crate) const MOTION_BARS: usize = 3;
pub(crate) const MOTION_RATE: f64 = 4.;

/// The Atlas mini strip's 172 × 32 canvas, the 23 × 26 object well at (3, 3)
/// the icon is drawn in (`rect(3, 3, 23, 26, yellow); program(14, 16, .94)`),
/// and the 14 / 16 centre and 0.94 scale of that icon.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
#[cfg(test)]
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
pub(crate) const WELL_X: f32 = 3.;
pub(crate) const WELL_Y: f32 = 3.;
pub(crate) const WELL_WIDTH: f32 = 23.;
pub(crate) const WELL_HEIGHT: f32 = 26.;
pub(crate) const MINI_ICON: (f32, f32) = (14., 16.);
pub(crate) const MINI_ICON_SCALE: f32 = 0.94;

/// The folded tab's title column: its Atlas 121-unit maximum
/// (`txt(key, …, 121)`) and the 23 units the trailing depth gadget keeps.
pub(crate) const TAB_TITLE_MAX: f32 = 121.;
pub(crate) const TAB_TRAIL: f32 = GADGET_TRAIL;

/// Tracker's expanded plate: 326 × 100, square corners
/// (`.badge.retro { border-radius: 0 }`), with the 165-unit project column at
/// x = 81 and no mark beside the text, because the document is the plate's own
/// canvas. The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: TAG_GAP,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Tracker's folded tab: 32 px tall, square corners (`.badge.retro` sets
/// `border-radius: 0`), with the 26 px art box at the leading inset, the
/// trailing depth gadget reserved and the centred line capped at 121 units
/// between them — WindowShade's shared 148 × 32 tab.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The Atlas `vintageArt` fixed inks for `i = 3`, before the branch's `enamel`
/// or mode mapping: `K`, `L`, `G`, `V`, the tab's two gradient stops and its
/// rail, the depth square's two stops and its edge, `yellow`, the document,
/// and the two activity-bar states.
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;
pub(crate) const SILVER: u32 = 0x00C0_C0C0;
pub(crate) const GREY: u32 = 0x0080_8080;
pub(crate) const YELLOW: u32 = 0x00FF_CF26;
pub(crate) const TAB_TOP: u32 = 0x00FF_EC7B;
pub(crate) const TAB_BOTTOM: u32 = 0x00FF_CB04;
pub(crate) const RAIL_LIGHT: u32 = 0x00FF_FFC1;
pub(crate) const RAIL_SHADE: u32 = 0x00B1_780A;
pub(crate) const DEPTH_TOP: u32 = 0x00FF_F69F;
pub(crate) const DEPTH_BOTTOM: u32 = 0x00DC_9D05;
pub(crate) const DEPTH_EDGE: u32 = 0x0064_4507;
pub(crate) const DOCUMENT: u32 = 0x00D8_D8D8;
pub(crate) const BAR_LIT: u32 = 0x0016_66B6;
pub(crate) const BAR_IDLE: u32 = 0x00DC_EAF3;
pub(crate) const LEAF: u32 = 0x0054_EE84;

/// The fixed bank the Atlas `program(x, y, z)` helper passes to
/// `desktopIcon`: the program class, `B = 2`.
pub(crate) const PROGRAM_BANK: u8 = 2;

/// The five desktop-object colours per icon class: the computer bodies, their
/// screens, the power LED, the program's navy, ice, green and nav details, the
/// palm's muted green and the folder's two tints.
pub(crate) const COMPUTER_BODY: [u32; 5] = [
    0x00E5_DBC0,
    0x0070_70C9,
    0x0052_C094,
    0x00CC_5589,
    0x0052_8CDC,
];
pub(crate) const COMPUTER_SCREEN: [u32; 5] = [
    0x00E4_F7FF,
    0x00B4_DCFF,
    0x00DD_FFDE,
    0x00FA_B4DE,
    0x00DB_EFFF,
];
pub(crate) const COMPUTER_LED: u32 = 0x0065_A247;
pub(crate) const NAVY: u32 = 0x0000_0080;
pub(crate) const ICE: u32 = 0x006C_CAFE;
pub(crate) const PROGRAM_GREEN: u32 = 0x0034_6746;
pub(crate) const PROGRAM_NAV: u32 = 0x0026_4A86;
pub(crate) const PALM_GREEN: u32 = 0x0095_AE73;

/// The share Mono and Tinted mix the mapped dye toward white for the pale
/// stock, as Float and Primary map their pale stock (VS-06).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// How much the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 3` is
/// below the `i >= 20` `.56` branch).
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_STRENGTH: u32 = 38;
/// The share the Atlas `rawcomputer` mixes into a body for its highlight and
/// shadow: `mix(a, L, .47)` and `mix(a, Z, .51)`.
pub(crate) const COMPUTER_HIGHLIGHT_SHARE: f32 = 0.47;
pub(crate) const COMPUTER_SHADOW_SHARE: f32 = 0.51;

/// The tab band's height at `text_size`: the Atlas 27 units, or the host plus
/// its [`TAB_PAD`] above and below when larger text outgrows it (AX-02).
pub(crate) fn tab_height(text_size: f32) -> f32 {
    TAB_HEIGHT.max(host_size(text_size) + 2. * TAB_PAD)
}

/// The document's top edge at `text_size`: the Atlas 26 units behind the tab
/// band, which keeps the tab's one-unit overlap as the band grows (AX-02).
pub(crate) fn document_top(text_size: f32) -> f32 {
    tab_height(text_size) - TAB_OVERLAP
}

/// The project and ordinal row's height at `text_size`: the 24-unit project
/// against the 22-unit ordinal, both in Atlas units at the body.
pub(crate) fn row_height(text_size: f32) -> f32 {
    project_size(text_size).max(ordinal_size(text_size))
}

/// The project and ordinal row's top at `text_size`: the sheet's top edge plus
/// [`ROW_PAD_TOP`], 48 units on the standard plate.
pub(crate) fn row_top(text_size: f32) -> f32 {
    document_top(text_size) + BEVEL_INSET + ROW_PAD_TOP
}

/// The project and ordinal row's bottom at `text_size`: the Atlas 71-unit
/// baseline ([`ROW_BOTTOM`]) on the standard plate, and the grown row's own
/// bottom otherwise.
#[cfg(test)]
pub(crate) fn row_bottom(text_size: f32) -> f32 {
    row_top(text_size) + row_height(text_size)
}

/// The expanded plate's height at `text_size`: the 100-unit Atlas plate, or the
/// grown tab band, sheet, row and the sheet's two pads and margins when larger
/// text outgrows it (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    let needed = document_top(text_size)
        + BEVEL_INSET
        + ROW_PAD_TOP
        + row_height(text_size)
        + ROW_PAD_BOTTOM
        + BEVEL_INSET;
    PLATE_HEIGHT.max(needed)
}

/// The project line's shaped size: `24 / 13` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The oversized host's shaped size: `17 / 13` times the body.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The ordinal's shaped size: `22 / 13` times the body.
pub(crate) fn ordinal_size(text_size: f32) -> f32 {
    text_size * ORDINAL_SCALE
}

/// The Atlas tab stop for `host` at `text_size`: `min(234, 93 + host.length ·
/// 9)` with the 9-unit per-character term scaled by the host face against the
/// Atlas 13 px body, so the tab widens with the host it holds (AX-02).
pub(crate) fn tab_stop(host: &str, text_size: f32) -> f32 {
    let scale = host_size(text_size) / HOST_SIZE;
    let chars = host.chars().count() as f32;
    (STOP_BASE + STOP_PER_CHAR * scale * chars).min(STOP_MAX)
}

/// The folded tab's title column for a `width`-wide tab: returns `(x, width)`
/// in tab pixels, between the leading art box (`inset + mark + mark_gap`) and
/// the reserved trailing depth gadget (`inset + trail`), and capped at the
/// Atlas 121 units.
pub(crate) fn tab_title_box(width: f32) -> (f32, f32) {
    let left = TAB.inset + TAB.mark + TAB.mark_gap;
    let right = width - TAB.inset - TAB_TRAIL;
    let available = (right - left).max(0.);
    let title = TAB_TITLE_MAX.min(available);
    (left + (available - title) / 2., title)
}

/// The largest scale in `0..=1` at which an ordinal shaped `width` wide fits
/// its [`TAG_MAX_WIDTH`] room before the motion bars, as the canvas's
/// `fillText` maximum width fits it (AX-02).
pub(crate) fn ordinal_fit(width: f32) -> f32 {
    if width <= 0. || TAG_MAX_WIDTH <= 0. {
        return 0.;
    }
    (TAG_MAX_WIDTH / width).min(1.)
}

/// When this process first drew a Tracker plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The activity meter's clock in seconds: zero where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which draws no bars, and the elapsed
/// seconds otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// Which of the three bars is lit at `elapsed` seconds: `Math.floor(t · 4) %
/// 3`. The rest frame `t = 0` lights the first bar, keeping the meter legible.
pub(crate) fn lit_bar(elapsed: f64) -> usize {
    ((elapsed * MOTION_RATE).floor().max(0.) as usize) % MOTION_BARS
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
    /// The expanded plate's frame: the plate's own 326 × 100 sheet at one unit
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

    /// The folded tab's frame: the Atlas's 23 × 26 object well drawn into the
    /// `mark`-wide art box at one scale, centred in it.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / WELL_HEIGHT;
        Self {
            x: (metrics.mark - WELL_WIDTH * unit) / 2. - WELL_X * unit,
            y: (metrics.mark - WELL_HEIGHT * unit) / 2. - WELL_Y * unit,
            ux: unit,
            uy: unit,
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

/// The art box in the folded tab: the 26 px art box at the tab's leading inset,
/// on the physical left in every locale (D3.36).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The hero reading the production painter hands the plate: the pale field's
/// mapped stock, after the shared contrast pass.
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
