// ABOUTME: Patchbay's art (PRD §49): the 382 × 111 modular plate, the six sockets, two cables and the lamp strip.
// ABOUTME: Data and plain geometry: the Atlas volume-art route table, the socket grid and the inks.

//! Treatment 24, Patchbay (PRD §49): a 382 × 111 px plate with 6 px corners
//! (Atlas `.folio.t23 { border-radius: 6px }`), drawn in the volume study's own
//! canvas at the plate's size (`volumeArt`, `ix = k − 15 = 8`, `W = 382`,
//! `H = 111`).
//!
//! On the plate, in the Atlas's painting order: seven hairline guides at
//! `x = 14 + 12i` for `i = 1..7`, full height, in the ink at 11% alpha, 0.65
//! wide (`ln(14 + 12 i, 0, 14 + 12 i, H, F + '1c', .65)`); two rows of three
//! sockets at x = 26, 69, 112 and y = 23, 85, each a 14-unit ink ring, a
//! 12-unit vertical gradient from the light to the ink and back, and an 8-unit
//! ink well (`disk(x, y, 14, F)`, `disk(x, y, 12, gradient(…, L, F, L))`,
//! `disk(x, y, 8, F)`); two cables, each from the upper socket `x` at y = 23
//! to the lower socket `y` at y = 85 by the cubic `(x, 23) → (x, 85) → (y, 38)
//! → (y, 85)`, drawn an 8-unit ink keyline below a 5-unit dyed core, the second
//! in the companion ink, with 7-unit plugs in the cable's own ink at both ends
//! (PRD §49: "Draw an 8-unit keyline and 5-unit dyed core on each cubic. Use
//! the companion ink for B"); the lamp strip at `(146 + 16j, 19)` for `j = 0..7`,
//! radius 4, one lamp lit in the dye and the other seven in the ink at 0x61
//! alpha with a 0.6-unit ink rim; and the words: the project at `(142, 58)` in
//! the project face at 34 px and the host line at `(142, 86)` at 16 px.
//!
//! `F` (the form) and `C` (the cut) pick the cable route: the four digits at
//! `edition = F + 5·C` of [`ROUTES`] are the upper end of cable A, the lower
//! end of cable A, the upper end of cable B and the lower end of cable B, each
//! a socket column index (PRD §49: "Read the four digits at E in the route
//! table on page 13"). `D` is not read.
//!
//! Motion: only the lamp strip chases, one lamp of the eight lit at
//! `floor(5t) mod 8` (Atlas `animate = t => { … j === Math.floor(t*5)%8 … }`;
//! PRD §49: "Only the independent lamp strip chases"). The sockets, cables and
//! guides stand still.
//!
//! The folded tab is the Atlas's 28 × 28 mini canvas (`case 8`): two straight
//! runs from `(4 + 10·upper, 4)` to `(4 + 10·lower, 24)` in the ink at 2.5
//! units, with 3.6-unit plugs in the dye and the companion ink at the two ends
//! (PRD §49: "Draw straight runs with endpoints at x=4+10 times the socket
//! index, y=4 or 24").
//!
//! Inks follow the Atlas `volumeInk`: the plate is the study's own stock
//! `#e4e0d5` with 18% of the session's dye; the ink is `#15171a` with 11% of
//! the dye; the dye cable mixes the session's dye 14% into `#e33223`; the
//! companion cable mixes the soft ink 22% into `#2148c0`. The study's own
//! accent is unused by this plate. The study is not
//! in the Atlas's dark-theme nudge list, so its plate is the same stock in both
//! themes.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::ColorMode;

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the guides, the sockets, the cables and the lamp strip
/// — lives beside this file in `paint.rs`, so the model here holds no GPUI
/// type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Patchbay draws (PRD §49).
pub(crate) const TREATMENT: u8 = 24;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws the project at 34 px and the host line at 16 px on the 382 px
/// plate (Atlas `type(cap, 142, 58, 34, 'Ticket', F, 207)` and `mono(detail,
/// 142, 86, 16)`), 2.125 times the body.
pub(crate) const PROJECT_SCALE: f32 = 2.125;

/// The room the text column takes from the plate's leading edge: the Atlas
/// sets both lines at x = 142.
pub(crate) const TEXT_LEAD: f32 = 142.;
/// The room the expanded plate keeps clear at its trailing edge: the Atlas
/// caps the project at 207 px from 142, so the words stop 33 px short of the
/// trailing edge.
pub(crate) const TEXT_TRAIL: f32 = 33.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Patchbay's expanded plate: 382 × 111, 6 px corners, a 10 px line gap and no
/// mark beside the text (PRD §49). The width is fixed.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 10.,
    height: 111.,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: 382.,
    width: 382.,
    widest: 382.,
};

/// Patchbay's folded tab: 32 px tall, 5 px corners, with the sheet's 28 × 28
/// mini canvas drawn in the 26 px art box that leads the initials, host,
/// ordinal and code (PRD §49).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 5.,
    corners_left: 5.,
    corners_right: 5.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the volume art draws in: the canvas is the plate's own size
/// (Atlas `W = info[4] = 382`, `H = info[5] = 111`).
pub(crate) const PLATE_WIDTH: f32 = 382.;
pub(crate) const PLATE_HEIGHT: f32 = 111.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's mini canvas for the volume studies (Atlas `W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;
/// How many points one cubic is sampled into.
pub(crate) const CURVE_SAMPLES: usize = 48;

/// The hairline guides: at `x = 14 + 12i` for `i = 1..7`, full height, the ink
/// at 0x1c alpha, 0.65 units wide (Atlas
/// `for (let i = 1; i < 8; i++) ln(14 + 12 i, 0, 14 + 12 i, H, F + '1c', .65)`).
pub(crate) const GUIDE_FIRST: f32 = 14.;
pub(crate) const GUIDE_STEP: f32 = 12.;
pub(crate) const GUIDES: usize = 7;
pub(crate) const GUIDE_ALPHA: u32 = 0x1c;
pub(crate) const GUIDE_WIDTH: f32 = 0.65;

/// The socket grid: three columns at 26, 69, 112 and two rows at 23 and 85
/// (PRD §49: "Place two rows of three sockets at x=26,69,112 and y=23,85").
pub(crate) const SOCKET_X: [f32; 3] = [26., 69., 112.];
pub(crate) const SOCKET_Y: [f32; 2] = [23., 85.];
/// The socket rings and well: 14, 12 and 8 units (Atlas `disk(x, y, 14, F)`,
/// `disk(x, y, 12, gradient(…, L, F, L))`, `disk(x, y, 8, F)`).
pub(crate) const SOCKET_OUTER: f32 = 14.;
pub(crate) const SOCKET_SHELL: f32 = 12.;
pub(crate) const SOCKET_WELL: f32 = 8.;

/// A cable's keyline and core: an 8-unit ink stroke below a 5-unit ink of the
/// cable, and 7-unit plugs at both ends (Atlas `for (let j of [8, 5]) { …
/// g.lineWidth = j; g.strokeStyle = j === 8 ? F : v }`, `disk(u, q, 7, v)`).
pub(crate) const CABLE_KEYLINE: f32 = 8.;
pub(crate) const CABLE_CORE: f32 = 5.;
pub(crate) const PLUG_RADIUS: f32 = 7.;

/// The lamp strip: eight lamps at `(146 + 16j, 19)`, radius 4, the one at
/// `floor(5t) mod 8` lit in the dye (Atlas `animate = t => { for (let j = 0; j
/// < 8; j++) disk(146 + j*16, 19, 4, j === Math.floor(t*5)%8 ? A : F + '61',
/// F, .6) }`).
pub(crate) const LAMP_X: f32 = 146.;
pub(crate) const LAMP_STEP: f32 = 16.;
pub(crate) const LAMP_Y: f32 = 19.;
pub(crate) const LAMP_RADIUS: f32 = 4.;
pub(crate) const LAMPS: usize = 8;
pub(crate) const LAMP_DIM_ALPHA: u32 = 0x61;
pub(crate) const LAMP_RIM: f32 = 0.6;
/// The lamp strip's chase rate in steps a second (Atlas `t * 5`).
pub(crate) const LAMP_RATE: f64 = 5.;

/// The routes: twenty rows of four socket-column indices — upper A, lower A,
/// upper B, lower B — indexed by `edition = F + 5·C` (Atlas `patch`, PRD §49
/// "the route table on page 13").
pub(crate) const ROUTES: [[u8; 4]; 20] = [
    [0, 0, 2, 2],
    [0, 2, 2, 0],
    [1, 2, 0, 1],
    [0, 1, 2, 1],
    [0, 2, 1, 0],
    [0, 2, 1, 1],
    [0, 0, 1, 1],
    [1, 1, 2, 2],
    [1, 1, 2, 0],
    [0, 1, 1, 0],
    [0, 2, 1, 2],
    [0, 1, 1, 1],
    [1, 0, 2, 0],
    [1, 1, 2, 1],
    [0, 0, 2, 1],
    [0, 1, 2, 2],
    [0, 0, 1, 2],
    [1, 2, 2, 1],
    [1, 0, 2, 2],
    [0, 2, 2, 2],
];

/// The folded tab's runs: from `(4 + 10·upper, 4)` to `(4 + 10·lower, 24)`, at
/// 2.5 units, with 3.6-unit plugs (Atlas mini `case 8`).
pub(crate) const TAB_ORIGIN: f32 = 4.;
pub(crate) const TAB_COLUMN_STEP: f32 = 10.;
pub(crate) const TAB_TOP: f32 = 4.;
pub(crate) const TAB_BOTTOM: f32 = 24.;
pub(crate) const TAB_RUN_WIDTH: f32 = 2.5;
pub(crate) const TAB_PLUG: f32 = 3.6;

/// The Atlas's study stock, ink, dye and companion (volume `'e4e0d5 15171a
/// e33223 2148c0 f7b900'`, read as paper, ink, dye, companion and accent).
pub(crate) const STUDY_PAPER: u32 = 0x00E4_E0D5;
pub(crate) const STUDY_INK: u32 = 0x0015_171A;
pub(crate) const STUDY_DYE: u32 = 0x00E3_3223;
pub(crate) const STUDY_COMPANION: u32 = 0x0021_48C0;

/// How far the session's dye mixes into the study's stock and ink (Atlas
/// `volumeInk`: paper `mix(paper, dye, .18)`, ink `mix(ink, dye, .11)`).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.18;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
/// How far the session's ink mixes into the study's dye and companion (Atlas
/// `a = mix(dark ? soft : dye, a, .14)` and `b = mix(dark ? dye : soft, b,
/// .22)` with `dark` false for this light study).
pub(crate) const DYE_DYE_SHARE: f32 = 0.14;
pub(crate) const COMPANION_SHARE: f32 = 0.22;
/// How far the soft ink mixes the dye toward white (the Atlas `p.b`).
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the mapped dye mixes toward white in Mono and Tinted.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// The drawing operations one plate paints, at most: the stock, the seven
/// guides, the six sockets (each ring, shell and well), the two cables (keyline,
/// core, two plugs), the eight lamps and the capsule. An explicit bounded
/// proxy, not a frame time: the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 1 + 7 + 18 + 8 + 8 + 1;

/// `F`'s clamped index: past the sheet's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the sheet's four cuts the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The route row `F` and `C` pick: `F + 5·C` of [`ROUTES`].
pub(crate) fn route(form: u8, cut: u8) -> [u8; 4] {
    let edition = usize::from(clamped_form(form)) + 5 * usize::from(clamped_cut(cut));
    ROUTES[edition]
}

/// One cable's two socket columns (upper, lower) for cable `0` (A) or `1` (B).
pub(crate) fn cable(form: u8, cut: u8, index: usize) -> (f32, f32) {
    let row = route(form, cut);
    let (upper, lower) = if index == 0 {
        (row[0], row[1])
    } else {
        (row[2], row[3])
    };
    (
        SOCKET_X[usize::from(upper).min(2)],
        SOCKET_X[usize::from(lower).min(2)],
    )
}

/// A cubic's `CURVE_SAMPLES` points from `(x0, y0)` with controls `(c1x, c1y)`
/// and `(c2x, c2y)` to `(x1, y1)` — the Atlas `bezierCurveTo(x, 85, y, 38, y,
/// 85)` off `moveTo(x, 23)`.
pub(crate) fn curve(
    from: (f32, f32),
    c1: (f32, f32),
    c2: (f32, f32),
    to: (f32, f32),
) -> Vec<(f32, f32)> {
    (0..=CURVE_SAMPLES)
        .map(|step| {
            let t = step as f32 / CURVE_SAMPLES as f32;
            let u = 1. - t;
            let (a, b, c, d) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
            (
                a * from.0 + b * c1.0 + c * c2.0 + d * to.0,
                a * from.1 + b * c1.1 + c * c2.1 + d * to.1,
            )
        })
        .collect()
}

/// The points of a cable's cubic: the Atlas `moveTo(x, 23); bezierCurveTo(x,
/// 85, y, 38, y, 85)`.
pub(crate) fn cable_curve(upper: f32, lower: f32) -> Vec<(f32, f32)> {
    curve(
        (upper, SOCKET_Y[0]),
        (upper, SOCKET_Y[1]),
        (lower, 38.),
        (lower, SOCKET_Y[1]),
    )
}

/// The points of a circle about `(cx, cy)` of `radius`.
pub(crate) fn circle_points(cx: f32, cy: f32, radius: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / CIRCLE_SAMPLES as f32;
            (cx + radius * turn.cos(), cy + radius * turn.sin())
        })
        .collect()
}

/// The guide `index`'s x position: `14 + 12·(index + 1)`.
pub(crate) fn guide_x(index: usize) -> f32 {
    GUIDE_FIRST + GUIDE_STEP * (index as f32 + 1.)
}

/// Where every socket stands on the expanded plate.
pub(crate) fn sockets() -> Vec<(f32, f32)> {
    SOCKET_X
        .iter()
        .flat_map(|&x| SOCKET_Y.iter().map(move |&y| (x, y)))
        .collect()
}

/// Where lamp `index` stands.
pub(crate) fn lamp(index: usize) -> (f32, f32) {
    (LAMP_X + LAMP_STEP * index as f32, LAMP_Y)
}

/// Which lamp is lit at `elapsed` seconds: `floor(5t) mod 8` (Atlas
/// `Math.floor(t * 5) % 8`).
pub(crate) fn lit_lamp(elapsed: f64) -> usize {
    ((elapsed * LAMP_RATE).floor() as i64).rem_euclid(LAMPS as i64) as usize
}

/// When this process first drew a Patchbay plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The seconds since the first Patchbay plate, or `None` where the plate may
/// not animate (ID-05, MT-02) and on the folded tab, whose strip is still.
pub(crate) fn lamp_clock(animates: bool, density: Density) -> Option<f64> {
    if !animates || density != Density::Expanded {
        return None;
    }
    Some(
        crate::motion::now()
            .saturating_duration_since(epoch())
            .as_secs_f64(),
    )
}

/// Which lamp is lit now: the dye at `lit_lamp`, and none (`None`) where the
/// plate stands still, so every lamp draws dim.
pub(crate) fn lit_now(animates: bool, density: Density) -> Option<usize> {
    lamp_clock(animates, density).map(lit_lamp)
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (PRD §49).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px study box at the tab's leading
/// inset, on the physical left in every locale (PRD §49).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The plate's stock for a session's wash: the Atlas's `#e4e0d5` study paper
/// with 18% of the session's dye in Full colour and the mapped dye mixed 86%
/// to white in Mono and Tinted; the study is not in the Atlas's dark-theme
/// nudge list, so the stock is the same in both themes.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Pale, ColorMode::Full) => paper(wash.mark),
        (Field::Pale, ColorMode::Monochrome | ColorMode::Tinted) => {
            palette::blend(wash.mark, 0xffffff, MODE_STOCK_SHARE)
        }
        (Field::Deep, _) => wash.ground,
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The study's paper for `dye`: `mix(#e4e0d5, dye, .18)`.
pub(crate) fn paper(dye: u32) -> u32 {
    palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE)
}

/// The study's ink for `dye`: `mix(#15171a, dye, .11)`.
pub(crate) fn ink(dye: u32) -> u32 {
    palette::blend(STUDY_INK, dye, INK_DYE_SHARE)
}

/// The soft ink: the dye mixed 52% toward white, the Atlas `p.b`.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The dyed cable and lamp: `mix(dye, #e33223, .14)` (Atlas `A`).
pub(crate) fn dye_ink(reading: Reading) -> u32 {
    palette::blend(reading.mark, STUDY_DYE, DYE_DYE_SHARE)
}

/// The companion cable: `mix(soft, #2148c0, .22)` (Atlas `B`).
pub(crate) fn companion_ink(reading: Reading) -> u32 {
    palette::blend(soft(reading), STUDY_COMPANION, COMPANION_SHARE)
}
