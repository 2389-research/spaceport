// ABOUTME: Photon's art (Atlas vintageArt i = 7, treatment 43): the 374 × 106 QNX Neutrino console, its gradient header, recessed host field and nine-cell Workplace map.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the workspace wiring table, the controls, the bevels, the activity bars and the folded grid.

//! Treatment 43, Photon (PRD §68, issue #2026): a 374 × 106 px plate with
//! 5 px corners (Atlas `.retro.t42 { border-radius: 5px }`), drawn in the
//! Atlas's own canvas at the plate's own size (`vintageArt`, `vintage[7] =
//! ['Photon', 'QNX Neutrino', …, 374, 106]`, `k = 42`, so the canvas is
//! 374 × 106 with no stretch). The treatment's `k` is `treatment − 1 = 42` and
//! its CSS class is `t42`; the Atlas dispatches `k >= 35` to its vintage
//! studies, so treatment 43 is `vintage[7]` (`i = k − 35 = 7`) rather than a
//! `volumeArt` branch. The Atlas table and branch are the design's source of
//! truth and PRD §68 is an outline.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **gradient console plate**: `round(0, 0, W, H, 5, grad(0, 0, 0, 23,
//!   #c6e2fb, #6894b6, #376787), K)`, a vertical three-stop header gradient
//!   that clamps to `#376787` below y = 23, over a 5-unit rounded plate;
//! - the **field**: `rect(2, 23, W − 4, H − 25, #d6d8de)` with its
//!   `rail(2, 23, W − 4, H − 25, L, V)` inner highlight and shade;
//! - the **title**: `txt(project, 14, 17, 14, L, 'UI', 700, 260)` in the top
//!   band, and the three `round(W − 63 + 21i, 4, 16, 14, 4, grad(0, 5, 0, 18,
//!   L, #82aac9), #2a4055)` controls with the `rect(W − 18, 13, 8, 2, K)`
//!   shade bar at the right;
//! - the **recessed host field**: `bevel(8, 29, 261, 69, #ebf0f3, true)` with
//!   `txt(host, 20, 65, 27, #13344d)` and `txt('Console  ' + code, 21, 84,
//!   13, #296c98, 'Data', 400)`;
//! - the **Workplace map**: `bevel(276, 27, 92, 73, #d6d8de)` with its
//!   `rect(282, 33, 80, 14, #296c98)` World View header and centred 10 px
//!   `L` label, then nine `bevel(x, y, 26, 15, active ? #296c98 : #d6d8de,
//!   active)` cells at `x = 282 + 27·(j mod 3)`, `y = 50 + 15·floor(j / 3)`;
//!   every active cell also carries the `rect(x + 5, y + 4, 13, 6, L)` pale
//!   inset; and
//! - the **activity meter**: eight `rect(187 + 9j, 81, 6, −10 − 23·|sin(
//!   0.48j + F + 1.7t)|, j = F ? tagColor : #296c98)` bars whose small
//!   amplitudes vary independently, rising from the baseline y = 81.
//!
//! **E = F + 5C** indexes the twenty row-major workspace strings of the Atlas
//! `wiring` table (`"012"`, `"036"`, …, `"01478"`), so the nine-cell map is
//! independent of the activity meter and the `F`/`C` pair selects all twenty
//! distinct maps. **F** also picks the bar in the meter drawn in
//! `tagColor[F]` (`#db4615`, `#444bcb`, `#05865c`, `#bb2567`, `#116daa`) and
//! the bars' phase. The branch seeds `rnd = seed(detailSeed(k))` in the
//! Atlas `vintageArt` prelude, but `i = 7` never draws from it, so **D**
//! places nothing here and this module does not advance a PRNG stream.
//!
//! Motion: the eight bars follow the Atlas `Math.sin(0.48j + F + 1.7t)` curve
//! while the plate may animate, and stand at the rest frame `t = 0` (still
//! drawn, with non-zero heights) when it may not (ID-05, MT-02). The folded
//! tab draws no meter and reads no clock.
//!
//! The folded tab is the Atlas 172 × 32 mini canvas: the 5 px rounded gradient
//! plate, nine 6 × 6 squares on a 7 px pitch from (5, 6) — bright `L` on the
//! dark `#18283d` ground for exactly the same `wiring` indices — the
//! `txt(key, 32, 21, 14, L, 'UI', 700, 112)` title, one control at
//! `(W − 22, 9)` and the `rect(W − 18, 18, 8, 2, K)` shade bar. The app's
//! folded tab is the shared 148 × 32 geometry (112..240 wide): its leading
//! 5 px inset and 20 px mark box hold the Atlas grid at (5, 6), the title
//! column starts at x = 32 and is capped at the Atlas 112 units, and the
//! trailing control keeps its 22-unit right reservation (16 px control at
//! `width − 22`, shade bar at `width − 18`). The title draws the shared line
//! (initials, host, ordinal and code) in place of the Atlas `key` only, as
//! WindowShade's strip does, and the folded tab never draws the meter or the
//! World View heading.
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 7`:
//!
//! - in **Full colour** every fixed colour is remapped by `enamel`: unlike
//!   `i = 0`, `i = 7` has no dyed-white special case, so `#ffffff` stays
//!   `#ffffff`; every other colour is mixed `strength > 38 ? .84 : .42` toward
//!   the tone body `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)`,
//!   where `v = (.28R + .55G + .17B) / 255` and `strength = max − min`;
//! - in **Mono** and **Tinted** the Atlas maps each fixed colour through its
//!   inline pivot-.48 ramp; this module uses the shared VS-06 ramps
//!   ([`mode_stop`](inks::mode_stop)) for each fixed stop and the mapped dye
//!   mixed 86% toward white for the pale stock (`MODE_STOCK_SHARE`), as
//!   WindowShade, Float and Primary map their pale stock, so a monochrome
//!   plate carries no hue and a tinted one stays on its hue.
//!
//! The plate is a pale study in both themes (`Field::Pale`): the raw field is
//! [`FIELD`] mapped through the branch, and the shared [`Reading`] applies
//! AX-02's backdrop-first floors to it and to the words, edge, dye and
//! contour. The plate's header gradient and its controls stand in front of
//! that field, so their stops are held over the header as described below.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **AX-02 contrast floors.** The Atlas's dark `K` outlines, `#000000`
//!   shadow, `#296c98` blue and header gradient can fall below the shared
//!   floors under a tint or mono ramp. [`outline_ink`] and [`shadow_ink`] hold
//!   `K` and `Z` to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
//!   reading's ground; [`header_stops`] holds the three gradient stops to
//!   [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the white project ink so
//!   the Atlas `L` title reads across the whole header; [`blue_ink`] holds
//!   `#296c98` over the ground, the host field and white for the World View
//!   header, its label, the active cells and the base bars;
//!   [`header_outline_ink`] and [`control_bottom_ink`] hold the shade bar and
//!   control edges/foot over the header stops; [`tag_ink`] holds each
//!   `tagColor` bar over the ground and host field; the host and ordinal are
//!   held over the recessed host field (`[`host_text_ink`]`); and the folded
//!   tab's shared words are held over the tab's dark gradient stops
//!   (`[`tab_text_ink`]`). Text, muted, edge and dye floors come from the
//!   shared [`Reading`], and the painted field is the reading's ground after
//!   its backdrop-first pass rather than the raw `#d6d8de` enamel.
//! - **Plate outline and shadow.** The Atlas's `.retro.t42` does not override
//!   the `.badge.retro` drop shadow, and its canvas strokes the rounded plate
//!   with `K`. Like Float's `.folio.t30` note, the drop shadow is not painted,
//!   and the 1 px plate outline is the shared [`Reading::edge`] rather than
//!   the Atlas `K`, as WindowShade's plate outline is. The rounded plate path
//!   is painted by this module (`own_plate`), because its fill is a gradient.
//! - **Gradients.** GPUI 0.3 offers two-stop linear gradients, so the plate's
//!   three-stop header is laid as a solid bottom stop with two gradient bands
//!   at the header's half, and each control's gradient spans the control's
//!   own 16 × 14 bounds instead of the Atlas canvas y 5..18 line. The plate
//!   gradient stretches over the grown header at 200% text.
//! - **Text path.** The Atlas sets the project in `'UI'` bold `L` at 14 px,
//!   the host in 27 px `#13344d`, `'Console  ' + code` in `'Data'` regular
//!   13 px and `World View` in 10 px `'UI'` bold `L`. The app draws the
//!   project in the configured project face at [`PROJECT_SCALE`] (`14 / 13`
//!   times the body, semibold), returns its Atlas `L` white ink through
//!   [`header_text_ink`], draws the oversized host in the configured mono face
//!   at [`HOST_SCALE`] (`27 / 13` times the body) and the ordinal in the
//!   configured mono face at the body size through the shared role map. The
//!   model's `#n` ordinal replaces the Atlas `'Console  '` prefix and `num2`
//!   `('0' + n).slice(-2)` zero-padded helper, the expanded plate prints no
//!   `Role::Code` (as WindowShade, Afterimage and Palace do), and the folded
//!   tab prints the whole shared line including the code. The fixed
//!   `World View` heading is drawn in the configured project face at the
//!   Atlas 10 px, unscaled by the model text size, because it is art text.
//! - **Text room and vertical growth.** The project is fitted to the Atlas
//!   260-unit maximum ([`PROJECT_MAX_WIDTH`]) at x = 14, leaving the
//!   [`TEXT_TRAIL`] of 100 px; the host is fitted to its 240-unit room
//!   ([`HOST_MAX_WIDTH`]) inside the 261-unit recess, leaving the bevel clear
//!   (the Atlas default `maxWidth` is its 340-unit canvas), and the ordinal is
//!   one unit in at x = 21 ([`MONO_INDENT`]). At 200% text the header grows to
//!   hold the project, the host field to hold the host and ordinal with
//!   [`LINE_GAP`] and [`V_PAD`], and the plate with [`plate_height`] (AX-02);
//!   the field, host field, panel, controls and meter follow the grown header
//!   so nothing crosses the title band. The panel and controls keep their
//!   Atlas sizes.
//! - **Activity bars and stacking.** The Atlas paints the bars after the host
//!   text; the app draws the bars in the art canvas under the words layer, so
//!   a long fitted host stays legible over its meter, and the meter never
//!   overprints the model words. The bars still follow the Atlas height,
//!   phase and colour formula.
//! - **Folded tab units.** The Atlas mini strip is 172 × 32; the app's folded
//!   tab is the shared 148 × 32 geometry (112..240 wide), so the strip's
//!   leading 5 px inset and 20 px grid box are the Atlas coordinates, the
//!   title column starts at x = 32 and is capped at the Atlas 112 units, and
//!   the trailing 16 px control and 8 × 2 shade bar sit at `width − 22` and
//!   `width − 18` with a 6 px clear gap before the control, keeping the
//!   shared line off both the grid and the control.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the gradient console, recessed host field, Workplace
/// map, controls, activity bars and folded grid — lives beside this file in
/// `paint.rs`, the branch inks in `inks.rs` and the plain geometry in
/// `shapes.rs`, so the model here holds no GPUI type.
mod inks;
mod paint;
mod shapes;

pub(crate) use inks::*;
pub(crate) use paint::body;
pub(crate) use shapes::*;

/// The treatment ID Photon draws (PRD §68, issue #2026).
pub(crate) const TREATMENT: u8 = 43;

/// The Atlas `.retro.t42 { border-radius: 5px }` corner radius, applied to
/// both the expanded plate and the folded tab.
pub(crate) const CORNER_RADIUS: f32 = 5.;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project at 14 px and the `'Console  ' + code` line at
/// 13 px, so the body is the 13 px line.
pub(crate) const PROJECT_SIZE: f32 = 14.;
pub(crate) const LINE_SIZE: f32 = 13.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 27 px against the 13 px console line, [`HOST_SCALE`]
/// times the body (`txt(host, 20, 65, 27, '#13344d')`).
pub(crate) const HOST_SIZE: f32 = 27.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The Atlas host and console baselines on the 106-unit plate: 65 and 84, 19
/// units apart, so the 13 px console line leaves a [`LINE_GAP`] of 6 between
/// the two line boxes.
pub(crate) const HOST_BASELINE: f32 = 65.;
pub(crate) const ORDINAL_BASELINE: f32 = 84.;
pub(crate) const BASELINE_SPAN: f32 = ORDINAL_BASELINE - HOST_BASELINE;
pub(crate) const LINE_GAP: f32 = BASELINE_SPAN - LINE_SIZE;

/// The Atlas host's leading x and the console's one-unit indent
/// (`txt(host, 20, 65, …)` and `txt('Console  ' + code, 21, 84, …)`).
pub(crate) const HOST_LEAD: f32 = 20.;
pub(crate) const ORDINAL_LEAD: f32 = 21.;
pub(crate) const MONO_INDENT: f32 = ORDINAL_LEAD - HOST_LEAD;

/// The host's fitted room inside the 261-unit host field: the field runs
/// from x = 8 to 269 and the host starts at x = 20, leaving 249 units; the
/// bevel's inner rail and a 7 px pad take the rest, so the fitted host stops
/// at 240.
pub(crate) const HOST_MAX_WIDTH: f32 = 240.;

/// The padding the grown plate keeps above and below its host and ordinal
/// column inside the recessed host field (AX-02): 10 px at the field's
/// 69-unit height leaves exactly the 46-unit host, gap and ordinal column at
/// the body.
pub(crate) const V_PAD: f32 = 10.;

/// The project's lead from the plate's left edge and its Atlas 260-unit
/// maximum (`txt(project, 14, 17, 14, …, 260)`); the trailing room is the
/// remaining 100 units.
pub(crate) const TEXT_LEAD: f32 = 14.;
pub(crate) const PROJECT_MAX_WIDTH: f32 = 260.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - PROJECT_MAX_WIDTH;
#[cfg(test)]
pub(crate) const PROJECT_BASELINE: f32 = 17.;

/// The top gradient header band `y = 0..23`, its 4-unit pad around the
/// project line and the `HEADER_PAD` that lets 200% text grow it (AX-02).
pub(crate) const HEADER_BAND: f32 = 23.;
pub(crate) const HEADER_PAD: f32 = 4.;

/// The content field `rect(2, 23, W − 4, H − 25, #d6d8de)`: its 2-unit side
/// and bottom margins and its inner 1 px rail.
pub(crate) const FIELD_LEFT: f32 = 2.;
pub(crate) const FIELD_BOTTOM: f32 = 2.;

/// The recessed host field `bevel(8, 29, 261, 69, #ebf0f3, true)`: its left
/// edge, its 6-unit top offset below the header, its 261 × 69 body and the
/// 8-unit bottom margin it keeps from the plate's foot.
pub(crate) const HOST_FIELD_LEFT: f32 = 8.;
pub(crate) const HOST_FIELD_TOP: f32 = 6.;
pub(crate) const HOST_FIELD_WIDTH: f32 = 261.;
pub(crate) const HOST_FIELD_HEIGHT: f32 = 69.;
pub(crate) const HOST_FIELD_BOTTOM: f32 = 8.;

/// The Workplace map `bevel(276, 27, 92, 73, #d6d8de)`: its left edge, its
/// 4-unit top offset below the header, its 92 × 73 body and the 6-unit inset
/// of the World View header and the 3 × 3 cell grid inside it.
pub(crate) const PANEL_LEFT: f32 = 276.;
pub(crate) const PANEL_TOP: f32 = 4.;
pub(crate) const PANEL_WIDTH: f32 = 92.;
pub(crate) const PANEL_HEIGHT: f32 = 73.;
pub(crate) const PANEL_INSET: f32 = 6.;

/// The World View header `rect(282, 33, 80, 14, #296c98)` and its centred
/// 10 px `L` label (`ctr('World View', 322, 44, 10, L)`).
pub(crate) const WORLD_VIEW_LEFT: f32 = PANEL_INSET;
pub(crate) const WORLD_VIEW_TOP: f32 = PANEL_INSET;
pub(crate) const WORLD_VIEW_WIDTH: f32 = 80.;
pub(crate) const WORLD_VIEW_HEIGHT: f32 = 14.;
pub(crate) const WORLD_VIEW_SIZE: f32 = 10.;
#[cfg(test)]
pub(crate) const WORLD_VIEW_CENTRE_X: f32 = 322.;
#[cfg(test)]
pub(crate) const WORLD_VIEW_BASELINE: f32 = 44.;

/// The nine-cell map `for j = 0..9`: x = 282 + 27·(j mod 3), y = 50 + 15·floor(j / 3),
/// each cell 26 × 15 with its active pale inset `rect(x + 5, y + 4, 13, 6, L)`.
pub(crate) const GRID_LEFT: f32 = PANEL_INSET;
pub(crate) const GRID_TOP: f32 = 23.;
pub(crate) const GRID_COLUMNS: usize = 3;
pub(crate) const CELL_COUNT: usize = 9;
pub(crate) const CELL_WIDTH: f32 = 26.;
pub(crate) const CELL_HEIGHT: f32 = 15.;
pub(crate) const CELL_PITCH_X: f32 = 27.;
pub(crate) const CELL_PITCH_Y: f32 = 15.;
pub(crate) const CELL_INSET_LEFT: f32 = 5.;
pub(crate) const CELL_INSET_TOP: f32 = 4.;
pub(crate) const CELL_INSET_WIDTH: f32 = 13.;
pub(crate) const CELL_INSET_HEIGHT: f32 = 6.;

/// The activity meter's eight bars: `rect(187 + 9j, 81, 6, −10 − 23·|sin(
/// 0.48j + F + 1.7t)|, …)`, their 52-unit offset below the host field's top
/// (81 − 29), their 10 and 23 amplitude bounds, phase step and rate.
pub(crate) const BAR_X: f32 = 187.;
pub(crate) const BAR_BASE: f32 = 52.;
pub(crate) const BAR_COUNT: usize = 8;
pub(crate) const BAR_PITCH: f32 = 9.;
pub(crate) const BAR_WIDTH: f32 = 6.;
pub(crate) const BAR_MIN: f32 = 10.;
pub(crate) const BAR_MAX: f32 = 23.;
pub(crate) const BAR_PHASE: f32 = 0.48;
pub(crate) const BAR_RATE: f64 = 1.7;

/// The three title controls `for x = W − 63; x < W − 10; x += 21` at y = 4,
/// each `round(x, y, 16, 14, 4, grad(0, 5, 0, 18, L, #82aac9), #2a4055)`,
/// and the `rect(W − 18, 13, 8, 2, K)` shade bar.
pub(crate) const CONTROL_START_RIGHT: f32 = 63.;
pub(crate) const CONTROL_TOP: f32 = 4.;
pub(crate) const CONTROL_WIDTH: f32 = 16.;
pub(crate) const CONTROL_HEIGHT: f32 = 14.;
pub(crate) const CONTROL_RADIUS: f32 = 4.;
pub(crate) const CONTROL_PITCH: f32 = 21.;
pub(crate) const CONTROL_COUNT: usize = 3;
pub(crate) const SHADE_RIGHT: f32 = 18.;
pub(crate) const SHADE_WIDTH: f32 = 8.;
pub(crate) const SHADE_HEIGHT: f32 = 2.;
pub(crate) const SHADE_TOP: f32 = 13.;
pub(crate) const SHADE_TOP_TAB: f32 = 18.;

/// Photon's expanded plate: 374 × 106, the Atlas `.retro.t42` 5 px corners,
/// a 6 px gap between the oversized host and the console line, and no mark
/// beside the text, because the whole canvas is the plate's own art. The width
/// is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: CORNER_RADIUS,
    corners_left: CORNER_RADIUS,
    corners_right: CORNER_RADIUS,
    gap: LINE_GAP,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Photon's folded tab: 32 px tall, the Atlas `.retro.t42` 5 px corners (which
/// also apply to `.retro.mini`), with the 20 px Workplace grid box at the
/// leading inset, the 112-unit title maximum after it and the trailing control
/// and shade bar reserved.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: CORNER_RADIUS,
    corners_left: CORNER_RADIUS,
    corners_right: CORNER_RADIUS,
    gap: 4.,
    height: 32.,
    inset: 5.,
    mark: MINI_BOX,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the vintage art draws in: the canvas is the plate's own size
/// (`vintage[7]` has `[374, 106]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 374.;
pub(crate) const PLATE_HEIGHT: f32 = 106.;

/// The Atlas mini strip's 172 × 32 canvas and its leading 20-unit grid box:
/// nine 6 × 6 cells on a 7 px pitch from (5, 6) fill the 20 × 20 box exactly.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
#[cfg(test)]
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
pub(crate) const MINI_BOX: f32 = 20.;
pub(crate) const MINI_CELL: f32 = 6.;
pub(crate) const MINI_PITCH: f32 = 7.;

/// The folded tab's centred title: its 112-unit Atlas maximum (`tw = 112` for
/// the mini strip), the trailing 16 px control at `width − 22` and the 6 px
/// clear gap before it, so the title column ends 28 units from the right edge
/// ([`TAB.inset`] + [`TAB_TRAIL`]).
pub(crate) const TAB_TITLE_MAX: f32 = 112.;
pub(crate) const TAB_CONTROL_RIGHT: f32 = 22.;
pub(crate) const TAB_TRAIL: f32 = 23.;

/// The Atlas `vintageArt` fixed inks for `i = 7`, before the branch's
/// `enamel` or mode mapping: the content field `#d6d8de`, the QNX blue
/// `#296c98`, the three header gradient stops, `K`, `Z`, `L`, `V`, the host
/// field `#ebf0f3`, its inner shade `#e3e3e3`, the panel's `#dfdfdf`, the
/// control's `#82aac9` foot and `#2a4055` edge, the mini grid's dark
/// `#18283d` ground and the five `tagColor` inks.
pub(crate) const FIELD: u32 = 0x00D6_D8DE;
pub(crate) const BLUE: u32 = 0x0029_6C98;
pub(crate) const HEADER_TOP: u32 = 0x00C6_E2FB;
pub(crate) const HEADER_MID: u32 = 0x0068_94B6;
pub(crate) const HEADER_BOTTOM: u32 = 0x0037_6787;
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;
pub(crate) const GREY: u32 = 0x0080_8080;
pub(crate) const HOST_FILL: u32 = 0x00EB_F0F3;
pub(crate) const BEVEL_SHADE: u32 = 0x00E3_E3E3;
#[cfg(test)]
pub(crate) const HOST_INK: u32 = 0x0013_344D;
pub(crate) const PANEL_LIGHT: u32 = 0x00DF_DFDF;
pub(crate) const CONTROL_BOTTOM: u32 = 0x0082_AAC9;
pub(crate) const CONTROL_EDGE: u32 = 0x002A_4055;
pub(crate) const DARK: u32 = 0x0018_283D;

/// The five Atlas `tagColor` inks (`['#db4615', '#444bcb', '#05865c',
/// '#bb2567', '#116daa'][F]`), selecting the one meter bar drawn in the
/// session's tag colour.
pub(crate) const TAG_COLORS: [u32; 5] = [
    0x00DB_4615,
    0x0044_4BCB,
    0x0005_865C,
    0x00BB_2567,
    0x0011_6DAA,
];

/// The Atlas `wiring` table for `vintageArt` `i = 7`, indexed by
/// `E = F + 5C`: the row-major active cell indices of each of the twenty
/// Workplace maps.
pub(crate) const WIRING: [&str; 20] = [
    "012",
    "036",
    "048",
    "246",
    "13457",
    "012345678",
    "0124678",
    "0268",
    "345",
    "147",
    "01236",
    "01258",
    "03678",
    "25678",
    "01247",
    "03458",
    "02468",
    "1345",
    "34678",
    "01478",
];

/// The share Mono and Tinted mix the mapped dye toward white for the pale
/// stock, as Float and Primary map their pale stock (VS-06).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// How much the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 7`
/// is below the `i >= 20` `.56` branch).
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_STRENGTH: u32 = 38;

/// When this process first drew a Photon plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The activity meter's clock in seconds: zero where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which draws no meter, and the elapsed
/// seconds otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// Where one plate's art stands, in the plate's own pixels: the canvas origin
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
    /// The expanded plate's frame: the plate's own 374 × 106 sheet at one unit
    /// per plate pixel.
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: 1.,
            uy: 1.,
        }
    }

    /// The folded tab's frame: the Atlas 20-unit grid box at one unit per mark
    /// pixel.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / MINI_BOX;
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

/// The art canvas in the expanded plate: the whole plate, which Photon paints
/// itself because its rounded fill is a gradient (D4.43).
pub(crate) fn art_box(rect: Rect) -> Rect {
    rect
}

/// The art box in the folded tab: the 20 px Workplace grid box at the tab's
/// leading inset and vertical centre, on the physical left in every locale.
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// `F`'s clamped index: past the study's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the study's four cuts the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The wiring table index `E = F + 5C` for a clamped `(form, cut)` pair.
pub(crate) fn wiring_index(form: u8, cut: u8) -> usize {
    usize::from(clamped_form(form)) + 5 * usize::from(clamped_cut(cut))
}

/// The active cell indices for `index`, clamped to the table's twenty rows.
pub(crate) fn wiring(index: usize) -> &'static str {
    WIRING[index % WIRING.len()]
}

/// Whether cell `j` of the Workplace map with wiring `index` is active.
pub(crate) fn cell_active(index: usize, cell: usize) -> bool {
    cell < CELL_COUNT
        && wiring(index)
            .as_bytes()
            .contains(&(b'0' + u8::try_from(cell).unwrap_or(0)))
}

/// The Atlas `tagColor[F]` for a clamped form.
pub(crate) fn tag_color(form: u8) -> u32 {
    TAG_COLORS[usize::from(clamped_form(form))]
}

/// The Atlas meter bar `j`'s height at `elapsed` seconds for `form`:
/// `10 + 23·|sin(0.48j + F + 1.7t)|`.
pub(crate) fn bar_height(form: u8, elapsed: f64, bar: usize) -> f32 {
    let phase = BAR_PHASE * bar as f32 + f32::from(clamped_form(form));
    let wave = (f64::from(phase) + elapsed * BAR_RATE).sin().abs() as f32;
    BAR_MIN + BAR_MAX * wave
}

/// The raw ink of meter bar `j`: `tagColor[F]` for the form's own bar and
/// `#296c98` for every other.
pub(crate) fn bar_ink(form: u8, bar: usize) -> u32 {
    if bar == usize::from(clamped_form(form)) {
        tag_color(form)
    } else {
        BLUE
    }
}

/// The project line's shaped size: `14 / 13` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The oversized host's shaped size: `27 / 13` times the body.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The top header band's height at `text_size`: the Atlas 23 units, or the
/// project line with the header's 4-unit pads when 200% text outgrows it
/// (AX-02).
pub(crate) fn header_height(text_size: f32) -> f32 {
    HEADER_BAND.max(project_size(text_size) + 2. * HEADER_PAD)
}

/// The recessed host field's height at `text_size`: the Atlas 69 units, or the
/// host, gap and console line with [`V_PAD`] above and below when 200% text
/// outgrows it (AX-02).
pub(crate) fn host_field_height(text_size: f32) -> f32 {
    (host_size(text_size) + LINE_GAP + text_size + 2. * V_PAD).max(HOST_FIELD_HEIGHT)
}

/// The expanded plate's height at `text_size`: the 106-unit Atlas plate, or
/// the grown header, host field's 6-unit top and 8-unit bottom margins when
/// larger text outgrows it (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    let needed = header_height(text_size)
        + HOST_FIELD_TOP
        + host_field_height(text_size)
        + HOST_FIELD_BOTTOM;
    PLATE_HEIGHT.max(needed)
}

/// The folded tab's title column for a `width`-wide tab: returns `(x, width)`
/// in tab pixels, centred between the leading 20 px grid box (`inset + mark +
/// mark_gap`) and the reserved trailing control (`inset + TAB_TRAIL`), capped
/// at the Atlas 112 units.
pub(crate) fn tab_title_box(width: f32) -> (f32, f32) {
    let left = TAB.inset + TAB.mark + TAB.mark_gap;
    let right = width - TAB.inset - TAB_TRAIL;
    let available = (right - left).max(0.);
    let title = TAB_TITLE_MAX.min(available);
    (left + (available - title) / 2., title)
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
