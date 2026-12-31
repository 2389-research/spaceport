// ABOUTME: Rose Window's art (PRD §39): the 370 × 111 stained-glass plate, its sectors, facets, spokes and boss.
// ABOUTME: Data and plain geometry: constants, facet polygons, leadwork spokes, bosses and the folded rosette.

//! Treatment 14, Rose Window (PRD §39): a 370 × 111 px plate with a 56 px
//! rounded nose on its leading corners and 5 px corners on its trailing edge
//! (Atlas `.t13:not(.mini) { width: 370px; height: 111px; border-radius:
//! 56px 5px 5px 56px }`), the rosette centred at (57, 54) in the sheet's
//! 380 × 108 canvas stretched over the plate (Atlas `device()`: `k === 13`),
//! and the project and host column 33% in from the leading edge with a 10 px
//! line gap (Atlas `.t13:not(.mini) .main { left: 33% }`, `.more:not(.mini)
//! .main { gap: 10px }`).
//!
//! The sheet's construction: a 50-unit disc at (57, 54) filled in the deep ink
//! `mix(dye, black, .68)` and rimmed in the light ink `mix(dye, white, .77)`
//! (1.2 units); `F`'s `n` sectors, each at `z = j·TAU/n + F·0.2`, split into
//! two facets (`q = 0` on the `z − PI/n` side and `q = 1` on `z + PI/n`), each
//! a quad of radii (8 @ z, 29 @ i, 47 @ z, 24 @ z) over a triangle of (29 @ i,
//! 47 @ z, 47 @ i); the quads take the second ink on `q = 0` and the blend
//! `mix(dye, second ink, 0.55 + 0.42·sin(0.7·t + z))` on `q = 1`, the
//! triangles the dye on `q = 0` and the light ink on `q = 1`, and every facet
//! is outlined in the plate's ground (1.45 units on the quad, 1.1 on the
//! triangle) as its opaque lead lines. Then the leadwork spokes — `2n` points
//! alternating 10 and 21 units (28 in the folded tab) from angle zero, filled
//! in the light ink and stroked in the deep ink (1.4) — and `C`'s boss: a
//! disc of radius `[4, 14, 17, 6][C]` in the deep ink, the 9-unit light
//! opening for `C` 2 and the 41-unit light ring (6 wide) for `C` 3.
//!
//! `F` selects the sector count `[5, 8, 4, 13, 6]` and shifts every sector by
//! `F·0.2` radians; `C` the boss radius and its opening, ring or, in the
//! folded tab, the polarity: the tab adds `spokes(57, 54, n, 14, 38, −PI/2)`
//! filled in the light ink and stroked in the deep ink for odd cuts and the
//! reverse for even ones, its own 15-unit boss for `C` 1 (stroked in the light
//! ink, 2 wide), the 19-unit light disc with the 9-unit deep opening for
//! `C` 2 and the 44-unit light ring (8 wide) for `C` 3. The tab draws the same
//! sectors and facets scaled 0.24 about the origin and shifted 5 units left,
//! so the rosette's centre lands at (12.48, 12.96) in its 26 px box, and it
//! reads no clock. `D` is not read: the sheet draws this treatment from `F`,
//! `C` and the clock alone.
//!
//! The plate is always dark. The Atlas `newInk` sets `dark =
//! [7,8,9,13].includes(k)`, which is true for `k = 13` in both themes, so the
//! ground is the shared model's deep 74% black wash and the only field the
//! reading is derived on is [`Field::Deep`](super::palette::Field::Deep). The
//! lead lines are the plate's ground and the inks are the shared reading's:
//! the dye, the second ink, the deep ink `mix(dye, black, .68)` and the light
//! ink `mix(dye, white, .77)`. The facet blends and the light fills over
//! bright facets are the Atlas's own pairs, as its drawing states them.
//!
//! Motion: the `q = 1` quads fade between the dye and the second ink at 0.7
//! rad/s — `0.55 + 0.42·sin(0.7·t + z)`, so brightness stays between 0.13 and
//! 0.97 — while the leadwork, the spokes, the boss and the folded tab stay
//! fixed (PRD §39: "Vary facet brightness gently while the leadwork stays
//! fixed"). A plate that may not animate (ID-05, MT-02) stands at phase zero.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §39's or the Atlas's, and the pure functions that read them
//! are pinned by `tests/rosewindow.rs` without a window. The painter is
//! `rosewindow/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Reading};
use spaceport_settings::contrast::ink_on_chrome;

mod paint;

pub(crate) use paint::body;

/// The treatment ID Rose Window draws (PRD §39).
pub(crate) const TREATMENT: u8 = 14;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws it `8.4cqw` on the 370 px plate (31.08 px) against the sheet's
/// `4.3cqw` host (15.91 px), 1.9535 times the body (Atlas `.t13 .project` and
/// `.more .host`).
pub(crate) const PROJECT_SCALE: f32 = 1.9535;

/// The room the text column takes from the plate's leading edge: the Atlas
/// `.t13:not(.mini) .main { left: 33% }` rule on the 370 px plate.
const LEAD_SHARE: f32 = 0.33;
pub(crate) const TEXT_LEAD: f32 = PLATE_WIDTH * LEAD_SHARE;

/// The room the expanded plate keeps clear at its trailing edge: the anchor's
/// own 12 px, so the fitted project and host line never run into the rounded
/// corner.
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Rose Window's expanded plate: 370 × 111, a 56 px nose on the leading
/// corners, 5 px trailing corners, a 10 px line gap and no mark beside the
/// text, because the rosette is the plate's own canvas (PRD §39). The width is
/// fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 5.,
    corners_left: 56.,
    corners_right: 5.,
    gap: 10.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Rose Window's folded tab: 32 px tall, the app's 6 px control radius, with
/// the sheet's 26 px rosette box leading the initials, host, ordinal and code
/// (PRD §39: "Center the rosette at 26 px").
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The sheet's canvas, which `device()` draws in for every treatment (PRD
/// §39): 380 × 108, stretched over the 370 × 111 plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §39).
pub(crate) const PLATE_WIDTH: f32 = 370.;
pub(crate) const PLATE_HEIGHT: f32 = 111.;
/// The folded tab's 26 × 26 art box: the sheet's mini canvas drawn scaled 0.24
/// and shifted 5 units left, so the rosette's centre lands at (12.48, 12.96)
/// in it (Atlas mini `g.scale(.24,.24); g.translate(-5,0)`), matching
/// Departures', Waterfall's, Ex Libris's, Gridline's, Truss's and Cassette's
/// 26 px boxes.
pub(crate) const TAB_BOX: f32 = 26.;
pub(crate) const TAB_SCALE: f32 = 0.24;
pub(crate) const TAB_SHIFT: f32 = -5.;

/// The rosette's centre in the sheet's canvas (PRD §39: "Center a 50-unit
/// stained-glass disc at (57,54)").
pub(crate) const CENTRE: (f32, f32) = (57., 54.);
/// The disc's radius and its light rim stroke (Atlas `disk(57,54,50,deep,
/// light,1.2)`).
pub(crate) const DISC_RADIUS: f32 = 50.;
pub(crate) const DISC_STROKE: f32 = 1.2;

/// `F`'s sector counts (PRD §39: "[5,8,4,13,6] sectors").
pub(crate) const SECTORS: [u8; 5] = [5, 8, 4, 13, 6];
/// The angle every sector is shifted by, per form (Atlas `z = j·TAU/n + id*.2`).
pub(crate) const SECTOR_SHIFT: f32 = 0.2;

/// Each sector's two facets, in radii from the centre: the quad (8 @ z, 29 @
/// i, 47 @ z, 24 @ z) and the triangle (29 @ i, 47 @ z, 47 @ i) (Atlas
/// `pts=[point(…,8,z),point(…,29,i),point(…,47,z),point(…,24,z)]` and
/// `path([point(…,29,i),point(…,47,z),point(…,47,i)])`).
pub(crate) const QUAD_RADII: [f32; 4] = [8., 29., 47., 24.];
pub(crate) const TRIANGLE_RADII: [f32; 3] = [29., 47., 47.];

/// The lead lines' widths: the quad's outline (1.45) and the triangle's (1.1).
pub(crate) const QUAD_LEAD: f32 = 1.45;
pub(crate) const TRIANGLE_LEAD: f32 = 1.1;

/// The leadwork spokes: `2n` points alternating the low and high radius, from
/// the start angle; 10 and 21 units on the expanded plate and 10 and 28 in the
/// folded tab (Atlas `spokes(57,54,n,10,mini?28:21)`), filled in the light ink
/// and stroked in the deep ink 1.4 wide.
pub(crate) const SPOKE_LOW: f32 = 10.;
pub(crate) const SPOKE_HIGH: f32 = 21.;
pub(crate) const TAB_SPOKE_REACH: f32 = 28.;
pub(crate) const SPOKE_STROKE: f32 = 1.4;

/// The folded tab's own spokes: `spokes(57,54,n,14,38,-1.57)` filled and
/// stroked in the light and deep inks by `C` parity, 3 wide.
pub(crate) const TAB_SPOKE_LOW: f32 = 14.;
pub(crate) const TAB_SPOKE_HIGH: f32 = 38.;
pub(crate) const TAB_SPOKE_START: f32 = -std::f32::consts::FRAC_PI_2;
pub(crate) const TAB_SPOKE_STROKE: f32 = 3.;

/// `C`'s boss radii on the expanded plate (PRD §39: "Boss radii are
/// [4,14,17,6]"), the hollow opening for `C` 2 and the outer band for `C` 3.
pub(crate) const BOSS_RADII: [f32; 4] = [4., 14., 17., 6.];
pub(crate) const HOLLOW_OPENING: f32 = 9.;
pub(crate) const OUTER_BAND: f32 = 41.;
pub(crate) const OUTER_BAND_STROKE: f32 = 6.;

/// The folded tab's `C` 1 boss, `C` 2 discs and `C` 3 ring (Atlas mini
/// `device()` block, `k === 13`).
pub(crate) const TAB_BOSS: f32 = 15.;
pub(crate) const TAB_BOSS_STROKE: f32 = 2.;
pub(crate) const TAB_DISC: f32 = 19.;
pub(crate) const TAB_DISC_STROKE: f32 = 3.;
pub(crate) const TAB_OPENING: f32 = 9.;
pub(crate) const TAB_BAND: f32 = 44.;
pub(crate) const TAB_BAND_STROKE: f32 = 8.;

/// The facet brightness's rate in radians a second, its base share and its
/// amplitude: the Atlas `mix(a, b, .55 + .42·sin(.7·t + z))`, so the blend
/// stays between 0.13 and 0.97.
pub(crate) const FACET_RATE: f64 = 0.7;
pub(crate) const FACET_BASE: f32 = 0.55;
pub(crate) const FACET_AMPLITUDE: f32 = 0.42;

/// How far the deep ink mixes the dye toward black (Atlas `mix(a, black, .68)`).
pub(crate) const DEEP_SHARE: f32 = 0.68;
/// How far the light ink mixes the dye toward white (Atlas `mix(a, white, .77)`).
pub(crate) const LIGHT_SHARE: f32 = 0.77;

/// The drawing operations one plate paints, at most: the disc's fill and rim,
/// eight lead-lined fills per sector (two quads and two triangles, each with
/// its outline), the spokes' fill and stroke, the boss and either its opening
/// or its band. The folded tab adds its own spokes and its cut's discs. An
/// explicit bounded proxy, not a frame time: glyph rasterisation is the text
/// system's cache and the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = {
    let sectors = SECTORS[3] as usize;
    let general = 2 + 8 * sectors + 2 + 1 + 1;
    general + 2 + 3
};

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The sector count `F` draws (PRD §39: "[5,8,4,13,6] sectors").
pub(crate) fn sectors(form: u8) -> u8 {
    SECTORS[usize::from(clamped_form(form))]
}

/// The boss radius `C` draws on the expanded plate (PRD §39: "[4,14,17,6]").
pub(crate) fn boss_radius(cut: u8) -> f32 {
    BOSS_RADII[usize::from(clamped_cut(cut))]
}

/// A point of the sheet's canvas at `radius` from `centre` in direction
/// `angle` (Atlas `point(x,y,r,z)`).
pub(crate) fn polar(centre: (f32, f32), radius: f32, angle: f32) -> (f32, f32) {
    (
        centre.0 + radius * angle.cos(),
        centre.1 + radius * angle.sin(),
    )
}

/// One facet of one sector: the sector's own angle `z` and the inner angle
/// `i = z ± PI/n` of the half `q` it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Facet {
    /// The sector's index, 0-based.
    pub(crate) j: u8,
    /// Which half of the sector: 0 is the `z − PI/n` side, 1 the `z + PI/n`
    /// side (Atlas `q`).
    pub(crate) q: u8,
    /// The sector's outer vertex angle `z = j·TAU/n + F·0.2`.
    pub(crate) z: f32,
    /// The inner vertex angle `i = z + (q ? 1 : −1)·PI/n`.
    pub(crate) i: f32,
}

/// `form`'s facets in painting order: for each of `F`'s sectors `j`, the
/// `z − PI/n` half and the `z + PI/n` half (Atlas `for j … for q`).
pub(crate) fn facets(form: u8) -> Vec<Facet> {
    let count = f32::from(sectors(form));
    let turn = std::f32::consts::TAU / count;
    let half = std::f32::consts::PI / count;
    let shift = f32::from(clamped_form(form)) * SECTOR_SHIFT;
    let mut drawn = Vec::with_capacity(usize::from(sectors(form)) * 2);
    for j in 0..sectors(form) {
        let z = f32::from(j) * turn + shift;
        for q in 0..2u8 {
            let i = z + if q == 1 { half } else { -half };
            drawn.push(Facet { j, q, z, i });
        }
    }
    drawn
}

/// Facet `f`'s quad: (8 @ z, 29 @ i, 47 @ z, 24 @ z) (Atlas `pts`).
pub(crate) fn quad(f: Facet) -> [(f32, f32); 4] {
    [
        polar(CENTRE, QUAD_RADII[0], f.z),
        polar(CENTRE, QUAD_RADII[1], f.i),
        polar(CENTRE, QUAD_RADII[2], f.z),
        polar(CENTRE, QUAD_RADII[3], f.z),
    ]
}

/// Facet `f`'s triangle: (29 @ i, 47 @ z, 47 @ i) (Atlas `path([...])`).
pub(crate) fn triangle(f: Facet) -> [(f32, f32); 3] {
    [
        polar(CENTRE, TRIANGLE_RADII[0], f.i),
        polar(CENTRE, TRIANGLE_RADII[1], f.z),
        polar(CENTRE, TRIANGLE_RADII[2], f.i),
    ]
}

/// `form`'s leadwork spokes: `2n` points from `start`, alternating `high` and
/// `low` radius (Atlas `spokes(57,54,n,lo,hi,z)` — `j%2 ? lo : hi`, so the
/// first point stands on `high`).
pub(crate) fn spokes(
    form: u8,
    low: f32,
    high: f32,
    start: f32,
    centre: (f32, f32),
) -> Vec<(f32, f32)> {
    let count = sectors(form);
    let step = std::f32::consts::PI / f32::from(count);
    (0..2 * count)
        .map(|k| {
            let radius = if k % 2 == 0 { high } else { low };
            polar(centre, radius, start + f32::from(k) * step)
        })
        .collect()
}

/// The companion ink the q = 0 quads and the q = 1 blends take: the reading's
/// second ink held at [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// dark glass. The shared model nudges `contour` against the stock it paints
/// labels on; this plate paints the companion ink straight on the glass (PRD
/// §39: "Separate dye, companion ink and highlights with opaque lead lines").
pub(crate) fn companion(reading: Reading) -> u32 {
    ink_on_chrome(
        reading.contour,
        [reading.ground; 3],
        palette::GRAPHIC_CONTRAST,
    )
}

/// The brand of ink facet `f` takes: `q` 0 is the dye's own half and `q` 1
/// the blended half.
pub(crate) fn facet_ink(f: Facet, phase: f32, reading: Reading) -> (u32, u32) {
    let second = companion(reading);
    if f.q == 1 {
        // An sRGB blend of the dye and the companion ink can dip a few
        // hundredths under the graphic floor on some dyes (gamma curvature
        // lowers the mid-value), so the q = 1 shade holds the floor over the
        // glass too.
        let shade = palette::blend(reading.mark, second, brightness(phase, f.z));
        let held = ink_on_chrome(shade, [reading.ground; 3], palette::GRAPHIC_CONTRAST);
        (held, light(reading))
    } else {
        (second, reading.mark)
    }
}

/// The share of the second ink facet `f`'s quad takes at `phase`:
/// `0.55 + 0.42·sin(phase + z)` (Atlas `mix(a, b, …)`).
pub(crate) fn brightness(phase: f32, z: f32) -> f32 {
    FACET_BASE + FACET_AMPLITUDE * (phase + z).sin()
}

/// When this process first drew a Rose Window plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The facet clock `elapsed` seconds after the plate was first drawn:
/// [`FACET_RATE`] radians a second, reduced to one turn in `f64` before the
/// cast so a window open for weeks never loses the facets' place (PRD §39).
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    ((elapsed * FACET_RATE) % std::f64::consts::TAU) as f32
}

/// The facet clock now: frozen at zero, the rest frame, where the plate may
/// not animate (ID-05, MT-02), and advancing [`FACET_RATE`] radians a second
/// otherwise.
pub(crate) fn phase(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    phase_at(elapsed)
}

/// The dark ink the disc, the boss and the spoke strokes take: the reading's
/// dye mixed 68% toward black, the Atlas `deep`.
pub(crate) fn deep(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0x000000, DEEP_SHARE)
}

/// The light ink the disc rim, the `q = 1` triangles, the spokes, the `C` 2
/// opening and the `C` 3 band take: the reading's dye mixed 77% toward white,
/// the Atlas `light`.
pub(crate) fn light(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, LIGHT_SHARE)
}

/// The folded tab's own spokes' ink: `C` parity picks which of the light and
/// deep inks fills and which strokes (Atlas `cut%2 ? light : deep` and the
/// reverse).
pub(crate) fn tab_spoke_inks(cut: u8, reading: Reading) -> (u32, u32) {
    if clamped_cut(cut) % 2 == 1 {
        (light(reading), deep(reading))
    } else {
        (deep(reading), light(reading))
    }
}

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: a bounded proxy (at most [`MAX_PRIMITIVES`]), never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: super::display::Density) -> usize {
    let count = usize::from(sectors(form));
    let cut = clamped_cut(cut);
    let general = 2 + 8 * count + 2 + 1 + usize::from(cut == 2) + usize::from(cut == 3);
    match density {
        super::display::Density::Expanded => general,
        super::display::Density::Tab => {
            let folded = match cut {
                1 => 2,
                2 => 3,
                3 => 1,
                _ => 0,
            };
            general + 2 + folded
        }
    }
}

/// Where one plate's sheet stands, in the plate's own pixels: the sheet origin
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
    /// The expanded plate's frame: the sheet's 380 × 108 canvas stretched over
    /// the plate, as the Atlas canvas fills the badge. A plate grown for larger
    /// text stretches the canvas with it, so the rosette keeps its canvas
    /// bounds (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: area.width() / CANVAS_WIDTH,
            uy: area.height() / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the sheet's canvas scaled `0.24` and shifted
    /// five units left in the tab's 26 px art box, so the rosette's centre
    /// lands at (12.48, 12.96) (Atlas mini `g.scale(.24,.24);
    /// g.translate(-5,0)`).
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / TAB_BOX * TAB_SCALE;
        Self {
            x: TAB_SHIFT * unit,
            y: 0.,
            ux: unit,
            uy: unit,
        }
    }

    /// This frame as the canvas at `(ox, oy)` draws it.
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
/// border (PRD §39).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px rosette box at the tab's leading
/// inset, on the physical left in every locale (PRD §39).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
