// ABOUTME: Inspector's art (Atlas vintageArt i = 8, treatment 44): the 345 × 98 NeXTSTEP inspector, its application tile, desktop icon, recess, white host plate and status light.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the icon families, the shapes and the clock.

//! Treatment 44, Inspector (Atlas `vintageArt` `i = 8`, `k = 43`): a 345 × 98
//! plate with square corners (Atlas `.badge.retro { border-radius: 0 }`), drawn
//! in the Atlas's own canvas at the plate's own size (`vintage[8] =
//! ['Inspector', 'NeXTSTEP', …, 345, 98]`, `k = 43`, so the canvas is 345 × 98
//! with no stretch). The treatment's `k` is `treatment − 1 = 43` and its CSS
//! class is `t43`; the Atlas dispatches `k >= 35` to its vintage studies, so
//! treatment 44 is `vintage[8]` (`i = k − 35 = 8`).
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **black inspector panel** `rect(89, 0, W − 89, H, #101010)` with its
//!   inner `#7a7a7a`/`#000000` rail at `rail(90, 1, W − 91, H − 2, …)`;
//! - the **application tile** `bevel(0, 8, 80, 80, #aaaaaa)` and its 2-unit
//!   inner rail `rail(2, 10, 76, 76, L, #535353, 2)`;
//! - the **desktop icon** `computer(8, 14, 2.7)` (`desktopIcon(0, 40.4, 46.4,
//!   2.7·1.07)`), whose **C** selects the class — `0` the compact computer, `1`
//!   the diskette, `2` the program, `3` the white square with the palm — and
//!   whose **F** selects the object among that class's five;
//! - the **close box** `bevel(W − 21, 5, 16, 16, #c0c0c0)` and its `xmark(W −
//!   18, 9, K)` (16 tiny 2 × 1 rects);
//! - the **right recess** `bevel(91, 26, W − 93, H − 28, #aaaaaa)` and the
//!   recessed **white host plate** `bevel(100, 35, 192, 52, L, true)`;
//! - the **status light** `rect(10 + 8 · step, 80, 6, 3, #ffcf26)` stepping
//!   along the tile's base, where `step = floor(t · 5) mod 8`;
//! - the **project** `ctr(project, 220, 19, 15, L, 'UI', 180)` centred in its
//!   180-unit column inside the panel, the **host** `txt(host, 111, 70, 28, K,
//!   'UI', 700, 171)` on the white plate and the **ordinal** `txt(tag, 300, 68,
//!   22, K)` on the grey recess.
//!
//! Motion: only the 6 × 3 yellow status light steps along the tile's base, at
//! five positions a second (`light_step(elapsed) = floor(t · 5) mod 8`). The
//! rest frame `t = 0` is `step = 0`, `light_x = 10`, so a plate that may not
//! animate (ID-05, MT-02) still shows the light at rest, and the folded tab
//! never draws a light and never reads a clock.
//!
//! The folded tab is the Atlas's 172 × 32 mini strip: the black panel, its
//! `#7a7a7a`/`#000000` rail, the 25 × 26 tile bevel `bevel(2, 3, 25, 26, G)`
//! with `computer(3, 4, 1)` inside it, the close box `bevel(W − 21, 8, 16, 16,
//! G)` with `xmark(W − 18, 12, K)` and the centred title `ctr(key, W / 2, 21,
//! 13, L, 'UI', 123)`. The app's folded tab is the shared 148 × 32 geometry
//! (112..240 wide), so the strip's own units are the tab's logical pixels: the
//! tile bevel is the 25 × 26 art box at the tab's 8 px inset, the 16 px close
//! box is anchored at the trailing inset with its decorative cross, the title
//! column is capped at the Atlas 123 units, and the shared line (initials, host,
//! ordinal and code) is painted there. The tab keeps square corners
//! (`.badge.retro`).
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 8`:
//!
//! - in **Full colour** every fixed colour is remapped by the general `enamel`
//!   formula (no `#ffffff` special — that is `i ∈ {0, 2, 12, 14}` — and no
//!   `#000080` special — that is `i ∈ {1, 5, 15}`): every colour is mixed
//!   `strength > 38 ? .84 : .42` toward the tone body `v < .5 ? mix(black, dye,
//!   2v) : mix(dye, white, 2v − 1)`, where `v = (.28R + .55G + .17B) / 255` and
//!   `strength = max − min`;
//! - in **Mono** and **Tinted** the Atlas maps each fixed colour's tonal value
//!   through its inline ramp; this module uses the shared VS-06 ramps
//!   ([`inks::mode_stop`](inks::mode_stop)) for each fixed stop and the mapped
//!   dye mixed 86% toward black for the dark stock ([`MODE_STOCK_SHARE`]),
//!   as Bower maps its dark stock, so a monochrome plate carries no hue and a
//!   tinted one stays on its hue.
//!
//! The plate is a deep study in both themes (`Field::Deep`): the raw field is
//! [`INK`] mapped through the branch, and the shared [`Reading`] applies AX-02's
//! backdrop-first floors to it and to the words, edge, dye and shadow.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **Fold tile size.** The issue card calls the folded tile "a 26 × 26
//!   bevel"; the Atlas mini is `bevel(2, 3, 25, 26, G)`, a 25 × 26 bevel at the
//!   8 px inset. This module follows the Atlas; the card's "check the icon at
//!   1× without the status light" matches (the mini icon is `computer(3, 4, 1)`
//!   = `desktopIcon(0, 15, 16, 1.07)`, with no light).
//! - **AX-02 contrast floors.** `BLACK` is held to [`GRAPHIC_CONTRAST`] over
//!   the ground; the project and folded line are held over the black field, the
//!   host over the white plate and the ordinal over the grey recess, all at
//!   [`TEXT_CONTRAST`]; text, muted, edge and dye floors come from the shared
//!   [`Reading`]; the inspector field is the reading's ground after its
//!   backdrop-first pass, not the raw `#101010` enamel; the tile, rails,
//!   bevels, close box and status light are the branch's mapped stops
//!   (decoration).
//! - **Ordinal fitting.** The Atlas draws `tag` at (300, 68) with no maximum
//!   up to the plate edge; the app shapes the ordinal in a 43-unit Atlas box at
//!   (300, baseline − size) and scales it with [`ordinal_scale`] (Broadside and
//!   Cut & Paste precedent) so the digits stay whole and inside the plate at
//!   200% text and for any tab number.
//! - **Text path.** Configured project and mono faces replace the Atlas `'UI'`;
//!   the model's `#n` replaces `tag`; the folded line carries `Role::Code`; the
//!   expanded plate prints no code (WindowShade and Afterimage do the same);
//!   the project is centred in its 180-unit Atlas column.
//! - **Vertical growth (AX-02).** The title baseline lifts once the project
//!   line outgrows `19` ([`project_baseline`]), the recess, white plate, host
//!   and close box follow [`head`] / [`project_top`], and the plate grows with
//!   [`plate_height`]; the tile, icon, recess x, white plate x and the status
//!   light keep their Atlas positions.
//! - **Alpha and gradients.** None in this branch.
//! - **Shadow and outline.** `.retro.t43:not(.mini)`'s `filter:
//!   drop-shadow(1px 3px 3px #151a2444)` is not painted; the plate has square
//!   corners (`.badge.retro { border-radius: 0 }`) and the badge keeps
//!   `border_1` + `ground`.
//! - **Fold.** The app keeps the shared 148 × 32 (112..240) tab; the Atlas
//!   mini's 172 × 32 units map 1:1 into the tab pixels with the tile bevel at
//!   the 8 px inset (25 × 26), the title column capped at 123 units, and the
//!   close box anchored at the trailing inset ([`TAB_TRAIL`] = 16) with its
//!   decorative `xmark`.
//! - **Stacking.** The words (project, host, ordinal and the folded line) are
//!   text nodes above the canvas.
//! - **Motion.** Only the 6 × 3 yellow status light steps along the tile base
//!   at five positions a second (`light_x = 10 + 8 · (floor(5t) mod 8)`), rest
//!   frame `t = 0` → x = 10; the icon is never lit or dimmed; the folded tab
//!   never reads a clock and draws no light; `identity_spinning` is true only
//!   on the expanded plate with art under a working agent.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the panel, tile, icon, recess, white plate, status light
/// and folded strip — lives beside this file in `paint.rs`, and the branch's
/// inks in `inks.rs`, so the model here holds no GPUI type.
mod inks;
mod paint;

pub(crate) use inks::*;
pub(crate) use paint::body;

mod shapes;
pub(crate) use shapes::*;

/// The treatment ID Inspector draws.
pub(crate) const TREATMENT: u8 = 44;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project at 15 px and the folded key's line at 13 px
/// (`ctr(project, …, 15, 'UI', …)` and `ctr(key, …, 13, 'UI', …)`), so the body
/// is the 13 px line.
pub(crate) const PROJECT_SIZE: f32 = 15.;
pub(crate) const LINE_SIZE: f32 = 13.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 28 px against the 13 px body, [`HOST_SCALE`] times the
/// body (`txt(host, 111, 70, 28, 'UI', 700, 171)`).
pub(crate) const HOST_SIZE: f32 = 28.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The Atlas ordinal's 22 px against the 13 px body, [`ORDINAL_SCALE`] times
/// the body (`txt(tag, 300, 68, 22)`).
pub(crate) const ORDINAL_SIZE: f32 = 22.;
pub(crate) const ORDINAL_SCALE: f32 = ORDINAL_SIZE / LINE_SIZE;

/// The plate: the Atlas vintage row's `[345, 98]`, one unit to one logical
/// pixel.
pub(crate) const PLATE_WIDTH: f32 = 345.;
pub(crate) const PLATE_HEIGHT: f32 = 98.;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The black inspector panel starts here (`rect(x, 0, W − x, H, K)` with
/// `x = 89`).
pub(crate) const INSPECTOR_LEFT: f32 = 89.;

/// The centred project column: `ctr(project, W / 2 + x / 2 + 3, 19, 15, L,
/// 'UI', 180)` is centred at x = 220, i.e. a 180-unit column from 130 to 310.
pub(crate) const PROJECT_CENTRE_X: f32 = 220.;
pub(crate) const PROJECT_MAX_WIDTH: f32 = 180.;
pub(crate) const TEXT_LEAD: f32 = PROJECT_CENTRE_X - PROJECT_MAX_WIDTH / 2.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - PROJECT_CENTRE_X - PROJECT_MAX_WIDTH / 2.;

/// The Atlas project baseline `19` and the gap `6` between the project line and
/// the recess top (`head`) below it.
pub(crate) const PROJECT_BASELINE: f32 = 19.;
pub(crate) const HEAD_GAP: f32 = 6.;

/// The Atlas host lead `111`, its 171-unit maximum (`txt(host, …, 171)`) and
/// the 8-unit pad inside the white host plate above and below the host line.
pub(crate) const HOST_LEAD: f32 = 111.;
pub(crate) const HOST_MAX_WIDTH: f32 = 171.;
pub(crate) const HOST_PAD: f32 = 8.;

/// The Atlas ordinal lead `300`, baseline `68`, its 2-unit trailing margin and
/// the 43-unit room (`W − 300 − 2`) it may fill.
pub(crate) const ORDINAL_LEAD: f32 = 300.;
pub(crate) const ORDINAL_BASELINE: f32 = 68.;
pub(crate) const ORDINAL_TRAIL: f32 = 2.;
pub(crate) const ORDINAL_ROOM: f32 = PLATE_WIDTH - ORDINAL_LEAD - ORDINAL_TRAIL;

/// The application tile `bevel(0, 8, 80, 80, #aaaaaa)` and its 2-unit inner
/// rail `rail(2, 10, 76, 76, L, #535353, 2)`: the tile is named `TILE_BOX`
/// because [`TILE`] is the branch's `#aaaaaa` ink stop.
pub(crate) const TILE_BOX: (f32, f32, f32, f32) = (0., 8., 80., 80.);
pub(crate) const TILE_RAIL: (f32, f32, f32, f32, f32) = (2., 10., 76., 76., 2.);

/// The desktop icon `computer(8, 14, 2.7)`: its origin and scale.
pub(crate) const ICON_ORIGIN: (f32, f32, f32) = (8., 14., 2.7);

/// The close box `bevel(W − 21, 5, 16, 16, G)` with its cross `xmark(W − 18,
/// 5 + 4, K)`: the box's size and trailing inset, and the cross's 4-unit
/// vertical inset and 3-unit horizontal inset inside the box.
pub(crate) const CLOSE: (f32, f32, f32) = (16., 21., 4.);
pub(crate) const CLOSE_GLYPH_INSET: f32 = 3.;

/// The right recess `bevel(x + 2, 26, W − x − 4, H − 28, #aaaaaa)` with `x =
/// 89`: its (91, 26) inset and its 2-unit margin from the plate's right edge.
pub(crate) const RECESS_INSET: (f32, f32) = (91., 26.);
pub(crate) const RECESS_MARGIN: f32 = 2.;

/// The recessed white host plate `bevel(100, 35, 192, 52, L, true)`: its x and
/// width, its 52-unit height, its 9-unit drop below `head` and the 18-unit
/// footer the recess keeps below it (`host_plate_height + 18`).
pub(crate) const HOST_PLATE: (f32, f32) = (100., 192.);
pub(crate) const HOST_PLATE_H: f32 = 52.;
pub(crate) const HOST_PLATE_GAP: f32 = 9.;
pub(crate) const RECESS_H: f32 = 70.;
pub(crate) const RECESS_PAD: f32 = 18.;

/// The 2-unit foot the plate keeps below the recess at the Atlas (96 → 98).
pub(crate) const PAGE_FOOT: f32 = 2.;

/// The 6 × 3 status light `rect(10 + … , 80, 6, 3, yellow)` along the tile's
/// base, its 8-unit step, eight steps and five steps a second.
pub(crate) const LIGHT: (f32, f32, f32, f32) = (10., 80., 6., 3.);
pub(crate) const LIGHT_STEP: f32 = 8.;
pub(crate) const LIGHT_STEPS: u8 = 8;
pub(crate) const LIGHT_RATE: f64 = 5.;

/// The folded tab's mini tile `bevel(2, 3, 25, 26, G)` and its 16-unit close
/// box `bevel(W − 21, 8, 16, 16, G)`.
pub(crate) const TAB_TILE_X: f32 = 2.;
pub(crate) const TAB_TILE_Y: f32 = 3.;
pub(crate) const TAB_TILE_WIDTH: f32 = 25.;
pub(crate) const TAB_TILE_HEIGHT: f32 = 26.;
pub(crate) const TAB_CLOSE_Y: f32 = 8.;

/// The folded title's 123-unit Atlas maximum (`ctr(key, …, 123)`) and the
/// 16 px close box reserved at the trailing inset.
pub(crate) const TAB_TITLE_MAX: f32 = 123.;
pub(crate) const TAB_TRAIL: f32 = 16.;

/// Inspector's expanded plate: 345 × 98, square corners (`.badge.retro
/// { border-radius: 0 }`), with the centred 180-unit project column and no
/// mark beside the text, because the panel is the plate's own canvas. The
/// width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: HEAD_GAP,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Inspector's folded tab: 32 px tall, square corners (`.badge.retro` set
/// `border-radius: 0`), with the 25 × 26 tile bevel at the leading inset, the
/// 16 px close box reserved at the trailing inset and the centred title capped
/// at 123 units between them.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 4.,
    height: 32.,
    inset: 8.,
    mark: TAB_TILE_WIDTH,
    mark_gap: 2.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The Atlas `vintageArt` fixed inks for `i = 8`, before the branch's
/// `enamel` or mode mapping: the black inspector `K`, `Z`, `L`, `G`, the rail
/// `#7a7a7a`, the tile `#aaaaaa` and its `#535353` inner-rail shade, the bevel
/// lights, the yellow status light, the grey `V` and the icon-family colours.
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;
pub(crate) const GREY: u32 = 0x0080_8080;
pub(crate) const SILVER: u32 = 0x00C0_C0C0;
pub(crate) const RAIL: u32 = 0x007A_7A7A;
pub(crate) const TILE: u32 = 0x00AA_AAAA;
pub(crate) const TILE_SHADE: u32 = 0x0053_5353;
pub(crate) const BEVEL_LIGHT: u32 = 0x00DF_DFDF;
pub(crate) const BEVEL_SHADE: u32 = 0x00E3_E3E3;
pub(crate) const YELLOW: u32 = 0x00FF_CF26;

/// The five desktop-object colours per icon class: the computer bodies,
/// screens, the power LED, the program's green/navy details and the palm's
/// muted green, with the family's leaf light.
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
pub(crate) const LEAF: u32 = 0x0054_EE84;
pub(crate) const PROGRAM_GREEN: u32 = 0x0034_6746;
pub(crate) const PROGRAM_NAV: u32 = 0x0026_4A86;
pub(crate) const PALM_GREEN: u32 = 0x0095_AE73;

/// The share Mono and Tinted mix the mapped dye toward black for the dark
/// stock, as Bower maps its dark stock (VS-06).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// How much the Atlas `enamel` mixes a raw colour toward its tone body: `.84`
/// for a colour whose channel strength exceeds 38, `.42` otherwise (`i = 8` is
/// below the `i >= 20` `.56` branch and has neither the white nor the navy
/// special case).
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_STRENGTH: u32 = 38;
/// The share the Atlas `rawcomputer` mixes into a body for its highlight and
/// shadow: `mix(a, white, .47)` and `mix(a, black, .51)`.
pub(crate) const COMPUTER_HIGHLIGHT_SHARE: f32 = 0.47;
pub(crate) const COMPUTER_SHADOW_SHARE: f32 = 0.51;

/// When this process first drew an Inspector plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The status light's clock in seconds: zero where the plate may not animate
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

/// Which of the eight status-light positions `elapsed` seconds show:
/// `floor(t · 5) mod 8`. The rest frame `t = 0` is step zero.
pub(crate) fn light_step(elapsed: f64) -> u8 {
    ((elapsed * LIGHT_RATE) as u64 % u64::from(LIGHT_STEPS)) as u8
}

/// The status light's left x at `step`: `10 + 8 · step`.
pub(crate) fn light_x(step: u8) -> f32 {
    LIGHT.0 + LIGHT_STEP * f32::from(step)
}

/// The project line's shaped size: `15 / 13` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The oversized host's shaped size: `28 / 13` times the body.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The ordinal's shaped size: `22 / 13` times the body.
pub(crate) fn ordinal_size(text_size: f32) -> f32 {
    text_size * ORDINAL_SCALE
}

/// The project line's baseline at `text_size`: the Atlas 19, lifted once the
/// project line outgrows it so the line keeps its 4-unit descender room
/// (AX-02).
pub(crate) fn project_baseline(text_size: f32) -> f32 {
    PROJECT_BASELINE.max(project_size(text_size) + 4.)
}

/// The project line box's top at `text_size`: `baseline − (size − 1)`, the
/// Atlas 5 at the body.
pub(crate) fn project_top(text_size: f32) -> f32 {
    project_baseline(text_size) - (project_size(text_size) - 1.)
}

/// The recess top (`head`) at `text_size`: the Atlas 26, or the project line
/// plus [`HEAD_GAP`] when larger text outgrows it (AX-02).
pub(crate) fn head(text_size: f32) -> f32 {
    RECESS_INSET
        .1
        .max(project_top(text_size) + project_size(text_size) + HEAD_GAP)
}

/// The white host plate's top at `text_size`: the Atlas 35 (`head + 9`), so
/// the plate follows a grown recess top (AX-02).
pub(crate) fn host_plate_top(text_size: f32) -> f32 {
    head(text_size) + HOST_PLATE_GAP
}

/// The white host plate's height at `text_size`: the Atlas 52, or the 28/13
/// host plus its 8-unit [`HOST_PAD`] above and below when larger text outgrows
/// it (AX-02).
pub(crate) fn host_plate_height(text_size: f32) -> f32 {
    HOST_PLATE_H.max(host_size(text_size) + 2. * HOST_PAD)
}

/// The right recess's height at `text_size`: the Atlas 70, or the host plate
/// plus its 18-unit footer when larger text outgrows it (AX-02).
pub(crate) fn recess_height(text_size: f32) -> f32 {
    RECESS_H.max(host_plate_height(text_size) + RECESS_PAD)
}

/// The expanded plate's height at `text_size`: the Atlas 98, or the head, the
/// recess and the 2-unit foot when larger text outgrows it (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    PLATE_HEIGHT.max(head(text_size) + recess_height(text_size) + PAGE_FOOT)
}

/// The ordinal's shared baseline at `text_size`: the Atlas 68, moved with the
/// grown recess top (`ORDINAL_BASELINE + (head − 26)`).
pub(crate) fn ordinal_baseline(text_size: f32) -> f32 {
    ORDINAL_BASELINE + (head(text_size) - RECESS_INSET.1)
}

/// The largest scale in `0..=1` at which an ordinal shaped `run_width` by
/// `line_height` fits the `box_width` by `box_height` box, so the number stays
/// whole and inside the plate at any text scale (AX-02).
pub(crate) fn ordinal_scale(
    run_width: f32,
    line_height: f32,
    box_width: f32,
    box_height: f32,
) -> f32 {
    if run_width <= 0. || line_height <= 0. {
        return 1.;
    }
    (box_width / run_width)
        .min(box_height / line_height)
        .min(1.)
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
    /// The expanded plate's frame: the plate's own 345 × 98 sheet at one unit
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

    /// The folded tab's frame: the Atlas mini tile's 25-unit box drawn into
    /// the `mark`-wide art box at one scale, with the mini canvas origin
    /// `(2, 3)` mapped onto the tile box's own top-left.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / TAB_TILE_WIDTH;
        Self {
            x: -TAB_TILE_X * unit,
            y: -TAB_TILE_Y * unit,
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
/// border (Atlas `vintageArt` `i = 8`).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 25 × 26 tile bevel at the tab's leading
/// inset and y = 3, on the physical left in every locale.
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + TAB_TILE_Y,
        metrics.mark,
        TAB_TILE_HEIGHT,
    )
}

/// The folded tab's title column for a `width`-wide tab: returns `(x, width)`
/// in tab pixels, centred between the leading tile box (`inset + mark +
/// mark_gap`) and the reserved trailing close box (`inset + TAB_TRAIL`), and
/// capped at the Atlas 123 units.
pub(crate) fn tab_title_box(width: f32) -> (f32, f32) {
    let left = TAB.inset + TAB.mark + TAB.mark_gap;
    let right = width - TAB.inset - TAB_TRAIL;
    let available = (right - left).max(0.);
    let title = TAB_TITLE_MAX.min(available);
    (left + (available - title) / 2., title)
}

/// The hero reading the production painter hands the plate: the deep field's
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
