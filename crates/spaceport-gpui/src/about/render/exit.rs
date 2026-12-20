//! Last Exit: an eclipsed sun over a night coast, with a perspective road
//! running out of the vanishing point — and the Pixel coast the treatment
//! drives down instead.
//!
//! Vector is field.c's `exitway`, drawn in the kit's order: the dust, the rows
//! of the sun with the cutting disc's span taken out of them, the two rings, the
//! dial and the third arc, fourteen coast profiles a side, the ground laid over
//! their lower ends, 39 rays and 17 cross-lines off the vanishing point, the
//! lane studs, and the road's own ten towers, fourteen markers and two small
//! moons — then whatever residue a committed switch stands on the reflectors. The
//! name is stamped last, slanted, in the kit's second style.
//!
//! [`HORIZON`] is the one row the whole drawing is measured from: the coast
//! profiles start there, the ground that covers their ends is laid from there,
//! every ray and cross-line is measured down from it, and the towers' feet step
//! away from it. One constant is what keeps the boundary from tearing — a second
//! spelling of 237 would put the cover one row off the line it covers.
//!
//! `tower` and `marker` are the two pure functions the road is made of, so a
//! test can ask where a lamp is and how strongly it is drawn without drawing
//! one: a tower's foot steps away from the horizon as the square of how far down
//! the road it stands, its height with it, and its weight is nothing at both ends
//! of that march — which is why nothing pops when the cycle wraps. A marker's own
//! `centre` is the point B1's residue stands a mark on, and its `size` is what the
//! drawing paints the stud with, so the two cannot drift apart.
//!
//! Pixel is disk.c's `exitway`: a six-stop dusk, 210 stars, the banded sun, three
//! crags scrolling at four, eight and twelve pixels a second, the road rows
//! inverse-mapped by `z = 1/(y − 170)`, eleven runway pairs and four palms. The
//! reciprocal is taken once a row rather than once a pixel; every paint after it
//! is the kit's own.

use super::glyphs::{self, Lettering};
use super::palette::{Ink, rgb};
use super::vector::Pos;
use super::{Rgba, Surface, blend, mask, math, phase, pixel, residue, vector};
use crate::about::model::Receipts;

/// The renderer id the kit draws Last Exit at: `field.c`'s `case 0`, which is
/// also the family its inks come from and the row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 0;

/// The row the horizon is: the coast profiles leave it, the ground covering
/// their ends is laid from it, the rays and cross-lines are measured down from
/// it, and the towers stand beside it.
pub(in crate::about) const HORIZON: f32 = 237.;

/// The column the road's vanishing point stands at: the rays fan out either side of
/// it, the eclipse hangs over it, and the lane a reflector stands in runs out of it.
pub(in crate::about) const MIDDLE: f32 = 400.;

/// The eclipse: the sun's centre and its radius, and the radius of the disc that
/// cuts into it.
pub(in crate::about) const SUN: Pos = Pos { x: MIDDLE, y: 177. };
pub(in crate::about) const SUN_RADIUS: f32 = 112.;
pub(in crate::about) const CUT_RADIUS: f32 = 95.;

/// How many rows the sun is drawn with, one every three units of its radius.
const SUN_ROWS: i32 = 70;
/// How many rows of the sky the dusk is drawn into, and the row the road's own
/// perspective is measured from.
const SKY_ROWS: i32 = 180;

/// The sun's own arc, its dial and the third arc past them.
const ARC_RADIUS: f32 = 121.;
const DIAL_RADIUS: f32 = 126.;
const OUTER_RADIUS: f32 = 136.;

/// The Vector treatment's dust: how many specks and how fast they drift.
const SPECKS: u32 = 356;
const SPECK_RATE: f32 = 0.002;

/// The coast: how many profiles a side, and how many samples each is drawn with.
pub(in crate::about) const PROFILES: usize = 14;
const PROFILE_STEPS: i32 = 110;

/// The rays off the vanishing point either side of the middle, and the
/// cross-lines drawn between them.
const RAYS: i32 = 19;
const CROSS_LINES: i32 = 17;

/// The towers a side of the road, and the markers beside them.
pub(in crate::about) const TOWERS: usize = 10;
pub(in crate::about) const MARKERS: usize = 14;

/// Where and how the scene sets its name: 2.48 units a step of the nine-line
/// lattice, at the sun's foot, in the style that leans further over the taller
/// it gets.
pub(in crate::about) const NAME: Lettering = Lettering {
    face: glyphs::Face::Disc,
    hidden: false,
    origin: Pos { x: 400., y: 189. },
    scale: 2.48,
    style: glyphs::Style::Slant,
};

/// The dusk the Pixel sky is drawn in, from the top down.
const DUSK: [Rgba; 6] = [
    rgb(0x090624),
    rgb(0x271054),
    rgb(0x73178c),
    rgb(0xdd207b),
    rgb(0xff6759),
    rgb(0xffb657),
];

/// The two ends of the Pixel sun's rows.
const SUN_LIGHT: Rgba = rgb(0xfffb95);
const SUN_HOT: Rgba = rgb(0xff246a);
/// The three crags' bodies, lit edges and tips, near to far.
const CRAG: [Rgba; 3] = [rgb(0x9f256a), rgb(0x47144f), rgb(0x180b37)];
const CRAG_LIT: [Rgba; 3] = [rgb(0xff6c83), rgb(0xb83688), rgb(0x702075)];
/// The road's own ramp: its far end, its near end, and the stripe it is laid
/// with.
const ROAD: [Rgba; 2] = [rgb(0x48116e), rgb(0x0d082a)];
const STRIPE: [Rgba; 2] = [rgb(0xff3fc1), rgb(0x8f35f1)];
/// The lane's stripes on the outside of the road.
const MARGIN: Rgba = rgb(0x871061);
/// The runway's amber, and the flare of its nearer lights.
const RUNWAY: Rgba = rgb(0xffdc70);
const FLARE: Rgba = rgb(0xff7027);
/// The ink the Pixel road's residue is drawn in before the palette recolours the
/// picture: the runway's own amber lifted pale, which is what a reflector reads
/// as where it is one cell across.
const REFLECTOR: Rgba = rgb(0xfff2c4);
/// The palms' own dark, and where their light falls off.
const PALM: Rgba = rgb(0x090821);
/// The Pixel starfield's ink, how many stars it holds and how fast they drift.
const STARS: u32 = 210;
const STAR_HEIGHT: f32 = 126.;
const STAR_SPEED: f32 = 2.;
const STAR_INK: Rgba = rgb(0x915bd7);
/// The sun's radius in Pixel's own pixels, and the row its top sits at.
pub(in crate::about) const PIXEL_SUN_RADIUS: i32 = 73;
pub(in crate::about) const PIXEL_SUN_TOP: i32 = 96;
/// The row the Pixel road starts at, and the one its reciprocal is measured
/// from.
const ROAD_TOP: i32 = 181;
const ROAD_ORIGIN: i32 = 170;
/// How many runway pairs the Pixel road carries, and how many palms.
const RUNWAYS: usize = 11;

/// How far the cutting disc's centre sits right of the sun's at `t`: `31 + 18
/// sin(.28t)`. It is the disc's own offset and the column the sun's rows are cut
/// at, which is why the two passes of the eclipse agree on one value.
pub(in crate::about) fn cut_offset(t: f32) -> f32 {
    31. + 18. * phase::sn(0.28 * t)
}

/// The point `q` of the way along the `profile`th coast line of a side at `t`:
/// the four sine frequencies the kit sums, and the row the horizon is.
pub(in crate::about) fn coast(side: f32, profile: usize, q: f32, t: f32) -> Pos {
    let u = q * 350. + t * (4. + profile as f32 * 0.42);
    let rise = 70.
        + 31. * phase::sn(0.033 * u)
        + 14. * phase::sn(u * 0.087)
        + 5. * phase::sn(u * 0.217)
        + 2. * phase::sn(u * 0.59);
    Pos {
        x: 400. + side * (25. + q * 345.),
        y: HORIZON + profile as f32 * 3.2 - q * rise,
    }
}

/// The row the `index`th cross-line of the road is drawn at, `march` of the way
/// through its cycle: `237 + 160((index + march)/17)²`.
pub(in crate::about) fn cross_line(index: usize, march: f32) -> f32 {
    let a = (index as f32 + march) / CROSS_LINES as f32;
    HORIZON + 160. * a * a
}

/// One tower beside the road at one instant: where its foot stands, how tall it
/// is, how far down the road it has come, and how strongly it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Tower {
    /// The weight every part of it is drawn at: nothing at either end of the
    /// march, so a tower arrives at the horizon and leaves the near field
    /// without a flash.
    pub alpha: f32,
    /// How far down the road it is, squared: the depth every part scales by.
    pub depth: f32,
    /// Where its foot stands.
    pub foot: Pos,
    /// How tall it is.
    pub height: f32,
}

/// The `index`th tower of a side at `march` of the road's cycle: the pair steps
/// away from the horizon as the square of how far down the road it stands, and
/// is drawn nothing at all where the cycle begins and ends.
pub(in crate::about) fn tower(side: f32, index: usize, march: f32) -> Tower {
    let down = (index as f32 + march) / TOWERS as f32;
    let depth = down * down;
    Tower {
        alpha: math::clamp((1. - down) * 16.) * math::clamp(down * 12.),
        depth,
        foot: Pos {
            x: 400. + side * (23. + 298. * depth),
            y: HORIZON + 155. * depth,
        },
        height: 6. + 101. * depth,
    }
}

/// One of the amber markers of a lane: where it stands and how wide the stud is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Marker {
    /// How far down the road it is, squared.
    pub depth: f32,
    /// The near corner of the stud.
    pub foot: Pos,
}

impl Marker {
    /// Where the middle of the stud stands: the point a residue mark takes as the
    /// reflector it stands on.
    pub(in crate::about) fn centre(&self) -> Pos {
        let (across, down) = self.size();
        Pos {
            x: self.foot.x + across / 2.,
            y: self.foot.y + down / 2.,
        }
    }

    /// How wide and how tall the stud is: both grow with the square of how far
    /// down the road it stands, so it reads as a lamp seen from further away.
    pub(in crate::about) fn size(&self) -> (f32, f32) {
        (2. + 6. * self.depth, 1.5 + 4. * self.depth)
    }
}

/// The `index`th marker of a side at `t`: its own `.104` cycle, a step out of
/// phase with the towers' so the two lanes never pulse together.
pub(in crate::about) fn marker(side: f32, index: usize, t: f32) -> Marker {
    let down = math::phase(index as f32 / MARKERS as f32 + t * 0.104);
    let depth = down * down;
    Marker {
        depth,
        foot: Pos {
            x: 399. + side * (13. + 119. * depth),
            y: 239. + 151. * depth,
        },
    }
}

/// The Vector treatment at `t`, drawn in `inks`, with whatever residue a
/// committed switch carried onto the road's reflectors.
pub(in crate::about) fn draw_vector(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    receipts: &Receipts,
) {
    vector::specks(surface, SPECKS, SPECK_RATE, inks, t);
    sun(surface, inks, t);
    for side in [-1., 1.] {
        coastline(surface, inks, side, t);
    }
    road(surface, inks, t);
    // The reflectors the residue stands on are laid down with the road, so the
    // marks are drawn over it and under the name, which is the last thing drawn.
    residue::points(surface, receipts.iter(), inks.hot, inks.primary);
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

/// The Pixel treatment at `t`: the dusk, its stars, the banded sun, the crags,
/// the road and the palms it passes, the residue a committed switch carried onto
/// the reflectors — then the plate wordmark and the palette's recolour of the
/// finished picture.
pub(in crate::about) fn draw_pixel(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    plate: &mut mask::Cache,
    receipts: &Receipts,
) {
    for row in 0..SKY_ROWS {
        pixel::rect(surface, 0, row, pixel::WIDTH as i32, 1, dusk(row));
    }
    pixel::stars(surface, STARS, STAR_HEIGHT, STAR_SPEED, STAR_INK, t);
    pixel_sun(surface);
    crags(surface, t);
    pavement(surface, t);
    for index in 0..RUNWAYS {
        runway(surface, t, index);
    }
    for (x, y, scale) in [
        (28, 100, 1.16),
        (79, 146, 0.59),
        (451, 112, 1.1),
        (411, 155, 0.51),
    ] {
        palm(surface, x, y, scale, t);
    }
    // The runway lights the marks stand beside are the road's own, so the marks
    // are laid down over the finished road and under the plate wordmark.
    residue::cells(surface, receipts, REFLECTOR);
    if lettering {
        mask::draw(surface, plate, &mask::ARTWORK, RENDERER, t);
    }
    for drawn in surface.pixels_mut() {
        *drawn = inks.recolour(*drawn);
    }
}

/// The Pixel dusk's colour at `row`: the six-stop ramp, a stop every 30 rows.
fn dusk(row: i32) -> Rgba {
    pixel::ramp(&DUSK, row as f32 / SKY_ROWS as f32)
}

/// The eclipse: the sun's rows, each cut off at the column the two discs meet,
/// the two rims, the dial and the third arc.
fn sun(surface: &mut Surface, inks: &Ink, t: f32) {
    let offset = cut_offset(t);
    for step in 0..SUN_ROWS {
        let down = -110 + step * 3;
        let j = down as f32;
        let half = (SUN_RADIUS * SUN_RADIUS - j * j).sqrt();
        let across = j + 19.;
        let cut = if across * across < CUT_RADIUS * CUT_RADIUS {
            (CUT_RADIUS * CUT_RADIUS - across * across).sqrt()
        } else {
            0.
        };
        let end = offset - cut;
        if end > -half {
            vector::ln(
                surface,
                400. - half,
                SUN.y + j,
                400. + if end < half { end } else { half },
                SUN.y + j,
                blend(inks.hot, inks.third, (j + 110.) / 220.),
                0.96,
            );
        }
        if offset + cut < half {
            vector::ln(
                surface,
                400. + offset + cut,
                SUN.y + j,
                400. + half,
                SUN.y + j,
                inks.hot,
                0.47,
            );
        }
    }
    vector::ring(surface, SUN, SUN_RADIUS, inks.hot, 0.85);
    vector::ring(
        surface,
        Pos {
            x: 400. + offset,
            y: SUN.y - 19.,
        },
        CUT_RADIUS,
        inks.third,
        0.5,
    );
    vector::arc(surface, SUN, ARC_RADIUS, -3.28, 3.43, inks.hot, 0.55);
    vector::dial(surface, SUN, DIAL_RADIUS, -3.28, 3.43, 91, inks.hot);
    vector::arc(
        surface,
        SUN,
        OUTER_RADIUS,
        0.14 * t - 2.68,
        0.6,
        inks.third,
        1.,
    );
}

/// One side's coast: fourteen profiles of four sine frequencies, the first of
/// them the hot one and the brighter.
fn coastline(surface: &mut Surface, inks: &Ink, side: f32, t: f32) {
    for profile in 0..PROFILES {
        let colour = if profile == 0 { inks.hot } else { inks.primary };
        let mut last = coast(side, profile, 0., t);
        for step in 1..=PROFILE_STEPS {
            let q = step as f32 / PROFILE_STEPS as f32;
            let point = coast(side, profile, q, t);
            vector::seg(
                surface,
                last,
                point,
                colour,
                if profile == 0 { 0.92 } else { 0.21 + 0.29 * q },
            );
            last = point;
        }
    }
}

/// The road: the ground laid over the coast's lower ends from the horizon, the
/// rays and cross-lines off the vanishing point, the lane studs, and the towers,
/// markers and moons either side.
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: field.c's own half turn for the cross-lines' alpha, kept verbatim"
)]
fn road(surface: &mut Surface, inks: &Ink, t: f32) {
    vector::rect(surface, 30., HORIZON, 740., 166., inks.ground, 0.97);
    for ray in -RAYS..=RAYS {
        let end = ray as f32 * 58.;
        let shorten = if end.abs() > 365. {
            365. / end.abs()
        } else {
            1.
        };
        vector::ln(
            surface,
            MIDDLE + ray as f32 * 3.,
            HORIZON,
            MIDDLE + end * shorten,
            HORIZON + shorten * 160.,
            inks.primary,
            if ray % 4 == 0 { 0.82 } else { 0.43 },
        );
    }
    let march = math::phase(t * 0.75);
    for index in 0..CROSS_LINES as usize {
        let row = cross_line(index, march);
        let a = (index as f32 + march) / CROSS_LINES as f32;
        vector::ln(
            surface,
            36.,
            row,
            764.,
            row,
            inks.primary,
            0.1 + 0.7 * phase::sn(a * 3.14159),
        );
    }
    vector::ln(surface, 35., HORIZON, 765., HORIZON, inks.hot, 1.);
    for stud in 0..26 {
        vector::rect(
            surface,
            388.,
            244. + stud as f32 * 6.,
            24.,
            3.,
            inks.hot,
            0.35 * (1. - stud as f32 / 26.),
        );
    }
    for side in [-1., 1.] {
        for index in 0..TOWERS {
            tower_at(surface, inks, side, index, march);
        }
        for index in 0..MARKERS {
            let marker = marker(side, index, t);
            let (across, down) = marker.size();
            vector::rect(
                surface,
                marker.foot.x,
                marker.foot.y,
                across,
                down,
                inks.hot,
                0.84,
            );
        }
        let x = 400. + side * 258.;
        for ring in 0..4 {
            vector::arc(
                surface,
                Pos { x, y: 89. },
                15. + ring as f32 * 3.,
                t * 0.37 + ring as f32 * 0.38,
                3.8,
                if ring == 0 { inks.hot } else { inks.primary },
                0.55,
            );
        }
        vector::cross(surface, Pos { x, y: 89. }, 9., inks.hot, 0.91);
    }
}

/// One tower of a side: its front edge and the one beside it, the arm off its
/// top, the lit box that arm carries, three bands up the front, and — for the
/// three nearest — a flare on the box.
fn tower_at(surface: &mut Surface, inks: &Ink, side: f32, index: usize, march: f32) {
    let Tower {
        alpha,
        depth,
        foot,
        height,
    } = tower(side, index, march);
    let (x, y) = (foot.x, foot.y);
    let arm = Pos {
        x: x - side * height * 0.23,
        y: y - height * 0.92,
    };
    vector::ln(surface, x, y, x, y - height, inks.primary, alpha);
    vector::ln(
        surface,
        x + side * 4. * depth,
        y,
        x + side * 4. * depth,
        y - height,
        inks.primary,
        0.65 * alpha,
    );
    vector::ln(surface, x, y - height, arm.x, arm.y, inks.hot, alpha);
    vector::rect(
        surface,
        arm.x - 2. * depth,
        arm.y,
        6. * depth + 1.,
        1.5 + depth * 2.,
        inks.front,
        alpha,
    );
    for band in 0..3 {
        let row = y - height * 0.5 + band as f32 * 4. * depth;
        vector::ln(
            surface,
            x,
            row,
            x + side * 4. * depth,
            row,
            inks.primary,
            alpha,
        );
    }
    if (6..9).contains(&index) {
        vector::flare(surface, arm, 2. + 6. * depth, inks.hot, inks);
    }
}

/// Whether the sun's `down`th row — counted from the top of its disc — is one of
/// the three bands the kit leaves out of it.
pub(in crate::about) fn sun_gap(down: i32) -> bool {
    down > 53 && down % 10 < (down - 43) / 13
}

/// The Pixel sun: 147 rows of a radius-73 disc, banded by the rows [`sun_gap`]
/// leaves out.
fn pixel_sun(surface: &mut Surface) {
    for row in -PIXEL_SUN_RADIUS..=PIXEL_SUN_RADIUS {
        let down = row + PIXEL_SUN_RADIUS;
        if sun_gap(down) {
            continue;
        }
        let half = ((PIXEL_SUN_RADIUS * PIXEL_SUN_RADIUS - row * row) as f32).sqrt() as i32;
        pixel::rect(
            surface,
            240 - half,
            PIXEL_SUN_TOP + row,
            half * 2,
            1,
            blend(SUN_LIGHT, SUN_HOT, down as f32 / 134.),
        );
    }
}

/// The three crags scrolling at four, eight and twelve pixels a second: a body
/// from its top down to the road, and the lit line along its top.
fn crags(surface: &mut Surface, t: f32) {
    for crag in 0..3 {
        let index = crag as i32;
        for column in 0..pixel::WIDTH as i32 {
            let a = column as f32 + t * (index as f32 + 1.) * 4.;
            let fall = 0.24 + (column - 240).abs() as f32 * 0.0037;
            let relief = pixel::noise(index * 77, a / 37.) * 53.
                + pixel::noise(index * 43, a / 8.) * 11.
                + pixel::noise(70, a / 3.) * 4.;
            let top = (175. + index as f32 * 5. - fall * relief) as i32;
            pixel::rect(surface, column, top, 1, 190 - top, CRAG[crag]);
            pixel::rect(
                surface,
                column,
                top,
                1,
                (1. + pixel::noise(index * 22, a / 11.) * 4.) as i32,
                CRAG_LIT[crag],
            );
        }
    }
}

/// The road's depth at `row`: the reciprocal of how far the row is below the row
/// the perspective is measured from, `1/(row − 170)`. It is taken once a row and
/// every column of that row then steps laterally through it.
pub(in crate::about) fn road_depth(row: i32) -> f32 {
    1. / (row - ROAD_ORIGIN) as f32
}

/// How many longitudinal stripes a road row's full width spans: the lateral
/// coordinate advances .71 of the row's depth a pixel, so a row near the horizon
/// — a wider depth — carries more of them.
pub(in crate::about) fn road_stripes(row: i32) -> f32 {
    pixel::WIDTH as f32 * road_depth(row) * 0.71
}

/// The road rows: every row below the horizon inverse-mapped to the road's own
/// depth, striped on its longitudinal and lateral coordinates.
fn pavement(surface: &mut Surface, t: f32) {
    for row in ROAD_TOP..pixel::HEIGHT as i32 {
        let depth = road_depth(row);
        let along = math::phase(depth * 85. + t * 0.93);
        let far = blend(ROAD[0], ROAD[1], (row - 180) as f32 / 74.);
        let stripe = blend(STRIPE[0], STRIPE[1], (row - 180) as f32 / 85.);
        for column in 0..pixel::WIDTH as i32 {
            let across = math::phase((column - 240) as f32 * depth * 0.71);
            let shade = if along < 100. * depth * depth || across < 0.85 * depth {
                stripe
            } else {
                blend(
                    far,
                    MARGIN,
                    math::clamp(1. - (column - 240).abs() as f32 * 0.009) * 0.6,
                )
            };
            pixel::dot(surface, column, row, shade);
        }
    }
}

/// One pair of the runway's passing lights at `t`: a stud growing as the pair
/// comes near, flaring once it is close.
fn runway(surface: &mut Surface, t: f32, index: usize) {
    let mut depth = (index as f32 + math::phase(t * 0.93)) / RUNWAYS as f32;
    depth *= depth;
    for side in [-1., 1.] {
        let x = (240. + side * (13. + 116. * depth)) as i32;
        let y = (ROAD_TOP as f32 + 87. * depth) as i32;
        pixel::rect(
            surface,
            x,
            y,
            (1. + depth * 4.) as i32,
            (1. + depth * 2.) as i32,
            RUNWAY,
        );
        if depth > 0.48 {
            pixel::glint(surface, x, y, 2, FLARE);
        }
    }
}

/// One palm at `at`: a trunk leaning out of its base, and thirteen fronds bent
/// by the scene's clock.
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: disk.c's own sine frequency for a frond, kept verbatim"
)]
fn palm(surface: &mut Surface, at: i32, up: i32, scale: f32, t: f32) {
    for trunk in 0..170 {
        let j = trunk as f32;
        let x = (at as f32 + scale * (0.19 * j - 0.0026 * j * j)) as i32;
        pixel::rect(
            surface,
            (x as f32 - scale * (2. + 0.018 * j)) as i32,
            (up as f32 + scale * j) as i32,
            (scale * (4. + 0.038 * j) + 1.) as i32,
            2,
            PALM,
        );
    }
    for frond in 0..13 {
        let side = if frond % 2 == 1 { 1. } else { -1. };
        let angle = (frond / 2) as f32 * 0.33 - 0.38 + 0.06 * phase::s(t + frond as f32);
        let length = scale * (44. + 23. * math::sample(frond as u32 + 1));
        let mut step = 0i32;
        while (step as f32) < length {
            let f = step as f32 / length;
            let x =
                (at as f32 + side * (phase::c(angle) * step as f32 + 0.19 * step as f32)) as i32;
            let y = (up as f32 - phase::s(angle) * step as f32 + f * f * length * 0.58) as i32;
            let reach = (scale
                * (2. + 10. * phase::s(3.14 * f))
                * (0.45 + 0.55 * math::sample(700 + step as u32))) as i32;
            pixel::line(
                surface,
                x,
                y,
                (x as f32 + side * reach as f32 * 0.55) as i32,
                y + reach,
                PALM,
            );
            pixel::dot(surface, x, y - 1, PALM);
            step += 1;
        }
    }
}
