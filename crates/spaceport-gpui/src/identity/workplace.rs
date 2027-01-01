// ABOUTME: Workplace's art (Atlas vintageArt i = 6, treatment 42): the 370 × 118 OS/2 Warp 3 notebook, its violet title bar, index tabs, binding, desktop icon and bobbing pointer.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the notebook furniture, the icon families, the shapes and the clock.

//! Treatment 42, Workplace (D4.42): a 370 × 118 px plate with square corners
//! (Atlas `.badge.retro { border-radius: 0 }`), drawn in the Atlas's own canvas
//! at the plate's own size (`vintageArt`, `vintage[6] = ['Workplace', 'OS/2 Warp
//! 3', …, 370, 118]`, `k = 41`, so the canvas is 370 × 118 with no stretch).
//! The treatment's `k` is `treatment − 1 = 41` and its CSS class is `t41`; the
//! Atlas dispatches `k >= 35` to its vintage studies, so treatment 42 is
//! `vintage[6]` (`i = k − 35 = 6`), the same bank WindowShade (36) uses.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **window chassis**: `bevel(0, 0, W, H, #cccccc)`, the field and its
//!   outer `L`/`Z` and inner `#dfdfdf`/`V` rails;
//! - the **violet title bar** `rect(4, 4, W − 8, tab, #622573)`, the raised left
//!   system button `bevel(4, 4, 22, tab, #cccccc)` with its `rect(9, glyph_y, 12,
//!   3, K)` bar, and two title buttons at `x = W − 25 − 22j` — the close button
//!   `edge(x + 6, …, 10, 10, K)` and the square `rect(x + 8, …, 5, 4, K)`;
//! - the **notebook** `bevel(7, nb_top, W − 15, nb_height, #cccccc, true)` with
//!   the paper `rect(26, page_top, 287, page_height, #fffcec)` and its `V`
//!   outline;
//! - the **three index tabs** `rect(313, q, 43, 22, INDEX[x])` outlined in `V`
//!   at `q = page_top + 2 + 23x` in yellow, ice and pink, each labelled
//!   `Host`/`Tab`/`ID`;
//! - the **binding**: seven rows from `page_top + 5` to `page_top +
//!   page_height − 1` every 10 units, each a punched hole `rect(28, y, 7, 6, K)`
//!   over a ring `bevel(16, y, 17, 5, #c0c0c0)`;
//! - the **desktop icon** `computer(245, page_top + 7, 2.38)` (Atlas
//!   `desktopIcon` bank `B = 0`): **C** selects the icon class — `0` the compact
//!   computer, `1` the diskette, `2` the program, `3` the white square with the
//!   palm — and **F** selects the object among that class's five;
//! - the **pointer** `shape([[304, y], [310, y + 4], [304, y + 8]], #622573)`
//!   with `y = 44 + round(3 · sin(2 · elapsed))`.
//!
//! The **project** line sits left at x = 32 inside the title bar in the
//! configured project face at 15/14 the body, semibold, elided to the Atlas
//! 250-unit maximum; the **host** is printed on the paper at x = 52 in the
//! configured mono face at 30/14 the body, fitted to a 186-unit column that
//! keeps it clear of the icon; the model's `#n` **ordinal** sits below it at
//! x = 54 in the body size. The Atlas's static `'  –  Settings'` title suffix
//! names no fact of the session and is not painted: the project is printed
//! alone in the full 250-unit room. The three index-tab labels are Atlas
//! chrome and stay as static `Host`/`Tab`/`ID` text nodes above the canvas,
//! each centred in its own tab box; the badge's accessible name stays the
//! model's.
//!
//! Motion: only the pointer triangle bobs, `y = 44 + round(3 · sin(2t))` at
//! 2 radians a second. The rest frame `t = 0` is y = 44, so a plate that may
//! not animate (ID-05, MT-02) stands still, and the folded tab draws no pointer
//! and never reads a clock. The binding and the index tabs never move.
//!
//! The folded tab keeps the shared 148 × 32 geometry (112..240 wide): its field
//! bevel, the violet title bar `rect(4, 4, W − 8, H − 8)`, the raised left
//! system button `bevel(inset, 4, 22, H − 8)` holding the mini icon
//! `computer(5, 6, 0.87)` in the Atlas's `Frame::tab` coordinates, and the right
//! title button `bevel(W − inset − 21, 4, 21, H − 8)` with its close edge. The
//! shared line (initials, host, ordinal and code) is painted in the title
//! column between the two controls, capped at the Atlas 115 units.
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 6`:
//!
//! - in **Full colour** every fixed colour is remapped by `enamel` with the
//!   general formula (no `#ffffff` or `#000080` special, which belong to other
//!   vintage rows): `strength > 38 ? .84 : .42` toward the tone body
//!   `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)` where
//!   `v = (.28R + .55G + .17B) / 255` and `strength = max − min`;
//! - in **Mono** and **Tinted** each fixed colour takes the shared VS-06 ramp
//!   ([`inks::mode_stop`](inks::mode_stop)) and the pale stock is the mapped
//!   dye mixed 86% toward white ([`MODE_STOCK_SHARE`]), as Float, Primary and
//!   WindowShade map theirs.
//!
//! The plate is a pale study in both themes (`Field::Pale`): the raw chassis is
//! [`CHASSIS`] mapped through the branch, and the shared [`Reading`] applies
//! AX-02's backdrop-first floors to it and to the words, edge, dye and contour.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **Card vs Atlas.** None of substance: `B = 0`, the icon at (245, 42) ×
//!   2.38, the three index tabs with their labels and the folded icon at 0.87×
//!   all match `vintageArt` `i = 6` (`i = k − 35 = 6` because the Atlas
//!   dispatches `k >= 35` to `vintageArt`).
//! - **AX-02 contrast floors.** [`inks::outline_ink`] and
//!   [`inks::shadow_ink`] hold the Atlas `INK` (`K`) and `BLACK` (`Z`) to
//!   [`GRAPHIC_CONTRAST`](super::palette::GRAPHIC_CONTRAST) over the reading's
//!   ground; the title is held over the violet bar, the host and ordinal over
//!   the paper, the index labels over their own tab stock and the folded line
//!   over the bar, all at `TEXT_CONTRAST`. Text, muted, edge and dye floors
//!   come from the shared [`Reading`], and the painted field is the reading's
//!   ground after its backdrop-first pass, not the raw `#cccccc` enamel. The
//!   rails, the violet bar, the paper, the three index stocks, the ring
//!   `#c0c0c0` and the icon interiors are the branch's mapped stops
//!   (decoration).
//! - **Text path.** The app draws the project in the configured project face
//!   (semibold) and the host, ordinal and folded line in the configured mono
//!   face instead of the Atlas `'UI'` face and `K`; the model's `#n` replaces
//!   `'Tab ' + n`; the folded line also carries `Role::Code`; the expanded
//!   plate prints no code (as WindowShade and Afterimage do); the Atlas static
//!   `'  –  Settings'` title suffix is not painted, so the project takes the
//!   whole 250-unit room; the three index-tab labels `Host`/`Tab`/`ID` are
//!   painted as static Atlas chrome because the card requires them (English
//!   literals, [`INDEX_LABELS`]; identity modules are not `// i18n: migrated`).
//! - **Title geometry.** The project line is centred vertically in the
//!   (possibly grown) title bar at `top = 4 + (tab − size) / 2` (Atlas baseline
//!   20); the system-button glyph and the two title-button glyphs centre
//!   vertically with the bar (`glyph_y = 4 + (tab − 3) / 2`, button glyphs
//!   `4 + (tab − 10) / 2` and `4 + (tab − 4) / 2`) rather than at fixed Atlas
//!   y — at `tab = 21` they are 13, 9.5 and 12.5 against the Atlas 13, 10 and
//!   14.
//! - **Vertical growth (AX-02).** The title bar grows with
//!   `project_size + 2 · TITLE_PAD`, the paper with the host/ordinal column
//!   ([`page_height`]), the notebook bevel with the paper and the plate with
//!   [`plate_height`]; the index tabs, binding and icon move with `page_top`,
//!   the binding repeating every 10 units to `page_top + page_height − 1`.
//! - **Gradients and alpha.** None in this branch.
//! - **Shadow.** `.badge.retro`'s `box-shadow: 0 4px 10px #12131d33` is not
//!   painted; the plate's outline is the canvas's own bevel rails (the outer
//!   rail clips under the badge's 1 px `Reading::edge` border) and the badge
//!   keeps `border_1` + `ground`, as WindowShade does.
//! - **Fold.** The app keeps the shared 148 × 32 (112..240) tab; the Atlas
//!   172 × 32 mini's units map 1:1 into the tab pixels with the right title
//!   button anchored at the inset (`TAB_TRAIL = 21`), the raised system button
//!   at the 8 px inset (22 wide, `height − 8` tall), the icon `computer(5, 6,
//!   .87)` in the button box and the compact key capped at 115 units.
//! - **Stacking.** The words (project, host, ordinal and the three index
//!   labels) are text nodes above the canvas, so the canvas never overprints
//!   them (the Atlas draws the icon after the host and ordinal strings).
//! - **Motion.** Only the violet pointer triangle bobs,
//!   `y = 44 + round(3 · sin(2t))` at 2 rad/s, rest frame `t = 0` → y = 44; the
//!   folded tab never reads a clock; the binding and index tabs never move;
//!   `identity_spinning` is true only on the expanded plate with art under a
//!   working agent.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the notebook page, its title bar, index tabs, binding,
/// icon and pointer — lives beside this file in `paint.rs`, and the branch's
/// inks in `inks.rs`, so the model here holds no GPUI type.
mod inks;
mod paint;

pub(crate) use inks::*;
pub(crate) use paint::body;

mod shapes;
pub(crate) use shapes::*;

/// The treatment ID Workplace draws (D4.42).
pub(crate) const TREATMENT: u8 = 42;

/// The size the ordinal line is shaped at, against the body's `text_size`:
/// the Atlas prints `txt('Tab ' + n, 54, 94, 14, …)`, so the body is the 14 px
/// line and every other face is scaled from it.
pub(crate) const LINE_SIZE: f32 = 14.;
/// The Atlas host's 30 px against the 14 px line (`txt(host, 52, 74, 30, …)`).
pub(crate) const HOST_SIZE: f32 = 30.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;
/// The Atlas project's 15 px against the 14 px line (`txt(project + '  –  Settings',
/// 32, 20, 15, …)`).
pub(crate) const TITLE_SIZE: f32 = 15.;
pub(crate) const PROJECT_SCALE: f32 = TITLE_SIZE / LINE_SIZE;
/// The Atlas index-tab label's 12 px against the 14 px line
/// (`ctr(['Host','Tab','ID'][x], 334, q + 15, 12, K)`).
pub(crate) const INDEX_LABEL_SIZE: f32 = 12.;
pub(crate) const INDEX_LABEL_SCALE: f32 = INDEX_LABEL_SIZE / LINE_SIZE;

/// The plate the vintage art draws in: the canvas is the plate's own size
/// (`vintage[6]` has `[370, 118]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 370.;
pub(crate) const PLATE_HEIGHT: f32 = 118.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The title bar `rect(4, 4, W − 8, tab, #622573)` and the system button's
/// 4-unit top/left inset, its 22-unit width and the glyph bar inside it
/// (`rect(9, glyph_y, 12, 3, K)`).
pub(crate) const BAR_INSET: f32 = 4.;
pub(crate) const SYSTEM_WIDTH: f32 = 22.;
pub(crate) const SYSTEM_GLYPH_X: f32 = 9.;
pub(crate) const SYSTEM_GLYPH_WIDTH: f32 = 12.;
pub(crate) const SYSTEM_GLYPH_HEIGHT: f32 = 3.;

/// The Atlas 21-unit title bar, or the project line plus the 3-unit pads when
/// 200% text outgrows it (AX-02).
pub(crate) const TITLE_BAR: f32 = 21.;
pub(crate) const TITLE_PAD: f32 = 3.;

/// The two 21-unit title buttons at `x = W − 25 − 22j` (`j = 0, 1`): the close
/// button's `edge(x + 6, …, 10, 10, K)` and the square's `rect(x + 8, …, 5, 4,
/// K)`.
pub(crate) const TITLE_BUTTON_END: f32 = 25.;
pub(crate) const TITLE_BUTTON_PITCH: f32 = 22.;
pub(crate) const TITLE_BUTTON_WIDTH: f32 = 21.;
pub(crate) const TITLE_BUTTON_COUNT: usize = 2;
pub(crate) const CLOSE_GLYPH_OFFSET: f32 = 6.;
pub(crate) const CLOSE_GLYPH_SIZE: f32 = 10.;
pub(crate) const SQUARE_GLYPH_X: f32 = 8.;
pub(crate) const SQUARE_GLYPH_WIDTH: f32 = 5.;
pub(crate) const SQUARE_GLYPH_HEIGHT: f32 = 4.;

/// The project line's left lead (`txt(…, 32, 20, 15, …)`) and the Atlas
/// 250-unit text maximum, centred in the plate's own trailing room:
/// `TEXT_LEAD = 32`, `TEXT_TRAIL = 370 − 32 − 250 = 88`.
pub(crate) const TITLE_LEAD: f32 = 32.;
pub(crate) const PROJECT_MAX_WIDTH: f32 = 250.;
pub(crate) const TEXT_LEAD: f32 = TITLE_LEAD;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - PROJECT_MAX_WIDTH;

/// The Atlas host's leading x and its 186-unit fit column (the Atlas sets no
/// maximum; 186 keeps the 30-unit host 8 px clear of the icon at x ≈ 246).
pub(crate) const HOST_LEAD: f32 = 52.;
pub(crate) const HOST_MAX_WIDTH: f32 = 186.;

/// The ordinal's leading x and the 20-unit baseline span from the host's 74 to
/// the ordinal's 94, which leaves a 6-unit [`LINE_GAP`] at the 14 px body.
pub(crate) const ORDINAL_LEAD: f32 = 54.;
pub(crate) const BASELINE_SPAN: f32 = 20.;
pub(crate) const LINE_GAP: f32 = BASELINE_SPAN - LINE_SIZE;

/// The notebook page: the paper `rect(26, page_top, 287, page_height, #fffcec)`
/// inside the sunken notebook bevel `bevel(7, nb_top, W − 15, nb_height,
/// #cccccc, true)`, 9 units below the title bar, 5 units below the bevel's top
/// and with a 6-unit foot to the bevel's bottom (`nb_height = page_height +
/// 11`), whose bottom sits 7 units above the plate's.
pub(crate) const PAGE_LEAD: f32 = 26.;
pub(crate) const PAGE_WIDTH: f32 = 287.;
pub(crate) const PAGE_HEIGHT: f32 = 70.;
pub(crate) const PAGE_TOP_GAP: f32 = 5.;
pub(crate) const PAGE_FOOT: f32 = 6.;
pub(crate) const NOTEBOOK_SIDE: f32 = 7.;
pub(crate) const NOTEBOOK_RIGHT: f32 = 8.;
pub(crate) const NOTEBOOK_GAP: f32 = 9.;
pub(crate) const PLATE_MARGIN: f32 = 7.;

/// The padding the grown plate keeps above and below its host and ordinal
/// column inside the paper (AX-02): 10 px leaves exactly the 30 + 6 + 14
/// column at the body.
pub(crate) const V_PAD: f32 = 10.;

/// The three index tabs `rect(313, q, 43, 22, INDEX[x])` at `q = page_top + 2
/// + 23x`, their Atlas stocks and their static labels.
pub(crate) const INDEX_X: f32 = 313.;
pub(crate) const INDEX_TOP_GAP: f32 = 2.;
pub(crate) const INDEX_PITCH: f32 = 23.;
pub(crate) const INDEX_WIDTH: f32 = 43.;
pub(crate) const INDEX_HEIGHT: f32 = 22.;
pub(crate) const INDEX_LABELS: [&str; 3] = ["Host", "Tab", "ID"];

/// The binding: a hole `rect(28, y, 7, 6, K)` over a ring `bevel(16, y, 17, 5,
/// #c0c0c0)`, from `page_top + 5` to `page_top + page_height − 1` every 10
/// units.
pub(crate) const BINDING_HOLE_X: f32 = 28.;
pub(crate) const BINDING_HOLE_WIDTH: f32 = 7.;
pub(crate) const BINDING_HOLE_HEIGHT: f32 = 6.;
pub(crate) const BINDING_RING_X: f32 = 16.;
pub(crate) const BINDING_RING_WIDTH: f32 = 17.;
pub(crate) const BINDING_RING_HEIGHT: f32 = 5.;
pub(crate) const BINDING_PITCH: f32 = 10.;
pub(crate) const BINDING_TOP_GAP: f32 = 5.;
pub(crate) const BINDING_FOOT: f32 = 1.;

/// The desktop icon `computer(245, page_top + 7, 2.38)`: the Atlas body anchor
/// (245, 42), its 7-unit inset inside the paper and its 2.38 scale.
pub(crate) const ICON_ORIGIN: (f32, f32) = (245., 42.);
pub(crate) const ICON_TOP_GAP: f32 = 7.;
pub(crate) const ICON_SCALE: f32 = 2.38;

/// The violet motion pointer `shape([[304, y], [310, y + 4], [304, y + 8]],
/// #622573)`: its body at x = 304, its tip at x = 310, its 8-unit height, its
/// rest y = 44 and the 3-unit swing at 2 rad/s.
pub(crate) const POINTER_X: f32 = 304.;
pub(crate) const POINTER_TIP_X: f32 = 310.;
pub(crate) const POINTER_HEIGHT: f32 = 8.;
pub(crate) const POINTER_Y: f32 = 44.;
pub(crate) const POINTER_SWING: f64 = 3.;
pub(crate) const POINTER_RATE: f64 = 2.;

/// The folded tab's title column: its Atlas 115-unit maximum
/// (`txt(key, 32, 21, 13, L, 'UI', 700, 115)`), the 21-unit right title
/// button's trailing reservation (`TAB_TRAIL`), the 22-unit raised system
/// button, its 4-unit top margin and the title bar's 4-unit inset.
pub(crate) const TAB_TITLE_MAX: f32 = 115.;
pub(crate) const TAB_TRAIL: f32 = 21.;
pub(crate) const TAB_BUTTON_WIDTH: f32 = 22.;
pub(crate) const TAB_BUTTON_MARGIN: f32 = 4.;
pub(crate) const TAB_BAR_INSET: f32 = 4.;

/// The Atlas mini icon `computer(5, 6, .87)` inside the raised system button.
pub(crate) const TAB_ICON: (f32, f32) = (5., 6.);
pub(crate) const TAB_ICON_SCALE: f32 = 0.87;

/// Workplace's expanded plate: 370 × 118, square corners
/// (`.badge.retro { border-radius: 0 }`), with the 250-unit project column and
/// no mark beside the text, because the notebook is the plate's own canvas.
/// The width is fixed, so the narrowest and widest plates are one.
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

/// Workplace's folded tab: 32 px tall, square corners (`.badge.retro` set
/// `border-radius: 0`), with the 22-unit raised system button at the leading
/// inset, the 21-unit right title button reserved and the centred title capped
/// at 115 units between them.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 4.,
    height: 32.,
    inset: 8.,
    mark: 22.,
    mark_gap: 6.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The Atlas `vintageArt` fixed inks for `i = 6`, before the branch's `enamel`
/// or mode mapping: the chassis `#cccccc`, the violet title bar `#622573`, `K`,
/// `Z`, `L`, the silver ring/silver, `V`, the paper `#fffcec`, the bevel's
/// `#dfdfdf`/`#e3e3e3`, the three index stocks and the icon-family colours.
pub(crate) const CHASSIS: u32 = 0x00CC_CCCC;
pub(crate) const VIOLET: u32 = 0x0062_2573;
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;
pub(crate) const SILVER: u32 = 0x00C0_C0C0;
pub(crate) const GREY: u32 = 0x0080_8080;
pub(crate) const PAPER: u32 = 0x00FF_FCEC;
pub(crate) const BEVEL_LIGHT: u32 = 0x00DF_DFDF;
pub(crate) const BEVEL_SHADE: u32 = 0x00E3_E3E3;

/// The three index-tab stocks: yellow, ice and pink.
pub(crate) const INDEX: [u32; 3] = [0x00F9_E469, 0x0094_D9F7, 0x00E5_A5B6];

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
pub(crate) const LEAF: u32 = 0x0054_EE84;
pub(crate) const NAVY: u32 = 0x0000_0080;
pub(crate) const ICE: u32 = 0x006C_CAFE;
pub(crate) const YELLOW: u32 = 0x00FF_CF26;
pub(crate) const PROGRAM_GREEN: u32 = 0x0034_6746;
pub(crate) const PROGRAM_NAV: u32 = 0x0026_4A86;
pub(crate) const PALM_GREEN: u32 = 0x0095_AE73;

/// The share Mono and Tinted mix the mapped dye toward white for the pale
/// stock, as Float, Primary and WindowShade map their pale stock (VS-06).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// How much the Atlas general `enamel` mixes a raw colour toward its tone body:
/// `.84` for a colour whose channel strength exceeds 38, `.42` otherwise (`i =
/// 6` is below the `i >= 20` `.56` branch).
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_STRENGTH: u32 = 38;

/// The share the Atlas `rawcomputer` mixes into a body for its highlight and
/// shadow: `mix(a, white, .47)` and `mix(a, black, .51)`.
pub(crate) const COMPUTER_HIGHLIGHT_SHARE: f32 = 0.47;
pub(crate) const COMPUTER_SHADOW_SHARE: f32 = 0.51;

/// When this process first drew a Workplace plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The pointer's clock in seconds: zero where the plate may not animate (ID-05,
/// MT-02) or on the folded tab, which draws no pointer, and the elapsed seconds
/// otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// The pointer's y at `elapsed` seconds: `44 + Math.round(3 · sin(2t))`. The
/// rest frame `t = 0` is y = 44, keeping the pointer visible and still.
pub(crate) fn triangle_y(elapsed: f64) -> f32 {
    POINTER_Y + (POINTER_SWING * (elapsed * POINTER_RATE).sin()).round() as f32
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
    /// The expanded plate's frame: the plate's own 370 × 118 sheet at one unit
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

    /// The folded tab's frame: the Atlas mini's raised system button, 22 units
    /// wide, drawn into the `mark`-wide button box at one scale, with the
    /// mini's button origin (4, 4) mapping onto that box's top-left.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / TAB_BUTTON_WIDTH;
        Self {
            x: -TAB_BUTTON_MARGIN * unit,
            y: -TAB_BUTTON_MARGIN * unit,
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
/// border (D4.42).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the raised left system button at the tab's
/// leading inset, on the physical left in every locale (D4.42).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + TAB_BUTTON_MARGIN,
        metrics.mark,
        rect.height() - 2. * TAB_BUTTON_MARGIN,
    )
}

/// The folded tab's title column for a `width`-wide tab: returns `(x, width)`
/// in tab pixels, centred between the leading system button (`inset + mark +
/// mark_gap`) and the reserved trailing title button (`inset + TAB_TRAIL`),
/// and capped at the Atlas 115 units.
pub(crate) fn tab_title_box(width: f32) -> (f32, f32) {
    let left = TAB.inset + TAB.mark + TAB.mark_gap;
    let right = width - TAB.inset - TAB_TRAIL;
    let available = (right - left).max(0.);
    let title = TAB_TITLE_MAX.min(available);
    (left + (available - title) / 2., title)
}

/// The project line's shaped size: `15 / 14` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The host's shaped size: `30 / 14` times the body.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The index-tab label's shaped size: `12 / 14` times the body.
pub(crate) fn index_label_size(text_size: f32) -> f32 {
    text_size * INDEX_LABEL_SCALE
}

/// The title bar's height at `text_size`: the Atlas 21 units, or the project
/// line plus the title bar's 3-unit pads when 200% text outgrows it (AX-02).
pub(crate) fn title_height(text_size: f32) -> f32 {
    TITLE_BAR.max(project_size(text_size) + 2. * TITLE_PAD)
}

/// The paper's top at `text_size`: the title bar, the notebook's 9-unit gap
/// and the paper's 5-unit inset inside the bevel (35 at the body).
pub(crate) fn page_top(text_size: f32) -> f32 {
    title_height(text_size) + NOTEBOOK_GAP + PAGE_TOP_GAP
}

/// The paper's height at `text_size`: the 70-unit Atlas page, or the host,
/// gap and ordinal column with its [`V_PAD`] above and below when larger text
/// outgrows it (AX-02).
pub(crate) fn page_height(text_size: f32) -> f32 {
    let content = host_size(text_size) + LINE_GAP + text_size;
    PAGE_HEIGHT.max(content + 2. * V_PAD)
}

/// The expanded plate's height at `text_size`: the 118-unit Atlas plate, or the
/// title bar, the notebook gap, the paper with its 11-unit bevel margins and
/// the plate's 7-unit bottom margin when larger text outgrows it (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    let tab = title_height(text_size);
    let nb_top = tab + NOTEBOOK_GAP;
    let nb_height = page_height(text_size) + PAGE_TOP_GAP + PAGE_FOOT;
    PLATE_HEIGHT.max(nb_top + nb_height + PLATE_MARGIN)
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
