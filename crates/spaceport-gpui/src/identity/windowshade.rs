// ABOUTME: WindowShade's art (Atlas vintageArt i = 0, treatment 36): the 342 × 102 Mac OS 9 plate, its striped platinum rails, desktop icon, folder and activity light.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the window controls, the icon families, the folder, the shapes and the clock.

//! Treatment 36, WindowShade (PRD §61): a 342 × 102 px plate with square
//! corners (Atlas `.badge.retro { border-radius: 0 }`), drawn in the Atlas's
//! own canvas at the plate's own size (`vintageArt`, `vintage[0] = ['WindowShade',
//! 'Mac OS 9', …, 342, 102]`, `k = 35`, so the canvas is 342 × 102 with no
//! stretch). The treatment's `k` is `treatment − 1 = 35` and its CSS class is
//! `t35`; the Atlas dispatches `k >= 35` to its vintage studies, so treatment
//! 36 is `vintage[0]` (`i = k − 35 = 0`) rather than a `volumeArt` branch: the
//! issue card's `volumeArt` note misplaces it, and the Atlas branch wins. The Atlas
//! table and branch are the design's source of truth and PRD §61 is an
//! outline.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **platinum window**: the plate field `#cecece` with its 1 px outline
//!   (`edge(0, 0, W, H, K)`), an inner 1 px highlight/shadow rail
//!   `rail(1, 1, W − 2, H − 2, L, V)` and six paired light/shadow rules across
//!   the title bar (`rect(29, y + 3j, W − 58, 1, L)` over
//!   `rect(29, y + 1 + 3j, W − 58, 1, V)` for `j = 0..6`, `y = 6`);
//! - the **title**: a field-coloured box `rect((W − 128) / 2, 3, 128, 24)`
//!   that interrupts the rules, with the project line centred inside it
//!   (`ctr(project, W / 2, 20, 16, K, 'UI', 123)`);
//! - the **window controls**: two 15-unit `titleSquare`s at `(7, 6)` and
//!   `(W − 22, 6)` — a white outer edge, a `V → #e9e9e9` diagonal gradient, a
//!   `#444444` inner edge and a `V`/`L` rail — and the shade bar
//!   `rect(W − 20, 9, 11, 3, K)` inside the trailing square;
//! - the **raised sheet**: `bevel(5, 28, W − 10, H − 33, L, true)`, the fill in
//!   the dyed white `L`, the outer rail `V`/`L` and the inner rail `K`/`#e3e3e3`;
//! - the **desktop icon** `computer(14, 35, 2.34)` (Atlas `desktopIcon` bank
//!   `B = 0`): **C** selects the icon class — `0` the compact computer, `1` the
//!   diskette, `2` the program, `3` the white square with the palm — and **F**
//!   selects the object among that class's five;
//! - the **host** line `txt(host, 85, 68, 31, K, 'UI', 700, 180)` and the
//!   ordinal `txt('Tab ' + n, 86, 86, 13, K, 'UI', 400)`;
//! - the **right panel** `bevel(W − 66, 36, 52, 51, #d4d4d4)` with the
//!   recessed panel `rect(W − 60, 42, 40, 39, #e6e6e6)`, the folder
//!   `folder(W − 58, 48, 1.7, F odd ? #a1a8ec : #83cbe7)` inside it and the
//!   activity light `rect(26, 76, 5, 5, …)` below the icon.
//!
//! **F** (`styleOf`) selects the icon object and the folder tint parity;
//! **C** (`cutOf`) selects the icon class; the detail seed **D** places nothing
//! in this branch. The Atlas's folder helper is drawn over the recessed panel,
//! and the icon's `desktopIcon` bank is the fixed `computer` helper's `B = 0`.
//!
//! Motion: only the 5 × 5 activity light blinks under the icon, at
//! `Math.sin(4t) > 0 ? #54ee84 : #165922` — four radians a second, lit while
//! the sine is positive. The rest frame `t = 0` is the dark `#165922` state, so
//! a plate that may not animate (ID-05, MT-02) still shows the device and its
//! unlit light, and the folded tab never draws a light and never reads a clock.
//!
//! The folded tab is the Atlas's 172 × 32 rolled-up title strip: field, 1 px
//! outline, inner rail, six paired rules `rect(29, 8 + 3j, W − 58, 1, L)` /
//! `rect(29, 9 + 3j, W − 58, 1, V)`, the title box `rect((W − 107) / 2, 3,
//! 107, 24)`, the left icon square `rect(2, 2, 29, 28)` with
//! `computer(4, 4, 1, true)` inside it, the trailing shade square
//! `titleSquare(W − 22, 8)` with `rect(W − 20, 11, 11, 3, K)` and the centred
//! title `ctr(key, W / 2, 21, 13, K, 'UI', 107 − 5)`. The app's folded tab is
//! the shared 148 × 32 geometry (112..240 wide), so the strip's own units are
//! scaled into the app's tab: the left icon box is the 26 px art box at the
//! tab's 8 px inset, the trailing 15-unit shade square is reserved with a 5 px
//! gap, the title is centred between those two controls and capped at the
//! Atlas 107 units, and the shared line (initials, host, ordinal and code) is
//! painted there. The tab keeps square corners (`.badge.retro`).
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 0`:
//!
//! - in **Full colour** every fixed colour is remapped by `enamel`: `#ffffff`
//!   becomes the dyed white `mix(dye, white, .83)`, and every other colour is
//!   mixed `strength > 38 ? .84 : .42` toward the tone body
//!   `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)` where
//!   `v = (.28R + .55G + .17B) / 255` and `strength = max − min`. That is the
//!   "tint the platinum rails, recessed panel and folder using the session
//!   dye" of PRD §61;
//! - in **Mono** and **Tinted** the Atlas maps each fixed colour's tonal value
//!   through its inline pivot-.48 lightened/darkened `tab` ramp; this module uses the shared VS-06 ramps
//!   ([`windowshade::inks::mode_stop`](inks::mode_stop)) for each fixed stop
//!   and the mapped dye mixed 86% toward white for the pale stock
//!   ([`MODE_STOCK_SHARE`]), as Float and Primary map their pale stock, so a
//!   monochrome plate carries no hue and a tinted one stays on its hue.
//!
//! The plate is a pale study in both themes (`Field::Pale`): the raw field is
//! [`PLATINUM`] mapped through the branch, and the shared [`Reading`] applies
//! AX-02's backdrop-first floors to it and to the words, edge, dye and
//! contour.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **Branch placement.** The issue card calls treatment 36 a `volumeArt`
//!   branch at `ix = 20` (PRD §61 itself never names `volumeArt`); the Atlas's
//!   `vintageArt` dispatch (`k >= 35`) and its
//!   `vintage[0]` row make it the first vintage study (`i = 0`). This module
//!   follows the Atlas. The PRD's "compare the stacked pages and drive rack"
//!   has no counterpart in the Atlas `i = 0` branch, so it is not painted.
//! - **AX-02 contrast floors.** The Atlas's dark outlines can fall below the
//!   shared 3:1 graphic floor under a dark tint or mono ramp, so
//!   [`inks::outline_ink`], [`inks::shadow_ink`] and [`inks::control_ink`]
//!   hold the Atlas `K`, `Z` and `#444444` inks to
//!   [`GRAPHIC_CONTRAST`](super::palette::GRAPHIC_CONTRAST) over the reading's ground
//!   before painting. Those are the device, control, folder and bevel
//!   outlines; the platinum rails, highlights, fills, folder and device
//!   interior colours are the branch's own mapped stops, as Confetti paints
//!   its pastel stops. Text, muted, edge and dye floors come from the shared
//!   [`Reading`], and the painted field is the reading's ground after its
//!   backdrop-first pass rather than the raw square's `#cecece` enamel.
//! - **Text path.** The Atlas sets the project in its `'UI'` face, the host in
//!   bold `'UI'` and `'Tab ' + n` in regular `'UI'`, all in `K`. The app draws
//!   the project in the configured project face at [`PROJECT_SCALE`]
//!   (`16 / 13` times the body, semibold), the oversized host in the
//!   configured mono face at [`HOST_SCALE`] (`31 / 13` times the body) and the
//!   ordinal in the configured mono face at the body size through the shared
//!   role map — `Role::Host` quieter than `Role::Ordinal` — rather than the
//!   Atlas `K`. The model's `#n` ordinal replaces `'Tab ' + n`, the expanded
//!   plate prints no `Role::Code` (as Afterimage and Palace do), and the
//!   folded tab prints the whole shared line including the code.
//! - **Text room.** The project is fitted into the Atlas's 123-unit title
//!   maximum (`tw − 5`, [`PROJECT_MAX_WIDTH`]) and centred in the 128-unit
//!   title box; the host is fitted to its 180-unit Atlas maximum
//!   ([`HOST_MAX_WIDTH`]) and starts at x = 85 with the ordinal one unit in
//!   at x = 86 ([`MONO_INDENT`]); the folded tab's line is fitted to the
//!   centred 107-unit title column between the icon and the reserved shade
//!   square ([`TAB_TITLE_MAX`]).
//! - **Vertical text and growth.** At 200% text the title bar grows to hold
//!   the project line and the sheet grows with [`plate_height`], so the host
//!   and ordinal column keeps its [`LINE_GAP`] and [`V_PAD`] inside the raised
//!   sheet (AX-02); the icon, panel, folder and shade keep the Atlas
//!   coordinates from the plate's top.
//! - **Tab mini-canvas units.** The Atlas mini strip is 172 × 32; the app's
//!   folded tab is the shared 148 × 32 geometry (112..240 wide), so the
//!   branch's strip units are the tab's own logical pixels: the 24-unit icon
//!   is scaled into the 26 px art box at the leading inset, the 15-unit shade
//!   square is reserved with a 5 px gap before the title column, and the
//!   title column is the available width capped at 107 units.
//! - **Alpha and gradients.** The branch's one gradient is the title square's
//!   diagonal `V → #e9e9e9`; GPUI 0.3 paints it as a 135° two-stop linear
//!   gradient on the square's bounds. The branch uses no alpha suffixes.
//! - **Plate outline and shadow.** The Atlas's `.retro.t35` carries
//!   `box-shadow: 2px 2px #252525`; like Float's identical `.folio.t30` note,
//!   that drop shadow is not painted, and the plate's outer 1 px outline is
//!   the shared `Reading::edge` (VS-05 second ink) through `badge.border_1()`
//!   rather than the Atlas `edge(0, 0, W, H, K)`.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the window, its controls, the icon, folder and light —
/// lives beside this file in `paint.rs`, and the branch's inks in `inks.rs`,
/// so the model here holds no GPUI type.
mod inks;
mod paint;

pub(crate) use inks::*;
pub(crate) use paint::body;

mod shapes;
pub(crate) use shapes::*;

/// The treatment ID WindowShade draws (PRD §61).
pub(crate) const TREATMENT: u8 = 36;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project at 16 px and the `'Tab ' + n` line at 13 px
/// (`ctr(project, W / 2, 20, 16, 'UI', …)` and
/// `txt('Tab ' + n, 86, 86, 13, 'UI', 400)`), so the body is the 13 px line.
pub(crate) const PROJECT_SIZE: f32 = 16.;
pub(crate) const LINE_SIZE: f32 = 13.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 31 px against the 13 px ordinal line, [`HOST_SCALE`] times
/// the body (`txt(host, 85, 68, 31, 'UI', 700, 180)`).
pub(crate) const HOST_SIZE: f32 = 31.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The Atlas host and ordinal baselines on the 102-unit plate: 68 and 86, 18
/// units apart, so the 13 px ordinal line leaves a [`LINE_GAP`] of 5 between
/// the two line boxes.
pub(crate) const HOST_BASELINE: f32 = 68.;
pub(crate) const ORDINAL_BASELINE: f32 = 86.;
pub(crate) const BASELINE_SPAN: f32 = ORDINAL_BASELINE - HOST_BASELINE;
pub(crate) const LINE_GAP: f32 = BASELINE_SPAN - LINE_SIZE;

/// The Atlas host's leading x and the ordinal's one-unit indent
/// (`txt(host, 85, 68, …)` and `txt('Tab ' + n, 86, 86, …)`).
pub(crate) const HOST_LEAD: f32 = 85.;
pub(crate) const MONO_LEAD: f32 = 86.;
pub(crate) const MONO_INDENT: f32 = MONO_LEAD - HOST_LEAD;

/// The Atlas host's 180 px maximum (`txt(host, …, 180)`) and the 31 px host's
/// 180-unit room, which the measure step fits the oversized host to.
pub(crate) const HOST_MAX_WIDTH: f32 = 180.;

/// The centred project column: the title box `rect((W − 128) / 2, 3, 128, 24)`
/// with the Atlas text maximum `tw − 5 = 123` inside it.
pub(crate) const TITLE_WIDTH: f32 = 128.;
pub(crate) const PROJECT_MAX_WIDTH: f32 = 123.;
pub(crate) const TEXT_CENTRE_X: f32 = PLATE_WIDTH / 2.;
pub(crate) const TEXT_LEAD: f32 = TEXT_CENTRE_X - PROJECT_MAX_WIDTH / 2.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_CENTRE_X - PROJECT_MAX_WIDTH / 2.;

/// The title box's Atlas vertical span `y = 3..27` inside the 28-unit title
/// bar, its 3-unit top pad for a grown title bar, and the six paired rule rows
/// starting at y = 6.
pub(crate) const TITLE_BAR: f32 = 28.;
pub(crate) const TITLE_TOP: f32 = 3.;
pub(crate) const TITLE_PAD: f32 = 3.;
pub(crate) const TITLE_BOX_HEIGHT: f32 = 24.;
pub(crate) const STRIPE_TOP: f32 = 6.;
pub(crate) const STRIPE_COUNT: usize = 6;
pub(crate) const STRIPE_PITCH: f32 = 3.;
pub(crate) const STRIPE_SIDE: f32 = 29.;
pub(crate) const STRIPE_FULL: f32 = 58.;

/// The two 15-unit window controls at `(7, 6)` and `(W − 22, 6)`, the shade
/// bar `rect(W − 20, 9, 11, 3, K)` inside the trailing one.
pub(crate) const CONTROL_SIZE: f32 = 15.;
pub(crate) const CONTROL_LEFT: f32 = 7.;
pub(crate) const CONTROL_TRAIL_RIGHT: f32 = 22.;
pub(crate) const CONTROL_TOP: f32 = 6.;
pub(crate) const SHADE_WIDTH: f32 = 11.;
pub(crate) const SHADE_HEIGHT: f32 = 3.;
pub(crate) const SHADE_TOP: f32 = 3.;

/// The raised sheet `bevel(5, 28, W − 10, H − 33, L, true)`: its 5-unit side
/// and bottom margins and its 2-unit bevel.
pub(crate) const SHEET_MARGIN: f32 = 5.;
#[cfg(test)]
pub(crate) const SHEET_BEVEL: f32 = 2.;

/// The padding the grown plate keeps above and below its host and ordinal
/// column inside the sheet (AX-02): 10 px at the sheet's 69-unit inner height
/// leaves exactly the 49-unit host, gap and ordinal column at the body.
pub(crate) const V_PAD: f32 = 10.;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// WindowShade's expanded plate: 342 × 102, square corners
/// (`.badge.retro { border-radius: 0 }`), with the centred 123-unit project
/// column and no mark beside the text, because the window is the plate's own
/// canvas. The width is fixed, so the narrowest and widest plates are one.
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

/// WindowShade's folded tab: 32 px tall, square corners (`.badge.retro` set
/// `border-radius: 0`), with the 26 px icon box at the leading inset, the
/// trailing shade square reserved and the centred title capped at 107 units
/// between them.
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
/// (`vintage[0]` has `[342, 102]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 342.;
pub(crate) const PLATE_HEIGHT: f32 = 102.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 172 × 32 rolled-up mini strip and the 28-unit icon box the mini
/// `computer(4, 4, 1, true)` is drawn in.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
pub(crate) const MINI_BOX: f32 = 28.;

/// The folded tab's centred title: its 107-unit Atlas maximum (`tw = 107` for
/// the mini strip), the 15-unit shade square's 17-unit outer edge and the
/// 5-unit gap between the title column and that square.
pub(crate) const TAB_TITLE_MAX: f32 = 107.;
pub(crate) const TAB_SHADE_OUTER: f32 = 17.;
pub(crate) const TAB_SHADE_GAP: f32 = 5.;

/// The trailing room the folded tab keeps past `2 · inset + mark + mark_gap`
/// for its shade square and gap: `17 + 5 = 22`.
pub(crate) const TAB_TRAIL: f32 = TAB_SHADE_OUTER + TAB_SHADE_GAP;

/// The icon square and folder geometry inside the raised sheet: the icon at
/// `computer(14, 35, 2.34)`, the right panel `bevel(W − 66, 36, 52, 51,
/// #d4d4d4)`, its recessed panel `rect(W − 60, 42, 40, 39, #e6e6e6)` and the
/// folder `folder(W − 58, 48, 1.7, …)`.
pub(crate) const ICON_ORIGIN: (f32, f32) = (14., 35.);
pub(crate) const ICON_SCALE: f32 = 2.34;
pub(crate) const PANEL_RIGHT: f32 = 66.;
pub(crate) const PANEL_TOP: f32 = 36.;
pub(crate) const PANEL_WIDTH: f32 = 52.;
pub(crate) const PANEL_HEIGHT: f32 = 51.;
pub(crate) const RECESS_RIGHT: f32 = 60.;
pub(crate) const RECESS_TOP: f32 = 42.;
pub(crate) const RECESS_WIDTH: f32 = 40.;
pub(crate) const RECESS_HEIGHT: f32 = 39.;
pub(crate) const FOLDER_RIGHT: f32 = 58.;
pub(crate) const FOLDER_TOP: f32 = 48.;
pub(crate) const FOLDER_SCALE: f32 = 1.7;

/// The 5 × 5 activity light `rect(26, 76, 5, 5, …)` below the icon and its
/// blink rate: `Math.sin(t * 4)` in radians a second.
pub(crate) const LIGHT_X: f32 = 26.;
pub(crate) const LIGHT_Y: f32 = 76.;
pub(crate) const LIGHT_SIZE: f32 = 5.;
pub(crate) const LIGHT_RATE: f64 = 4.;

/// The Atlas mini icon `computer(4, 4, 1, true)` inside the 28-unit box.
pub(crate) const MINI_ICON: (f32, f32) = (4., 4.);

/// The Atlas `vintageArt` fixed inks for `i = 0`, before the branch's
/// `enamel` or mode mapping: `K`, `Z`, `L`, `G`, `V`, the platinum field, the
/// panel's `#d4d4d4`, the recessed `#e6e6e6`, the bevel's `#dfdfdf`/`#e3e3e3`,
/// the control `#444444`, the title gradient's `#e9e9e9`, the two folder
/// tints, the activity light's on/off greens and the icon-family colours.
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;
pub(crate) const SILVER: u32 = 0x00C0_C0C0;
pub(crate) const GREY: u32 = 0x0080_8080;
pub(crate) const PLATINUM: u32 = 0x00CE_CECE;
pub(crate) const PANEL: u32 = 0x00D4_D4D4;
pub(crate) const SHEET: u32 = 0x00E6_E6E6;
pub(crate) const BEVEL_LIGHT: u32 = 0x00DF_DFDF;
pub(crate) const BEVEL_SHADE: u32 = 0x00E3_E3E3;
pub(crate) const CONTROL: u32 = 0x0044_4444;
pub(crate) const TITLE_HI: u32 = 0x00E9_E9E9;
pub(crate) const FOLDER_BLUE: u32 = 0x0083_CBE7;
pub(crate) const FOLDER_LILAC: u32 = 0x00A1_A8EC;
pub(crate) const LEAF: u32 = 0x0054_EE84;
pub(crate) const LEAF_OFF: u32 = 0x0016_5922;

/// The five desktop-object colours per icon class: the computer bodies,
/// screens, the power LED, the program's green/navy details and the palm's
/// muted green.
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
pub(crate) const YELLOW: u32 = 0x00FF_CF26;
pub(crate) const PROGRAM_GREEN: u32 = 0x0034_6746;
pub(crate) const PROGRAM_NAV: u32 = 0x0026_4A86;
pub(crate) const PALM_GREEN: u32 = 0x0095_AE73;

/// The share Mono and Tinted mix the mapped dye toward white for the pale
/// stock, as Float and Primary map their pale stock (VS-06).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// How much the Atlas `enamel` mixes the raw `#ffffff` toward the dye
/// (`mix(dye, white, .83)` for `i = 0`).
pub(crate) const WHITE_DYE_SHARE: f32 = 0.83;
/// How much the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 0`
/// is below the `i >= 20` `.56` branch).
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_STRENGTH: u32 = 38;
/// The share the Atlas `rawcomputer` mixes into a body for its highlight and
/// shadow: `mix(a, white, .47)` and `mix(a, black, .51)`.
pub(crate) const COMPUTER_HIGHLIGHT_SHARE: f32 = 0.47;
pub(crate) const COMPUTER_SHADOW_SHARE: f32 = 0.51;

/// When this process first drew a WindowShade plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The activity light's blink in seconds: zero where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which draws no light, and the elapsed
/// seconds otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// Whether the activity light is lit at `elapsed` seconds:
/// `Math.sin(4t) > 0`. The rest frame `t = 0` is unlit, keeping the device
/// visible.
pub(crate) fn light_on(elapsed: f64) -> bool {
    (elapsed * LIGHT_RATE).sin() > 0.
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
    /// The expanded plate's frame: the plate's own 342 × 102 sheet at one unit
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

    /// The folded tab's frame: the Atlas's 28-unit icon box drawn into the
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
