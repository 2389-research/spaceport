// ABOUTME: Broadside's art (PRD §43): the 390 × 108 Atlas volume plate, its disc, slab, dye band, tilted title box, shards and wedge.
// ABOUTME: Data and plain geometry: constants, the Atlas volumeInk, the shard quads, the title tilt and the moving wedge.

//! Treatment 18, Broadside (PRD §43): a 390 × 108 px plate following the Atlas
//! `volumeArt` prototype's `ix = 2` branch (`volume[2]`, `k = 17`), drawn in the
//! canvas at the plate's own size (390 × 108, one unit per logical pixel), with
//! the CSS clip-path `.folio.t17:not(.mini)` cutting the top-left corner:
//! `polygon(0 9%, 91% 0, 100% 0, 100% 100%, 0 100%)`.
//!
//! The expanded plate, in the Atlas's painting order:
//! - `disk(35, 47, 52, A)`: the disc of radius 52 at (35, 47) in the dye `A`
//!   (the Atlas `disk(x, y, r, …)` arcs at radius `r`, so the disc overhangs
//!   the plate's leading and top edges and the clip-path cuts it);
//! - `poly([[56,35],[258,4],[348,80],[57,63]], F)`: the ink slab in `F`;
//! - `poly([[0,90],[380,0],[390,24],[0,102]], A)`: the dye band across the foot;
//! - `at(104, 84, -.172, ...)`: the ink title box `box(-6, -51, 244, 51, F)`
//!   with the host `h` in the paper `P` at 50 px along a `-0.172` radian
//!   baseline from the local (0, -6), maximum 219 units wide;
//! - `shard(362, 46, 18, F)`: `1 + F` parallel cut-paper shards at (362, 46),
//!   radius 18, in `F`, each group rotated `[0, -0.8, 0.7, -0.36, 1.43][F] +
//!   0.73·C` radians;
//! - `mono(cap, 243, 100, 14, F)`: the project caption in the ink `F` at
//!   (243, 100), 14 px;
//! - `type(num2, 7, 66, 47, 'Ticket', safe(A), 70)`: the two-digit ordinal in
//!   the reversed ink over the disc;
//! - `animate`: the paper wedge `poly([[53,34],[168,y-17],[140,y]], P)` with
//!   `y = 12 + 7·sin(1.2·t)`.
//!
//! `F` (`id`) picks `1 + F` shards and the base rotation of the shard group and
//! the folded tab's shards; `C` (`cut`) turns the group a further `0.73`
//! radians each cut. `D` is not read: the Atlas branch draws the plate from `F`,
//! `C` and the clock alone.
//!
//! Inks follow the Atlas `volumeInk` for `k = 17`: the volume's tokens are paper
//! `#f3e8c8`, ink `#1a1916`, `a` `#cd2a17`, `b` `#193777` and `y` `#ffb945`, and
//! its paper has luminance 0.63, so `dark = lum(paper) < .32` is false and the
//! plate is pale in both themes. `k = 17` is not in the Atlas's dark-theme nudge
//! list `[15,16,20,24,30]`, so there is no theme nudge. In Full colour the
//! paper is `mix(#f3e8c8, dye, .18)`, the ink `F` is `mix(#1a1916, dye, .11)`
//! and the dye `A` is `mix(dye, #cd2a17, .14)`; `b` (`mix(soft, #193777, .22)`)
//! and `y` (`mix(other, #ffb945, .45)`) exist in the palette but the `ix = 2`
//! branch paints neither. Mono and Tinted keep the shared VS-06 model: the
//! plate's stock is the mapped dye mixed 86% to white, and each fixed Atlas stop
//! is mapped into the mode's ramp (neutral in Mono, the tint's ramp in Tinted)
//! before it is mixed, as Primary's and International's stops are.
//!
//! The plate is the reading's own ground: the Atlas `P` is the paper the sheet
//! stands on, so the app paints the plate and the host's paper ink with
//! `reading.ground` (the AX-02-adjusted stock), and the plate's 1 px edge with
//! `reading.edge`. The art's two inks are the Atlas's own mixes, un-nudged as
//! the Atlas draws them; every text ink is held to AX-02's text floor over the
//! surface it stands on, and each choice is stated here:
//! - the host is paper over the ink title box while the art is drawn, held to
//!   the text floor over that box ([`host_ink`]); an exhausted workspace (H-06)
//!   draws no box, so the host takes the reading's own text over the plate;
//! - the caption is the Atlas ink `F` over the plate, held to the text floor
//!   ([`caption_ink`]);
//! - the code beside the caption takes the reading's muted ink;
//! - the ordinal is the Atlas `safe(A)` pole (dark `#121317` above 0.32
//!   luminance, white at or below it) held to the text floor over the disc dye
//!   ([`ordinal_ink`]), because the Atlas's binary switch can pick white at as
//!   little as 3:1 on a mid-luminance dye; with no disc drawn it takes the
//!   reading's own text.
//!
//! Deliberate AX-02 additions and deviations from the Atlas branch, each with
//! its reason:
//! - the tilted title box's `-0.172` radians are carried on the glyphs' baseline
//!   anchors, as Gridline carries its shear and International its baselines:
//!   GPUI 0.3 cannot rotate shaped glyphs, and the configured project face
//!   stands in for the condensed display face `'Os'`. The host is fitted to the
//!   Atlas's 219-unit maximum width with the window's shaping ([`host_fit`]), so
//!   a wide glyph or a long host scales rather than leaving the box;
//! - the model's ordinal is `Display`'s `Role::Ordinal` (`#1`), where the Atlas
//!   prints `num2` (`01`) at (7, 66); the app prints the model's ordinal in the
//!   mono face, standing in for `'Ticket'`, centred inside the disc and fitted
//!   into it and to the Atlas's 70-unit maximum width ([`ordinal_scale`]), so
//!   the reversed ink never leaves the circle at any text scale;
//! - the caption is the fitted project uppercased, followed by the pane's code;
//!   the measure step fits the project and the display line separately to the
//!   caption's 135 px room, so the pair is right-anchored inside that room at
//!   the trailing margin (x = 390 − 12) rather than fixed at the Atlas's x = 243:
//!   a short caption starts further right, and an elided project plus its code
//!   never crosses the plate's edge;
//! - the Atlas `.folio:not(.mini)` base 4 px border-radius is not applied: the
//!   clipped pentagon is the plate's one outline ([`plate_outline`]), so its
//!   three unclipped corners are square; the folded tab takes the Atlas `t17`
//!   0 px corners;
//! - the host is `Role::Host`, which the measure step shapes and elides at the
//!   body size while it paints at the Atlas's `50/14` scale ([`HOST_SCALE`]);
//!   the expanded line (host, ordinal and code) is fitted to the Atlas's 219-unit
//!   title-box maximum ([`TITLE_MAX_WIDTH`]), not to the 135 px caption column,
//!   so the oversized host is elided to the box rather than vanishing;
//! - a plate grown for larger text (AX-02) stretches the 390 × 108 sheet with
//!   the plate, as Gridline's and the old Broadside's did, so the ink box grows
//!   with the host: [`tilted_height`] reserves the height where the stretched
//!   box holds the host's capitals and the caption stays on the plate below the
//!   slab.
//!
//! The folded tab is the Atlas's 28 × 28 mini canvas (`W = mini ? 28 : …`),
//! drawn into the tab's 26 px art box: `shard(14, 14, 10, A)` alone, the same
//! `1 + F` shards at the same rotation in the dye `A`, clipped to the mini
//! canvas. The tab reads no clock.
//!
//! Motion: only the paper wedge `poly([[53,34],[168,y-17],[140,y]], P)` moves,
//! with `y = 12 + 7·sin(1.2·t)`; it is drawn after the title box, over the
//! paper, ink and dye it crosses. A plate that may not animate (ID-05, MT-02)
//! stands at phase zero, `y = 12`, and the folded tab draws no wedge.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is the Atlas `ix = 2` branch's, and the pure functions that read
//! them are pinned by `tests/broadside*.rs` without a window. The painter is
//! `broadside/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::{ink_on_chrome, luminance};
use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Reading, Wash};

mod paint;

pub(crate) use paint::body;

/// The treatment ID Broadside draws (PRD §43).
pub(crate) const TREATMENT: u8 = 18;

/// The size the caption is shaped at, against the body's `text_size`: the
/// Atlas's smallest text in the `ix = 2` branch is
/// `mono(cap, 243, 100, 14, F)` at 14 px, which is the body itself.
pub(crate) const PROJECT_SCALE: f32 = 1.0;

/// The size the oversized host is shaped at, against the body's `text_size`:
/// the Atlas draws `type(h, 0, -6, 50, 'Os', P, 219)` at 50 px against its
/// 14 px caption, `50 / 14`.
pub(crate) const HOST_SCALE: f32 = 50. / 14.;

/// The share of the host's size its capitals rise above the baseline, which
/// [`tilted_height`] reserves inside the stretched ink box.
pub(crate) const HOST_CAP: f32 = 0.75;

/// The size the ordinal is shaped at, against the body's `text_size`: the
/// Atlas draws `type(num2, 7, 66, 47, 'Ticket', safe(A), 70)` at 47 px against
/// its 14 px caption, `47 / 14`.
pub(crate) const ORDINAL_SCALE: f32 = 47. / 14.;

/// The room the caption column takes from the plate's leading edge: the Atlas
/// sets the mono caption at x = 243 on the 390 px plate.
pub(crate) const TEXT_LEAD: f32 = 243.;

/// The room the expanded plate keeps clear at its trailing edge: the Atlas's
/// caption ends inside the plate's 12 px margin.
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px outline, which the plate layer strokes instead of the
/// badge's own border: the clipped plate is the badge's shape.
pub(crate) const BORDER: f32 = 1.;

/// The caption's baseline on the 108 px plate: `mono(cap, 243, 100, 14, F)`.
pub(crate) const CAPTION_BASELINE: f32 = 100.;

/// The share of the caption's size above and below its baseline, which the
/// caption's line box and [`tilted_height`] read.
pub(crate) const CAPTION_ASCENT: f32 = 0.8;
pub(crate) const CAPTION_DESCENT: f32 = 0.25;

/// Broadside's expanded plate: 390 × 108 with its own clipped corners, a 6 px
/// line gap and no mark beside the text, because the disc, slab, band, title
/// box and shards are the plate's own canvas (PRD §43). The Atlas
/// `.folio:not(.mini)` base 4 px border-radius is not applied (AX-02 keeps the
/// clipped pentagon as the plate's one outline), so the three unclipped corners
/// are square. The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 6.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Broadside's folded tab: 32 px tall with the Atlas `t17` folded tab's 0 px
/// corners (`.folio.mini:is(.t15,.t16,.t17,…){border-radius:0}`), the sheet's
/// 28-unit mini shard canvas drawn into the 26 px art box that leads the
/// initials, host, ordinal and code (PRD §43).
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

/// The plate and the Atlas `volumeArt` canvas for `k = 17`: 390 × 108, one
/// unit per logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 390.;
pub(crate) const PLATE_HEIGHT: f32 = 108.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The folded tab's 28 × 28 mini canvas (`W = mini ? 28 : …`), drawn into the
/// tab's 26 px art box, as Rose Window's and Gridline's boxes are.
pub(crate) const TAB_BOX: f32 = 28.;

/// The `.folio.t17:not(.mini)` clip-path: the plate's top-left corner cut from
/// 9% of its height down its leading edge to 91% of its width along its top.
pub(crate) const LEADING_CUT: f32 = 0.09;
pub(crate) const TOP_CUT: f32 = 0.91;

/// The disc: `disk(35, 47, 52, A)`. The Atlas `disk(x, y, r, …)` calls
/// `arc(x, y, r, …)`, so the radius is 52 (diameter 104); the plate's clip-path
/// cuts the overhang past the leading and top edges.
pub(crate) const DISC_CENTRE: (f32, f32) = (35., 47.);
pub(crate) const DISC_RADIUS: f32 = 52.;
/// How many points the disc is sampled into, as the neighbours sample theirs.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The ink slab: `poly([[56,35],[258,4],[348,80],[57,63]], F)`. Its lowest
/// point is [`SLAB_FOOT`], which [`tilted_height`] keeps the caption clear of.
pub(crate) const SLAB: [(f32, f32); 4] = [(56., 35.), (258., 4.), (348., 80.), (57., 63.)];
pub(crate) const SLAB_FOOT: f32 = 80.;

/// The dye band across the foot: `poly([[0,90],[380,0],[390,24],[0,102]], A)`.
pub(crate) const BAND: [(f32, f32); 4] = [(0., 90.), (380., 0.), (390., 24.), (0., 102.)];

/// The tilted title box and its host: `at(104, 84, -.172, () => { box(-6, -51,
/// 244, 51, F); type(h, 0, -6, 50, 'Os', P, 219) })`. `TITLE_BOX` is the box's
/// local rectangle (x, y, width, height) and [`HOST_BASELINE`] the host's
/// baseline anchor in the same local frame.
pub(crate) const TITLE_ORIGIN: (f32, f32) = (104., 84.);
pub(crate) const TITLE_TILT: f32 = -0.172;
pub(crate) const TITLE_BOX: (f32, f32, f32, f32) = (-6., -51., 244., 51.);
pub(crate) const HOST_BASELINE: (f32, f32) = (0., -6.);
/// The Atlas's 219-unit maximum width for the host's text in the title box
/// (`type(h, 0, -6, 50, 'Os', P, 219)`): the room the measure step fits the
/// expanded line to, so the oversized host is elided to the title box rather
/// than to the caption column.
pub(crate) const TITLE_MAX_WIDTH: f32 = 219.;
/// The local room above the host's baseline inside the title box (`-6 − -51`),
/// which [`tilted_height`] stretches to hold the host's capitals.
pub(crate) const TITLE_HEADROOM: f32 = 45.;

/// The shard group: `shard(362, 46, 18, F)`.
pub(crate) const SHARD_CENTRE: (f32, f32) = (362., 46.);
pub(crate) const SHARD_RADIUS: f32 = 18.;
/// `F`'s five base rotations in radians (`[0, −0.8, 0.7, −0.36, 1.43][id]`).
pub(crate) const SHARD_ANGLES: [f32; 5] = [0., -0.8, 0.7, -0.36, 1.43];
/// The rotation `C` adds to the shard group, `0.73·C`.
pub(crate) const SHARD_CUT_ROTATION: f32 = 0.73;
/// One shard in the Atlas's `shard()`: a quadrilateral `[-r, off]` to
/// `[r, off − .35r]` across its top, `[r, off + 1.22r/(id+1)]` and
/// `[-r, off + 1.12r/(id+1)]` along its foot, at `off = i·2r/(id+1) − r`.
pub(crate) const SHARD_TOP: f32 = 0.35;
pub(crate) const SHARD_FOOT_RIGHT: f32 = 1.22;
pub(crate) const SHARD_FOOT_LEFT: f32 = 1.12;
/// The most shards `F` creates: `1 + F` for the Atlas's five forms.
#[cfg(test)]
pub(crate) const SHARDS: usize = 5;

/// The folded tab's shard: `shard(14, 14, 10, A)` on the 28 × 28 mini canvas.
pub(crate) const TAB_SHARD_CENTRE: (f32, f32) = (14., 14.);
pub(crate) const TAB_SHARD_RADIUS: f32 = 10.;

/// The moving paper wedge: `animate = t => { let y = 12 + 7·sin(t·1.2);
/// poly([[53,34],[168,y-17],[140,y]], P) }`.
pub(crate) const WEDGE_LEAD: (f32, f32) = (53., 34.);
pub(crate) const WEDGE_APEX_X: f32 = 168.;
pub(crate) const WEDGE_APEX_DROP: f32 = 17.;
pub(crate) const WEDGE_TRAIL_X: f32 = 140.;
pub(crate) const WEDGE_MID: f32 = 12.;
pub(crate) const WEDGE_SWING: f32 = 7.;
/// The wedge's angular rate in radians a second (`t·1.2`).
pub(crate) const WEDGE_RATE: f64 = 1.2;

/// The share of the disc's box the ordinal's run may use across and down, so
/// the reversed number stays inside the circle at any text scale (AX-02).
pub(crate) const ORDINAL_WIDTH_SHARE: f32 = 0.72;
pub(crate) const ORDINAL_HEIGHT_SHARE: f32 = 0.5;
/// The Atlas ordinal's maximum width (`type(num2, 7, 66, 47, …, 70)`).
pub(crate) const ORDINAL_MAX_WIDTH: f32 = 70.;

/// The Atlas `volumeInk` tokens for `k = 17`: paper, ink and the `a` dye stop.
/// The `b` (`#193777`) and `y` (`#ffb945`) tokens exist in the volume palette
/// but the `ix = 2` branch paints neither.
pub(crate) const PAPER: u32 = 0xF3E8C8;
pub(crate) const INK: u32 = 0x1A1916;
pub(crate) const A_STOP: u32 = 0xCD2A17;
/// How far the session's dye mixes into the paper, the ink and the dye stop
/// (Atlas `volumeInk`: paper `mix(paper, dye, .18)`, ink `mix(ink, dye, .11)`,
/// `a = mix(dye, a, .14)` with `dark` false for this light study).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.18;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
pub(crate) const A_SHARE: f32 = 0.14;
/// How much white the mapped dye mixes toward on the pale stock in Mono and
/// Tinted, as Gridline's, Cassette's and Primary's pale stocks do.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// The luminance above which the Atlas's `safe(v)` picks the dark reversed ink,
/// and the two inks it picks between.
pub(crate) const SAFE_LIGHT_ABOVE: f32 = 0.32;
pub(crate) const DARK_INK: u32 = 0x121317;
pub(crate) const WHITE: u32 = 0xFFFFFF;

/// The drawing operations one plate paints, at most: the plate's own fill and
/// edge (2), the disc, the ink slab, the dye band and the title box (4), the
/// host's shaped line, the shards (`1 + F`), the wedge, the ordinal's shaped
/// line and the caption's project and code (2). An explicit bounded proxy, not
/// a frame time: glyph rasterisation is the text system's cache and the native
/// frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 11 + SHARDS;

/// The form index `F` reads: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` reads: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// How many parallel shards `F` creates: `1 + F`.
pub(crate) fn shard_count(form: u8) -> usize {
    1 + usize::from(clamped_form(form))
}

/// The rotation `F` and `C` give the shard group:
/// `[0, −0.8, 0.7, −0.36, 1.43][F] + 0.73·C` radians.
pub(crate) fn shard_angle(form: u8, cut: u8) -> f32 {
    SHARD_ANGLES[usize::from(clamped_form(form))] + SHARD_CUT_ROTATION * f32::from(clamped_cut(cut))
}

/// A point at `radius` from `centre` in direction `angle` (screen coordinates,
/// y down).
pub(crate) fn polar(centre: (f32, f32), radius: f32, angle: f32) -> (f32, f32) {
    (
        centre.0 + radius * angle.cos(),
        centre.1 + radius * angle.sin(),
    )
}

/// The disc's outline about [`DISC_CENTRE`], sampled [`CIRCLE_SAMPLES`] times
/// from angle zero.
pub(crate) fn disc() -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / CIRCLE_SAMPLES as f32;
            polar(DISC_CENTRE, DISC_RADIUS, turn)
        })
        .collect()
}

/// `point` rotated about `centre` by `angle` radians (positive clockwise on
/// screen).
pub(crate) fn rotate(point: (f32, f32), centre: (f32, f32), angle: f32) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    let (dx, dy) = (point.0 - centre.0, point.1 - centre.1);
    (
        centre.0 + dx * cos - dy * sin,
        centre.1 + dx * sin + dy * cos,
    )
}

/// A point of the tilted title frame, `local` from the frame's origin, in the
/// sheet's canvas: `at(104, 84, -.172, …)`.
pub(crate) fn title_point(local: (f32, f32)) -> (f32, f32) {
    rotate(
        (TITLE_ORIGIN.0 + local.0, TITLE_ORIGIN.1 + local.1),
        TITLE_ORIGIN,
        TITLE_TILT,
    )
}

/// The title box's four corners in the sheet's canvas, clockwise from its local
/// upper left: `box(-6, -51, 244, 51, F)` turned `-.172` about (104, 84).
pub(crate) fn title_box() -> [(f32, f32); 4] {
    let (x, y, width, height) = TITLE_BOX;
    [
        title_point((x, y)),
        title_point((x + width, y)),
        title_point((x + width, y + height)),
        title_point((x, y + height)),
    ]
}

/// The host's baseline origin in the sheet's canvas: `type(h, 0, -6, …)` in the
/// tilted title frame.
pub(crate) fn host_origin() -> (f32, f32) {
    title_point(HOST_BASELINE)
}

/// The point `advance` along the host's `-.172` radian baseline from
/// [`host_origin`], in the sheet's canvas.
pub(crate) fn host_point(advance: f32) -> (f32, f32) {
    let (sin, cos) = TITLE_TILT.sin_cos();
    let (x, y) = host_origin();
    (x + advance * cos, y + advance * sin)
}

/// One shard group's unrotated quads: `1 + F` parallel cut-paper shards of
/// `radius` centred on the origin, in the Atlas `shard()` geometry.
pub(crate) fn shard_quads(form: u8, radius: f32) -> Vec<[(f32, f32); 4]> {
    let count = shard_count(form);
    let pitch = 2. * radius / count as f32;
    (0..count)
        .map(|shard| {
            let off = shard as f32 * pitch - radius;
            [
                (-radius, off),
                (radius, off - radius * SHARD_TOP),
                (radius, off + radius * SHARD_FOOT_RIGHT / count as f32),
                (-radius, off + radius * SHARD_FOOT_LEFT / count as f32),
            ]
        })
        .collect()
}

/// `form`'s shards at `cut` in the sheet's canvas: `shard(362, 46, 18, F)`.
pub(crate) fn shards(form: u8, cut: u8) -> Vec<[(f32, f32); 4]> {
    let angle = shard_angle(form, cut);
    shard_quads(form, SHARD_RADIUS)
        .into_iter()
        .map(|quad| {
            quad.map(|point| {
                let turned = rotate(point, (0., 0.), angle);
                (SHARD_CENTRE.0 + turned.0, SHARD_CENTRE.1 + turned.1)
            })
        })
        .collect()
}

/// `form`'s shards at `cut` in the folded tab's 28 × 28 mini canvas:
/// `shard(14, 14, 10, A)`.
pub(crate) fn tab_shards(form: u8, cut: u8) -> Vec<[(f32, f32); 4]> {
    let angle = shard_angle(form, cut);
    shard_quads(form, TAB_SHARD_RADIUS)
        .into_iter()
        .map(|quad| {
            quad.map(|point| {
                let turned = rotate(point, (0., 0.), angle);
                (TAB_SHARD_CENTRE.0 + turned.0, TAB_SHARD_CENTRE.1 + turned.1)
            })
        })
        .collect()
}

/// The moving paper wedge at `phase`: `[[53, 34], [168, y − 17], [140, y]]`
/// with `y = 12 + 7·sin(phase)`.
pub(crate) fn wedge(phase: f32) -> [(f32, f32); 3] {
    let y = WEDGE_MID + WEDGE_SWING * phase.sin();
    [
        WEDGE_LEAD,
        (WEDGE_APEX_X, y - WEDGE_APEX_DROP),
        (WEDGE_TRAIL_X, y),
    ]
}

/// The plate's clip-path outline in the plate's own pixels: `polygon(0 9%,
/// 91% 0, 100% 0, 100% 100%, 0 100%)`.
pub(crate) fn plate_outline(width: f32, height: f32) -> [(f32, f32); 5] {
    [
        (0., height * LEADING_CUT),
        (width * TOP_CUT, 0.),
        (width, 0.),
        (width, height),
        (0., height),
    ]
}

/// The host's shape size at `text_size`: the Atlas's 50 px against its 14 px
/// caption.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// `text` uppercased, as the Atlas's `h = host.toUpperCase()` and
/// `cap = name.toUpperCase()` set the title and the caption; the cases are the
/// configured face's, as Departures and Gridline take the Atlas's
/// `text-transform: uppercase`.
pub(crate) fn upper(text: &str) -> String {
    text.chars().flat_map(char::to_uppercase).collect()
}

/// The ordinal's shape size at `text_size`: the Atlas's 47 px against its 14 px
/// caption.
pub(crate) fn ordinal_size(text_size: f32) -> f32 {
    text_size * ORDINAL_SCALE
}

/// The caption's baseline on a plate `height` tall: 100 of the 108 px sheet,
/// scaled with the stretched sheet.
pub(crate) fn caption_baseline(height: f32) -> f32 {
    CAPTION_BASELINE * height / PLATE_HEIGHT
}

/// The caption's line-box top on a plate `height` tall: its baseline less the
/// caption's ascent.
pub(crate) fn caption_top(height: f32, text_size: f32) -> f32 {
    caption_baseline(height) - text_size * CAPTION_ASCENT
}

/// The largest scale in `0..=1` at which the host shaped `width` wide fits the
/// Atlas's [`TITLE_MAX_WIDTH`] maximum, as the Atlas's `fillText` maximum does
/// (AX-02: a wide glyph or long host scales rather than leaving the box).
pub(crate) fn host_fit(width: f32) -> f32 {
    if width <= 0. {
        return 1.;
    }
    (TITLE_MAX_WIDTH / width).min(1.)
}

/// The scale that fits an ordinal shaped `width` by `height` into the disc's
/// `box_width` by `box_height` and the Atlas's [`ORDINAL_MAX_WIDTH`]: at most
/// one, never growing a short run, so the reversed number never leaves the
/// circle at any text scale (AX-02).
pub(crate) fn ordinal_scale(width: f32, height: f32, box_width: f32, box_height: f32) -> f32 {
    if width <= 0. || height <= 0. {
        return 1.;
    }
    (ORDINAL_MAX_WIDTH / width)
        .min(box_width * ORDINAL_WIDTH_SHARE / width)
        .min(box_height * ORDINAL_HEIGHT_SHARE / height)
        .min(1.)
}

/// The plate height a grown plate reserves for `text_size`: the sheet stretches
/// with the plate, so the height where the title box's 45-unit headroom holds
/// the host's capitals, and where the caption's line stands below the ink slab
/// and inside the foot, is the height a full-size host and caption need (AX-02).
pub(crate) fn tilted_height(text_size: f32) -> f32 {
    let head = host_size(text_size) * HOST_CAP * PLATE_HEIGHT / TITLE_HEADROOM;
    let above_slab = text_size * CAPTION_ASCENT * PLATE_HEIGHT / (CAPTION_BASELINE - SLAB_FOOT);
    let foot = text_size * CAPTION_DESCENT * PLATE_HEIGHT / (PLATE_HEIGHT - CAPTION_BASELINE);
    PLATE_HEIGHT.max(head).max(above_slab).max(foot)
}

/// The signed area of a polygon: positive when its vertices run clockwise in
/// screen coordinates (y down).
fn signed_area(points: &[(f32, f32)]) -> f32 {
    let mut sum = 0.;
    for index in 0..points.len() {
        let (x1, y1) = points[index];
        let (x2, y2) = points[(index + 1) % points.len()];
        sum += x1 * y2 - x2 * y1;
    }
    sum * 0.5
}

/// Where the segment `p`–`q` crosses the infinite edge `a`–`b`.
fn crossing(p: (f32, f32), q: (f32, f32), a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let d = (q.0 - p.0, q.1 - p.1);
    let e = (b.0 - a.0, b.1 - a.1);
    let denominator = d.0 * e.1 - d.1 * e.0;
    if denominator.abs() < f32::EPSILON {
        return q;
    }
    let t = ((a.0 - p.0) * e.1 - (a.1 - p.1) * e.0) / denominator;
    (p.0 + d.0 * t, p.1 + d.1 * t)
}

/// The part of `subject` inside the convex `clip` polygon (Sutherland–Hodgman),
/// in the polygon's own coordinates. The clip is oriented clockwise in screen
/// coordinates before clipping, whatever order its vertices arrive in.
pub(crate) fn clip_convex(subject: &[(f32, f32)], clip: &[(f32, f32)]) -> Vec<(f32, f32)> {
    if subject.len() < 3 || clip.len() < 3 {
        return Vec::new();
    }
    let mut clip = clip.to_vec();
    if signed_area(&clip) < 0. {
        clip.reverse();
    }
    let mut output = subject.to_vec();
    for index in 0..clip.len() {
        if output.is_empty() {
            break;
        }
        let a = clip[index];
        let b = clip[(index + 1) % clip.len()];
        // Clockwise in screen coordinates (y down): the interior lies where
        // this cross product is positive.
        let inside = |point: (f32, f32)| {
            (b.0 - a.0) * (point.1 - a.1) - (b.1 - a.1) * (point.0 - a.0) >= -1e-4
        };
        let mut next: Vec<(f32, f32)> = Vec::with_capacity(output.len() + 2);
        for current in 0..output.len() {
            let point = output[current];
            let previous = output[(current + output.len() - 1) % output.len()];
            match (inside(point), inside(previous)) {
                (true, true) => next.push(point),
                (true, false) => {
                    next.push(crossing(previous, point, a, b));
                    next.push(point);
                }
                (false, true) => next.push(crossing(previous, point, a, b)),
                (false, false) => {}
            }
        }
        output = next;
    }
    output
}

/// When this process first drew a Broadside plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The wedge's phase `elapsed` seconds after the plate was first drawn:
/// `1.2` radians a second, reduced to one turn in `f64` before the cast so a
/// window open for weeks never loses the wedge's place.
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    ((elapsed * WEDGE_RATE) % std::f64::consts::TAU) as f32
}

/// The wedge's phase now: frozen at zero, the rest frame where `y = 12`, where
/// the plate may not animate (ID-05, MT-02), and advancing `1.2` radians a
/// second otherwise.
pub(crate) fn phase(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    phase_at(elapsed)
}

/// The tint hue a wash means: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as the palette reads it.
pub(crate) fn hue(tint: Tint, theme: &Theme) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => theme.primary(),
    }
}

/// The Atlas stop `colour` mapped into `mode`'s ramp: unchanged in Full colour,
/// the neutral value in Monochrome and `hue`'s ramp in Tinted (VS-06).
pub(crate) fn mode_stop(colour: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => colour,
        ColorMode::Monochrome => palette::neutral(colour),
        ColorMode::Tinted => palette::tinted(colour, hue),
    }
}

/// The Atlas ink `F` for the plate's dye: `mix(#1a1916, dye, .11)`, with the
/// #1a1916 stop mapped into the colour mode first.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The Atlas dye `A` for the plate's dye: `mix(dye, #cd2a17, .14)`, with the
/// #cd2a17 stop mapped into the colour mode first.
pub(crate) fn dye(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(A_STOP, mode, hue), A_SHARE)
}

/// The Atlas `safe(v)`: `#121317` above 0.32 luminance and `#ffffff` at or
/// below it.
pub(crate) fn safe_ink(backing: u32) -> u32 {
    if luminance(backing) > SAFE_LIGHT_ABOVE {
        DARK_INK
    } else {
        WHITE
    }
}

/// The ink the ordinal inside the drawn disc takes: the Atlas `safe(A)` pole
/// mapped into the colour mode and held to
/// [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the disc dye, so a
/// mid-luminance dye gets an ink the Atlas's binary switch would not pick at
/// 3:1; where an exhausted workspace draws no disc, the reading's own text over
/// the plate (H-06, AX-02).
pub(crate) fn ordinal_ink(drawn: bool, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if drawn {
        let backing = dye(reading, mode, hue);
        let pole = mode_stop(safe_ink(backing), mode, hue);
        ink_on_chrome(pole, [backing; 3], palette::TEXT_CONTRAST)
    } else {
        reading.text
    }
}

/// The ink the caption takes: the Atlas ink `F` held to
/// [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the plate's ground (AX-02).
pub(crate) fn caption_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink_on_chrome(
        ink(reading, mode, hue),
        [reading.ground; 3],
        palette::TEXT_CONTRAST,
    )
}

/// The ink the host title takes: the plate's paper `P` over the Atlas's ink `F`
/// title box, held to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over that box;
/// where an exhausted workspace draws no box, the reading's own text over the
/// plate (H-06, AX-02).
pub(crate) fn host_ink(drawn: bool, reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    if drawn {
        ink_on_chrome(
            reading.ground,
            [ink(reading, mode, hue); 3],
            palette::TEXT_CONTRAST,
        )
    } else {
        reading.text
    }
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` paper for `k = 17` — `#f3e8c8` with 18% of the dye in Full
/// colour and the mapped dye mixed 86% to white in Mono and Tinted. The stock
/// field is the ground itself: the folded tab carries no separate stock.
pub(crate) fn stock(wash: Wash, mode: ColorMode) -> Wash {
    let ground = match mode {
        ColorMode::Full => palette::blend(PAPER, wash.mark, PAPER_DYE_SHARE),
        ColorMode::Monochrome | ColorMode::Tinted => {
            palette::blend(wash.mark, WHITE, MODE_STOCK_SHARE)
        }
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: a bounded proxy (at most [`MAX_PRIMITIVES`]), never a timing. The
/// expanded plate counts its own fill and edge, the disc, the slab, the band
/// and the title box, the host's shaped line, `1 + F` shards, the wedge, the
/// ordinal's shaped line and the caption's project and code; the folded tab
/// draws the fitted shards alone.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: super::display::Density) -> usize {
    let _ = cut;
    let count = shard_count(form);
    match density {
        super::display::Density::Expanded => 11 + count,
        super::display::Density::Tab => count,
    }
}

/// Where one plate's canvas stands, in the plate's own pixels: the sheet origin
/// and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The sheet origin across the plate.
    pub(crate) x: f32,
    /// The sheet origin down the plate.
    pub(crate) y: f32,
    /// One sheet unit across, in logical pixels.
    pub(crate) ux: f32,
    /// One sheet unit down, in logical pixels.
    pub(crate) uy: f32,
}

impl Frame {
    /// The expanded plate's frame: the 390 × 108 sheet stretched over the plate,
    /// one unit per pixel at the standard plate. A plate grown for larger text
    /// stretches the sheet with it, so the title box grows with the host
    /// (AX-02), as Gridline's sheet grows with its plate.
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: area.width() / CANVAS_WIDTH,
            uy: area.height() / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the Atlas's 28 × 28 mini canvas drawn into the
    /// tab's 26 px art box at one scale, one unit being `mark / TAB_BOX` logical
    /// pixels.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / TAB_BOX;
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

/// The art canvas in the expanded plate: the whole plate, whose clipped
/// `.folio.t17` shape the treatment draws itself.
pub(crate) fn art_box(rect: Rect) -> Rect {
    rect
}

/// The art box in the folded tab: the 26 px shard box at the tab's leading
/// inset, on the physical left in every locale (PRD §43).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The disc's bounding box on `rect`, in `rect`'s own coordinates: the box the
/// ordinal is centred in, the radius-52 disc through `Frame::expanded(rect)`,
/// so the ordinal sits exactly in the painted disc. The box overhangs the
/// plate's leading (17 px) and top (5 px) edges, as the Atlas disc does.
pub(crate) fn disc_box(rect: Rect) -> Rect {
    let frame = Frame::expanded(rect);
    let (cx, cy) = frame.point(DISC_CENTRE.0, DISC_CENTRE.1);
    let rx = DISC_RADIUS * frame.ux;
    let ry = DISC_RADIUS * frame.uy;
    Rect::new(cx - rx, cy - ry, 2. * rx, 2. * ry)
}
