//! Outer Track: a globe turning inside a tilted ring plane, and the gas giant
//! the Pixel treatment draws in its place.
//!
//! Vector is field.c's `outer`, drawn in the kit's order: 510 specks and two
//! phase-shaded moons with their note combs, then two passes over the scene for
//! the two halves of the rings. The first half goes down before the globe, which
//! erases its own disc out of everything behind it; the second half is painted
//! over the globe afterwards. The globe between them is the outline, its
//! 180-tick dial, 25 latitude curves and the visible half of 40 meridians, with
//! the bright grid points a double sine picks out. Eight nodes are tracked round
//! a plane of their own — one orbit each, and a size that turns with the index —
//! and the name is stamped last.
//!
//! [`project_globe`] is the orthographic projection of a sphere Bounce Test
//! shares, and [`ring_point`] the ellipse of the rings, flattened by
//! [`FLATTEN`] and turned by [`incline`]: the same .97/.24 turn the lettering
//! wears, which is why the name lies on the rings' plane. [`tracked_node`]
//! answers where the eight nodes are and where a residue point's orbit has put it,
//! so the transition reads the scene's own projection instead of recomputing it.
//!
//! Two deliberate habits of the C are kept, because they change the picture:
//!
//! - The half painted first is the half the globe hides — its deepest point sits
//!   inside the disc and the disc's own fill erases it — while the half painted
//!   second crosses the disc and stays. The two halves meet at the ellipse's
//!   ends, so the order is the whole of the occlusion.
//! - A tracked node is hidden when its *pre-tilt* radius falls inside the globe
//!   and its angle's sine is negative ([`behind_globe`]). That is not the same
//!   sign the ring halves are split on, and it tests the flattened radius rather
//!   than the projected point. Both are the kit's, and both are what it draws.
//!
//! Pixel is disk.c's `outer`: a nebula measured once and reused ([`Nebula`]),
//! 800 stars, two moons, and 12,000 particle candidates swept in two sign-
//! filtered passes around a radius-93 sphere. The sphere is shaded from its
//! reconstructed normal with drifting terrain and a rim ramp, the grains skip
//! two radial gaps, and the plate wordmark is stamped at the row `mask` gives
//! this renderer. Every coordinate reaches the surface while it is still signed.

use super::glyphs::{self, Lettering};
use super::palette::{Ink, rgb};
use super::vector::Pos;
use super::{Rgba, Surface, blend, mask, math, phase, pixel, score, vector};
use crate::about::model::Receipts;
use crate::about::model::residue;

/// The renderer id the kit draws Outer Track at: `field.c`'s `case 9`, which is
/// also the family its inks come from, its row in the score's tables, and the
/// row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 9;

/// The scene's tempo, which is the beat its kick falls on and the row its note
/// combs report.
const BPM: f32 = 116.;

/// The globe's centre in Vector's units and the radius of its disc.
pub(in crate::about) const CENTRE: Pos = Pos { x: 400., y: 211. };
pub(in crate::about) const RADIUS: f32 = 148.;

/// The angle the globe and its grid are turned by.
const LEAN: f32 = 0.39;

/// How far the rings' ellipse is flattened along its minor axis, before the
/// incline turns it.
pub(in crate::about) const FLATTEN: f32 = 0.288;

/// Where and how the scene sets its name: the globe's own centre, 1.83 units a
/// step of the nine-line lattice, in the turned style that puts the word on the
/// rings' plane.
pub(in crate::about) const NAME: Lettering = Lettering {
    face: glyphs::Face::Disc,
    hidden: false,
    origin: CENTRE,
    scale: 1.83,
    style: glyphs::Style::Rotate,
};

/// The ring radii the kit tries, and the three of that run it leaves out.
pub(in crate::about) const RING_CANDIDATES: usize = 23;
const RING_OMITTED: core::ops::Range<usize> = 15..18;

/// The last sample of each half of a ring: 144 points over half a turn, spaced
/// a 286th of a turn apart, so the two halves meet at the ellipse's ends.
pub(in crate::about) const RING_SAMPLES: usize = 143;
const RING_STEPS: f32 = 286.;

/// How many nodes the scene tracks round the plane, the radius the first of them
/// orbits at and the step between them.
pub(in crate::about) const TRACKED: usize = 8;
const TRACK_RADIUS: f32 = 196.;
const TRACK_STEP: f32 = 12.;

/// The Vector treatment's dust: how many specks and how fast they drift.
const SPECKS: u32 = 510;
const SPECK_RATE: f32 = 0.0024;

/// How many grain candidates the Pixel plane sweeps.
pub(in crate::about) const GRAINS: u32 = 12_000;

/// The rings' incline, turned about `centre`: the plane turn (.97u + .24v,
/// .97v − .24u) that both the ellipse and the name wear.
pub(in crate::about) fn incline(centre: Pos, u: f32, v: f32) -> Pos {
    Pos {
        x: centre.x + 0.97 * u + 0.24 * v,
        y: centre.y + 0.97 * v - 0.24 * u,
    }
}

/// The point on the ring `major` out at angle `a`: the ellipse flattened onto
/// the rings' plane and turned onto their incline.
pub(in crate::about) fn ring_point(centre: Pos, major: f32, a: f32) -> Pos {
    let (u, v) = flat(major, a);
    incline(centre, u, v)
}

/// The flattened coordinates of the point `major` out at angle `a`, before the
/// incline turns them: what the occlusion test reads.
fn flat(major: f32, a: f32) -> (f32, f32) {
    (major * phase::cs(a), FLATTEN * major * phase::sn(a))
}

/// The angle the `sample`th point of the `side`th half of a ring sits at. Each
/// half covers half a turn, and the two meet at the ellipse's ends: the first
/// runs over the lower lobe, the second over the upper one.
pub(in crate::about) fn ring_angle(side: usize, sample: usize) -> f32 {
    math::TAU * (sample as f32 / RING_STEPS + side as f32 * 0.5)
}

/// The `candidate`th of the ring radii the kit tries, or `None` for the three
/// it leaves out: `181 + 5.2i`, without the sixteenth to the eighteenth.
pub(in crate::about) fn ring_major(candidate: usize) -> Option<f32> {
    (!RING_OMITTED.contains(&candidate)).then_some(181. + 5.2 * candidate as f32)
}

/// Whether the rings' point `major` out at `a` is behind the globe: the kit
/// hides a tracked node when the sine of its angle is negative and its flattened
/// radius falls inside the disc. The test is the C's, on the flattened radius
/// rather than the projected point, and on the other sign from the one the two
/// ring halves are split on.
pub(in crate::about) fn behind_globe(major: f32, a: f32) -> bool {
    let (x, y) = flat(major, a);
    phase::sn(a) < 0. && x * x + y * y < RADIUS * RADIUS
}

/// Where the `index`th tracked node is at `t`, or `None` when the globe hides
/// it.
pub(in crate::about) fn tracked_node(index: usize, t: f32) -> Option<Pos> {
    let a = tracked_angle(index, t);
    let major = TRACK_RADIUS + TRACK_STEP * index as f32;
    (!behind_globe(major, a)).then(|| ring_point(CENTRE, major, a))
}

/// The radius the `index`th tracked node is drawn at: every third one of the
/// eight is larger than the rest, so no two marks are the same.
pub(in crate::about) fn tracked_size(index: usize) -> f32 {
    3. + 1.5 * (index % 3) as f32
}

/// The angle the `index`th tracked node has reached at `t`: one orbit each, the
/// outer ones the faster.
pub(in crate::about) fn tracked_angle(index: usize, t: f32) -> f32 {
    t * (0.22 + 0.035 * index as f32) + 0.85 * index as f32
}

/// The `index`th moon's centre and radius in Vector's units: the small one
/// filling the empty upper left corner, the larger one the lower right.
pub(in crate::about) fn moon(index: usize) -> (Pos, f32) {
    if index == 0 {
        (Pos { x: 119., y: 91. }, 21.)
    } else {
        (Pos { x: 680., y: 325. }, 29.)
    }
}

/// How far round its arc the `index`th moon has turned at `t`: the scene's own
/// clock, so a pause holds the moons where it found them.
pub(in crate::about) fn moon_phase(index: usize, t: f32) -> f32 {
    t * 0.39 + index as f32 * 2.
}

/// The orthographic projection of a sphere of `radius` about `centre`: the
/// longitude `longitude` and latitude `latitude` in radians, seen down the frame
/// turned by `lean`. The near limb is the half where the sine of the longitude
/// is positive; the far half maps into the same disc, which is what the globe
/// draws instead of itself.
pub(in crate::about) fn project_globe(
    centre: Pos,
    radius: f32,
    longitude: f32,
    latitude: f32,
    lean: f32,
) -> Pos {
    let a = phase::sn(longitude) * phase::cs(latitude) * radius;
    let b = phase::sn(latitude) * radius;
    Pos {
        x: centre.x + a * phase::cs(lean) - b * phase::sn(lean),
        y: centre.y + a * phase::sn(lean) + b * phase::cs(lean),
    }
}

/// The Vector treatment at `t`, drawn in `inks`, with whatever residue a committed
/// switch carried into the scene (`receipts`).
pub(in crate::about) fn draw_vector(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    receipts: &Receipts,
) {
    vector::specks(surface, SPECKS, SPECK_RATE, inks, t);
    moons(surface, inks, t);
    // The half painted first ends up behind the globe: the disc is erased out
    // of it, and the second half is painted over the disc afterwards. The residue
    // is split the same way, by the globe's own occlusion test, so a point behind
    // the globe is drawn with the rings behind it.
    for side in 0..2 {
        if side == 1 {
            globe(surface, inks, t);
        }
        rings(surface, inks, side);
        residue_points(surface, inks, receipts, side == 0);
    }
    for index in 0..TRACKED {
        if let Some(node) = tracked_node(index, t) {
            vector::node(surface, node, tracked_size(index), inks.hot, 1.);
        }
    }
    glyphs::draw(
        surface,
        Lettering {
            hidden: !lettering,
            ..NAME
        },
        inks,
        t,
    );
}

/// The Pixel treatment at `t`: the cached nebula, its stars and moons, the
/// sphere with the grains of the plane it sits in, and the plate wordmark —
/// then the palette's recolour of the finished picture.
pub(in crate::about) fn draw_pixel(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    plate: &mut mask::Cache,
    nebula: &Nebula,
    receipts: &Receipts,
) {
    surface.pixels_mut().copy_from_slice(nebula.pixels());
    pixel::stars(
        surface,
        STAR_COUNT,
        pixel::HEIGHT as f32,
        STAR_SPEED,
        STAR,
        t,
    );
    pixel_moons(surface, t);
    // The half of the plane above the sphere goes down first, and the sphere is
    // painted over it; the half below is painted over the sphere. The kit's
    // order, and what makes the grains pass behind the globe and in front of it.
    for layer in 0..2 {
        if layer == 1 {
            sphere(surface, t);
        }
        grains(surface, t, layer);
    }
    if lettering {
        mask::draw(surface, plate, &mask::ARTWORK, RENDERER, t);
    }
    // Residue goes down before the recolour, so it is drawn in the scene's own ink
    // and takes the palette with the rest of the picture.
    pixel_residue(surface, receipts);
    for drawn in surface.pixels_mut() {
        *drawn = inks.recolour(*drawn);
    }
}

/// The globe: the disc erased out of everything behind it, its outline, the
/// 180-tick dial around it, 25 latitude curves and the visible half of 40
/// meridians, with the bright points a double sine picks out along them.
fn globe(surface: &mut Surface, inks: &Ink, t: f32) {
    vector::dot(surface, CENTRE.x, CENTRE.y, RADIUS, inks.ground, 1.);
    vector::ring(surface, CENTRE, RADIUS, inks.primary, 0.91);
    vector::ring(surface, CENTRE, RADIUS + 4., inks.primary, 0.59);
    vector::dial(
        surface,
        CENTRE,
        RADIUS + 10.,
        0.,
        math::TAU,
        180,
        inks.primary,
    );
    for latitude in -12..=12 {
        let v = latitude as f32 * math::TAU / 52.;
        let alpha = if latitude % 3 == 0 { 0.65 } else { 0.34 };
        let mut last = CENTRE;
        for step in 0..=100 {
            let u = (step - 50) as f32 * math::TAU / 200.;
            let point = project_globe(CENTRE, RADIUS, u, v, LEAN);
            if step > 0 {
                vector::seg(surface, last, point, inks.primary, alpha);
            }
            last = point;
        }
    }
    // Only the near half of the meridians is drawn: the far half is the part of
    // the grid the globe itself would hide.
    for meridian in 0..40 {
        let u = math::TAU * meridian as f32 / 40. + 0.14 * t;
        let facing = phase::cs(u);
        if facing < 0. {
            continue;
        }
        let mut last = CENTRE;
        for step in 0..=72 {
            let v = (step - 36) as f32 * math::TAU / 144.;
            let point = project_globe(CENTRE, RADIUS, u, v, LEAN);
            if step > 0 {
                vector::seg(surface, last, point, inks.primary, 0.26 + 0.37 * facing);
            }
            last = point;
            if (step + 2 * meridian) % 4 == 0
                && phase::sn(v * 9. + phase::cs(u * 4.)) + phase::sn(u * 8. + v * 3. + t * 0.2)
                    > 0.12
            {
                vector::dot(surface, point.x, point.y, 1.34, inks.primary, 0.9);
            }
        }
    }
}

/// One half of the rings: the 20 radii the kit draws of its 23 candidates, each
/// sampled over half a turn, the fourth of them carrying nodes every 24 samples.
fn rings(surface: &mut Surface, inks: &Ink, side: usize) {
    for candidate in 0..RING_CANDIDATES {
        let Some(major) = ring_major(candidate) else {
            continue;
        };
        let colour = if candidate % 4 == 0 {
            inks.third
        } else {
            inks.hot
        };
        let alpha = if candidate % 4 == 0 { 0.76 } else { 0.28 };
        let mut last = CENTRE;
        for sample in 0..=RING_SAMPLES {
            let point = ring_point(CENTRE, major, ring_angle(side, sample));
            if sample > 0 {
                vector::seg(surface, last, point, colour, alpha);
            }
            last = point;
            if candidate % 4 == 0 && sample % 24 == 0 {
                vector::node(surface, point, 1.7, inks.hot, 0.75);
            }
        }
    }
}

/// How long a residue point's stroke is, in logical units, and how big its dot is:
/// enough to say which way the geometry it came from ran, and never enough to read
/// as one of the scene's own nodes.
const STROKE: f32 = 4.5;
const DOT: f32 = 1.35;

/// The residue on the half of the ring plane `behind` names: where each point's
/// orbit has put it, at the share of its peak its batch is drawn at, with a short
/// stroke along the tangent it carries.
///
/// The two halves are the globe's, not the ring plane's: a point the disc hides is
/// drawn before the globe and erased by it, and the rest over it — the same order
/// the rings are painted in, so residue sits in the picture rather than on top of
/// it.
fn residue_points(surface: &mut Surface, inks: &Ink, receipts: &Receipts, behind: bool) {
    for receipt in receipts.iter().filter(|receipt| receipt.behind == behind) {
        vector::dot(
            surface,
            receipt.at.x,
            receipt.at.y,
            DOT,
            inks.front,
            receipt.opacity,
        );
        vector::seg(
            surface,
            receipt.at,
            Pos {
                x: receipt.at.x + STROKE * phase::cs(receipt.tangent),
                y: receipt.at.y + STROKE * phase::sn(receipt.tangent),
            },
            inks.hot,
            receipt.opacity * 0.7,
        );
    }
}

/// The same residue on the Pixel plate: each point where its orbit has put it, at
/// the nearest cell of the plate's own raster, with the ordered dither that holds
/// the batch to its Vector opacity on average rather than at every cell.
fn pixel_residue(surface: &mut Surface, receipts: &Receipts) {
    let across = pixel::WIDTH as f32 / vector::UNITS_WIDTH;
    let down = pixel::HEIGHT as f32 / vector::UNITS_HEIGHT;
    for receipt in receipts.iter() {
        let x = (receipt.at.x * across) as i32;
        let y = (receipt.at.y * down) as i32;
        if residue::dithered(receipt.opacity, x, y) {
            pixel::dot(surface, x, y, DITHERED);
        }
    }
}

/// The ink the Pixel plate's residue is drawn in before the palette recolours the
/// picture: the plate's brightest stop, which is what a drawn dot reads as.
const DITHERED: Rgba = rgb(0xfec3ff);

/// The two moons: their arc, their phase-shaded discs, the ticks beside them and
/// the combs that report the note density of the module's next rows.
fn moons(surface: &mut Surface, inks: &Ink, t: f32) {
    let pitch = score::pitch().ok();
    let beat = score::beat(t, BPM);
    for index in 0..2 {
        let (centre, radius) = moon(index);
        let turn = moon_phase(index, t);
        vector::arc(surface, centre, radius + 9., turn, 4.41, inks.primary, 0.82);
        vector::ring(surface, centre, radius, inks.third, 0.87);
        vector::ring(surface, centre, radius + 4., inks.primary, 0.49);
        // Nine hatches either side of the moon's equator, each running out to
        // the phase's own edge: the lit fraction of the disc.
        for hatch in -9..=9 {
            let a = hatch as f32 * radius / 10.;
            let half = (radius * radius - a * a).sqrt();
            vector::ln(
                surface,
                centre.x - half,
                centre.y + a,
                centre.x + half * phase::sn(turn),
                centre.y + a,
                inks.hot,
                0.83,
            );
        }
        vector::node(
            surface,
            vector::polar(centre.x, centre.y, radius + 9., turn),
            3.,
            inks.front,
            0.86,
        );
        for tick in 0..13 {
            let beside = if index == 0 { 1. } else { -1. };
            vector::rect(
                surface,
                centre.x + beside * (49. + tick as f32 * 4.),
                centre.y - 1.,
                1.65,
                if tick % 4 == 0 { 6. } else { 2. },
                inks.third,
                0.87,
            );
        }
        if let Some(pitch) = pitch {
            comb(surface, inks, pitch, index, centre.y - 32., beat);
        }
    }
}

/// The `channel`th moon's comb: sixteen boxes reporting how far the module's
/// next rows reach, a row with no note on it a single faint bar. The first
/// moon's comb runs right from x = 45, the second one left from x = 755.
fn comb(
    surface: &mut Surface,
    inks: &Ink,
    pitch: &score::Pitch,
    channel: usize,
    down: f32,
    beat: f32,
) {
    let backwards = channel == 1;
    let from = if backwards { 755. } else { 45. };
    let at = (beat * 4.) as i32;
    for row in 0..16 {
        let slot = at.wrapping_add(row) as u8;
        let note = pitch.note(RENDERER, slot, channel);
        let length = 4. + f32::from(note) * 0.99;
        vector::rect(
            surface,
            if backwards { from - length } else { from },
            down + row as f32 * 4.,
            length,
            1.85,
            inks.primary,
            if note == 0 { 0.21 } else { 0.75 },
        );
    }
}

/// The nebula's six stops: the dark ground of a grain through violet to the lit
/// end.
const DUST: [Rgba; 6] = [
    rgb(0x05061a),
    rgb(0x0a1442),
    rgb(0x37206b),
    rgb(0x7d326e),
    rgb(0xee7146),
    rgb(0xffe4b8),
];

/// The dark the sphere's night side is mixed from.
const NIGHT: Rgba = rgb(0x080921);
/// The two ends of a grain's own ramp.
const GRAIN: [Rgba; 2] = [rgb(0x6a489a), rgb(0xffc193)];
/// The two ends of a moon's phase shading.
const MOON: [Rgba; 2] = [rgb(0x0b0a28), rgb(0xf4af71)];
/// The sphere's rim, warm where the light reaches it and cold where it does not.
const RIM: [Rgba; 2] = [rgb(0x7752ae), rgb(0xffe59a)];
/// The starfield's ink, how many stars it holds, and how fast it drifts left.
const STAR: Rgba = rgb(0x748cbd);
const STAR_COUNT: u32 = 800;
const STAR_SPEED: f32 = 3.;

/// The Pixel treatment's ground: the three-frequency nebula and its grain,
/// measured once for its own fixed scatter and kept for as long as the box is
/// open, rather than per frame and never as an image of its own.
#[derive(Debug)]
pub(in crate::about) struct Nebula {
    pixels: Vec<Rgba>,
}

impl Nebula {
    /// The nebula a Pixel frame starts from.
    pub(in crate::about) fn new() -> Self {
        let mut pixels = Vec::with_capacity(pixel::WIDTH * pixel::HEIGHT);
        for row in 0..pixel::HEIGHT as i32 {
            for column in 0..pixel::WIDTH as i32 {
                let a = column as f32 * 0.014;
                let b = (row as f32 + column as f32 * 0.32) * 0.019;
                let q = 0.48 * pixel::terrain(a, b)
                    + 0.24 * pixel::terrain(a * 3., b * 3.)
                    + 0.19 * pixel::terrain(a * 8., b * 8.)
                    + 0.08 * math::sample((column + row * pixel::WIDTH as i32) as u32);
                // The grain thins as the nebula reaches the horizon.
                let light = q * math::clamp(1. - (b - 3.6).abs() * 0.31);
                pixels.push(pixel::ramp(&DUST, light));
            }
        }
        Self { pixels }
    }

    /// The nebula's pixels, a row at a time from the top left.
    pub(in crate::about) fn pixels(&self) -> &[Rgba] {
        &self.pixels
    }
}

/// The two Pixel moons, each phase-shaded from the line its terminator falls on
/// and bobbing on the scene's clock.
fn pixel_moons(surface: &mut Surface, t: f32) {
    for index in 0..2 {
        let x = 69. + 345. * index as f32;
        let y = 48. + 9. * phase::s(0.42 * t + index as f32);
        let radius = 12. + 6. * index as f32;
        let reach = radius as i32;
        for down in -reach..=reach {
            let across = (radius * radius - (down * down) as f32).sqrt() as i32;
            for offset in -across..=across {
                let light = math::clamp(0.17 - (offset as f32 + down as f32 * 0.65) / radius);
                pixel::dot(
                    surface,
                    x as i32 + offset,
                    y as i32 + down,
                    blend(MOON[0], MOON[1], light),
                );
            }
        }
    }
}

/// The sphere: the front of a radius-93 globe at (240,133), shaded from its
/// reconstructed normal with terrain that drifts, and rimmed where the shell
/// turns away.
fn sphere(surface: &mut Surface, t: f32) {
    for down in -93..=93 {
        for across in -93..=93 {
            let a = across as f32 / 93.;
            let b = down as f32 / 93.;
            let radius = a * a + b * b;
            if radius > 1. {
                continue;
            }
            let z = (1. - radius).sqrt();
            let light = math::clamp(-a * 0.74 - b * 0.53 - z * 0.34);
            let n = pixel::terrain(a * 3. + t * 0.37, 10. + b * 13. + a * 4.);
            let lit = math::clamp(0.61 + n * 0.21 + 0.09 * phase::s(51. * b + 16. * a + n * 4.));
            let mut shade = blend(NIGHT, pixel::ramp(&DUST, lit), light * 1.46);
            if z < 0.26 {
                let rim = if light > 0.15 { RIM[1] } else { RIM[0] };
                shade = blend(shade, rim, (1. - z / 0.26) * (0.41 + light));
            }
            pixel::dot(surface, 240 + across, 133 + down, shade);
        }
    }
}

/// The radius the `index`th grain candidate flies at, before the two gaps are
/// applied.
pub(in crate::about) fn grain_orbit(index: u32) -> f32 {
    109. + math::sample(index + 991) * 98.
}

/// Where the `index`th grain of `layer` is at `t`, with the orbit it flies at,
/// or `None` for a candidate one of the two radial gaps leaves out or the other
/// pass draws: the two passes split the plane on the sign of the grain's
/// vertical displacement.
pub(in crate::about) fn grain(index: u32, layer: usize, t: f32) -> Option<(Pos, f32)> {
    let radius = grain_orbit(index);
    if (radius > 143. && radius < 153.) || (radius > 181. && radius < 185.) {
        return None;
    }
    let a = math::sample(index) * math::TAU_PIXEL + t * 165. / radius;
    let v = phase::s(a) * radius;
    if (v >= 0.) != (layer == 1) {
        return None;
    }
    let u = phase::c(a) * radius;
    let w = v * 0.248;
    Some((
        Pos {
            x: 240. + 0.95 * u + 0.31 * w,
            y: 133. - 0.31 * u + 0.95 * w,
        },
        radius,
    ))
}

/// One pass of the plane's 12,000 grain candidates, each drawn in the colour its
/// radius and index mix.
fn grains(surface: &mut Surface, t: f32, layer: usize) {
    for index in 0..GRAINS {
        let Some((place, radius)) = grain(index, layer, t) else {
            continue;
        };
        let shade = 0.39 + 0.29 * phase::s(radius * 0.36) + 0.37 * math::sample(index + 56);
        // disk.c hands its `dot` the float point, which truncates toward zero.
        pixel::dot(
            surface,
            place.x as i32,
            place.y as i32,
            blend(GRAIN[0], GRAIN[1], shade),
        );
    }
}
