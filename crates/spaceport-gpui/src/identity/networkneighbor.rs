// ABOUTME: Network Neighbor's art (Atlas vintageArt i = 1, treatment 37): the 359 × 108 Windows 95 plate, its deep-dye title bar, connection diagram, channel and folded strip.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the desktop icons, the bevels and the motion clock.

//! Treatment 37, Network Neighbor (PRD §62): a 359 × 108 px plate with square
//! corners (Atlas `.badge.retro { border-radius: 0 }`), drawn in the Atlas's
//! own canvas at the plate's own size (`vintageArt`, `vintage[1] = ['Network
//! Neighbor', 'Windows 95', …, 359, 108]`, `k = 36`, so the canvas is
//! 359 × 108 with no stretch). The treatment's `k` is `treatment − 1 = 36` and
//! its CSS class is `t36`; the Atlas dispatches `k >= 35` to its vintage
//! studies, so treatment 37 is `vintage[1]` (`i = k − 35 = 1`). The Atlas table
//! and branch are the design's source of truth and PRD §62 is an outline.
//!
//! The expanded plate follows the Atlas `i = 1` branch in its painting order:
//!
//! - the **raised gray frame** [`FRAME`] `#c0c0c0`: the outer bevel's white
//!   highlight, black shadow, `#dfdfdf` inner light and `V` inner shade around
//!   the plate, with the field itself the shared [`Reading`]'s ground;
//! - the **deep-dye title bar** `rect(3, 3, W − 6, 22, N)` with `N = #000080`
//!   remapped to `mix(dye, black, .52)`, holding the 23 × 20 light well
//!   `rect(5, 4, 23, 20, #eeeef2)`, the primary desktop icon
//!   `computer(6, 4, .86)` and the project line in white from x = 31;
//! - the **window controls** `winControls(W − 63, 5)`: the minimize bevel and
//!   its dark bar, the maximize bevel with its `K`-edged box, and the close
//!   bevel with its `xmark`;
//! - the **connection diagram**: the primary desktop icon
//!   `computer(10, 32, 1.78, F)` and its companion `computer(52, 58, 1.05,
//!   (F + 2) mod 5)`, the two `V` connector bars `rect(24, 72, 3, 13)` and
//!   `rect(24, 84, 28, 3)`, the host line `txt(host, 91, 62, 27, K, 'UI', 700,
//!   155)` and the ordinal `txt('Tab ' + n, 284, 57, 13, K, 'UI', 400)`;
//! - the **segmented activity channel** `blocks(91, 72, 251, 21, N, G)`: the
//!   recessed bevel with 21 segments 9 units wide at 13 high, the Atlas step
//!   `(251 − 8) / 21`.
//!
//! **F** (`styleOf`) selects the primary desktop object and its colour; the
//! companion repeats the selected class with `(F + 2) mod 5`. **C** (`cutOf`)
//! selects the icon class `(0 + C) mod 4` — the computer, diskette, program or
//! white square with the palm. The detail seed **D** places nothing in this
//! branch. The Atlas's `computer` helper is the fixed `desktopIcon(0, …)`
//! bank; the title icon is always the primary.
//!
//! Motion: the Atlas `i = 1` branch registers two callbacks. A data block
//! travels diagonally between the devices, `f = floor(8t) mod 9`, at
//! `(44 + 2f, 34 + 2f)` 6 × 4 in `N` with a 4 × 1 `L` top edge; and the
//! channel's highlighted five-segment run marches across the 21 segments,
//! `m = floor(5t) mod 25`, lighting `j <= m && j > m − 5`. Both run only on
//! the expanded plate. The frozen frame `t = 0` shows the block at its start
//! and the first channel segment lit, so a plate that may not animate (ID-05,
//! MT-02) still reads; the folded tab draws no motion and never reads a clock.
//!
//! The folded tab is the Atlas's 172 × 32 rolled-up strip: the raised frame,
//! the title bar `rect(3, 3, W − 6, 26, N)`, the primary icon over its 22-unit
//! light well at `(4, 5)` (`computer(4, 6, .86)`), the key printed from x = 28
//! in white, and the right bevel `winControls(W − 24, 7, true)` with its dark
//! bar. The app's folded tab is the shared 148 × 32 geometry (112..240 wide),
//! so the well is the 22 px art box at the 4 px inset, the key column starts
//! at x = 28 and is capped at the Atlas 111 units, and the 18 × 17 right bevel
//! is reserved with a 9-unit gap before the title column. The tab keeps square
//! corners (`.badge.retro`).
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 1`:
//!
//! - in **Full colour** every fixed colour is remapped by `enamel`: `#000080`
//!   becomes `mix(dye, black, .52)`, while every other colour — `#ffffff`
//!   included, which this branch leaves white — is mixed
//!   `strength > 38 ? .84 : .42` toward the tone body
//!   `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)` where
//!   `v = (.28R + .55G + .17B) / 255` and `strength = max − min`;
//! - in **Mono** and **Tinted** the Atlas maps each fixed colour's tonal value
//!   through its inline pivot-.48 lightened/darkened `tab` ramp; this module
//!   uses the shared VS-06 ramps ([`networkneighbor::inks::mode_stop`](inks::mode_stop))
//!   for each fixed stop and the mapped dye mixed 86% toward white for the
//!   pale stock ([`MODE_STOCK_SHARE`]), as Float, Primary and WindowShade map
//!   their pale stock, so a monochrome plate carries no hue and a tinted one
//!   stays on its hue.
//!
//! The plate is a pale study in both themes (`Field::Pale`): the raw field is
//! [`SILVER`] mapped through the branch, and the shared [`Reading`] applies
//! AX-02's backdrop-first floors to it and to the words, edge, dye and
//! contour.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **CSS `.retro.t36`.** The Atlas assigns treatment 37 the class `t36`
//!   (`.badge t36`), but its stylesheet has no `.retro.t36` rule: the shared
//!   `.badge.retro` square corners apply and the default soft `box-shadow:
//!   0 4px 10px #12131d33` is not painted, as WindowShade does not paint
//!   `.retro.t35`'s `2px 2px #252525`. (`.retro.t37` belongs to treatment 38.)
//! - **PRD prose outside the branch.** PRD §62's "check exclamation, checklist
//!   and clock on the dark bar" has no counterpart in the Atlas `i = 1`
//!   branch, where the folded strip reserves one minimize bevel and the
//!   expanded plate draws the three standard controls; the Atlas wins, so the
//!   branch's controls are painted.
//! - **AX-02 contrast floors.** The Atlas's dark outlines can fall below the
//!   shared 3:1 graphic floor under a dark tint or mono ramp, so
//!   [`inks::outline_ink`] and [`inks::shadow_ink`] hold the Atlas `K` and `Z`
//!   inks to [`GRAPHIC_CONTRAST`](super::palette::GRAPHIC_CONTRAST) over the
//!   reading's ground before painting. The title bar's white project and folded
//!   key ([`inks::title_text_ink`]) are held to
//!   [`TEXT_CONTRAST`](super::palette::TEXT_CONTRAST) over the bar. The frame
//!   rails, highlights, fills, icon materials and channel colours are the
//!   branch's own mapped stops. In Full colour the field's Atlas enamel is
//!   lifted 6% toward white ([`FIELD_WHITE_SHARE`]) before the shared reading,
//!   because the raw `#c0c0c0` enamel is too mid for the edge to clear both the
//!   plate and a dark page in dyes 4, 17 and 19; the painted field is then the
//!   reading's ground after its backdrop-first pass. The outer bevel's
//!   `#c0c0c0` fill is that ground rather than a shape, while the controls and
//!   icons that reuse `#c0c0c0` map through the branch.
//! - **Text path.** The Atlas sets the project at 15 px `'UI'` semibold, the
//!   host at 27 px bold `'UI'`, the ordinal at 13 px regular `'UI'` and the
//!   folded key at 13 px `'UI'` semibold, all in `K` or `L`. The app draws the
//!   project in the configured project face at [`PROJECT_SCALE`] (`15 / 13`
//!   times the body, semibold), the host in the configured mono face at
//!   [`HOST_SCALE`] (`27 / 13` times the body) and the ordinal in the mono
//!   face at the body size through the shared role map. The model's `#n`
//!   ordinal replaces `'Tab ' + n`; the expanded plate prints no
//!   `Role::Code` (as WindowShade, Afterimage and Palace do), and the folded
//!   tab prints the whole shared line including the code, all in the title
//!   bar's white ink.
//! - **Text room.** The project is fitted into the Atlas's `W − 100 = 259`
//!   unit maximum ([`PROJECT_MAX_WIDTH`]) from x = 31; the host is fitted to
//!   its 155-unit Atlas maximum ([`HOST_MAX_WIDTH`]) at x = 91; the ordinal
//!   sits at x = 284 ([`ORDINAL_LEAD`]); the folded tab's line is fitted to
//!   the column from x = 28 capped at 111 units
//!   ([`TAB_TITLE_MAX`]) before the reserved bevel.
//! - **Vertical text and growth.** At 200% text the title bar grows to hold
//!   the project line, the connection panel shifts below it, the host line and
//!   the activity channel flow down with the host's height and the plate grows
//!   with [`plate_height`], so the host, ordinal and channel keep their Atlas
//!   gaps (AX-02); the title icon stays at the plate's top-left.
//! - **Tab mini-canvas units.** The Atlas mini strip is 172 × 32; the app's
//!   folded tab is the shared 148 × 32 geometry (112..240 wide), so the well
//!   is the place the branch draws it, the title column starts at x = 28 and
//!   the right bevel is reserved with its 9-unit gap. At a 170 px tab the
//!   Atlas's x = 148 bevel left and 111-unit title column match exactly.
//! - **Alpha and gradients.** The branch uses no alpha suffixes and no
//!   gradients.
//! - **Plate outline and shadow.** The shared `Reading::edge` through
//!   `badge.border_1()` draws the plate's outer 1 px outline rather than the
//!   Atlas `bevel(0, 0, W, H, G)` fill plus rails alone, and the shared
//!   `.badge.retro` soft shadow is not painted.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the frame, title bar, controls, connection diagram,
/// channel and folded strip — lives beside this file in `paint.rs`, its shapes
/// in `shapes.rs` and the branch's inks in `inks.rs`, so the model here holds
/// no GPUI type.
mod inks;
mod paint;
mod shapes;

pub(crate) use inks::*;
pub(crate) use paint::body;
pub(crate) use shapes::*;

/// The treatment ID Network Neighbor draws (PRD §62).
pub(crate) const TREATMENT: u8 = 37;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project at 15 px and the ordinal at 13 px
/// (`txt(project, 31, 20, 15, L, 'UI', 700, W − 100)` and
/// `txt('Tab ' + n, 284, 57, 13, K, 'UI', 400)`), so the body is the 13 px
/// line.
pub(crate) const PROJECT_SIZE: f32 = 15.;
pub(crate) const LINE_SIZE: f32 = 13.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 27 px against the 13 px ordinal line, [`HOST_SCALE`] times
/// the body (`txt(host, 91, 62, 27, K, 'UI', 700, 155)`).
pub(crate) const HOST_SIZE: f32 = 27.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The Atlas title bar `rect(3, 3, W − 6, 22, title)`: its 3-unit top, 22-unit
/// height and 3-unit pads for a title bar grown by 200% text.
pub(crate) const TITLE_TOP: f32 = 3.;
pub(crate) const TITLE_BAR: f32 = 22.;
pub(crate) const TITLE_PAD: f32 = 3.;

/// The Atlas project line's lead x = 31 and its `W − 100 = 259` unit maximum,
/// from which the shared expanded text column's margins follow.
pub(crate) const TITLE_LEAD: f32 = 31.;
pub(crate) const PROJECT_MAX_WIDTH: f32 = PLATE_WIDTH - 100.;
pub(crate) const TEXT_LEAD: f32 = TITLE_LEAD;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TITLE_LEAD - PROJECT_MAX_WIDTH;

/// The Atlas host line at x = 91 with its 155-unit maximum, the ordinal at
/// x = 284, the panel's 10-unit padding and the plate's 15-unit bottom margin.
pub(crate) const HOST_LEAD: f32 = 91.;
pub(crate) const HOST_MAX_WIDTH: f32 = 155.;
pub(crate) const ORDINAL_LEAD: f32 = 284.;
pub(crate) const ORDINAL_TRAIL: f32 = 8.;
pub(crate) const ORDINAL_ROOM: f32 = PLATE_WIDTH - ORDINAL_LEAD - ORDINAL_TRAIL;
pub(crate) const V_PAD: f32 = 10.;
pub(crate) const BOTTOM_MARGIN: f32 = 15.;

/// The Atlas baselines on the 108-unit plate: the host at y = 62 and the
/// ordinal at y = 57, from which the painted line boxes' tops follow.
pub(crate) const HOST_BASELINE: f32 = 62.;
pub(crate) const ORDINAL_BASELINE: f32 = 57.;
pub(crate) const HOST_TOP: f32 = HOST_BASELINE - HOST_SIZE;
pub(crate) const ORDINAL_TOP: f32 = ORDINAL_BASELINE - LINE_SIZE;

/// The two 18 × 17 window controls at y = 5, the expanded row's three buttons
/// at x = W − 63, the trailing button 39 units in, the dark bar 4 in and 12
/// down, and the title square's 8 × 2 bar.
pub(crate) const CONTROL_TOP: f32 = 5.;
pub(crate) const CONTROL_RIGHT: f32 = 63.;
pub(crate) const CONTROL_WIDTH: f32 = 18.;
pub(crate) const CONTROL_HEIGHT: f32 = 17.;
pub(crate) const CONTROL_STRIDE: f32 = 18.;
pub(crate) const CONTROL_CLOSE: f32 = 39.;
pub(crate) const CONTROL_BAR_TOP: f32 = 12.;
pub(crate) const CONTROL_BAR_WIDTH: f32 = 8.;
pub(crate) const CONTROL_BAR_HEIGHT: f32 = 2.;

/// The connection diagram's primary desktop icon `computer(10, 32, 1.78)` and
/// its companion `computer(52, 58, 1.05, (F + 2) mod 5)`, the two `V` connector
/// bars `rect(24, 72, 3, 13)` and `rect(24, 84, 28, 3)`, and the companion's
/// object shift.
pub(crate) const PRIMARY_ICON: (f32, f32) = (10., 32.);
pub(crate) const PRIMARY_SCALE: f32 = 1.78;
pub(crate) const COMPANION_ICON: (f32, f32) = (52., 58.);
pub(crate) const COMPANION_SCALE: f32 = 1.05;
pub(crate) const COMPANION_SHIFT: u8 = 2;
pub(crate) const CONNECTOR_VERTICAL: (f32, f32, f32, f32) = (24., 72., 3., 13.);
pub(crate) const CONNECTOR_HORIZONTAL: (f32, f32, f32, f32) = (24., 84., 28., 3.);

/// The title bar's primary icon `computer(6, 4, .86)` over its remaining 23 ×
/// 20 light well `rect(5, 4, 23, 20, #eeeef2)`.
pub(crate) const TITLE_ICON: (f32, f32) = (6., 4.);
pub(crate) const TITLE_ICON_SCALE: f32 = 0.86;
pub(crate) const WELL_BOX: (f32, f32, f32, f32) = (5., 4., 23., 20.);

/// The segmented activity channel `blocks(91, 72, 251, 21, N, G, 21)`: its
/// origin, size, 21 segments, 4-unit inset, 8-unit vertical inset and the
/// highlighted run's 5 segments.
pub(crate) const CHANNEL_ORIGIN: (f32, f32) = (91., 72.);
pub(crate) const CHANNEL_WIDTH: f32 = 251.;
pub(crate) const CHANNEL_HEIGHT: f32 = 21.;
pub(crate) const CHANNEL_COUNT: usize = 21;
pub(crate) const CHANNEL_INSET: f32 = 4.;
pub(crate) const CHANNEL_VERTICAL_INSET: f32 = 4.;
pub(crate) const CHANNEL_SEGMENT_HEIGHT: f32 = CHANNEL_HEIGHT - 2. * CHANNEL_VERTICAL_INSET;
pub(crate) const CHANNEL_TRAIL: i64 = 5;
pub(crate) const CHANNEL_RATE: f64 = 5.;

/// The travelling data block `rect(44 + 2f, 34 + 2f, 6, 4, N)` with its 4 × 1
/// `L` top edge and `f = floor(8t) mod 9`.
pub(crate) const DATA_ORIGIN: (f32, f32) = (44., 34.);
pub(crate) const DATA_STEP: f32 = 2.;
pub(crate) const DATA_STEPS: i64 = 9;
pub(crate) const DATA_WIDTH: f32 = 6.;
pub(crate) const DATA_HEIGHT: f32 = 4.;
pub(crate) const DATA_HIGHLIGHT: (f32, f32) = (4., 1.);
pub(crate) const DATA_RATE: f64 = 8.;

/// The plate's 1 px outline, which insets the art canvas and shifts the
/// badge's absolute children.
pub(crate) const BORDER: f32 = 1.;

/// Network Neighbor's expanded plate: 359 × 108, square corners
/// (`.badge.retro { border-radius: 0 }`), with the 259-unit project column
/// from x = 31 and no separate mark box, because the plate is the canvas. The
/// width is fixed, so the narrowest and widest plates are one.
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

/// Network Neighbor's folded tab: 32 px tall, square corners, the 22 px icon
/// well at the 4 px inset with a 2 px gap to the key printed from x = 28, and
/// the 18 × 17 right bevel reserved with a 9-unit gap before the title column.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 7.,
    height: 32.,
    inset: 4.,
    mark: 22.,
    mark_gap: 2.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the vintage art draws in: the canvas is the plate's own size
/// (`vintage[1]` has `[359, 108]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 359.;
pub(crate) const PLATE_HEIGHT: f32 = 108.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 172 × 32 folded mini strip, its 22-unit light well and its
/// 18 × 17 reserved bevel at 7 down.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
pub(crate) const MINI_BOX: f32 = 22.;
pub(crate) const MINI_ICON: (f32, f32) = (4., 6.);
pub(crate) const MINI_ICON_SCALE: f32 = 0.86;
pub(crate) const TAB_BEVEL_WIDTH: f32 = 18.;
pub(crate) const TAB_BEVEL_HEIGHT: f32 = 17.;
pub(crate) const TAB_BEVEL_TOP: f32 = 7.;
pub(crate) const TAB_BEVEL_GAP: f32 = 9.;

/// The folded tab's key column: its Atlas 111-unit maximum, the leading x = 28
/// after the well and its gap, and the trailing reserve of the bevel and gap.
pub(crate) const TAB_TITLE_MAX: f32 = 111.;
pub(crate) const TAB_TITLE_LEAD: f32 = TAB.inset + TAB.mark + TAB.mark_gap;
pub(crate) const TAB_TRAIL: f32 = TAB_BEVEL_WIDTH + TAB_BEVEL_GAP;

/// The Atlas `vintageArt` fixed inks for `i = 1`, before the branch's
/// `enamel` or mode mapping: `K`, `Z`, `L`, `G`, `V`, the `#000080` title bar,
/// the `#eeeef2` light well, the `#dfdfdf`/`#e3e3e3` bevel rails, the channel's
/// pre-mixed dim `mix(#c0c0c0, #000080, .12)` and the icon-family colours.
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;
pub(crate) const SILVER: u32 = 0x00C0_C0C0;
pub(crate) const GREY: u32 = 0x0080_8080;
pub(crate) const NAVY: u32 = 0x0000_0080;
pub(crate) const WELL: u32 = 0x00EE_EEF2;
pub(crate) const BEVEL_LIGHT: u32 = 0x00DF_DFDF;
pub(crate) const BEVEL_SHADE: u32 = 0x00E3_E3E3;
pub(crate) const CHANNEL_DIM: u32 = 0x00A9_B8B8;
pub(crate) const LEAF: u32 = 0x0054_EE84;
pub(crate) const COMPUTER_LED: u32 = 0x0065_A247;

/// The five desktop-object colours per icon class: the computer bodies,
/// screens, the program's green/navy details and the palm's muted green.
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
pub(crate) const ICE: u32 = 0x006C_CAFE;
pub(crate) const YELLOW: u32 = 0x00FF_CF26;
pub(crate) const PROGRAM_GREEN: u32 = 0x0034_6746;
pub(crate) const PROGRAM_NAV: u32 = 0x0026_4A86;
pub(crate) const PALM_GREEN: u32 = 0x0095_AE73;

/// The share Mono and Tinted mix the mapped dye toward white for the pale
/// stock, as Float, Primary and WindowShade map their pale stock (VS-06).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// The share the Full field's Atlas enamel is lifted toward white before the
/// shared reading, so AX-02's 3:1 edge clears both the plate and a dark page in
/// every dye; the raw `#c0c0c0` enamel is too mid for dyes 4, 17 and 19.
pub(crate) const FIELD_WHITE_SHARE: f32 = 0.06;

/// How much the Atlas `enamel` mixes the raw `#000080` toward black
/// (`mix(dye, black, .52)` for `i = 1, 5, 15`).
pub(crate) const NAVY_BLACK_SHARE: f32 = 0.52;
/// How much the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 1`
/// is below the `i >= 20` `.56` branch).
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_STRENGTH: u32 = 38;
/// The share the Atlas `rawcomputer` mixes into a body for its highlight and
/// shadow: `mix(a, white, .47)` and `mix(a, black, .51)`.
pub(crate) const COMPUTER_HIGHLIGHT_SHARE: f32 = 0.47;
pub(crate) const COMPUTER_SHADOW_SHARE: f32 = 0.51;

/// When this process first drew a Network Neighbor plate: one clock across
/// every window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The motion clock in seconds: zero where the plate may not animate (ID-05,
/// MT-02) or on the folded tab, which draws none, and the elapsed seconds
/// otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// The travelling data block's step `f = floor(8t) mod 9`.
pub(crate) fn data_step(elapsed: f64) -> f32 {
    ((elapsed * DATA_RATE).floor() as i64).rem_euclid(DATA_STEPS) as f32
}

/// The channel's highlighted-run start `m = floor(5t) mod (count + 4)`.
pub(crate) fn channel_sweep(elapsed: f64) -> i64 {
    ((elapsed * CHANNEL_RATE).floor() as i64).rem_euclid(CHANNEL_COUNT as i64 + 4)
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
    /// The expanded plate's frame: the plate's own 359 × 108 sheet at one unit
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

    /// The folded tab's frame: the Atlas's 22-unit light well drawn into the
    /// `mark`-wide art box at one scale.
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

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (D3.37).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 22 px light well at the tab's leading
/// inset, on the physical left in every locale (D3.37).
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
