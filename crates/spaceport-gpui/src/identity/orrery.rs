// ABOUTME: Orrery's art (PRD §28): the dark sky, the ringed globe, the moons and the satellite.
// ABOUTME: Data and plain geometry: the sheet's tables, the sphere raster, the scene and the body.

//! Treatment 03, Orrery (PRD §28): a 381 × 118 px dark sky clipped to a rounded
//! nose — 67 px left corners, 10 px right — with the art on the physical left
//! and the words 143 px past it. A value-noise globe sits at 18% of the plate's
//! width, centred vertically (59 px down at the sheet's 118 px height, and
//! following a plate that has grown for larger text); twelve tilted elliptical
//! rings pass behind it and
//! in front of it; the dye `R` shades the terminator and the bands.
//!
//! The session hash picks the rest: `F` tilts the rings and picks their stride
//! across the twelve ellipses, `C` gives the globe's radius and how many of the
//! three fixed moons it has, and `D` seeds the surface noise and the star field.
//! One small satellite travels the ring plane at 0.74 rad/s and leaves a fading
//! trail; the identifying moons stay where they are. The shaded globe is a
//! raster, turned with `F`'s tilt as the sheet blits it, held independently of
//! the orbital phase in a bounded store charged to MT-02's ceilings. The corner
//! asks for the satellite's frames itself, at the cadence MT-02's level allows
//! and no faster than PRD §21's twenty a second for linework.
//!
//! A working agent in the window the reader is looking at moves the satellite
//! (ID-05); any other plate is frozen at the satellite's resting angle. The
//! folded tab recomposes the same drawing on the sheet's 32-unit box reduced
//! into the tab's 28 px orb box: the star field goes and the rings thicken,
//! while the moons, the tilt and the relative disc size stay.
//!
//! The plate is always dark: this treatment's material is derived on
//! [`Field::Deep`](super::palette::Field::Deep) whichever theme the window is
//! in, and the plate's ink is the [`Reading`] that material answers. Nothing
//! here chooses a colour, a size or a form; every constant is the §28 sheet's
//! own, and the pure functions that read them are pinned by `tests/orrery.rs`
//! without a window.

use std::sync::OnceLock;
use std::time::Instant;

use gpui::{
    AnyElement, Bounds, Corners, FontWeight, Path, PathBuilder, Pixels, Window, canvas, div, fill,
    point, prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::display::{Density, Metrics, Style};
use super::measure::{Placement, Rect};
use super::paint::Ink;
use super::palette::Reading;

mod sphere;

use sphere::BANDS;
#[cfg(test)]
pub(crate) use sphere::{
    MAX_SIDE, building, clear_window, held_for, raster, release, shaded_sphere,
};
pub(crate) use sphere::{Sphere, bands, build, cached, claim, side};

/// The treatment ID Orrery draws (PRD §28).
pub(crate) const TREATMENT: u8 = 3;

/// The size the project line is shaped at, against the body's `text_size`: the
/// sheet draws it at 31 px against its 16 px host, just under twice the body
/// (PRD §28), and the app keeps it at twice the body size so it follows the
/// reader's text scale.
pub(crate) const PROJECT_SCALE: f32 = 2.;

/// The text lead the expanded plate gives the art zone: the globe, its rings and
/// the satellite sit left of it (PRD §28).
pub(crate) const TEXT_LEAD: f32 = 143.;

/// The room the expanded plate keeps clear of the text at its right edge: the
/// sheet leaves 8 px for the toggle and measures its words against 226 px.
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines: the
/// plate's inset is its text lead, so its vertical padding is the anchor's own
/// 12 px and a plate grows before its text reaches its edge (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// Orrery's expanded plate: 381 × 118, a 67 px nose and 10 px trailing corners,
/// a 7 px gap and no mark beside the text, because the art zone is its lead
/// (PRD §28). The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 10.,
    corners_left: 67.,
    corners_right: 10.,
    gap: 7.,
    height: 118.,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: 381.,
    width: 381.,
    widest: 381.,
};

/// Orrery's folded tab: Callsign's tab with the 28 px orb leading the line in
/// place of the mark, and the art zone's own 20 px and 5 px corners (PRD §28).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 5.,
    corners_left: 20.,
    corners_right: 5.,
    gap: 4.,
    height: 32.,
    inset: 6.,
    mark: 28.,
    mark_gap: 6.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The expanded plate's own width, which the art is drawn at.
const PLATE_WIDTH: f32 = 381.;

/// Where the orb stands across the plate, as a share of its width (PRD §28).
pub(crate) const ORB_X: f32 = 0.18;

/// `C` gives the globe's radius (PRD §28).
pub(crate) const RADII: [f32; 4] = [36., 26., 40., 23.];

/// `F` gives the rings' tilt in radians (PRD §28).
pub(crate) const TILTS: [f32; 5] = [-0.16, 1.23, -0.88, -1.49, 0.62];

/// `F` gives the rings' stride across the twelve ellipses: only `j % stride == 0`
/// is drawn (PRD §28).
pub(crate) const STRIDES: [u8; 5] = [6, 2, 4, 1, 3];

/// How many ring ellipses the sheet draws (PRD §28).
pub(crate) const RING_COUNT: usize = 12;

/// The innermost ellipse's radius and the step to the next (PRD §28).
pub(crate) const RING_BASE: f32 = 45.;
pub(crate) const RING_STEP: f32 = 1.48;

/// An ellipse's minor axis against its major axis: `RING_FLAT + RING_TILT * F`
/// (PRD §28).
pub(crate) const RING_FLAT: f32 = 0.19;
pub(crate) const RING_TILT: f32 = 0.018;

/// The ring stroke widths in the sheet's own pixels: the folded tab's thicker
/// rings, and the expanded plate's, where the ninth ellipse is a hair heavier
/// (PRD §28).
pub(crate) const RING_STROKE: f32 = 1.05;
pub(crate) const RING_STROKE_HEAVY: f32 = 1.45;
pub(crate) const RING_STROKE_TAB: f32 = 4.;

/// The ellipse the heavy stroke falls on (PRD §28).
const RING_HEAVY: usize = 8;

/// The rings' alpha bytes, by `j % 4` (PRD §28).
const RING_ALPHA: [u8; 4] = [0x74, 0xad, 0xaa, 0x35];

/// The moons' angles in `C`'s order, the ring they stand on and their radius
/// (PRD §28).
pub(crate) const MOONS: [f32; 3] = [-1.25, 2.14, -2.22];
pub(crate) const MOON_ORBIT: f32 = 50.;
pub(crate) const MOON_RADIUS: f32 = 9.;

/// The satellite's ellipse, its resting angle and its angular rate (PRD §28).
pub(crate) const SATELLITE_RX: f32 = 64.;
pub(crate) const SATELLITE_START: f32 = 0.85;
pub(crate) const SATELLITE_RATE: f32 = 0.74;

/// Its trail: the dots behind it, the angle between them and the head's radius
/// (PRD §28).
pub(crate) const TRAIL_DOTS: usize = 26;
pub(crate) const TRAIL_STEP: f32 = 0.028;
pub(crate) const SATELLITE_HEAD: f32 = 2.6;

/// The star field `D` seeds: how many stars, the largest side one is drawn at,
/// the alpha either side of the text lead and the put where the lead begins
/// (PRD §28).
pub(crate) const STARS: usize = 114;
pub(crate) const STAR_SIZE: f32 = 1.6;
pub(crate) const STAR_ALPHA: f32 = 0.72;
pub(crate) const STAR_DIM: f32 = 0.22;
pub(crate) const STAR_LEAD: f32 = 138.;

/// The folded tab's recomposition: the sheet's drawing reduced on a 32-unit box
/// (PRD §28).
pub(crate) const TAB_BOX: f32 = 32.;
pub(crate) const TAB_FRAME: f32 = 0.238;

/// The sheet's generator: `n * 16807 mod 2147483647`, read as `(n - 1) / 2147483646`
/// (PRD §28).
const SEED_MULTIPLIER: u64 = 16_807;
const SEED_MODULUS: u64 = 2_147_483_647;
const SEED_SPAN: f64 = 2_147_483_646.;

/// The sheet's own generator, from one 32-bit seed (PRD §28).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seed(u64);

impl Seed {
    /// The generator seeded with `seed`. Zero is the one fixed point of the
    /// sheet's multiplicative generator — every later value would be the same
    /// negative fraction — so a `D` of 0 starts the sequence at 1 instead.
    /// `D` is the 32-bit hash of the session, so zero is one residue in four
    /// billion; it is moved to 1 anyway so a zero seed still draws a varied
    /// sky. Recorded deviation from PRD H-03 ("Handle the zero residue as a
    /// constant stream for atlas parity"), ruled by the owner 2026-12-30.
    pub(crate) fn of(seed: u32) -> Self {
        Self(u64::from(seed.max(1)))
    }

    /// The next value in `[0, 1)`.
    pub(crate) fn next(&mut self) -> f32 {
        self.0 = (self.0 * SEED_MULTIPLIER) % SEED_MODULUS;
        ((self.0 as f64 - 1.) / SEED_SPAN) as f32
    }
}

/// The tilt `F` draws the rings at, in radians; the first entry outside the
/// sheet's five forms.
pub(crate) fn tilt(form: u8) -> f32 {
    TILTS.get(usize::from(form)).copied().unwrap_or(TILTS[0])
}

/// The stride `F` draws the rings at; the first entry outside the sheet's five
/// forms.
pub(crate) fn stride(form: u8) -> u8 {
    STRIDES
        .get(usize::from(form))
        .copied()
        .unwrap_or(STRIDES[0])
}

/// The globe's radius `C` draws; the first entry outside the sheet's four cuts.
pub(crate) fn globe_radius(cut: u8) -> f32 {
    RADII.get(usize::from(cut)).copied().unwrap_or(RADII[0])
}

/// How flat the ring plane is at `F`: an ellipse's minor axis against its major
/// axis (PRD §28).
pub(crate) fn flatness(form: u8) -> f32 {
    RING_FLAT + RING_TILT * f32::from(form)
}

/// One ring ellipse the plate draws: its radii, the stroke it is drawn with and
/// its slot in the ring cycle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ring {
    /// The major radius.
    pub(crate) rx: f32,
    /// The minor radius.
    pub(crate) ry: f32,
    /// Its slot in the ring cycle, `j % 4`.
    pub(crate) slot: u8,
    /// The stroke width in the sheet's own pixels.
    pub(crate) width: f32,
}

/// The rings `F` draws at `density`: `RING_COUNT` ellipses of radius
/// `RING_BASE + j * RING_STEP`, flattened by [`flatness`], keeping the ellipses
/// `F`'s stride selects (PRD §28).
pub(crate) fn rings(form: u8, density: Density) -> Vec<Ring> {
    let flat = flatness(form);
    let stride = usize::from(stride(form));
    let mut drawn = Vec::new();
    if stride == 0 {
        return drawn;
    }
    for j in 0..RING_COUNT {
        if j % stride != 0 {
            continue;
        }
        let rx = RING_BASE + j as f32 * RING_STEP;
        let width = match density {
            Density::Tab => RING_STROKE_TAB,
            Density::Expanded if j == RING_HEAVY => RING_STROKE_HEAVY,
            Density::Expanded => RING_STROKE,
        };
        drawn.push(Ring {
            rx,
            ry: rx * flat,
            slot: (j % 4) as u8,
            width,
        });
    }
    drawn
}

/// One star of the plate's sky: where it is in the plate's own pixels, the side
/// of the square it is drawn as, and how strong it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Star {
    /// Its alpha, before the alpha byte is taken.
    pub(crate) alpha: f32,
    /// The side of the square it is drawn as.
    pub(crate) side: f32,
    /// Its left edge.
    pub(crate) x: f32,
    /// Its upper edge.
    pub(crate) y: f32,
}

/// The star field `D` seeds across a `width` × `height` plate: `STARS` points,
/// each dimmer past `STAR_LEAD` so most of them stay away from the type (PRD
/// §28).
pub(crate) fn stars(detail: u32, width: f32, height: f32) -> Vec<Star> {
    let mut seed = Seed::of(detail);
    let mut drawn = Vec::with_capacity(STARS);
    for _ in 0..STARS {
        let x = seed.next() * width;
        let y = seed.next() * height;
        let r = seed.next();
        let alpha = if x > STAR_LEAD { STAR_DIM } else { STAR_ALPHA } * r;
        drawn.push(Star {
            alpha,
            side: r * STAR_SIZE,
            x,
            y,
        });
    }
    drawn
}

/// The orb's box in the expanded plate: the disc the globe fills, centred at
/// [`ORB_X`] of the plate's width and vertically on the plate — 59 px down at
/// its 118 px height — [`globe_radius`] in radius (PRD §28).
pub(crate) fn orb_box(rect: Rect, cut: u8) -> Rect {
    let radius = globe_radius(cut);
    let centre = (
        rect.left + rect.width() * ORB_X,
        rect.top + rect.height() / 2.,
    );
    Rect::new(
        centre.0 - radius,
        centre.1 - radius,
        radius * 2.,
        radius * 2.,
    )
}

/// The orb's box in the folded tab: the 28 px art zone at the tab's leading
/// inset, on the physical left in every locale as the expanded plate's art is
/// (PRD §28).
pub(crate) fn tab_orb_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The satellite's angle `elapsed` seconds after the plate was first drawn:
/// [`SATELLITE_START`], advancing [`SATELLITE_RATE`] radians a second (PRD §28).
#[cfg(test)]
pub(crate) fn satellite_angle(elapsed: f32) -> f32 {
    SATELLITE_START + elapsed * SATELLITE_RATE
}

/// When this process first drew an Orrery plate: one orbit, one clock, across
/// every window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The satellite's angle now: frozen at [`SATELLITE_START`] where the plate may
/// not animate (ID-05, MT-02), and on its orbit otherwise.
pub(crate) fn phase(animates: bool) -> f32 {
    if !animates {
        return SATELLITE_START;
    }
    // The elapsed time is reduced to one orbit while it still has an `f64`'s
    // precision, so a window open for weeks never loses the satellite's place
    // to an `f32` second count; the angle wrapped into [0, τ) is the same one
    // the unbounded product names.
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    let angle = (elapsed * f64::from(SATELLITE_RATE)) % std::f64::consts::TAU;
    SATELLITE_START + angle as f32
}

/// Where one plate's art stands inside the plate, in the plate's own pixels: the
/// orb's centre, the sheet's unit and the plate the moons stay inside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The measured plate, in the plate's own pixels.
    pub(crate) area: Rect,
    /// The orb's centre across the plate.
    pub(crate) x: f32,
    /// The orb's centre down the plate.
    pub(crate) y: f32,
    /// One sheet pixel in logical pixels.
    pub(crate) unit: f32,
}

impl Frame {
    /// The expanded plate's frame: the orb at [`ORB_X`] of the plate's width,
    /// centred vertically on the plate it is drawn on, at the sheet's own scale.
    /// At the sheet's 118 px height that centre is its 59 px.
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            area,
            x: area.left + area.width() * ORB_X,
            y: area.top + area.height() / 2.,
            unit: area.width() / PLATE_WIDTH,
        }
    }

    /// The folded tab's frame: the sheet's 32-unit box reduced into the orb box
    /// at the tab's leading inset (PRD §28).
    pub(crate) fn tab(area: Rect, metrics: Metrics) -> Self {
        let orb = tab_orb_box(area, metrics);
        Self {
            area,
            x: orb.left + metrics.mark / 2.,
            y: orb.top + metrics.mark / 2.,
            unit: metrics.mark / TAB_BOX * TAB_FRAME,
        }
    }

    /// This frame as the canvas at `(ox, oy)` draws it: the plate's pixels
    /// shifted into the window's own coordinates.
    pub(crate) fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            area: Rect::new(
                self.area.left + ox,
                self.area.top + oy,
                self.area.width(),
                self.area.height(),
            ),
            x: self.x + ox,
            y: self.y + oy,
            unit: self.unit,
        }
    }

    /// A point of the orb's own plane in the window's pixels.
    pub(crate) fn orb(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.unit, self.y + y * self.unit)
    }

    /// A point of the tilted ring plane at `(x, y)` of the sheet's own
    /// coordinates: turned by `tilt` about the orb.
    pub(crate) fn tilted(&self, tilt: f32, x: f32, y: f32) -> (f32, f32) {
        let (sin, cos) = tilt.sin_cos();
        self.orb(x * cos - y * sin, x * sin + y * cos)
    }

    /// `point` kept inside the measured plate with `radius` of clearance: a moon
    /// the tilt would push past an edge sits on it instead of vanishing.
    pub(crate) fn inside(&self, radius: f32, x: f32, y: f32) -> (f32, f32) {
        (
            x.clamp(self.area.left + radius, self.area.right - radius),
            y.clamp(self.area.top + radius, self.area.bottom - radius),
        )
    }
}

/// The `C` moons' centres in the plate's own pixels: the sheet's angles on the
/// [`MOON_ORBIT`] ring, turned by `F`'s tilt with the rings and kept inside the
/// plate (PRD §28).
pub(crate) fn moons(frame: Frame, form: u8, cut: u8) -> Vec<(f32, f32)> {
    let tilt = tilt(form);
    (0..usize::from(cut).min(MOONS.len()))
        .map(|index| {
            let angle = MOONS[index];
            let (x, y) = frame.tilted(tilt, MOON_ORBIT * angle.cos(), MOON_ORBIT * angle.sin());
            frame.inside(MOON_RADIUS * frame.unit, x, y)
        })
        .collect()
}

/// The path one half of `ring` draws: an ellipse arc in the orb's own plane,
/// turned by `tilt` about the orb and stroked at the ring's own width. The rear
/// half runs over the orb's top, the front half under its bottom (PRD §28).
pub(crate) fn ring_path(frame: Frame, tilt: f32, ring: Ring, front: bool) -> Option<Path> {
    let (from, to) = if front {
        (0., std::f32::consts::PI)
    } else {
        (std::f32::consts::PI, std::f32::consts::TAU)
    };
    let mut builder = PathBuilder::stroke(px(ring.width * frame.unit));
    builder.move_to(point(px(ring.rx * from.cos()), px(ring.ry * from.sin())));
    builder.arc_to(
        point(px(ring.rx), px(ring.ry)),
        px(0.),
        false,
        true,
        point(px(ring.rx * to.cos()), px(ring.ry * to.sin())),
    );
    builder.scale(frame.unit);
    builder.rotate(tilt.to_degrees());
    builder.translate(point(px(frame.x), px(frame.y)));
    builder.build().ok()
}

/// Everything one plate's canvases paint, as plain data: the plate's own
/// colours, the scene `F`, `C` and `D` resolve, where its orb stands and which
/// way the satellite is round its ellipse.
#[derive(Clone, Debug)]
struct Sketch {
    /// The seven stops of the sphere's shading.
    bands: [u32; BANDS],
    /// The stars', moons' and satellite's ink.
    bright: u32,
    /// `C`: the globe's radius and how many moons it has.
    cut: u8,
    /// `D`: the noise seed of the sphere's surface and of the star field.
    detail: u32,
    /// `F`: the rings' tilt and stride.
    form: u8,
    /// Where the art stands in the plate.
    frame: Frame,
    /// The `C` moons' centres, in the plate's pixels.
    moons: Vec<(f32, f32)>,
    /// The satellite's angle in radians, frozen where the plate may not move.
    phase: f32,
    /// The rings `F` draws at this plate's stroke.
    rings: Vec<Ring>,
    /// The ring inks, by `j % 4`: the soft ink, the bright ink, the second ink
    /// and the soft ink again (PRD §28).
    ring_inks: [u32; 4],
    /// The star field, empty in the folded tab.
    stars: Vec<Star>,
}

/// The sphere raster this plate needs, if it draws one: the key is a pure
/// function of the plate's reading and measurement, the same one the orb's
/// canvas asks the cache for, so the window can have it built before that
/// callback paints (MT-02).
pub(crate) fn sphere_key(placement: &Placement, reading: Reading, plate: Rect) -> Option<Sphere> {
    let display = &placement.display;
    if Style::of(display.commit.art.treatment) != Style::Orrery {
        return None;
    }
    let inputs = display.commit.art.inputs?;
    let rect = placement.rect;
    let area = Rect::new(
        rect.left - plate.left,
        rect.top - plate.top,
        rect.width(),
        rect.height(),
    );
    let frame = match display.density {
        Density::Expanded => Frame::expanded(area),
        Density::Tab => Frame::tab(area, Style::Orrery.metrics(Density::Tab)),
    };
    Some(Sphere {
        bands: bands(reading),
        detail: inputs.detail,
        form: inputs.form,
        side: side(globe_radius(inputs.cut) * frame.unit),
    })
}

/// The scene one plate draws from `reading` and `ink`, or `None` where the
/// workspace holds every slot and no accepted dye can seed the sky (H-06).
fn sketch(placement: &Placement, reading: Reading, ink: &Ink<'_>, plate: Rect) -> Option<Sketch> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let rect = placement.rect;
    let area = Rect::new(
        rect.left - plate.left,
        rect.top - plate.top,
        rect.width(),
        rect.height(),
    );
    let frame = match display.density {
        Density::Expanded => Frame::expanded(area),
        Density::Tab => Frame::tab(area, Style::Orrery.metrics(Density::Tab)),
    };
    Some(Sketch {
        bands: bands(reading),
        bright: reading.text,
        cut: inputs.cut,
        detail: inputs.detail,
        form: inputs.form,
        frame,
        moons: moons(frame, inputs.form, inputs.cut),
        phase: phase(ink.animates),
        rings: rings(inputs.form, display.density),
        ring_inks: [reading.edge, reading.text, reading.contour, reading.edge],
        stars: match display.density {
            Density::Expanded => stars(inputs.detail, area.width(), area.height()),
            Density::Tab => Vec::new(),
        },
    })
}

/// The Orrery body inside `paint::badge`'s plate: the sky behind the orb, the orb
/// itself, the rings and moons in front of it, and the words beside the art.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let mask = Rect::new(
        placement.mask.left - plate.left,
        placement.mask.top - plate.top,
        placement.mask.width(),
        placement.mask.height(),
    );
    let scene = sketch(placement, reading, ink, plate);
    let mut layers = Vec::with_capacity(3);
    if let Some(scene) = scene.clone() {
        layers.push(back(scene, plate));
    }
    layers.push(orb(scene.clone(), mask));
    if let Some(scene) = scene {
        layers.push(front(scene, plate));
    }
    div()
        .children(layers)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The expanded plate's words or the folded tab's line, in the column the art
/// zone leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| super::paint::part_of(part.role, &part.shaped(), reading, ink)),
    );
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .gap(px(metrics.gap))
            .child(project_line(project, reading, ink))
            .child(line),
        None => div().flex().child(line),
    };
    let (lead, trail) = match display.density {
        Density::Expanded => (TEXT_LEAD, TEXT_TRAIL),
        Density::Tab => (
            metrics.inset + metrics.mark + metrics.mark_gap,
            metrics.inset,
        ),
    };
    div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .pl(px(lead))
        .pr(px(trail))
        .child(column)
        .into_any_element()
}

/// The expanded plate's project line: semibold at [`PROJECT_SCALE`] the body size
/// in the project face, above the host line (PRD §28).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(Style::Orrery.project_size(ink.text_size)))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// One canvas element covering the plate inside its 1 px border, under
/// `selector`.
fn layer(
    selector: &'static str,
    plate: Rect,
    paint: impl FnOnce(Bounds<Pixels>, &mut Window) + 'static,
) -> AnyElement {
    div()
        .debug_selector(move || selector.into())
        .absolute()
        .w(px(plate.width() - 2.))
        .h(px(plate.height() - 2.))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint(bounds, window),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// Whether `(x, y)` of a `width` × `height` plate is inside its rounded
/// corners, which clip the star field the way the plate's own `overflow` clips
/// its rings and words (PRD §28).
pub(crate) fn inside_plate(x: f32, y: f32, width: f32, height: f32) -> bool {
    let (left, right) = (EXPANDED.corners_left, EXPANDED.corners_right);
    let corner = |cx: f32, cy: f32, radius: f32| {
        (x - cx) * (x - cx) + (y - cy) * (y - cy) <= radius * radius
    };
    if x < left && y < left {
        return corner(left, left, left);
    }
    if x < left && y > height - left {
        return corner(left, height - left, left);
    }
    if x > width - right && y < right {
        return corner(width - right, right, right);
    }
    if x > width - right && y > height - right {
        return corner(width - right, height - right, right);
    }
    true
}

/// The sky behind the orb: the star field in the expanded plate, then the rear
/// halves of the rings, then the satellite where it is behind the globe (PRD
/// §28).
fn back(scene: Sketch, plate: Rect) -> AnyElement {
    layer("identity-orrery", plate, move |bounds, window| {
        let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        for star in &scene.stars {
            if !inside_plate(star.x, star.y, width, height) {
                continue;
            }
            let alpha = (star.alpha.clamp(0., 1.) * 255.) as u8;
            square(
                window,
                ox + star.x,
                oy + star.y,
                star.side,
                scene.bright,
                alpha,
            );
        }
        let frame = scene.frame.at(ox, oy);
        for ring in &scene.rings {
            arc(window, &scene, frame, *ring, false);
        }
        if scene.phase.sin() < 0. {
            satellite(window, &scene, frame);
        }
    })
}

/// The rings and moons in front of the orb: the front halves of the rings, the
/// `C` fixed moons, and the satellite where it is in front of the globe (PRD
/// §28).
fn front(scene: Sketch, plate: Rect) -> AnyElement {
    layer("identity-orrery-rings", plate, move |bounds, window| {
        let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
        let frame = scene.frame.at(ox, oy);
        for ring in &scene.rings {
            arc(window, &scene, frame, *ring, true);
        }
        for &(x, y) in &scene.moons {
            disc(
                window,
                ox + x,
                oy + y,
                MOON_RADIUS * frame.unit,
                scene.bright,
                u8::MAX,
            );
        }
        if scene.phase.sin() >= 0. {
            satellite(window, &scene, frame);
        }
    })
}

/// The orb's box — the mask the measure step returned — with the cached sphere
/// painted inside it, or an empty box where the workspace holds every slot.
fn orb(scene: Option<Sketch>, mask: Rect) -> AnyElement {
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let Some(scene) = scene else {
        return box_.into_any_element();
    };
    box_.child(
        div()
            .debug_selector(|| "identity-orb".into())
            .absolute()
            .size_full()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let radius = globe_radius(scene.cut) * scene.frame.unit;
                        let centre = point(
                            bounds.origin.x + bounds.size.width / 2.,
                            bounds.origin.y + bounds.size.height / 2.,
                        );
                        let at = Bounds::new(
                            point(
                                px(f32::from(centre.x) - radius),
                                px(f32::from(centre.y) - radius),
                            ),
                            size(px(radius * 2.), px(radius * 2.)),
                        );
                        let key = Sphere {
                            bands: scene.bands,
                            detail: scene.detail,
                            form: scene.form,
                            side: side(radius),
                        };
                        let painter = window.window_handle().window_id().as_u64();
                        if let Some(image) = cached(painter, key) {
                            let _ = window.paint_image(at, at, Corners::default(), image, 0, false);
                        } else {
                            // The raster is built off this callback: the mid
                            // stop stands in until it lands and the window
                            // draws the orb itself.
                            disc(
                                window,
                                f32::from(centre.x),
                                f32::from(centre.y),
                                radius,
                                scene.bands[3],
                                u8::MAX,
                            );
                        }
                    },
                )
                .absolute()
                .size_full(),
            ),
    )
    .into_any_element()
}

/// One half of a ring, stroked in its slot's ink at the sheet's own alpha.
fn arc(window: &mut Window, scene: &Sketch, frame: Frame, ring: Ring, front: bool) {
    let slot = usize::from(ring.slot) % RING_ALPHA.len();
    let Some(path) = ring_path(frame, tilt(scene.form), ring, front) else {
        return;
    };
    let ink = (scene.ring_inks[slot] << 8) | u32::from(RING_ALPHA[slot]);
    window.paint_path(path, rgba(ink));
}

/// The satellite and its trail in the ring plane: the head at [`SATELLITE_RX`]
/// and each dot behind it fading with the square of its distance from the head
/// (PRD §28).
fn satellite(window: &mut Window, scene: &Sketch, frame: Frame) {
    let ry = SATELLITE_RX * flatness(scene.form);
    for dot in 0..TRAIL_DOTS {
        let angle = scene.phase - TRAIL_STEP * dot as f32;
        let (x, y) = frame.tilted(
            tilt(scene.form),
            SATELLITE_RX * angle.cos(),
            ry * angle.sin(),
        );
        let left = 1. - dot as f32 / TRAIL_DOTS as f32;
        let radius = if dot == 0 { SATELLITE_HEAD } else { 1. } * frame.unit;
        disc(
            window,
            x,
            y,
            radius,
            scene.bright,
            (left * left * 255.) as u8,
        );
    }
}

/// Paints a square of `colour` at `alpha` into the window.
fn square(window: &mut Window, x: f32, y: f32, side: f32, colour: u32, alpha: u8) {
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(side), px(side))),
        rgba((colour << 8) | u32::from(alpha)),
    ));
}

/// Paints a filled disc of `radius` at `(x, y)` in `colour` at `alpha`.
fn disc(window: &mut Window, x: f32, y: f32, radius: f32, colour: u32, alpha: u8) {
    window.paint_quad(
        fill(
            Bounds::new(
                point(px(x - radius), px(y - radius)),
                size(px(radius * 2.), px(radius * 2.)),
            ),
            rgba((colour << 8) | u32::from(alpha)),
        )
        .corner_radii(px(radius)),
    );
}
