//! Liquid Signal: two interleaved ribbons of cyan and rose drawn as a broad
//! figure of eight, with knots travelling the middle filament — and the folded
//! Pixel bands the same signal is drawn as.
//!
//! Vector is field.c's `liquid` and its `knots`, in the kit's order: two signs of
//! 37 filaments, 355 samples each, then 59 ticks above and below, the fourteen
//! knots and twelve indicators, and the rippling title at the crossing.
//!
//! [`Strand`] is the one equation the drawing has. A frame's path, the knots that
//! ride the middle filament and the travelling markers are all points of it, so a
//! knot cannot leave its filament — and a test measures exactly that. The 355
//! sample parameters do not read the clock, so they are worked out once
//! ([`samples`]) instead of 26,196 times a frame.
//!
//! Every twelfth strand is an accent: drawn near-opaque where the rest are thin,
//! and carrying one marker that travels its length. The eleven strands between
//! two accents are what keeps the crossing readable without hiding the ribbons
//! behind it.
//!
//! Pixel is disk.c's `liquid`: a teal sky, 64 bubble outlines, 255 stars, three
//! bands folded about the middle and four glassy sphere stamps, one per cosine
//! depth class, interleaved between the bands.

use super::glyphs::{self, Lettering};
use super::palette::{Ink, rgb};
use super::vector::Pos;
use super::{Rgba, Surface, blend, mask, math, phase, pixel, residue, vector};
use crate::about::model::Receipts;
use std::sync::OnceLock;

/// The renderer id the kit draws Liquid Signal at: `field.c`'s `case 5`, which is
/// also the family its inks come from, its row in the score's tables, and the
/// row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 5;

/// The scene's tempo, which its fast clock is counted against.
pub(in crate::about) const BPM: f32 = 128.;

/// The middle of the figure: the title's origin, and the point both signs are
/// mirrored about.
pub(in crate::about) const CENTRE: Pos = Pos { x: 400., y: 212. };

/// How many filaments one sign is drawn with, and how many samples each of them
/// has: the last repeats the first, which is the seam the slow-motion check
/// rides over.
pub(in crate::about) const STRANDS: usize = 37;
pub(in crate::about) const SAMPLES: usize = 355;
/// The last sample, which is also where the ribbon closes and where the
/// accents' travelling marker wraps.
const SEAM: usize = SAMPLES - 1;
/// The filament the knots ride: the one between the two boundaries.
const MIDDLE: usize = (STRANDS - 1) / 2;

/// The two ends of a filament's reach, and the two terms its sway is made of.
const REACH_NEAR: f32 = 275.;
const REACH_FAR: f32 = 53.;
const SWAY: f32 = 44.;
const DRIFT: f32 = 19.;

/// Every twelfth strand is an accent, drawn at its full strength and carrying a
/// marker.
const ACCENT: usize = 12;
const ACCENT_ALPHA: f32 = 0.9;
const STRAND_ALPHA: f32 = 0.29;
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: field.c's own 3.14 here is a marker's radius, not a turn"
)]
const MARKER_RADIUS: f32 = 3.14;

/// The half turn a filament's swing is measured over, as field.c writes it.
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: field.c's own 3.14, kept verbatim"
)]
const SWING_HALF_TURN: f32 = 3.14;

/// The ticks above and below the figure, and where they start and how far apart
/// they sit.
const TICKS: usize = 59;
const TICK_FIRST: f32 = 110.;
const TICK_STEP: f32 = 10.;
const TICK_TOP: f32 = 46.;
const TICK_FLOOR: f32 = 376.;
const TICK_BOTTOM: f32 = 414.;

/// The seven knots per sign, how fast they travel, and the indicators at each
/// end of the figure.
const KNOTS: usize = 7;
const KNOT_RATE: f32 = 0.039;
const INDICATORS: usize = 6;

/// Where and how the scene sets its name: 2.37 units a step of the nine-line
/// lattice, at the crossing, in the style that ripples before it is scaled.
pub(in crate::about) const NAME: Lettering = Lettering {
    face: glyphs::Face::Disc,
    hidden: false,
    origin: CENTRE,
    scale: 2.37,
    style: glyphs::Style::Wave,
};

/// How far the name ripples before it is scaled, in lattice steps.
pub(in crate::about) const RIPPLE: f32 = 3.;

/// The Pixel sky's two ends, its stars, and how fast they drift.
const SKY: [Rgba; 2] = [rgb(0x020d29), rgb(0x074146)];
const STARS: u32 = 255;
const STAR_SPEED: f32 = 5.;
const STAR_INK: Rgba = rgb(0x347f8d);

/// The 64 bubbles rising through the field: how many, the two ends of their
/// outline, and how many samples around it.
const BUBBLES: u32 = 64;
const BUBBLE: Rgba = rgb(0x1a6972);
const BUBBLE_LIT: Rgba = rgb(0x90ffe9);
const BUBBLE_STEPS: usize = 10;

/// The ink the Pixel plate's residue is drawn in before the palette recolours the
/// picture: the scene's own teal lifted pale, which is what a drawn cell reads as.
const DITHERED: Rgba = rgb(0xd7fff4);

/// The three bands folded about the middle, and the six stops they are ramped
/// through.
const BANDS: usize = 3;
const BAND_RAMP: [Rgba; 6] = [
    rgb(0x004370),
    rgb(0x02b3bd),
    rgb(0xbdffcb),
    rgb(0x38dac8),
    rgb(0x135aa0),
    rgb(0x0b1952),
];
/// What every fourth row of a band is darkened toward, and the band's middle
/// row and reach.
const BAND_SHADE: Rgba = rgb(0x081244);
const BAND_ROW: f32 = 134.;
const BAND_SWING: f32 = 65.;
const BAND_FOLD: f32 = 22.;
const BAND_HALF: f32 = 3.;
const BAND_SPREAD: f32 = 32.;

/// The quarter turn the four stamps are spread over, as field.c writes it.
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: field.c's own 1.5708, kept verbatim"
)]
const STAMP_QUARTER: f32 = 1.5708;

/// The four sphere stamps interleaved between the bands, the ramp they are
/// stamped in, and the circle they ride.
const STAMPS: usize = 4;
const POOL: [Rgba; 8] = [
    rgb(0x06172e),
    rgb(0x099487),
    rgb(0xffffff),
    rgb(0xb4fff0),
    rgb(0x062538),
    rgb(0x046793),
    rgb(0x43debb),
    rgb(0xffffdc),
];
const STAMP_CENTRE: (f32, f32) = (240., 134.);
const STAMP_REACH: (f32, f32) = (182., 84.);
const STAMP_RADIUS: f32 = 26.;
const STAMP_BEAT: f32 = 12.;

/// Which sign a filament is drawn under: the first rides one side of the
/// middle and the second is its mirror.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::about) enum Sign {
    Up,
    Down,
}

impl Sign {
    /// The two signs in the order the kit draws them.
    pub(in crate::about) const ALL: [Sign; 2] = [Sign::Up, Sign::Down];

    /// The sign the filament's amplitude carries.
    fn of(self) -> f32 {
        match self {
            Sign::Up => 1.,
            Sign::Down => -1.,
        }
    }

    /// How far past the shared count this sign's markers start in the sample
    /// they ride.
    fn offset(self) -> f32 {
        match self {
            Sign::Up => 0.,
            Sign::Down => 44.,
        }
    }
}

/// One of the 355 samples of a filament: its parameter, its cosine and twice its
/// parameter. None of the three reads the clock, so a frame works each of them
/// out once rather than once per strand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Sample {
    /// `cos u`: how far the sample reaches across.
    pub across: f32,
    /// `2u`: the argument of the filament's second sine.
    pub twice: f32,
    /// `u` itself.
    pub u: f32,
}

/// The samples every filament is drawn from, worked out once.
pub(in crate::about) fn samples() -> &'static [Sample; SAMPLES] {
    static SAMPLES_ONCE: OnceLock<[Sample; SAMPLES]> = OnceLock::new();
    SAMPLES_ONCE.get_or_init(|| {
        core::array::from_fn(|index| {
            let u = index as f32 * math::TAU / SEAM as f32 + math::TAU * 0.25;
            Sample {
                across: phase::cs(u),
                twice: 2. * u,
                u,
            }
        })
    })
}

/// One filament of one sign: the four quantities of its equation that never
/// read the clock, worked out once instead of 355 times a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Strand {
    /// How far it swings, signed by its side: `±(117 + 44 sin 3.14f)`.
    pub amplitude: f32,
    /// Its place between the boundaries: 0 at the first filament, 1 at the last.
    pub f: f32,
    /// The phase it adds to the second sine: `.65f`.
    pub follow: f32,
    /// How far it reaches across: `275 + 53f`.
    pub reach: f32,
}

/// The `index`th of a sign's 37 filaments.
pub(in crate::about) fn strand(sign: Sign, index: usize) -> Strand {
    let f = index as f32 / (STRANDS - 1) as f32;
    Strand {
        amplitude: sign.of() * (117. + SWAY * phase::sn(f * SWING_HALF_TURN)),
        f,
        follow: f * 0.65,
        reach: REACH_NEAR + REACH_FAR * f,
    }
}

impl Strand {
    /// Where the filament's `sample` lands at `t`.
    pub(in crate::about) fn at(&self, sample: Sample, t: f32) -> Pos {
        self.point(sample.across, sample.u, sample.twice, t)
    }

    /// Where the filament is at an arbitrary parameter, which is where a knot
    /// reads it: the kit gives each knot the middle filament's own equation, so
    /// a knot is a point of the ribbon and not a second curve beside it.
    pub(in crate::about) fn at_param(&self, u: f32, t: f32) -> Pos {
        self.point(phase::cs(u), u, 2. * u, t)
    }

    /// The point at `u`, with the sample's own cosine and double handed in so a
    /// frame can read them from the table.
    fn point(&self, across: f32, u: f32, twice: f32, t: f32) -> Pos {
        Pos {
            x: CENTRE.x + across * self.reach,
            y: CENTRE.y
                + self.amplitude * phase::sn(twice + t * 0.24 + self.follow)
                + DRIFT * phase::sn(u + t * 0.32),
        }
    }
}

/// The amplitude the kit gives a knot, in the decimal it writes there: the
/// middle filament's own equation comes to `117 + 44 sin 3.14`, and `161` is
/// that written out by hand. The two differ by one part in a hundred thousand —
/// a hundredth of a sample — and the rounded one is kept, so a knot lands on the
/// sample the kit's frame has rather than beside it.
const KNOT_AMPLITUDE: f32 = 161.;

/// Where the `index`th knot of `sign` rides at `t`: the middle filament, at the
/// parameter the knot's own clock picks. It is the ribbon's own evaluator with
/// that one rounded number, so a knot is a point of the ribbon and not a second
/// curve beside it.
pub(in crate::about) fn knot(sign: Sign, index: usize, t: f32) -> Pos {
    let u = math::TAU * (t * KNOT_RATE + index as f32 / KNOTS as f32);
    let middle = Strand {
        amplitude: sign.of() * KNOT_AMPLITUDE,
        ..strand(sign, MIDDLE)
    };
    middle.at_param(u, t)
}

/// The filament a sign's knots ride, which §03's extension also maps incoming
/// marks to: the middle filament, the one between the ribbon's two boundaries.
/// B1's residue reads its place through the same evaluator, so a mark is a point
/// of the ribbon and not a second curve beside it.
pub(in crate::about) fn centre(sign: Sign) -> Strand {
    strand(sign, MIDDLE)
}

/// The sample the `index`th strand's marker rides at `t`, or `None` for the
/// eleven strands between two accents. The marker's clock runs at 34 samples a
/// second, each accent starts 12 further along than the one before it, and the
/// second sign runs 44 behind the first; it wraps at the seam, so it never
/// points past the last sample.
pub(in crate::about) fn marker(sign: Sign, index: usize, t: f32) -> Option<usize> {
    if !index.is_multiple_of(ACCENT) {
        return None;
    }
    let at = (t * 34. + index as f32 * ACCENT as f32 + sign.offset()) as i32;
    Some(at.rem_euclid(SEAM as i32) as usize)
}

/// The colour a sign's filament is drawn in, `f` of the way from its boundary to
/// the primary ink.
pub(in crate::about) fn filament(sign: Sign, f: f32, inks: &Ink) -> Rgba {
    match sign {
        Sign::Up => blend(inks.hot, inks.primary, f),
        Sign::Down => blend(inks.third, inks.primary, f),
    }
}

/// The Vector treatment at `t`, drawn in `inks`, with whatever residue a committed
/// switch carried onto the middle filaments.
pub(in crate::about) fn draw_vector(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    receipts: &Receipts,
) {
    strands(surface, inks, t);
    // The residue rides the filaments it quantized to, so it is laid down with the
    // ribbons: the ticks, the travelling knots and the name all stay over it.
    residue::points(surface, receipts.iter(), inks.primary, inks.hot);
    ticks(surface, inks, t);
    knots(surface, inks, t);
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

/// The 74 filaments, in the kit's order: the two signs, each of 37 strands
/// sampled 355 times, with the accented ones carrying a marker that travels
/// their length.
fn strands(surface: &mut Surface, inks: &Ink, t: f32) {
    let samples = samples();
    for sign in Sign::ALL {
        for index in 0..STRANDS {
            let strand = strand(sign, index);
            let colour = filament(sign, strand.f, inks);
            let marker = marker(sign, index, t);
            let accented = marker.is_some();
            let mut last = Pos { x: 0., y: 0. };
            for (at, sample) in samples.iter().enumerate() {
                let point = strand.at(*sample, t);
                if at > 0 {
                    vector::seg(
                        surface,
                        last,
                        point,
                        colour,
                        if accented { ACCENT_ALPHA } else { STRAND_ALPHA },
                    );
                }
                if marker == Some(at) {
                    vector::node(
                        surface,
                        point,
                        MARKER_RADIUS,
                        match sign {
                            Sign::Up => inks.hot,
                            Sign::Down => inks.primary,
                        },
                        0.94,
                    );
                }
                last = point;
            }
        }
    }
}

/// The 59 ticks above the figure and the 59 below it: one column each, breathing
/// on the clock.
fn ticks(surface: &mut Surface, inks: &Ink, t: f32) {
    for tick in 0..TICKS {
        let x = TICK_FIRST + tick as f32 * TICK_STEP;
        let y = 33. + 8. * phase::sn(t + x * 0.06);
        vector::ln(surface, x, y, x, TICK_TOP, inks.primary, 0.74);
        vector::ln(surface, x, TICK_FLOOR, x, TICK_BOTTOM - y, inks.hot, 0.6);
    }
}

/// The knots riding both sides of the middle filament, and the six indicators at
/// each end of the figure.
fn knots(surface: &mut Surface, inks: &Ink, t: f32) {
    for sign in Sign::ALL {
        let colour = match sign {
            Sign::Up => inks.hot,
            Sign::Down => inks.primary,
        };
        for index in 0..KNOTS {
            let at = knot(sign, index, t);
            let radius = 3.5 + 1.5 * phase::sn(t + index as f32);
            vector::ring(surface, at, radius + 4., colour, 0.75);
            vector::node(surface, at, radius, colour, 1.);
            if index % 3 == 0 {
                vector::flare(surface, at, 11., colour, inks);
            }
        }
    }
    for end in Sign::ALL {
        let x = match end {
            Sign::Up => 56.,
            Sign::Down => 744.,
        };
        for index in 0..INDICATORS {
            let at = Pos {
                x,
                y: 95. + index as f32 * 47.,
            };
            vector::arc(
                surface,
                at,
                11.,
                t * 0.6 + index as f32 * 0.93,
                4.4,
                match end {
                    Sign::Up => inks.primary,
                    Sign::Down => inks.hot,
                },
                0.85,
            );
            vector::diamond(surface, at, 5., inks.third, 0.94);
            vector::dot(surface, at.x, at.y, 1.72, inks.hot, 0.94);
        }
    }
}

/// The Pixel treatment at `t`: the sky, its bubbles and stars, the three bands
/// with a sphere stamp between them, the residue the switch carried — then the
/// plate wordmark and the palette's recolour of the finished picture.
pub(in crate::about) fn draw_pixel(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    plate: &mut mask::Cache,
    receipts: &Receipts,
) {
    pixel::sky(surface, SKY[0], SKY[1], pixel::HEIGHT as f32);
    bubble_outlines(surface, t);
    pixel::stars(
        surface,
        STARS,
        pixel::HEIGHT as f32,
        STAR_SPEED,
        STAR_INK,
        t,
    );
    for band in 0..BANDS {
        bands(surface, band, t);
        // The stamps are filed by their cosine's depth class, so one of the four
        // lands between each pair of bands rather than all four over the last.
        for stamp in 0..STAMPS {
            let angle = stamp as f32 * STAMP_QUARTER + t * 0.98;
            if ((phase::c(angle) + 1.) * 1.49) as i32 != band as i32 {
                continue;
            }
            pixel::stamp(
                surface,
                (
                    (STAMP_CENTRE.0 + STAMP_REACH.0 * phase::s(angle)) as i32,
                    (STAMP_CENTRE.1 + STAMP_REACH.1 * phase::s(2. * angle + 0.6)) as i32,
                ),
                (STAMP_RADIUS + STAMP_BEAT * phase::c(angle)) as i32,
                angle,
                &POOL,
            );
        }
    }
    // The bands are what a mark rides in Pixel, so the residue is laid down with
    // them and under the plate wordmark.
    residue::cells(surface, receipts, DITHERED);
    if lettering {
        mask::draw(surface, plate, &mask::ARTWORK, RENDERER, t);
    }
    for drawn in surface.pixels_mut() {
        *drawn = inks.recolour(*drawn);
    }
}

/// The 64 bubble outlines climbing the field.
fn bubble_outlines(surface: &mut Surface, t: f32) {
    for bubble in 0..BUBBLES {
        let down = 1. - math::phase(t * 0.11 + math::sample(bubble + 43));
        let across = math::sample(bubble + 57) * pixel::WIDTH as f32
            + 8. * phase::c(down * 9. + bubble as f32);
        for step in 0..BUBBLE_STEPS {
            let a = math::TAU_PIXEL * step as f32 / BUBBLE_STEPS as f32;
            pixel::dot(
                surface,
                (across + 2. * phase::c(a)) as i32,
                (down * pixel::HEIGHT as f32 + 2. * phase::s(a)) as i32,
                if step == 7 { BUBBLE_LIT } else { BUBBLE },
            );
        }
    }
}

/// One of the three bands: a span of `3 + 32|cos b|` pixels a side about a
/// middle that folds with the clock, ramped across and darkened every fourth
/// row.
fn bands(surface: &mut Surface, band: usize, t: f32) {
    for column in 0..pixel::WIDTH as i32 {
        let x = column as f32;
        let a = x * 0.015 + band as f32 * 2.094 + t * 1.53;
        let b = x * 0.029 - t * 2. + band as f32 * 2.;
        let middle = (BAND_ROW + BAND_SWING * phase::s(a) + BAND_FOLD * phase::s(b)) as i32;
        let half = (BAND_HALF + BAND_SPREAD * phase::c(b).abs()) as i32;
        for offset in -half..=half {
            let colour = pixel::ramp(&BAND_RAMP, (offset + half) as f32 / (half as f32 * 2.));
            pixel::dot(
                surface,
                column,
                middle + offset,
                if offset % 4 == 0 {
                    blend(colour, BAND_SHADE, 0.28)
                } else {
                    colour
                },
            );
        }
    }
}
