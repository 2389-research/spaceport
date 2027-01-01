// ABOUTME: Professional's art (Atlas vintageArt i = 5, treatment 41): the 373 × 111 Windows 2000 plate, its graduated title, three-part status rail and signal bars.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the tinted gradient, the icon families, the status rail and the signal clock.

//! Treatment 41, Professional (PRD §66): a 373 × 111 px plate with square
//! corners (Atlas `.badge.retro { border-radius: 0 }`; the page carries no
//! `.retro.t40` rule) drawn in the Atlas's own canvas at the plate's own size
//! (`vintageArt`, `vintage[5] = ['Professional', 'Windows 2000', …, 373, 111]`,
//! `k = treatment − 1 = 40`, so `i = k − 35 = 5`). One Atlas unit is one logical
//! pixel.
//!
//! The expanded plate follows the Atlas `if (i === 1 || i === 5)` branch's
//! `i === 5` path in its painting order (the `i === 1` path is Network
//! Neighbor's and is not drawn here):
//!
//! - the **warm gray chassis** `bevel(0, 0, W, H, '#d4d0c8')`: the dyed field,
//!   a white/black outer rail and the `#dfdfdf`/`V` inner rail;
//! - the **graduated title** `rect(3, 3, W − 6, 22, grad(3, 0, W − 3, 0,
//!   '#0a246a', '#a6caf0'))`: a dark-to-light horizontal gradient inside the
//!   3-unit frame;
//! - the **icon well** `rect(5, 4, 23, 20, '#eeeef2')` holding the primary
//!   machine `computer(6, 4, .86)`, the title line `txt(project + '  –  ' +
//!   tag, 31, 20, 15, L, 'UI', 700, W − 100)` in white, and the three window
//!   controls `winControls(W − 63, 5)`;
//! - the **white document** `rect(4, 27, W − 8, 55, L)` with the `#264a86` nav
//!   strip `rect(4, 27, 7, 55)` down its left edge, the oversized host
//!   `txt(host, 23, 62, 30, K, 'UI', 700, 172)`, the three separator rules
//!   `rect(15, 69 + 3j, 150 + 41j, 1, ['#fdb51c', '#4b86df', '#87bded'][j])`,
//!   the eight signal bars `rect(216 + 10j, 61 − 3j, 7, 5 + 3j, …)` and the
//!   right-hand icon cluster: the primary machine `computer(W − 69, 32, 1.88,
//!   false, F)` and the secondary `computer(W − 34, 51, .92, false,
//!   (F + 1) mod 5)`;
//! - the **three-part status rail** `bevel(x, 85, w, 22, '#d4d0c8', true)` at
//!   `[[4, 108], [113, 166], [280, 89]]` under the document, carrying the
//!   project and the ordinal (`'Tab ' + n` in the Atlas);
//! - the **grip** `rule(W − 6 − 4j, H − 5, W − 6, H − 5 − 4j, V)` for `j = 0..4`
//!   in the plate's lower right corner.
//!
//! **F** (`styleOf`) selects the primary machine or object and **C**
//! (`cutOf`) the icon class, as in the Atlas `desktopIcon` bank `B = 0`
//! (`kind = C % 4`: computer, diskette, program, palm). The secondary machine
//! takes `(F + 1) mod 5` as its `who` and never replaces the primary on
//! collapse: the folded tab draws the primary alone. The Atlas forwards `who`
//! to `rawcomputer` only — `rawdiskette`, `rawprogram` and `rawpalm` branch on
//! the session's own `id` (= `F`) — so on a non-computer class the secondary
//! machine draws the primary's object. The detail seed **D** places nothing in
//! this branch. The Atlas calls `computer` without its `mono` flag in every
//! call this branch makes, so the icon families always draw their colour
//! bodies, and the mode ramps below are what neutralise them.
//!
//! Motion: only the eight signal bars on the white document vary, bar `j` lit
//! `#1673d7` when `j <= 3 + 3·sin(2t)` and `#c3d7f5` otherwise, at two radians
//! a second. The rest frame `t = 0` lights bars 0 through 3, so a plate that
//! may not animate (ID-05, MT-02) still shows a reading meter, and the folded
//! tab draws no bars and never reads a clock.
//!
//! The folded tab is the Atlas's 172 × 32 mini strip: chassis bevel
//! `bevel(0, 0, W, H, '#d4d0c8')`, the graduated title `rect(3, 3, W − 6, 26)`,
//! the light icon well `rect(4, 5, 22, 22, '#eeeef2')` under the 0.86× primary
//! `computer(4, 6, .86)`, the white line `txt(key, 28, 21, 13, L, 'UI', 700,
//! 111)` and one window control on the right `winControls(W − 24, 7, true)`.
//! The app's folded tab is the shared 148 × 32 geometry (112..240 wide), so the
//! strip's units are scaled into it the way WindowShade documents for its own
//! rolled-up strip: the 22-unit icon well becomes the 26 px art box at the tab's
//! 8 px inset, the 18 × 17 control bevel is reserved on the trailing side with
//! a 5 px gap before the title column, the title column is the room between
//! the two controls capped at the Atlas 111 units, and the shared line
//! (initials, host, ordinal and code) is painted there. The tab keeps square
//! corners (`.badge.retro`).
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 5`:
//!
//! - in **Full colour** every fixed colour is remapped by `enamel`: `#000080`
//!   (the Atlas `N`, the program class's ring and envelope) becomes the dyed
//!   dark `mix(dye, black, .52)`, and every other colour is mixed
//!   `strength > 38 ? .84 : .42` toward the tone body `v < .5 ? mix(black, dye,
//!   2v) : mix(dye, white, 2v − 1)` where `v = (.28R + .55G + .17B) / 255` and
//!   `strength = max − min`. The `#ffffff` dyed-white case is `i ∈ {0, 2, 12,
//!   14}` and does not reach 5, so the white document stays white. That is the
//!   "tint the header, separator and signal bars together" of PRD §66;
//! - in **Mono** and **Tinted** the Atlas maps each fixed colour's tonal value
//!   through its inline pivot-.48 `tab` ramp; this module uses the shared VS-06
//!   ramps ([`professional::inks::mode_stop`](inks::mode_stop)) for each fixed
//!   stop and the mapped dye mixed 86% toward white for the pale stock
//!   ([`MODE_STOCK_SHARE`]), as WindowShade, Float and Primary map their pale
//!   stock, so a monochrome plate carries no hue and a tinted one stays on its
//!   hue.
//!
//! The plate is a pale study in both themes (`Field::Pale`): the raw field is
//! the chassis `#d4d0c8` mapped through the branch, whose luminance stays above
//! 0.5 for all twenty dyes in every mode, and the shared [`Reading`] applies
//! AX-02's backdrop-first floors to it and to the words, edge, dye and contour.
//!
//! Recorded deviations from the Atlas canvas, all for review:
//!
//! - **Words on the gradient.** The Atlas sets the title line in white `L` over
//!   a gradient whose right end is `#a6caf0`; PRD §66 asks to "darken the part
//!   directly behind white text as needed". [`inks::title`] keeps the white
//!   (`#ffffff` maps to white in every mode for `i = 5`) and holds the light
//!   gradient stop to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) toward black
//!   with the shared AX-02 backing pass, so the graduated rail stays a
//!   graduation and white reads on all of it. The dark stop already clears the
//!   floor and is left as the branch maps it.
//! - **AX-02 contrast floors.** The Atlas's dark outlines can fall below the
//!   shared 3:1 graphic floor under a dark tint or mono ramp, so
//!   [`inks::outline_ink`] and [`inks::shadow_ink`] hold the Atlas `K` and `Z`
//!   inks to [`GRAPHIC_CONTRAST`](super::palette::GRAPHIC_CONTRAST) over the
//!   reading's ground before painting. Those are the bevel rails, the window
//!   control bevels and the icon-family outlines; the chassis rails, the nav
//!   strip, the icon well, the separator rules, the signal bars, the grip and
//!   the icon interiors are the branch's own mapped stops. Text, muted, edge and
//!   dye floors come from the shared [`Reading`], and the painted field is the
//!   reading's ground after its backdrop-first pass rather than the raw
//!   chassis enamel.
//! - **The `Connected` chip.** The Atlas prints the static word `Connected` in
//!   the first status box. No identity module owns a word — the app localizes
//!   its own labels — and the model carries no connection state here, so the
//!   first box is painted as the rail's own sunken bevel with no word in it.
//!   The other two boxes print the model's facts: the fitted project in the
//!   second and the model's `#n` ordinal in place of `'Tab ' + n` in the third.
//! - **Text path.** The Atlas sets the title line in bold `'UI'`, the host in
//!   bold `'UI'` and the status line in regular `'UI'`, all in `K` except the
//!   white title. The app draws the title line's project in the configured
//!   project face at [`PROJECT_SCALE`] (`15 / 12` times the body, semibold),
//!   its separator and ordinal in the configured mono face at the same size, the
//!   oversized host in the mono face at [`HOST_SCALE`] (`30 / 12` times the
//!   body) and the status line's project in the project face and its ordinal in
//!   the mono face, both at the body size and in the shared role inks over the
//!   chassis ground — the shared role map rather than the Atlas `K` and its 400
//!   weight. The expanded plate prints no `Role::Code` (as WindowShade,
//!   Afterimage and Palace do), and the folded tab prints the whole shared line
//!   including the code, in the title rail's white because it stands on the
//!   graduated rail.
//! - **Separator and elision.** The Atlas prints `project + '  –  ' + tag` in
//!   one run; the app prints the display's project, the two-space en dash
//!   [`SEPARATOR`] and the display's `#n` ordinal as three parts with no
//!   extra gap, and the measure step reserves the separator's and the ordinal's
//!   measured widths at the title size rather than the body size, so the fitted
//!   project and the painted title line agree (AX-02). The fitted project is
//!   also capped at the status rail's middle box
//!   ([`STATUS_ROOM`]) so the one fitted string reads in both places without
//!   spilling out of either.
//! - **Vertical text and growth.** At 200% text the title bar grows to hold the
//!   title line ([`title_height`]), the white document grows to hold the
//!   oversized host, its gap and the separator rules ([`document_height`]), and
//!   the status rail grows to hold the body line ([`rail_height`]), with the
//!   plate growing through [`plate_height`]. The icon well, the window controls
//!   and the title words follow the grown title bar; the host, the rules, the
//!   bars, the machines and the status boxes follow their own band.
//! - **Tab mini-canvas units.** The Atlas mini strip is 172 × 32; the app's
//!   folded tab is the shared 148 × 32 geometry (112..240 wide), so the
//!   branch's 22-unit icon well is scaled into the 26 px art box at the leading
//!   inset (the icon's origin is rebased from the well's corner to the box's),
//!   the 18-unit control bevel is reserved with a 5 px gap, and the title
//!   column is the available width capped at 111 units. The Atlas draws the
//!   mini icon over the well rather than inside it and the program class's
//!   magnifier handle reaches 22.36 units, so the art box clips under half a
//!   pixel of that one stroke.
//! - **Alpha and gradients.** The branch's one gradient is the title rail's
//!   `#0a246a → #a6caf0`; GPUI 0.3 paints it as a 90° two-stop linear gradient
//!   on the rail's own bounds, which are the Atlas gradient's `x = 3` to
//!   `x = W − 3` span. The branch uses no alpha suffixes.
//! - **Plate outline and shadow.** The Atlas's `.badge.retro` carries
//!   `box-shadow: 0 4px 10px #12131d33`; as with Float's and WindowShade's
//!   retro shadows that drop shadow is not painted, and the plate's outer 1 px
//!   outline is the shared `Reading::edge` (VS-05 second ink) through
//!   `badge.border_1()` rather than the Atlas `bevel`'s own `L`/`Z` rail.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the chassis, the graduated title, the document, the
/// status rail and the signal bars — lives beside this file in `paint.rs`, and
/// the branch's inks in `inks.rs`, so the model here holds no GPUI type.
mod inks;
mod paint;

pub(crate) use inks::*;
pub(crate) use paint::body;

mod shapes;
pub(crate) use shapes::*;

/// The treatment ID Professional draws (PRD §66).
pub(crate) const TREATMENT: u8 = 41;

/// The size the title line is shaped at, against the body's `text_size`: the
/// Atlas draws the title at 15 px and the status line at 12 px
/// (`txt(project + '  –  ' + tag, 31, 20, 15, …)` and `txt(project, 122, 101,
/// 12, …)`), so the body is the 12 px status line.
pub(crate) const PROJECT_SIZE: f32 = 15.;
pub(crate) const LINE_SIZE: f32 = 12.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 30 px against the 12 px status line, [`HOST_SCALE`] times
/// the body (`txt(host, 23, 62, 30, 'UI', 700, 172)`).
pub(crate) const HOST_SIZE: f32 = 30.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The title rail's frame: `rect(3, 3, W − 6, 22, title)` inside the plate's
/// bevel, the 3-unit text pad that puts the Atlas text top at y = 5, and the
/// 15 px line's height when larger text grows the rail (AX-02).
pub(crate) const TITLE_LEFT: f32 = 3.;
pub(crate) const TITLE_TOP: f32 = 3.;
pub(crate) const TITLE_SIDE: f32 = 6.;
pub(crate) const TITLE_BAR: f32 = 22.;
pub(crate) const TITLE_PAD: f32 = 2.;

/// The title line's column: the Atlas text lead x = 31 and its `W − 100`
/// maximum, which leaves 273 units from x = 31 to x = 304 and 69 units of
/// trailing margin beside the window controls.
pub(crate) const TITLE_LEAD: f32 = 31.;
pub(crate) const TITLE_MARGIN: f32 = 100.;
pub(crate) const TITLE_MAX_WIDTH: f32 = PLATE_WIDTH - TITLE_MARGIN;
pub(crate) const TEXT_LEAD: f32 = TITLE_LEAD;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TITLE_LEAD - TITLE_MAX_WIDTH;

/// The separator between the project and the ordinal on the title rail
/// (`project + '  –  ' + tag`, U+2013 EN DASH).
pub(crate) const SEPARATOR: &str = "  \u{2013}  ";

/// The light icon well `rect(5, 4, 23, 20, '#eeeef2')` and the 0.86× primary
/// machine `computer(6, 4, .86)` it holds.
pub(crate) const WELL_LEFT: f32 = 5.;
pub(crate) const WELL_TOP: f32 = 4.;
pub(crate) const WELL_WIDTH: f32 = 23.;
pub(crate) const WELL_HEIGHT: f32 = 20.;
pub(crate) const ICON_LEFT: f32 = 6.;
pub(crate) const ICON_TOP: f32 = 4.;
pub(crate) const ICON_SCALE: f32 = 0.86;

/// The three window controls `winControls(W − 63, 5)`: three 18 × 17 bevels
/// 18 units apart in the Atlas `bevel` default fill `G` ([`SILVER`]), the
/// minimize bar `rect(x + 4, y + 12, 8, 2)`, the maximize square
/// `edge(x + 22, y + 4, 10, 9)` over `rect(x + 22, y + 5, 10, 1)` and the
/// close cross `xmark(x + 43, y + 4)`.
pub(crate) const CONTROLS_RIGHT: f32 = 63.;
pub(crate) const CONTROLS_TOP: f32 = 5.;
pub(crate) const CONTROL_BOX: f32 = 18.;
pub(crate) const CONTROL_HEIGHT: f32 = 17.;
pub(crate) const CONTROL_STEP: f32 = 18.;
pub(crate) const CONTROL_BAR_LEFT: f32 = 4.;
pub(crate) const CONTROL_BAR_TOP: f32 = 12.;
pub(crate) const CONTROL_BAR_WIDTH: f32 = 8.;
pub(crate) const CONTROL_BAR_HEIGHT: f32 = 2.;
pub(crate) const MAXIMIZE_LEFT: f32 = 22.;
pub(crate) const MAXIMIZE_TOP: f32 = 4.;
pub(crate) const MAXIMIZE_WIDTH: f32 = 10.;
pub(crate) const MAXIMIZE_HEIGHT: f32 = 9.;
pub(crate) const CLOSE_LEFT: f32 = 39.;
pub(crate) const CLOSE_BOX: f32 = 18.;
pub(crate) const XMARK_LEFT: f32 = 43.;
pub(crate) const XMARK_TOP: f32 = 4.;
pub(crate) const XMARK_ARMS: usize = 8;

/// The white document `rect(4, 27, W − 8, 55, L)`, its `#264a86` nav strip
/// `rect(4, 27, 7, 55)` and the 2-unit gap under the title rail.
pub(crate) const DOCUMENT_LEFT: f32 = 4.;
pub(crate) const DOCUMENT_SIDE: f32 = 8.;
pub(crate) const DOCUMENT_TOP: f32 = 27.;
pub(crate) const DOCUMENT_HEIGHT: f32 = 55.;
pub(crate) const DOCUMENT_GAP: f32 = 2.;
pub(crate) const NAV_WIDTH: f32 = 7.;

/// The padding the document keeps above the oversized host, the 7-unit gap
/// under it and the 6-unit pad under the separator rules: `5 + 30 + 7 + 7 + 6`
/// is the Atlas document's own 55 units at the body.
pub(crate) const V_PAD: f32 = 5.;
pub(crate) const LINE_GAP: f32 = 7.;

/// The Atlas host's lead x = 23 and its 172 px maximum
/// (`txt(host, 23, 62, 30, 'UI', 700, 172)`), which the measure step fits the
/// oversized host to.
pub(crate) const HOST_LEAD: f32 = 23.;
pub(crate) const HOST_MAX_WIDTH: f32 = 172.;

/// The three separator rules `rect(15, 69 + 3j, 150 + 41j, 1, colour)`: their
/// lead, pitch, starting width and 41-unit stretch.
pub(crate) const RULE_LEFT: f32 = 15.;
pub(crate) const RULE_COUNT: usize = 3;
pub(crate) const RULE_PITCH: f32 = 3.;
pub(crate) const RULE_WIDTH: f32 = 150.;
pub(crate) const RULE_STRETCH: f32 = 41.;
pub(crate) const RULE_BOTTOM_PAD: f32 = 6.;

/// The right-hand icon cluster inside the document: the primary machine
/// `computer(W − 69, 32, 1.88, false, F)` and the secondary `computer(W − 34,
/// 51, .92, false, (F + 1) mod 5)`, both placed from the document's top.
pub(crate) const PRIMARY_RIGHT: f32 = 69.;
pub(crate) const PRIMARY_TOP: f32 = 5.;
pub(crate) const PRIMARY_SCALE: f32 = 1.88;
pub(crate) const SECONDARY_RIGHT: f32 = 34.;
pub(crate) const SECONDARY_TOP: f32 = 24.;
pub(crate) const SECONDARY_SCALE: f32 = 0.92;
pub(crate) const SECONDARY_AHEAD: u8 = 1;

/// The eight signal bars `rect(216 + 10j, 61 − 3j, 7, 5 + 3j, …)`: their lead,
/// pitch, top, rise, width, floor, growth and the 2 rad/s clock that lights bar
/// `j` while `j <= 3 + 3·sin(2t)`. The rest frame `t = 0` lights bars 0–3.
pub(crate) const BAR_COUNT: usize = 8;
pub(crate) const BAR_LEFT: f32 = 216.;
pub(crate) const BAR_PITCH: f32 = 10.;
pub(crate) const BAR_TOP: f32 = 34.;
pub(crate) const BAR_RISE: f32 = 3.;
pub(crate) const BAR_WIDTH: f32 = 7.;
pub(crate) const BAR_FLOOR: f32 = 5.;
pub(crate) const BAR_GROWTH: f32 = 3.;
pub(crate) const BAR_RATE: f64 = 2.;
pub(crate) const BAR_BASE: f64 = 3.;
pub(crate) const BAR_SPAN: f64 = 3.;

/// The three-part status rail `bevel(x, 85, w, 22, v, true)` at
/// `[[4, 108], [113, 166], [280, 89]]`, the words at x = 11, 122 and 289, the
/// 3-unit gap under the document and the 4-unit pad that puts the body line at
/// the Atlas text top y = 89.
pub(crate) const STATUS_BOXES: [(f32, f32); 3] = [(4., 108.), (113., 166.), (280., 89.)];
pub(crate) const STATUS_LEADS: [f32; 3] = [11., 122., 289.];
/// The middle status box's word room: its right edge less the Atlas text lead
/// there (`280 − 1` and `122`), which caps the fitted project so the one
/// string reads in the title rail and in the rail alike.
pub(crate) const STATUS_ROOM: f32 = STATUS_BOXES[1].0 + STATUS_BOXES[1].1 - STATUS_LEADS[1];
pub(crate) const RAIL_GAP: f32 = 3.;
pub(crate) const RAIL_HEIGHT: f32 = 22.;
pub(crate) const RAIL_PAD: f32 = 4.;
pub(crate) const BOTTOM_MARGIN: f32 = 4.;

/// The grip `rule(W − 6 − 4j, H − 5, W − 6, H − 5 − 4j, V)` for `j = 0..4` in
/// the plate's lower right corner.
pub(crate) const GRIP_COUNT: usize = 4;
pub(crate) const GRIP_SIDE: f32 = 6.;
pub(crate) const GRIP_BOTTOM: f32 = 5.;
pub(crate) const GRIP_PITCH: f32 = 4.;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Professional's expanded plate: 373 × 111, square corners
/// (`.badge.retro { border-radius: 0 }`), with the 273-unit title column and no
/// mark beside the text, because the window is the plate's own canvas. The
/// width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: LINE_GAP,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Professional's folded tab: 32 px tall, square corners (`.badge.retro`),
/// with the 26 px icon box at the leading inset, the trailing control bevel
/// reserved and the centred title capped at 111 units between them.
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

/// The plate the vintage art draws in: the canvas is the plate's own size
/// (`vintage[5]` has `[373, 111]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 373.;
pub(crate) const PLATE_HEIGHT: f32 = 111.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 172 × 32 rolled-up mini strip and the 22-unit icon well its
/// `rect(4, 5, 22, 22, '#eeeef2')` draws.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
pub(crate) const MINI_WELL: f32 = 22.;

/// The mini's icon well corner `(4, 5)` and the 0.86× primary machine
/// `computer(4, 6, .86)` it holds: the icon's origin is one unit below the
/// well's, which is what the art box's rebased frame draws.
pub(crate) const MINI_WELL_ORIGIN: (f32, f32) = (4., 5.);
pub(crate) const MINI_ICON: (f32, f32) = (4., 6.);
pub(crate) const MINI_ICON_SCALE: f32 = 0.86;

/// The folded tab's centred title: its 111-unit Atlas maximum (`tw = 111` for
/// the mini strip), the 18-unit control bevel reserved on the trailing side
/// and the 5-unit gap between the title column and that control.
pub(crate) const TAB_TITLE_MAX: f32 = 111.;
pub(crate) const TAB_CONTROL_OUTER: f32 = 18.;
pub(crate) const TAB_CONTROL_TOP: f32 = 7.;
pub(crate) const TAB_CONTROL_GAP: f32 = 5.;

/// The trailing room the folded tab keeps past `2 · inset + mark + mark_gap`
/// for its control bevel and gap: `18 + 5 = 23`.
pub(crate) const TAB_TRAIL: f32 = TAB_CONTROL_OUTER + TAB_CONTROL_GAP;

/// The Atlas `vintageArt` fixed inks for `i = 5`, before the branch's `enamel`
/// or mode mapping: the warm gray chassis `#d4d0c8`, the light icon well
/// `#eeeef2`, the graduated title's two stops, `K`, `Z`, `L`, `G`, `V`, the
/// bevel's `#dfdfdf`/`#e3e3e3`, the nav strip's `#264a86`, the three separator
/// rules, the two signal-bar inks, the grip's `V`, the program family's
/// `#000080`, yellow, ice and green and the computer family's body, screen and
/// LED stops.
pub(crate) const CHASSIS: u32 = 0x00D4_D0C8;
pub(crate) const WELL: u32 = 0x00EE_EEF2;
pub(crate) const TITLE_DARK: u32 = 0x000A_246A;
pub(crate) const TITLE_LIGHT: u32 = 0x00A6_CAF0;
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;
pub(crate) const SILVER: u32 = 0x00C0_C0C0;
pub(crate) const GREY: u32 = 0x0080_8080;
pub(crate) const BEVEL_LIGHT: u32 = 0x00DF_DFDF;
pub(crate) const BEVEL_SHADE: u32 = 0x00E3_E3E3;
pub(crate) const NAV: u32 = 0x0026_4A86;
pub(crate) const RULES: [u32; 3] = [0x00FD_B51C, 0x004B_86DF, 0x0087_BDED];
pub(crate) const BAR_LIT: u32 = 0x0016_73D7;
pub(crate) const BAR_DARK: u32 = 0x00C3_D7F5;
pub(crate) const NAVY: u32 = 0x0000_0080;
pub(crate) const YELLOW: u32 = 0x00FF_CF26;
pub(crate) const ICE: u32 = 0x006C_CAFE;
pub(crate) const PROGRAM_GREEN: u32 = 0x0034_6746;
pub(crate) const PROGRAM_NAV: u32 = 0x0026_4A86;
pub(crate) const PALM_GREEN: u32 = 0x0095_AE73;
pub(crate) const COMPUTER_LED: u32 = 0x0065_A247;
pub(crate) const LEAF: u32 = 0x0054_EE84;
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

/// The share Mono and Tinted mix the mapped dye toward white for the pale
/// stock, as Float, Primary and WindowShade map their pale stock (VS-06).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// How much the Atlas `enamel` mixes the raw `#000080` toward black
/// (`mix(dye, black, .52)` for `i` in `{1, 5, 15}`).
pub(crate) const NAVY_DYE_SHARE: f32 = 0.52;
/// How much the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 5` is
/// below the `i >= 20` `.56` branch).
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_STRENGTH: u32 = 38;
/// The share the Atlas `rawcomputer` mixes into a body for its highlight and
/// shadow: `mix(a, L, .47)` and `mix(a, Z, .51)`.
pub(crate) const COMPUTER_HIGHLIGHT_SHARE: f32 = 0.47;
pub(crate) const COMPUTER_SHADOW_SHARE: f32 = 0.51;

/// When this process first drew a Professional plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The signal bars' clock in seconds: zero where the plate may not animate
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

/// Whether signal bar `index` is lit at `elapsed` seconds:
/// `j <= 3 + 3·sin(2t)`. The rest frame `t = 0` lights bars 0 through 3.
pub(crate) fn bar_lit(index: usize, elapsed: f64) -> bool {
    index as f64 <= BAR_BASE + BAR_SPAN * (elapsed * BAR_RATE).sin()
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
    /// The expanded plate's frame: the plate's own 373 × 111 sheet at one unit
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

    /// The folded tab's frame: the Atlas's 22-unit icon well drawn into the
    /// `mark`-wide art box at one scale.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / MINI_WELL;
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
/// border (D3.36).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px icon box at the tab's leading
/// inset, on the physical left in every locale (D3.36).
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
