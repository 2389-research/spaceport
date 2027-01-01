// ABOUTME: Pinstripe's art (Atlas vintageArt i = 4, treatment 40): the 370 × 113 Mac OS X 10.0 pinstriped sheet, glass beads and barber pole.
// ABOUTME: Data and plain geometry: the plate metrics, the bead layouts, the housing, the pole and the clock.

//! Treatment 40, Pinstripe (PRD §65): a 370 × 113 px plate drawn in the Atlas's
//! own canvas at the plate's own size (`vintageArt`, `vintage[4] = ['Pinstripe',
//! 'Mac OS X 10.0', 'Each session has its own arrangement of glass beads above
//! the moving barber pole.', 370, 113]`, `k = 39`, so the canvas is 370 × 113
//! with no stretch). The treatment's `k` is `treatment − 1 = 39` and its CSS
//! class is `.retro.t39`; the Atlas dispatches `k >= 35` to its vintage studies,
//! so treatment 40 is `vintage[4]` (`i = k − 35 = 4`) rather than a `volumeArt`
//! branch: the issue card's `volumeArt` note misplaces it, and the Atlas branch
//! wins. The Atlas table and branch are the design's source of truth and PRD
//! §65 is an outline.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **pinstriped sheet**: the plate field `rect(0, 0, W, H,
//!   grad(0, 0, 0, H, L, #e7eef5, L))` — white down to the pale blue-grey
//!   `#e7eef5` and back — with its horizontal rules `hatch(0, 0, W, H,
//!   #acbec637, 3)`, one 1 px line every 3 units;
//! - the **title bar**: `rect(0, 0, W, 27, grad(0, 0, 0, 27, #eeeeee,
//!   #fdfdfd, #cecece))` — the light-to-shadow platinum ramp of 28 panel
//!   units — with its own white rules `hatch(0, 0, W, 26, #ffffff79, 3)`;
//! - the **three conventional controls**: three 7-unit beads
//!   (`jelly(15 + 20j, 14, ['#ff372b', '#ffba05', '#5bc42b'][j], 7)` for
//!   `j = 0..3`), the red, amber and green glass lamps of Mac OS X 10.0;
//! - the **project**: `ctr(project, W / 2, 20, 15, K, 'UI', 186)` — the
//!   centred title with a 186-unit maximum;
//! - the **glass tab button**: `round(W − 37, 8, 25, 11, 6, grad(0, 8, 0, 19,
//!   V, L), #6d7279)` — the polished 25 × 11 rounded crystal at the trailing
//!   edge of the title bar;
//! - the **separator**: `rect(0, 26, W, 1, #a1a1a1)` under the title bar;
//! - the **session beads** `beads(45, 65, 2.9)`: **F** chooses the arrangement
//!   published in the Atlas `layouts` table (one bead, a diagonal pair, a
//!   triangle, a horizontal triple or a square of four) and **C** the housing
//!   they sit in, both drawn in the session's own bead colour
//!   (`['#367edf', '#a461d8', '#d5498b', '#1baebf', '#ef742b'][F]`);
//! - the **host** `txt(host, 86, 64, 27, K, 'UI', 700, 170)`, the **glass
//!   capsule** `round(279, 40, 75, 27, 14, grad(0, 40, 0, 67, #3392e7, #cdf5ff,
//!   #65b9ff, #b4edff), #3f74ab)` behind it and the **ordinal**
//!   `ctr('Tab ' + n, 316, 59, 14, K)` on the capsule;
//! - the **barber pole**: the rounded housing `round(86, 80, 266, 15, 8,
//!   #226db5, #416f91)` under the clipped diagonal `#60c9ff` bars
//!   `shape([[x, 94], [x + 8, 81], [x + 17, 81], [x + 9, 94]])` stepping by 19
//!   units and the four-stop gloss `rect(86, 81, 266, 13, grad(0, 81, 0, 94,
//!   #ffffffc9, #ffffff12, #07297b46, #8fe0ffa8))` over them.
//!
//! **F** (`styleOf`) selects the bead arrangement and its colour; **C**
//! (`cutOf`) selects the housing: `0` bare glass, `1` the 11u dark disc, `2` the
//! 22u rounded metal tile with its `L → V` face, `3` the double circular
//! outline (`12u` ring in `K` over a `9u` `V` ring); the detail seed **D**
//! places nothing in this branch.
//!
//! Motion: the barber pole's bars scroll right at 19 units a second — the Atlas
//! `x = 62 + (t · 19 mod 19)` stepping by 19 under the gloss — clipped to the
//! pole's inner rounded rect `(87, 81, 264, 13)` at radius 7. Nothing else moves:
//! the beads, their housing, the title bar and the chrome are static, so the
//! number and the alignment of the glass beads are the same on every frame. The
//! folded tab draws no pole and never reads a clock, so a plate that may not
//! animate (ID-05, MT-02) still shows its beads at rest.
//!
//! The folded tab is the Atlas's 172 × 32 mini strip: the same field, title ramp
//! and white rules across the whole strip, the bead class drawn at
//! `beads(20, 16, 1.24)` — the same housing and arrangement as the expanded
//! plate, scaled by 1.24 instead of 2.9 — and the key line `txt(key, 46, 21, 13,
//! K, 'UI', 700, 119)`. The Atlas's mini branch draws none of the three
//! conventional controls, which is the PRD's "drop standard window controls
//! before losing the third bead": the folded strip never carries them, so the
//! bead arrangement is never the thing that goes. The app's folded tab is the
//! shared 148 × 32 geometry (112..178 wide), so the bead housing is the 30 px
//! art box at the leading 6 px inset, the title column starts at the Atlas's
//! x = 46 and is capped at the Atlas 119 units, and the shared line (initials,
//! host, ordinal and code) is painted there.
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 4`:
//!
//! - in **Full colour** every fixed colour is remapped by `enamel`: the tone
//!   body is `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)` where
//!   `v = (.28R + .55G + .17B) / 255`, and the colour is mixed toward that body
//!   `strength > 38 ? .84 : .42` with `strength = max − min`. The branch has no
//!   `#ffffff` special case (`i = 4` is not in the Atlas's `[0, 2, 12, 14]`
//!   list), and it needs none: white's tone body is white, so its `enamel`
//!   answers white for every dye;
//! - in **Mono** and **Tinted** the Atlas maps each fixed colour's tonal value
//!   through its inline pivot-.48 lightened/darkened `tab` ramp; this module
//!   uses the shared VS-06 ramps ([`pinstripe::inks::mode_stop`](inks::mode_stop))
//!   for each fixed stop and the mapped dye mixed 86% toward white for the pale
//!   stock ([`MODE_STOCK_SHARE`]), as Float, Primary and WindowShade map theirs,
//!   so a monochrome plate carries no hue and a tinted one stays on its hue.
//!
//! The plate is a pale study in both themes (`Field::Pale`): the raw field is
//! the `#e7eef5` mid stop of the sheet's gradient mapped through the branch, and
//! the shared [`Reading`] applies AX-02's backdrop-first floors to it and to the
//! words, edge, dye and contour.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **Branch placement.** The issue card's note calls treatment 40 a
//!   `volumeArt` branch at `ix = 24` (PRD §65 itself never names `volumeArt`);
//!   the Atlas's `vintageArt` dispatch (`k >= 35`) and its `vintage[4]` row make
//!   it the fifth vintage study (`i = 4`). This module follows the Atlas.
//! - **Gradient stop counts.** GPUI 0.3's `linear_gradient` takes two stops and
//!   no more, so the Atlas's three- and four-stop vertical ramps are painted as
//!   consecutive two-stop bands: [`shapes::bands`] for a rectangle and, for the
//!   capsule's rounded [`Shape::Round`] fill, one two-stop slab per share cut
//!   from the rounded outline, so every stop lands on its own colour and no
//!   stop paints outside the pill. The one ramp that cannot be banded is the
//!   bead's own three-stop body `mix(col, K, .33) → col → mix(col, L, .6)`: a
//!   disc's fill is one gradient, so [`shapes::jelly`] paints its two ends and
//!   loses the middle stop.
//! - **AX-02 contrast floors.** The Atlas's `K` housing ink, its `V` inner ring
//!   and the `#6d7279` glass button and `#416f91` pole outlines can fall below
//!   the shared 3:1 graphic floor under a light tint or a mono ramp, so
//!   [`inks::outline_ink`], [`inks::ring_ink`], [`inks::glass_ink`] and
//!   [`inks::pole_edge_ink`] hold them to
//!   [`GRAPHIC_CONTRAST`](super::palette::GRAPHIC_CONTRAST) over the reading's
//!   ground before painting. The sheet's own stops, the title ramp, the hatch
//!   rules, the lamps, the beads, the pole's fill and gloss are the branch's own
//!   mapped stops, as Confetti paints its pastel stops. Text, muted, edge and
//!   dye floors come from the shared [`Reading`], and the painted field is the
//!   reading's ground after its backdrop-first pass rather than the raw sheet.
//! - **Text path.** The Atlas sets the project in its `'UI'` face at 15 px, the
//!   host in bold `'UI'` at 27 px and `'Tab ' + n` in its `'UI'` face at 14 px,
//!   all in `K`. The app draws the project in the configured project face at
//!   [`PROJECT_SCALE`] (`15 / 14` times the body, semibold), the oversized host
//!   in the configured mono face at [`HOST_SCALE`] (`27 / 14` times the body)
//!   and the ordinal in the configured mono face at the body size through the
//!   shared role map — `Role::Host` quieter than `Role::Ordinal` — rather than
//!   the Atlas `K`. The model's `#n` ordinal replaces `'Tab ' + n`, the expanded
//!   plate prints no `Role::Code` (as Afterimage, Palace and WindowShade do),
//!   and the folded tab prints the whole shared line including the code.
//! - **Text room.** The project is fitted into the Atlas's 186-unit centred
//!   column ([`PROJECT_MAX_WIDTH`]); the host is fitted to its 170-unit Atlas
//!   maximum ([`HOST_MAX_WIDTH`]) at its 86-unit lead and the ordinal is centred
//!   in its own 56-unit column at the Atlas x = 316, so neither line can reach
//!   the other.
//! - **Vertical text and growth.** At 200% text the title bar grows to hold the
//!   project line, and the host, ordinal and barber pole move down together so
//!   the column keeps its [`HOST_PAD`], [`ORDINAL_OFFSET`], [`POLE_GAP`] and
//!   [`POLE_FOOT`] inside [`plate_height`] (AX-02); the bead housing stays at
//!   the Atlas coordinates from the plate's top.
//! - **Tab mini-canvas units.** The Atlas mini strip is 172 × 32; the app's
//!   folded tab is the shared 148 × 32 geometry (112..178 wide), so the branch's
//!   strip units are the tab's own logical pixels: the 24-unit bead housing is
//!   scaled into the 30 px art box at the leading 6 px inset, the title column
//!   begins at the Atlas x = 46 and is capped at 119 units, and the 7-unit Atlas
//!   right margin is reserved past it.
//! - **Plate outline and shadow.** The Atlas's `.retro.t39` carries
//!   `box-shadow: 0 6px 12px #12162844`; like Float's and WindowShade's notes,
//!   that drop shadow is not painted, and the plate's outer 1 px outline is the
//!   shared `Reading::edge` (VS-05 second ink) through `badge.border_1()`.
//! - **Plate corners.** `.badge.retro` sets `border-radius: 0` and `.retro.t39`
//!   overrides it with `10px 10px 6px 6px`, which the shared `Metrics` corners
//!   carry in both densities.
//! - **The pole's rounded clip.** The Atlas clips the bars and the gloss with
//!   `g.roundRect(87, 81, 264, 13, 7)`; the painter draws them in a child layer
//!   clipped to that rounded box, so no bar spills onto the housing's edge.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the sheet, its title bar, the lamps, the beads, the pole
/// and the strip — lives beside this file in `paint.rs`, the branch's inks in
/// `inks.rs` and its geometry in `shapes.rs`, so the model here holds no GPUI
/// type.
mod inks;
mod paint;

pub(crate) use inks::*;
pub(crate) use paint::body;

mod shapes;
pub(crate) use shapes::*;

/// The treatment ID Pinstripe draws (PRD §65).
pub(crate) const TREATMENT: u8 = 40;

/// The size the body line is shaped at, against the Atlas's own sizes: the
/// Atlas draws the project at 15 px, the host at 27 px and `'Tab ' + n` at
/// 14 px (`ctr(project, W / 2, 20, 15, …)`, `txt(host, 86, 64, 27, …)` and
/// `ctr('Tab ' + n, 316, 59, 14, …)`), so the body is the 14 px line.
pub(crate) const PROJECT_SIZE: f32 = 15.;
pub(crate) const LINE_SIZE: f32 = 14.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 27 px against the 14 px ordinal line, [`HOST_SCALE`] times
/// the body (`txt(host, 86, 64, 27, 'UI', 700, 170)`).
pub(crate) const HOST_SIZE: f32 = 27.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The Atlas host's leading x and the ordinal's centred column: the host starts
/// at x = 86 (`txt(host, 86, 64, …)`) and the ordinal is centred at x = 316
/// (`ctr('Tab ' + n, 316, 59, 14, K)`).
pub(crate) const HOST_LEAD: f32 = 86.;
pub(crate) const ORDINAL_CENTRE: f32 = 316.;
pub(crate) const ORDINAL_WIDTH: f32 = 75.;
pub(crate) const ORDINAL_LEAD: f32 = ORDINAL_CENTRE - ORDINAL_WIDTH / 2.;

/// The glass capsule behind the ordinal: `round(279, 40, 75, 27, 14,
/// grad(0, 40, 0, 67, #3392e7, #cdf5ff, #65b9ff, #b4edff), #3f74ab)` — the 75 ×
/// 27 blue glass pill the Atlas sets the ordinal on.
pub(crate) const CAPSULE_LEAD: f32 = 279.;
pub(crate) const CAPSULE_TOP: f32 = 40.;
pub(crate) const CAPSULE_WIDTH: f32 = 75.;
pub(crate) const CAPSULE_HEIGHT: f32 = 27.;
pub(crate) const CAPSULE_RADIUS: f32 = 14.;

/// The Atlas host's 170 px maximum (`txt(host, …, 170)`) and the room the
/// measure step fits the oversized host to.
pub(crate) const HOST_MAX_WIDTH: f32 = 170.;

/// The centred project column: the Atlas text maximum 186 in
/// `ctr(project, W / 2, 20, 15, 'UI', 186)`, centred on the plate.
pub(crate) const PROJECT_MAX_WIDTH: f32 = 186.;
pub(crate) const TEXT_CENTRE_X: f32 = PLATE_WIDTH / 2.;
pub(crate) const TEXT_LEAD: f32 = TEXT_CENTRE_X - PROJECT_MAX_WIDTH / 2.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_CENTRE_X - PROJECT_MAX_WIDTH / 2.;

/// The title bar `rect(0, 0, W, 27, …)`, the 3-unit pad above and below the
/// project line inside it, and the 26-unit rule span `hatch(0, 0, W, 26, …)`.
pub(crate) const TITLE_BAR: f32 = 27.;
pub(crate) const TITLE_TOP: f32 = 3.;
pub(crate) const TITLE_PAD: f32 = 3.;
pub(crate) const TITLE_RULE_SPAN: f32 = 1.;
pub(crate) const SHEET_RULE_PITCH: f32 = 3.;

/// The three conventional controls: `jelly(15 + 20j, 14, …, 7)` for `j = 0..3`.
pub(crate) const CONTROL_LEAD: f32 = 15.;
pub(crate) const CONTROL_PITCH: f32 = 20.;
pub(crate) const CONTROL_COUNT: usize = 3;
pub(crate) const CONTROL_Y: f32 = 14.;
pub(crate) const CONTROL_RADIUS: f32 = 7.;

/// The glass tab button `round(W − 37, 8, 25, 11, 6, …)`.
pub(crate) const GLASS_TRAIL: f32 = 37.;
pub(crate) const GLASS_TOP: f32 = 8.;
pub(crate) const GLASS_WIDTH: f32 = 25.;
pub(crate) const GLASS_HEIGHT: f32 = 11.;
pub(crate) const GLASS_RADIUS: f32 = 6.;

/// The separator `rect(0, 26, W, 1, #a1a1a1)` under the title bar.
pub(crate) const SEPARATOR_Y: f32 = 26.;
pub(crate) const SEPARATOR_HEIGHT: f32 = 1.;

/// The session beads `beads(45, 65, 2.9)`: the centre and the bead unit.
pub(crate) const BEAD_CENTRE: (f32, f32) = (45., 65.);
pub(crate) const BEAD_UNIT: f32 = 2.9;

/// The bean housing's radius in bead units: `disk(x, y, 11 * u, K)` and the
/// double outline's `12 * u`, so a 24-unit square holds the largest housing.
pub(crate) const HOUSING_RADIUS: f32 = 11.;
pub(crate) const HOUSING_RING: f32 = 12.;
pub(crate) const HOUSING_INNER: f32 = 9.;
pub(crate) const HOUSING_RING_WIDTH: f32 = 1.3;
pub(crate) const HOUSING_TILE_RADIUS: f32 = 4.;

/// The barber pole: the housing `round(86, 80, 266, 15, 8, #226db5, #416f91)`,
/// its inner rounded clip `g.roundRect(87, 81, 264, 13, 7)`, the gloss
/// `rect(86, 81, 266, 13, …)` and the bars' pitch, skew and scrolling rate.
pub(crate) const POLE_LEAD: f32 = 86.;
pub(crate) const POLE_WIDTH: f32 = 266.;
pub(crate) const POLE_GAP: f32 = 10.;
pub(crate) const POLE_HEIGHT: f32 = 15.;
pub(crate) const POLE_RADIUS: f32 = 8.;
pub(crate) const POLE_INNER_INSET: f32 = 1.;
pub(crate) const POLE_INNER_WIDTH: f32 = 264.;
pub(crate) const POLE_INNER_HEIGHT: f32 = 13.;
pub(crate) const POLE_INNER_RADIUS: f32 = 7.;
pub(crate) const POLE_FOOT: f32 = 18.;
/// The bars start at `x = 62 + (t · 19 mod 19)` and step by 19; each bar is a
/// parallelogram `[[x, 94], [x + 8, 81], [x + 17, 81], [x + 9, 94]]` — 17 units
/// across at the foot, 9 across at the head, the pole's full inner height.
pub(crate) const POLE_BAR_START: f32 = 62.;
pub(crate) const POLE_BAR_PITCH: f32 = 19.;
pub(crate) const POLE_BAR_RATE: f64 = 19.;
pub(crate) const POLE_BAR_SKEW: f32 = 8.;
pub(crate) const POLE_BAR_WIDTH: f32 = 17.;

/// The host column's pad below the title bar (`64 − 0.78 · 27 − 27`) and the
/// ordinal's drop below the host's top: the Atlas's two baselines, 64 and 59,
/// carry the 27 px host above the 14 px ordinal, so the ordinal sits 5 units
/// under the host's top.
pub(crate) const HOST_PAD: f32 = 16.;
pub(crate) const ORDINAL_OFFSET: f32 = 5.;

/// The gap between two parts of one line, in logical pixels: the app's own
/// body gap, since the Atlas sets the host and the ordinal in separate columns
/// rather than on one line.
pub(crate) const LINE_GAP: f32 = 4.;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The pad the plate keeps above its host column: the Atlas [`HOST_PAD`], which
/// the shared measure step reads as this style's `pad()`.
pub(crate) const V_PAD: f32 = HOST_PAD;

/// Pinstripe's expanded plate: 370 × 113 (`.retro.t39`'s
/// `border-radius: 10px 10px 6px 6px`), with the centred 186-unit project
/// column and no mark beside the text, because the sheet is the plate's own
/// canvas. The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 10.,
    corners_right: 10.,
    gap: LINE_GAP,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Pinstripe's folded tab: 32 px tall with `.retro.t39`'s 10/10/6 corners, the
/// 30 px bead housing at the leading 6 px inset, the Atlas x = 46 title lead
/// and its 119-unit cap.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 10.,
    corners_right: 10.,
    gap: 4.,
    height: 32.,
    inset: 6.,
    mark: 30.,
    mark_gap: 10.,
    narrowest: 112.,
    width: 148.,
    widest: 178.,
};

/// The plate the vintage art draws in: the canvas is the plate's own size
/// (`vintage[4]` has `[370, 113]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 370.;
pub(crate) const PLATE_HEIGHT: f32 = 113.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 172 × 32 mini strip and the 24-unit bead housing the mini
/// `beads(20, 16, 1.24)` draws in.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
#[cfg(test)]
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
pub(crate) const MINI_HOUSING: f32 = 24.;

/// The folded tab's title column: the Atlas's 119-unit maximum
/// (`txt(key, 46, 21, 13, K, 'UI', 700, 119)`) and the 7-unit right margin past
/// it in the 172-unit strip (`46 + 119 = 165`, leaving `7`).
pub(crate) const TAB_TITLE_MAX: f32 = 119.;
pub(crate) const TAB_TRAIL: f32 = 7.;

/// The Atlas `vintageArt` fixed inks for `i = 4`, before the branch's `enamel`
/// or mode mapping, each as the `rrggbbaa` value GPUI paints: `K` and `Z`, `L`,
/// `V`, the sheet's `#e7eef5` mid stop and its `#acbec637` rules, the title
/// ramp `#eeeeee → #fdfdfd → #cecece` with its `#ffffff79` rules, the glass
/// button's `#6d7279` outline, the separator `#a1a1a1`, the three conventional
/// lamps, the beads' own glint `#ffffffbb` and their `K`-mixed rims, and the
/// pole's fill, outline, bars and four-stop gloss.
pub(crate) const INK: u32 = 0x1010_10FF;
pub(crate) const BLACK: u32 = 0x0000_00FF;
pub(crate) const WHITE: u32 = 0xFFFF_FFFF;
pub(crate) const GREY: u32 = 0x8080_80FF;
/// The Atlas `V` ink as the double outline's inner ring stroke
/// (`disk(x, y, 9 * u, L, V)`): the same grey, marked as an outline so the
/// graphic floor holds it.
pub(crate) const RING: u32 = 0x8080_80FF;
pub(crate) const FIELD_MID: u32 = 0xE7EE_F5FF;
pub(crate) const FIELD_RULE: u32 = 0xACBE_C637;
pub(crate) const RAMP_TOP: u32 = 0xEEEE_EEFF;
pub(crate) const RAMP_MID: u32 = 0xFDFD_FDFF;
pub(crate) const RAMP_LOW: u32 = 0xCECE_CEFF;
pub(crate) const TITLE_RULE: u32 = 0xFFFF_FF79;
pub(crate) const GLASS_STROKE: u32 = 0x6D72_79FF;
pub(crate) const SEPARATOR: u32 = 0xA1A1_A1FF;
pub(crate) const LAMP_RED: u32 = 0xFF37_2BFF;
pub(crate) const LAMP_AMBER: u32 = 0xFFBA_05FF;
pub(crate) const LAMP_GREEN: u32 = 0x5BC4_2BFF;
pub(crate) const BEAD_GLINT: u32 = 0xFFFF_FFBB;
/// The capsule's four-stop blue glass `#3392e7 → #cdf5ff → #65b9ff → #b4edff`
/// and its `#3f74ab` outline, top to bottom.
pub(crate) const CAPSULE_GLASS: [u32; 4] = [0x3392_E7FF, 0xCDF5_FFFF, 0x65B9_FFFF, 0xB4ED_FFFF];
pub(crate) const CAPSULE_STROKE: u32 = 0x3F74_ABFF;
pub(crate) const POLE_FILL: u32 = 0x226D_B5FF;
pub(crate) const POLE_STROKE: u32 = 0x416F_91FF;
pub(crate) const POLE_BAR: u32 = 0x60C9_FFFF;
pub(crate) const POLE_GLOSS_TOP: u32 = 0xFFFF_FFC9;
pub(crate) const POLE_GLOSS_HIGH: u32 = 0xFFFF_FF12;
pub(crate) const POLE_GLOSS_SHADE: u32 = 0x0729_7B46;
pub(crate) const POLE_GLOSS_LOW: u32 = 0x8FE0_FFA8;

/// The five bead colours the Atlas `layouts` table dyes each arrangement:
/// `['#367edf', '#a461d8', '#d5498b', '#1baebf', '#ef742b'][F]`.
pub(crate) const BEAD_INKS: [u32; 5] = [
    0x367E_DFFF,
    0xA461_D8FF,
    0xD549_8BFF,
    0x1BAE_BFFF,
    0xEF74_2BFF,
];

/// How much the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 4` is
/// below the `i >= 20` `.56` branch).
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_STRENGTH: u32 = 38;

/// How much the Atlas `jelly` mixes into a bead's own colour for its shadow and
/// highlight: the body `mix(col, K, .33)`, the rim `mix(col, K, .38)` and the
/// lit face `mix(col, L, .6)`.
pub(crate) const BEAD_SHADOW_SHARE: f32 = 0.33;
pub(crate) const BEAD_RIM_SHARE: f32 = 0.38;
pub(crate) const BEAD_LIGHT_SHARE: f32 = 0.6;
/// The rim's stroke width (`jelly`'s `0.8`) and the glint's radius share and
/// drop (`r · .69`, `r · .35`, `r · .45`).
pub(crate) const BEAD_RIM_WIDTH: f32 = 0.8;
pub(crate) const GLINT_WIDTH_SHARE: f32 = 0.69;
pub(crate) const GLINT_HEIGHT_SHARE: f32 = 0.35;
pub(crate) const GLINT_DROP_SHARE: f32 = 0.45;

/// The share Mono and Tinted mix the mapped dye toward white for the pale
/// stock, as Float, Primary and WindowShade map their pale stock (VS-06).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// The bead arrangements the Atlas `layouts` table publishes for **F**: one
/// bead, a diagonal pair, a triangle, a horizontal triple and a square of four,
/// each entry an `(x, y, radius)` in bead units.
pub(crate) const BEAD_LAYOUTS: [&[(f32, f32, f32)]; 5] = [
    &[(0., 0., 9.)],
    &[(-5., -4., 5.), (5., 4., 5.)],
    &[(-6., 5., 4.5), (6., 5., 4.5), (0., -5., 4.5)],
    &[(-6., 0., 3.), (0., 0., 3.), (6., 0., 3.)],
    &[(-5., -5., 4.), (5., 5., 4.), (-5., 5., 4.), (5., -5., 4.)],
];

/// The three conventional lamps in the Atlas's order: red, amber, green.
pub(crate) const LAMPS: [u32; CONTROL_COUNT] = [LAMP_RED, LAMP_AMBER, LAMP_GREEN];

/// When this process first drew a Pinstripe plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The barber pole's clock in seconds: zero where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which draws no pole, and the elapsed
/// seconds otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// The bar pattern's phase at `elapsed` seconds: `t · 19 mod 19`, the Atlas's
/// own offset into one pitch. The rest frame `t = 0` is phase zero, so a plate
/// that may not animate still draws a full pole.
pub(crate) fn pole_phase(elapsed: f64) -> f32 {
    let pitch = f64::from(POLE_BAR_PITCH);
    ((elapsed * POLE_BAR_RATE) % pitch) as f32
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
    /// The expanded plate's frame: the plate's own 370 × 113 sheet at one unit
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

    /// The folded tab's frame: the Atlas's 24-unit bead housing drawn into the
    /// `mark`-wide art box at one scale, the housing centred on the frame's
    /// origin.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / MINI_HOUSING;
        Self {
            x: 0.,
            y: 0.,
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
/// border (D3.40).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 30 px bead housing at the tab's leading
/// inset, on the physical left in every locale (D3.40).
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
