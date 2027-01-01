// ABOUTME: Workbench's art (Atlas vintageArt i = 2, treatment 38): the 378 × 106 AmigaOS 1.3 plate, its blue drawer, white rail, gadgets, disk drawer and busy wheel.
// ABOUTME: Data and plain geometry: the Atlas vintage study, the desktop-object families, the frame, the scroller and the folded tab.

//! Treatment 38, Workbench (PRD §63, issue #2021): a 378 × 106 px plate with
//! square corners (Atlas `.badge.retro { border-radius: 0; overflow: hidden }`),
//! one of the vintage studies the Atlas draws in its own canvas at the plate's
//! own size (`vintageArt`, `vintage[2] = ['Workbench', 'AmigaOS 1.3', …, 378,
//! 106]`, `k = 37`, so the canvas is 378 × 106 with no stretch). The treatment's
//! `k` is `treatment − 1 = 37` and its CSS class is `t37`; the Atlas dispatches
//! `k >= 35` to its vintage studies, so treatment 38 is `vintage[2]`
//! (`i = k − 35 = 2`) rather than a `volumeArt` branch. The Atlas table and
//! branch are the design's source of truth; PRD §63 is an outline.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **dyed drawer**: the whole plate in `a = #0055aa`, its thick two-tone
//!   frame `edge(0, 0, W, H, L, 2)` and the pale title rail
//!   `rect(2, 2, W − 4, 22, L)` above it;
//! - the **left gadget well**: `rect(4, 4, 20, 17, a)` with the pale plate
//!   `rect(8, 8, 12, 9, L)` and the orange latch `rect(12, 10, 4, 5, o)`;
//! - the **project label**: the project set at `(30, 6)` in the drawer ink `a`
//!   over the pale rail;
//! - the **depth gadgets**: two 22 × 17 blue buttons at `(W − 53, 4)` and
//!   `(W − 26, 4)`, each with the pale `rect(x + 3, 7, 11, 7, L)`, the paired
//!   inner rectangle `rect(x + 8, 10, 11, 8, …)` — the leading button's `L`,
//!   the trailing button's `o` — and its `edge(x + 8, 10, 11, 8, a)` outline;
//! - the **vertical scroller**: the 2-unit pale track `rect(W − 21, 24, 2, 81,
//!   L)` and the 11 × 44 pale thumb `rect(W − 17, 34, 11, 44, L)` with its
//!   orange insert `rect(W − 17, 36, 11, 20, o)`;
//! - the **primary object**: `diskette(38, 62, 2.4)`, the Atlas `desktopIcon`
//!   bank `B = 1` (`kind = (1 + C) % 4`), so **C** selects the class —
//!   `0` storage media (the diskette), `1` applications (the program), `2`
//!   organizer tools (the white square with the palm) and `3` machines (the
//!   computer) — and **F** selects the object among that class's five;
//! - the **oversized host**: the host uppercased at `(78, 41)` in the pale `L`,
//!   drawn by the Atlas at double the project's pixel height (`h = 4, w = 4,
//!   heavy = 1` against the project's `h = 2, w = 2, heavy = 1`);
//! - the **small UNIT line**: `'UNIT ' + code` at `(80, 79)` in `o`, at the
//!   project's 2 × 2 pixel height (`h = 2, w = 2, heavy = 0`);
//! - the **eight-segment busy wheel**: `at(319, 62, 2t, …)`, eight 5 × 9
//!   segments turned by `TAU/8` each, the first four in `o` and the last four
//!   in `L`; `t` is seconds, so the wheel turns two radians a second.
//!
//! `F` (`styleOf`) selects the object inside the class and **C** (`cutOf`)
//! selects the class; the detail seed **D** places nothing in this branch. The
//! Atlas branch declares the Park-Miller stream `rnd = seed(detailSeed(k))` at
//! the top of `vintageArt` for every study, but `i = 2` draws no shape from
//! it: the plate is a pure function of `F` and `C`.
//!
//! Motion: only the eight-segment busy wheel turns, at `2t` radians a second,
//! and only on the expanded plate. The rest frame `t = 0` shows all eight
//! segments at their first turn, so a plate that may not animate (ID-05,
//! MT-02) still shows the wheel, and the folded tab draws no wheel and never
//! reads a clock. The wheel's segments are filled polygons in the window's
//! pixels because GPUI 0.3 paints axis-aligned quads and paths, not rotated
//! rectangles.
//!
//! The folded tab follows the Atlas's 172 × 32 mini strip: the drawer field
//! with its 2 px pale frame and white inner field, the trailing 22 × 24 blue
//! gadget at `W − 24` with the paired white rectangles and its blue edge, the
//! white icon box at the left with the same object at `(14, 16)` at `1×`, and
//! the dark pixel label at `(30, 9)`. The app's folded tab is the shared
//! 148 × 32 geometry (112..240 wide), so the strip's units map into it: the
//! left icon box is the 26 px art box at the tab's 8 px inset, the trailing
//! 22 × 24 gadget is reserved 2 px from the right edge, and the title column
//! runs from x = 38 to `width − 28` (capped by the measured line). The tab keeps
//! square corners (`.badge.retro`). The mini's left well shapes
//! (`rect(4, 4, 20, 24, a)`, `rect(8, 8, 12, 16, L)`, `rect(12, 12, 4, 8, o)`)
//! are fully overpainted by the mini's white icon box `rect(3, 3, 23, 26, L)`
//! before the object, so the tab paints only the visible white box and object.
//!
//! Inks follow the Atlas `vintageArt` colour prelude for `i = 2`:
//!
//! - in **Full colour** every fixed colour is remapped by `enamel`: `#ffffff`
//!   becomes the dyed white `mix(dye, white, .83)`, and every other colour is
//!   mixed `strength > 38 ? .84 : .42` toward the tone body
//!   `v < .5 ? mix(black, dye, 2v) : mix(dye, white, 2v − 1)` where
//!   `v = (.28R + .55G + .17B) / 255` and `strength = max − min`;
//! - in **Mono** and **Tinted** the Atlas maps each fixed colour's tonal value
//!   through its inline pivot-.48 lightened/darkened `tab` ramp; this module
//!   uses the shared VS-06 ramps ([`workbench::inks::mode_stop`](inks::mode_stop))
//!   for each fixed stop;
//! - the drawer `#0055aa` is always dark in Full, Mono and Tinted, so the
//!   plate's field is [`Field::Deep`](super::palette::Field::Deep) and the
//!   shared [`Reading`] takes its ground and applies AX-02's floors to it.
//!
//! The plate's words stand on two backdrops: the project label and the folded
//! tab's line sit on the pale rail, while the oversized host and the small
//! UNIT line sit on the dark drawer. Each branch ink token therefore records
//! the backdrop and floor it answers ([`Ink`](inks::Ink)), so the dark
//! outlines of the desktop objects are held to
//! [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the drawer, the palm
//! symbol is held over its pale object box, the project label and the tab line
//! are held to the text floor over the rail, and the host and UNIT line are
//! held to the text floor over the drawer. The pale rail and frame are the
//! mapped white stop, which clears the graphic floor over the drawer in every
//! mode, dye and theme.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **AX-02 contrast floors.** The Atlas's dark outlines, orange accents and
//!   text can fall below the shared 3:1 graphic and 4.5:1 text floors over the
//!   dyed drawer or the pale rail, so [`Ink`](inks::Ink) holds each stop to the
//!   floor its backdrop needs before painting. The mapped fills stay the
//!   branch's own stops, as WindowShade paints its folder and device fills.
//!   Text, muted, edge and dye floors come from the shared [`Reading`].
//! - **Pixel lettering and text path.** The Atlas sets the project, host and
//!   UNIT line in its 5 × 7 bitmap `pix` face. The app draws every word
//!   through the shared text path — the project in the configured project face
//!   at [`PROJECT_SCALE`] (the body size, semibold), the host in the configured
//!   mono face at [`HOST_SCALE`] (twice the body, the Atlas's double-height
//!   host) and the UNIT line in the configured mono face at the body size —
//!   rather than the Atlas bitmap glyphs, as WindowShade sets its words in the
//!   configured faces rather than the Atlas `'UI'` face.
//! - **Text fitting and elision.** The Atlas `pix` draws the project and host
//!   at their full length with no maximum. The app's measure step fits the
//!   project to its [`PROJECT_MAX_WIDTH`] 295-unit column and the host to
//!   [`HOST_MAX_WIDTH`] 222 units, stopping clear of the busy wheel's leading
//!   edge (`319 − 19 = 300`), and elides with whole grapheme clusters; the
//!   folded tab's shared line is fitted to the title column between the icon
//!   box and the trailing gadget.
//! - **Model ordinals.** The Atlas prints `'UNIT ' + code`, where `code` is its
//!   `num2` two-digit zero-padded ordinal; the app prints the static `UNIT `
//!   label and the model's `#n` ordinal (`Role::Ordinal`) where the Atlas
//!   prints `code`. The expanded plate prints no `Role::Code`, as Afterimage,
//!   WindowShade and the other studies do; the folded tab prints the whole
//!   shared line including the code.
//! - **Vertical text and plate growth.** At 200% text the title rail grows to
//!   hold the project line, the drawer grows with [`plate_height`] so the host
//!   and UNIT line keep their [`UNIT_GAP`] and [`BOTTOM_PAD`], and the
//!   scroller stretches with the plate; the left well, the two depth gadgets,
//!   the primary object and the busy wheel keep their Atlas coordinates from
//!   the plate's top. The host starts at [`HOST_LEAD`] and x = 78, the UNIT
//!   line at [`UNIT_LEAD`] and x = 80, as the Atlas does.
//! - **Tab mini-canvas units.** The Atlas mini strip is 172 × 32 while the
//!   app's folded tab is the shared 148 × 32 geometry (112..240 wide). The
//!   strip's 2 px frame, white inner field, 26 px left icon box, trailing
//!   22 × 24 gadget and title column are drawn in the tab's own logical pixels;
//!   the object stays at the Atlas's 1× scale centred in the 26 px box, and
//!   the shared line takes the Atlas dark `a` label's place over the pale
//!   field.
//! - **Plate outline and shadow.** The Atlas's `.retro.t37` carries
//!   `box-shadow: 2px 2px #040404`; like Float's `.folio.t30` and WindowShade's
//!   `.retro.t35` notes, that drop shadow is not painted, and the plate's outer
//!   1 px boundary is the shared `Reading::edge` through `badge.border_1()`.
//!   The branch paints no gradients and no alpha suffixes.
//! - **Deterministic PRNG.** The Atlas branch's Park-Miller stream
//!   `n = n × 16807 mod 2147483647`, `(n − 1) / 2147483646` seeded by
//!   `detailSeed(k)` is the same generator the model carries as `D` (salt
//!   `k + 1 = treatment`), and [`seed`] reproduces its exact stream for the
//!   fixture proof; `i = 2` draws nothing from it.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
#[cfg(test)]
use super::palette::{Field, Reading, Wash};

/// The painted plate — the frame, rail, gadgets, scroller, objects and busy
/// wheel — lives beside this file in `paint.rs`, the branch's inks in
/// `inks.rs` and its plain geometry in `shapes.rs`, so the model here holds no
/// GPUI type.
mod inks;
mod paint;
mod shapes;

pub(crate) use inks::*;
pub(crate) use paint::body;
pub(crate) use shapes::*;

/// The treatment ID Workbench draws (PRD §63, issue #2021).
pub(crate) const TREATMENT: u8 = 38;

/// The size the project line and the small UNIT line are shaped at, against
/// the body's `text_size`: the Atlas draws both at 2 × 2 pixel cells (7 rows =
/// 14 px) and the host at 4 × 4 pixel cells (28 px), so the body's 14 px line
/// is the small line and the project is `14 / 14 = 1×`.
pub(crate) const LINE_SIZE: f32 = 14.;
pub(crate) const PROJECT_SIZE: f32 = 14.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / LINE_SIZE;

/// The Atlas host's 28 px against the 14 px small line, [`HOST_SCALE`] times
/// the body: the double-height host (`h = 4, w = 4, heavy = 1`).
pub(crate) const HOST_SIZE: f32 = 28.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The room the project line takes from the plate's leading edge: the Atlas
/// sets the project at `x = 30` in the 2 × 2 pixel face.
pub(crate) const TEXT_LEAD: f32 = 30.;

/// The room the project line has on the title rail: from x = 30 to the leading
/// depth gadget at `W − 53 = 325`, 295 units.
pub(crate) const PROJECT_MAX_WIDTH: f32 = 295.;

/// The room the expanded plate keeps clear at its trailing edge:
/// `378 − 30 − 295 = 53`.
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - PROJECT_MAX_WIDTH;

/// The Atlas project's top inside the pale rail: `y = 6` at the standard rail.
#[cfg(test)]
pub(crate) const PROJECT_TOP: f32 = 6.;
/// The padding the grown title rail keeps above and below the project line.
pub(crate) const TITLE_PAD: f32 = 4.;

/// The Atlas host's leading x and the UNIT line's leading x, in plate pixels
/// (`pix(upper, 78, 41, …)` and `pix('UNIT ' + code, 80, 79, …)`).
pub(crate) const HOST_LEAD: f32 = 78.;
pub(crate) const UNIT_LEAD: f32 = 80.;

/// The Atlas host's leading edge at `y = 41` on the standard 106-unit plate:
/// 17 units below the 24-unit title bar.
pub(crate) const HOST_TOP_PAD: f32 = 17.;

/// The room the oversized host keeps clear of the busy wheel: from x = 78 to
/// the wheel's leading edge (`319 − 19 = 300`), 222 units.
pub(crate) const HOST_MAX_WIDTH: f32 = 222.;

/// The 10-unit gap between the host's foot and the UNIT line (`79 − (41 + 28)`)
/// and the padding the drawer keeps below the UNIT line (`106 − 93`).
pub(crate) const UNIT_GAP: f32 = 10.;
pub(crate) const BOTTOM_PAD: f32 = 13.;

/// The padding the expanded drawer keeps above its host column (AX-02): the
/// 17 units between the title bar and the host.
pub(crate) const V_PAD: f32 = HOST_TOP_PAD;

/// The plate's 1 px outline, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The thick two-tone frame: `edge(0, 0, W, H, L, 2)`.
pub(crate) const FRAME: f32 = 2.;

/// The pale title rail's standard bottom (`rect(2, 2, W − 4, 22, L)`), its top
/// and the inner rail height at the standard plate.
pub(crate) const TITLE_BAR: f32 = 24.;
pub(crate) const RAIL_TOP: f32 = 2.;
#[cfg(test)]
pub(crate) const TITLE_RAIL: f32 = 22.;

/// Workbench's expanded plate: 378 × 106, square corners
/// (`.badge.retro { border-radius: 0 }`), with the project column on the pale
/// title rail and no mark beside the text, because the whole canvas is the
/// plate's own art. The width is fixed, so the narrowest and widest plates are
/// one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: UNIT_GAP,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Workbench's folded tab: 32 px tall, square corners (`.badge.retro` sets
/// `border-radius: 0`), with the 26 px icon box at the leading inset, the
/// trailing 22 × 24 gadget reserved at the right edge and the title column
/// between them.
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
/// (`vintage[2]` has `[378, 106]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 378.;
pub(crate) const PLATE_HEIGHT: f32 = 106.;
#[cfg(test)]
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
#[cfg(test)]
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 172 × 32 mini strip, its 2 px frame and the trailing gadget it
/// reserves: the gadget starts 24 units from the tab's right edge and is 22
/// units wide and 24 tall.
#[cfg(test)]
pub(crate) const MINI_STRIP_WIDTH: f32 = 172.;
#[cfg(test)]
pub(crate) const MINI_STRIP_HEIGHT: f32 = 32.;
pub(crate) const TAB_GADGET_RIGHT: f32 = 24.;
pub(crate) const TAB_GADGET_WIDTH: f32 = 22.;
pub(crate) const TAB_GADGET_HEIGHT: f32 = 24.;

/// The folded tab's title column: it starts after the icon box and the 4-unit
/// gap (8 + 26 + 4 = 38), stops 4 units before the trailing gadget
/// (`width − 24 − 4 = width − 28`) and is capped by the measured line. The
/// extra room past `2 · inset + mark + mark_gap` that the trailing gadget
/// reserves is [`TAB_TRAIL`]; the title column is `width − 66`.
pub(crate) const TAB_TITLE_LEAD: f32 = TAB.inset + TAB.mark + TAB.mark_gap;
pub(crate) const TAB_TRAIL_GAP: f32 = 4.;
pub(crate) const TAB_TRAIL: f32 = FRAME + TAB_GADGET_WIDTH + TAB_TRAIL_GAP - TAB.inset;

/// The left gadget well `rect(4, 4, 20, 17, a)`, its pale plate `rect(8, 8, 12,
/// 9, L)` and the orange latch `rect(12, 10, 4, 5, o)`.
pub(crate) const WELL_X: f32 = 4.;
pub(crate) const WELL_Y: f32 = 4.;
pub(crate) const WELL_WIDTH: f32 = 20.;
pub(crate) const WELL_HEIGHT: f32 = 17.;
pub(crate) const WELL_PLATE: (f32, f32, f32, f32) = (8., 8., 12., 9.);
pub(crate) const WELL_LATCH: (f32, f32, f32, f32) = (12., 10., 4., 5.);

/// The two depth gadgets `rect(W − 53, 4, 22, 17, a)` and
/// `rect(W − 26, 4, 22, 17, a)` with their paired inner rectangles:
/// `rect(x + 3, 7, 11, 7, L)` and `rect(x + 8, 10, 11, 8, …)`.
pub(crate) const GADGET_RIGHT_FIRST: f32 = 53.;
pub(crate) const GADGET_RIGHT_SECOND: f32 = 26.;
pub(crate) const GADGET_TOP: f32 = 4.;
pub(crate) const GADGET_WIDTH: f32 = 22.;
pub(crate) const GADGET_HEIGHT: f32 = 17.;
pub(crate) const GADGET_PAIR_ONE: (f32, f32, f32, f32) = (3., 3., 11., 7.);
pub(crate) const GADGET_PAIR_TWO: (f32, f32, f32, f32) = (8., 6., 11., 8.);

/// The right-hand vertical scroller: the 2-unit track `rect(W − 21, 24, 2, 81,
/// L)` and the 11 × 44 thumb `rect(W − 17, 34, 11, 44, L)` with its 11 × 20
/// orange insert `rect(W − 17, 36, 11, 20, o)`.
pub(crate) const SCROLLER_RIGHT: f32 = 21.;
pub(crate) const SCROLLER_WIDTH: f32 = 2.;
pub(crate) const SCROLLER_BOTTOM: f32 = 1.;
pub(crate) const THUMB_RIGHT: f32 = 17.;
pub(crate) const THUMB_TOP_PAD: f32 = 10.;
pub(crate) const THUMB_WIDTH: f32 = 11.;
pub(crate) const THUMB_HEIGHT: f32 = 44.;
pub(crate) const THUMB_INSET_PAD: f32 = 2.;
pub(crate) const THUMB_INSET_HEIGHT: f32 = 20.;

/// The primary object `diskette(38, 62, 2.4)` and the Atlas mini object
/// `diskette(14, 16, 1)` at 1× in the 26 px folded-tab icon box.
pub(crate) const PRIMARY_ORIGIN: (f32, f32) = (38., 62.);
pub(crate) const PRIMARY_SCALE: f32 = 2.4;
#[cfg(test)]
pub(crate) const MINI_BOX: f32 = 26.;
pub(crate) const MINI_ICON_CENTRE: (f32, f32) = (13., 13.);
pub(crate) const MINI_ICON_SCALE: f32 = 1.;

/// The eight-segment busy wheel `at(319, 62, 2t, …)`: its centre, its eight
/// `5 × 9` segments at `(−3, −18)`, its turn rate of two radians a second and
/// its eight turns of `TAU / 8`.
pub(crate) const WHEEL_CENTRE: (f32, f32) = (319., 62.);
pub(crate) const WHEEL_RATE: f64 = 2.;
pub(crate) const WHEEL_SEGMENTS: usize = 8;
pub(crate) const WHEEL_SEG_X: f32 = -3.;
pub(crate) const WHEEL_SEG_Y: f32 = -18.;
pub(crate) const WHEEL_SEG_WIDTH: f32 = 5.;
pub(crate) const WHEEL_SEG_HEIGHT: f32 = 9.;

/// The Atlas `pix` colours' raw stops for `i = 2`, before the branch's
/// `enamel` or mode mapping: the drawer `a = #0055aa`, the orange `o =
/// #ff8800`, `L = #ffffff`, `K = #101010`, `Z = #000000`, `G = #c0c0c0`,
/// `V = #808080`, the program and palm details and the computer family's
/// five bodies, screens and power LED.
pub(crate) const DRAWER_BLUE: u32 = 0x0000_55AA;
pub(crate) const ORANGE: u32 = 0x00FF_8800;
pub(crate) const WHITE: u32 = 0x00FF_FFFF;
pub(crate) const INK: u32 = 0x0010_1010;
pub(crate) const BLACK: u32 = 0x0000_0000;
pub(crate) const SILVER: u32 = 0x00C0_C0C0;
pub(crate) const GREY: u32 = 0x0080_8080;
pub(crate) const NAVY: u32 = 0x0000_0080;
pub(crate) const NAV: u32 = 0x0026_4A86;
pub(crate) const YELLOW: u32 = 0x00FF_CF26;
pub(crate) const ICE: u32 = 0x006C_CAFE;
pub(crate) const PROGRAM_GREEN: u32 = 0x0034_6746;
pub(crate) const PALM_GREEN: u32 = 0x0095_AE73;
pub(crate) const LEAF: u32 = 0x0054_EE84;

/// The five workstation bodies and screens (`rawcomputer`'s `a` and `screen`
/// tables), and its power LED.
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

/// How far the Atlas `enamel` mixes the raw `#ffffff` toward the dye
/// (`mix(dye, white, .83)` for `i = 2`), and how far it mixes a raw colour
/// toward its tone body: `.84` for a colour whose channel strength exceeds 38,
/// `.42` otherwise (`i = 2` is below the `i >= 20` `.56` branch).
pub(crate) const WHITE_DYE_SHARE: f32 = 0.83;
pub(crate) const STRONG_SHARE: f32 = 0.84;
pub(crate) const WEAK_SHARE: f32 = 0.42;
pub(crate) const STRONG_STRENGTH: u32 = 38;

/// The share the Atlas `rawcomputer` mixes into a body for its highlight and
/// shadow: `mix(a, white, .47)` and `mix(a, black, .51)`.
pub(crate) const COMPUTER_HIGHLIGHT_SHARE: f32 = 0.47;
pub(crate) const COMPUTER_SHADOW_SHARE: f32 = 0.51;

/// When this process first drew a Workbench plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The busy wheel's angle in seconds: zero where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which draws no wheel, and the elapsed
/// seconds otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// The title rail's height at `text_size`: the Atlas 24 units, or the project
/// line plus its top pad above the rail's 2-unit frame when 200% text outgrows
/// it (AX-02).
pub(crate) fn title_height(text_size: f32) -> f32 {
    TITLE_BAR.max(RAIL_TOP + project_size(text_size) + 2. * TITLE_PAD)
}

/// The project line's shaped size: `14 / 14` times the body.
pub(crate) fn project_size(text_size: f32) -> f32 {
    text_size * PROJECT_SCALE
}

/// The oversized host's shaped size: `28 / 14` times the body, the Atlas's
/// double-height host.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The project's top inside the grown title rail, centred between the frame's
/// bottom and the rail's bottom.
pub(crate) fn project_top(text_size: f32) -> f32 {
    RAIL_TOP + (title_height(text_size) - RAIL_TOP - project_size(text_size)) / 2.
}

/// The expanded plate's height at `text_size`: the 106-unit Atlas plate, or
/// the title rail plus the drawer's host, gap, UNIT line and bottom pad when
/// larger text outgrows it (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    let needed = title_height(text_size)
        + HOST_TOP_PAD
        + host_size(text_size)
        + UNIT_GAP
        + text_size
        + BOTTOM_PAD;
    PLATE_HEIGHT.max(needed)
}

/// The folded tab's title column for a `width`-wide tab: returns `(x, width)`
/// in tab pixels, running from the icon box's gap at x = 38 to 4 units before
/// the trailing gadget at `width − 28`.
pub(crate) fn tab_title_box(width: f32) -> (f32, f32) {
    let right = width - TAB_GADGET_RIGHT - TAB_TRAIL_GAP;
    (TAB_TITLE_LEAD, (right - TAB_TITLE_LEAD).max(0.))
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
    /// The expanded plate's frame: the plate's own 378 × 106 sheet at one unit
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

    /// The folded tab's icon frame: the 26 px icon box at one unit per pixel.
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

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (D3.38).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px icon box at the tab's leading
/// inset, on the physical left in every locale (D3.38).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The Atlas branch's Park-Miller stream: `seed(n)` returns the next
/// `(n − 1) / 2147483646` after advancing `n = n × 16807 mod 2147483647`.
/// The `i = 2` branch seeds it from `D` (`detailSeed(k)`) but draws nothing
/// from it; the helper is kept for the fixture proof that the model's `D`
/// and the Atlas seed are the same stream.
#[cfg(test)]
pub(crate) fn seed(start: u32) -> impl FnMut() -> f64 {
    const MODULUS: u64 = 2_147_483_647;
    const MULTIPLIER: u64 = 16_807;
    const DIVISOR: f64 = 2_147_483_646.;
    let mut state = u64::from(start);
    move || {
        state = (state * MULTIPLIER) % MODULUS;
        (state - 1) as f64 / DIVISOR
    }
}

/// The hero reading the production painter hands the plate: the dark drawer's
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
