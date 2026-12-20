//! Chrome Relay: a face, a dial and a trefoil of nested strands threaded through
//! four couplers — and the chrome knot the Pixel treatment stamps in its place.
//!
//! Vector is field.c's `relay`. A 150-tick dial rings the face and three arcs
//! and twelve register marks ride outside it; then 42 strands each sample the
//! trefoil 343 times. Two of their phases are pure functions of the sample — the
//! radius's and the 31-unit vector's — so [`strand`] answers where one point
//! lands without drawing anything, and [`strand_alpha`] says how strongly it is
//! drawn: the two boundary strands are the only ones near-opaque, which is what
//! keeps the crossing readable while every strand between them shows the drawing
//! behind it. Sixteen threads run into the loop from the left, five beat diamonds
//! mark the tempo, and [`coupler`] answers the four couplers' places and angles
//! before 65 phase bars close the figure out.
//!
//! Pixel is disk.c's `relay`: a sky, 510 stars, nine bands and 42 glints, and
//! then 330 beads of a trefoil turned in three dimensions. Their depths are
//! bucketed into 256 lists and stamped from the furthest to the nearest, so a
//! bead covers the ones behind it without a per-pixel depth test — the self
//! occlusion the check looks for. [`beads`] returns the whole stamping order, so
//! a test can ask what covers what without drawing a frame, and the order is
//! built by threading each bucket rather than by sorting: two beads in one
//! bucket keep their places from frame to frame, which is what rules out a pop.

use super::glyphs::{self, Lettering};
use super::palette::{Ink, rgb};
use super::vector::Pos;
use super::{Rgba, Surface, blend, mask, math, phase, pixel, residue, score, vector};
use crate::about::model::Receipts;

/// The renderer id the kit draws Chrome Relay at: `field.c`'s `case 1`, which is
/// also the family its inks come from, its row in the score's tables, and the
/// row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 1;

/// The scene's tempo, which is the beat its five diamonds mark and the cube its
/// Pixel beads breathe on.
pub(in crate::about) const BPM: f32 = 145.;

/// The face every ring, arc and strand is measured from.
pub(in crate::about) const CENTRE: Pos = Pos { x: 546., y: 211. };

/// The four rings around it: the face's own, its dial, the radius the three arcs
/// and twelve marks ride, and the ticks the dial carries.
const FACE: f32 = 166.;
const DIAL: f32 = 172.;
const MARKS: f32 = 179.;
const TICKS: usize = 150;

/// How many strands the trefoil is drawn with, and how many samples each has.
pub(in crate::about) const STRANDS: usize = 42;
const SAMPLES: usize = 342;

/// How far the vector that runs off each sample reaches.
const OFFSET: f32 = 31.;

/// The threads running into the loop from the left, the diamonds that mark the
/// beat, the couplers and the phase bars.
const THREADS: usize = 16;
const THREAD_SAMPLES: usize = 150;
const DIAMONDS: usize = 5;
pub(in crate::about) const COUPLERS: usize = 4;
pub(in crate::about) const BARS: usize = 65;

/// Where and how the scene sets its name: 1.32 units a step of the nine-line
/// lattice, in the plain style, in the face whose disc carries a hot counter-dot
/// — which is the kit's own lettering for Relay and no other scene.
pub(in crate::about) const NAME: Lettering = Lettering {
    face: glyphs::Face::Relay,
    hidden: false,
    origin: Pos { x: 199., y: 191. },
    scale: 1.32,
    style: glyphs::Style::Plain,
};

/// The Pixel sky's two ends, the bands drawn over it and the stars' ink.
const SKY: [Rgba; 2] = [rgb(0x02062a), rgb(0x2a1175)];
const BAND: [Rgba; 2] = [rgb(0x080837), rgb(0x57baff)];
const STARS: u32 = 510;
const STAR_SPEED: f32 = 21.;
const STAR_INK: Rgba = rgb(0x3a69de);

/// The nine bands' first row, their step and how many rows each shows.
const BAND_TOP: i32 = 137;
const BAND_STEP: f32 = 97.;
const BAND_ROWS: i32 = 7;

/// The glints orbiting the knot: how many, the ellipse they ride and the two
/// inks they take.
const GLINTS: usize = 42;
const GLINT_CENTRE: (f32, f32) = (240., 136.);
const GLINT_REACH: (f32, f32) = (202., 82.);
const GLINT_INK: [Rgba; 2] = [rgb(0x4c6dec), rgb(0xff8cff)];

/// The beads of the trefoil: how many points, how many depth buckets, and the
/// projection and stamp constants the kit gives them.
pub(in crate::about) const POINTS: usize = 330;
const BUCKETS: usize = 256;
const KNOT_REACH: f32 = 46.;
const BEAD_HEIGHT: f32 = 55.;
const BEAD_CENTRE: (i32, i32) = (240, 138);
const STAMP: f32 = 400.;
const STAMP_FAR: f32 = 470.;

/// The two angles the trefoil is turned by at one second, one about the vertical
/// and one about the horizontal.
const TURN_X: f32 = 0.69;
const TURN_Y: f32 = 0.4;

/// The metal ramp the beads are stamped in, from the dark of the far side
/// through the lit band to the cold rim.
const METAL: [Rgba; 8] = [
    rgb(0x142056),
    rgb(0x258dea),
    rgb(0xcaefff),
    rgb(0xffffff),
    rgb(0x151536),
    rgb(0x312082),
    rgb(0x9852ff),
    rgb(0xaafcfe),
];

/// The ink the Pixel plate's residue is drawn in before the palette recolours the
/// picture: the scene's own pink lifted pale, which is what a drawn cell reads as.
const DITHERED: Rgba = rgb(0xfee2ef);

/// A point of the knot before it is turned: the three-dimensional figure the
/// kit's two rotations are applied to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// The turn of `point` about `a` and then `b`: disk.c's `turn`.
pub(in crate::about) fn turn(point: Point, a: f32, b: f32) -> Point {
    let x = point.x * phase::c(a) - point.z * phase::s(a);
    let z = point.x * phase::s(a) + point.z * phase::c(a);
    Point {
        x,
        y: point.y * phase::c(b) - z * phase::s(b),
        z: point.y * phase::s(b) + z * phase::c(b),
    }
}

/// The `point`th of the knot's 330 points, before the clock turns it: the trefoil
/// `(sin a + 2 sin 2a, cos a − 2 cos 2a, −sin 3a)`, 46 units wide and 55 deep.
pub(in crate::about) fn knot(point: usize) -> Point {
    let a = math::TAU_PIXEL * point as f32 / POINTS as f32;
    Point {
        x: (phase::s(a) + 2. * phase::s(2. * a)) * KNOT_REACH,
        y: (phase::c(a) - 2. * phase::c(2. * a)) * KNOT_REACH,
        z: -phase::s(3. * a) * BEAD_HEIGHT,
    }
}

/// One bead of the knot as a frame stamps it: where its centre lands on the
/// surface, how big it is stamped, the depth bucket it was filed in, and the
/// rotation its shading is measured from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Bead {
    /// The depth bucket, 0 the furthest. The kit stamps the buckets in order, so
    /// a bead in a nearer bucket is drawn over one in a further bucket.
    pub bucket: usize,
    /// The pixel at the bead's centre: disk.c's stamp truncates the projected
    /// point toward zero.
    pub centre: (i32, i32),
    pub radius: i32,
    /// How far round the bead its shading is measured from.
    pub rot: f32,
    /// Which of the knot's 330 points it is: inside one bucket the beads keep the
    /// order their indices were filed in, which is what stops two of them
    /// swapping over each other from frame to frame.
    pub index: usize,
}

impl Bead {
    /// A bead before one is stamped: what the fixed array of a frame starts
    /// from.
    const EMPTY: Self = Self {
        bucket: 0,
        centre: (0, 0),
        radius: 0,
        rot: 0.,
        index: 0,
    };
}

/// The `index`th bead of the knot at `t`, stamped at `pulse` of the beat.
pub(in crate::about) fn bead(index: usize, t: f32, pulse: f32) -> Bead {
    let turned = turn(knot(index), t * TURN_X, t * TURN_Y);
    let depth = STAMP / (STAMP_FAR - turned.z);
    Bead {
        bucket: (128 + (turned.z * 0.8) as i32).clamp(0, BUCKETS as i32 - 1) as usize,
        centre: (
            (BEAD_CENTRE.0 as f32 + turned.x * depth) as i32,
            (BEAD_CENTRE.1 as f32 + turned.y * depth) as i32,
        ),
        radius: (24. * depth + 2. * pulse) as i32,
        rot: t + index as f32 * 0.038,
        index,
    }
}

/// The kit's 330 beads at `t`, in the order it stamps them: the buckets from the
/// furthest to the nearest, and inside one bucket the points in the order they
/// were filed, newest first. Nothing is sorted — the order comes from threading
/// each bucket's list — so two beads in the same bucket keep their places from
/// one frame to the next and never swap over each other.
pub(in crate::about) fn beads(t: f32, pulse: f32) -> [Bead; POINTS] {
    let mut filed = [Bead::EMPTY; POINTS];
    let mut head = [-1i32; BUCKETS];
    let mut next = [-1i32; POINTS];
    for index in 0..POINTS {
        let bead = bead(index, t, pulse);
        next[index] = head[bead.bucket];
        head[bead.bucket] = index as i32;
        filed[index] = bead;
    }
    let mut stamped = [Bead::EMPTY; POINTS];
    let mut at = 0;
    for first in head {
        let mut index = first;
        while index >= 0 {
            stamped[at] = filed[index as usize];
            at += 1;
            index = next[index as usize];
        }
    }
    stamped
}

/// The colour one sample of a bead is stamped in, or `None` outside the disc:
/// `across` and `down` are measured from the bead's centre, `radius` is how big
/// it was stamped, and `rot` is what its shading is measured from. The stamp is
/// the raster's own ([`pixel::sphere`]); the ramp is the knot's metal.
pub(in crate::about) fn bead_shade(across: i32, down: i32, radius: i32, rot: f32) -> Option<Rgba> {
    pixel::sphere(across, down, radius, rot, &METAL)
}

/// One pass of the trefoil at `t`: the phases that stay the same for all 343
/// of its samples, worked out once per pass rather than per sample.
pub(in crate::about) struct Pass {
    clock: f32,
    offset: f32,
    sway: f32,
    twist: f32,
    v: f32,
}

impl Pass {
    /// The `strand`th pass of the trefoil at `t`.
    pub(in crate::about) fn new(strand: usize, t: f32) -> Self {
        let index = strand as f32;
        Self {
            clock: 0.44 * t,
            offset: 0.073 * index,
            sway: 0.09 * index,
            twist: 0.33 * t,
            v: t * 0.26 + index * 0.011,
        }
    }

    /// The angle the pass reaches round the face at parameter zero: the `v` its
    /// own equation carries, which is what B1's residue reads to find the
    /// parameter that comes round to a saved point.
    pub(in crate::about) fn phase(&self) -> f32 {
        self.v
    }

    /// The point `sample` of the way round this pass. The terms are added in
    /// the kit's own order so the f32 rounding is the same either way.
    pub(in crate::about) fn point(&self, sample: usize) -> Pos {
        self.at(math::TAU * sample as f32 / SAMPLES as f32)
    }

    /// The point `u` radians round this pass: what a sample of the trefoil and a
    /// point of residue riding the strand both read, so neither is a second curve
    /// beside it.
    pub(in crate::about) fn at(&self, u: f32) -> Pos {
        let radius = 99.
            + 24. * phase::cs(3. * u + self.v)
            + 14. * phase::sn((3. * u - self.twist) + self.sway);
        let (across, down) = (
            radius * phase::cs(2. * u + self.v),
            radius * phase::sn(2. * u + self.v),
        );
        let out = (3. * u + self.clock) + self.offset;
        Pos {
            x: CENTRE.x + across + OFFSET * phase::cs(out),
            y: CENTRE.y + down + OFFSET * phase::sn(out),
        }
    }
}

/// The point `sample` of the way round the `strand`th pass of the trefoil at
/// `t`.
pub(in crate::about) fn strand(strand: usize, sample: usize, t: f32) -> Pos {
    Pass::new(strand, t).point(sample)
}

/// How strongly the `strand`th pass is drawn: the two boundary strands are the
/// near-opaque pair and every strand between them is thin, which is what lets the
/// crossing read in one colour.
pub(in crate::about) fn strand_alpha(strand: usize) -> f32 {
    if strand == 0 || strand == STRANDS - 1 {
        0.94
    } else {
        0.32
    }
}

/// The point `f` of the way along the `thread`th thread that runs into the loop
/// at `t`.
pub(in crate::about) fn thread(thread: usize, f: f32, t: f32) -> Pos {
    Pos {
        x: 44. + f * 386.,
        y: 248.
            + phase::sn(f * 15. + t * 1.3 + thread as f32 * 0.1) * f * f * 50.
            + (thread as f32 - 7.) * 1.9,
    }
}

/// The `index`th coupler at `t`: where it sits and how far round its two ellipses
/// are turned.
pub(in crate::about) fn coupler(index: usize, t: f32) -> (Pos, f32) {
    (
        Pos {
            x: 76. + index as f32 * 72.,
            y: 329. + phase::sn(0.64 * t + index as f32 * 0.29) * 7.,
        },
        t * 0.45 + index as f32 * math::TAU / 4.,
    )
}

/// The Vector treatment at `t`, drawn in `inks`, with whatever residue a committed
/// switch carried onto the trefoil's strands.
pub(in crate::about) fn draw_vector(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    receipts: &Receipts,
) {
    let beat = score::beat(t, BPM);
    vector::ring(surface, CENTRE, FACE, inks.primary, 0.29);
    vector::dial(surface, CENTRE, DIAL, 0., math::TAU, TICKS, inks.primary);
    for arc in 0..3 {
        vector::arc(
            surface,
            CENTRE,
            MARKS,
            arc as f32 * math::TAU / 3. + t * 0.135,
            1.12,
            inks.hot,
            0.7,
        );
    }
    for mark in 0..12 {
        let point = vector::polar(
            CENTRE.x,
            CENTRE.y,
            MARKS,
            mark as f32 * math::TAU / 12. + 0.135 * t,
        );
        if mark % 4 == 0 {
            vector::node(surface, point, 4., inks.hot, 0.96);
        } else {
            vector::diamond(surface, point, 2.3, inks.primary, 0.63);
        }
    }
    trefoil(surface, inks, t);
    // The residue rides the strands it quantized to, so it is laid down with them:
    // the threads, the beat diamonds and the couplers are the scene's foreground
    // and stay over it, and the name is the last thing drawn.
    residue::points(surface, receipts.iter(), inks.hot, inks.primary);
    threads(surface, inks, t);
    for diamond in 0..DIAMONDS {
        vector::diamond(
            surface,
            Pos {
                x: 51. + 18. * diamond as f32,
                y: 146.,
            },
            4.,
            if diamond == (beat as i32 % DIAMONDS as i32) as usize {
                inks.hot
            } else {
                inks.primary
            },
            0.85,
        );
    }
    couplers(surface, inks, t);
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

/// The Pixel treatment at `t`: the sky, its stars, the bands, the glints and the
/// knot stamped far to near, the residue the switch carried — then the plate
/// wordmark and the palette's recolour of the finished picture.
pub(in crate::about) fn draw_pixel(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    plate: &mut mask::Cache,
    receipts: &Receipts,
) {
    pixel::sky(surface, SKY[0], SKY[1], pixel::HEIGHT as f32);
    pixel::stars(
        surface,
        STARS,
        pixel::HEIGHT as f32,
        STAR_SPEED,
        STAR_INK,
        t,
    );
    for band in 0..9 {
        let top = (BAND_TOP as f32 + BAND_STEP * phase::s(t * 1.8 + band as f32 * 0.24)) as i32;
        for row in 0..BAND_ROWS {
            let light = if row < 4 {
                row as f32 * 0.25
            } else {
                (BAND_ROWS - row) as f32 * 0.25
            };
            pixel::rect(
                surface,
                0,
                top + row,
                pixel::WIDTH as i32,
                1,
                blend(BAND[0], BAND[1], light),
            );
        }
    }
    for glint in 0..GLINTS {
        let a = math::TAU_PIXEL * glint as f32 / GLINTS as f32 + t * 0.28;
        let x = GLINT_CENTRE.0 + GLINT_REACH.0 * phase::c(a);
        let y = GLINT_CENTRE.1 + GLINT_REACH.1 * phase::s(a);
        // Every seventh glint is the wide one, and the only one in the hot ink.
        let wide = glint % 7 == 0;
        pixel::glint(
            surface,
            x as i32,
            y as i32,
            if wide { 3 } else { 1 },
            if wide { GLINT_INK[1] } else { GLINT_INK[0] },
        );
    }
    let pulse = score::kick(score::beat(t, BPM));
    for bead in beads(t, pulse) {
        pixel::stamp(surface, bead.centre, bead.radius, bead.rot, &METAL);
    }
    // The strands the residue quantized to are the trefoil the beads stamp, so the
    // marks are laid down with it — over the beads and under the plate wordmark.
    residue::cells(surface, receipts, DITHERED);
    if lettering {
        mask::draw(surface, plate, &mask::ARTWORK, RENDERER, t);
    }
    for drawn in surface.pixels_mut() {
        *drawn = inks.recolour(*drawn);
    }
}

/// The 42 passes of the trefoil, each 343 samples drawn as segments whose two
/// boundary strands are the near-opaque pair.
fn trefoil(surface: &mut Surface, inks: &Ink, t: f32) {
    let head = (t * 37.) as i32 % SAMPLES as i32;
    for pass in 0..STRANDS {
        let colour = blend(inks.third, inks.hot, pass as f32 / (STRANDS - 1) as f32);
        let run = Pass::new(pass, t);
        let mut last = run.point(0);
        for sample in 0..=SAMPLES {
            let point = run.point(sample);
            if sample > 0 {
                vector::seg(surface, last, point, colour, strand_alpha(pass));
            }
            if sample as i32 == head && pass % 8 == 0 {
                vector::dot(surface, point.x, point.y, 2.1, inks.front, 0.93);
            }
            last = point;
        }
    }
}

/// The sixteen threads running into the loop, the seventh the hot one and
/// brighter than the rest.
fn threads(surface: &mut Surface, inks: &Ink, t: f32) {
    for index in 0..THREADS {
        let mut last = thread(index, 0., t);
        for step in 1..=THREAD_SAMPLES {
            let f = step as f32 / THREAD_SAMPLES as f32;
            let point = thread(index, f, t);
            vector::seg(
                surface,
                last,
                point,
                if index == 7 { inks.hot } else { inks.primary },
                if index == 7 { 0.94 } else { 0.38 },
            );
            last = point;
        }
    }
}

/// The four couplers: their rings, the two ellipses each turns, the node that
/// rides it, the link to the next one and the six boxes under it — then the 65
/// phase bars and the base line they hang from.
fn couplers(surface: &mut Surface, inks: &Ink, t: f32) {
    for index in 0..COUPLERS {
        let (centre, angle) = coupler(index, t);
        if index < COUPLERS - 1 {
            let (next, _) = coupler(index + 1, t);
            vector::ln(
                surface,
                centre.x + 25.,
                centre.y,
                centre.x + 47.,
                next.y,
                inks.third,
                0.64,
            );
        }
        vector::ring(surface, centre, 21., inks.primary, 0.57);
        vector::arc(surface, centre, 25., angle, 3.3, inks.hot, 0.97);
        vector::ellipse(surface, centre, 17., 6., angle, inks.third, 0.93);
        vector::ellipse(surface, centre, 17., 6., -angle, inks.hot, 0.71);
        vector::node(
            surface,
            vector::polar(centre.x, centre.y, 21., angle),
            2.5,
            inks.front,
            0.98,
        );
        for bar in 0..6 {
            vector::rect(
                surface,
                centre.x - 15. + bar as f32 * 6.,
                378.,
                2.8,
                2. + 5. * math::sample((index * 11 + bar) as u32),
                inks.primary,
                0.64,
            );
        }
    }
    for bar in 0..BARS {
        let x = 45. + 4.2 * bar as f32;
        let y = 80.
            + 12. * phase::sn(t * 1.4 + bar as f32 * 0.21)
            + 7. * phase::sn(t * 2. + bar as f32 * 0.61);
        vector::ln(
            surface,
            x,
            80.,
            x,
            y,
            if bar % 5 == 0 { inks.hot } else { inks.primary },
            0.86,
        );
        vector::dot(surface, x, y, 0.82, inks.third, 0.92);
    }
    vector::ln(surface, 45., 80., 325., 80., inks.primary, 0.42);
}
