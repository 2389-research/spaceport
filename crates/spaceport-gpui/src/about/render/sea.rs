//! Sea of RAM: a striped sun over a valley of nested survey profiles, with a
//! sounding path snaking down the river — and the Pixel flight between solid
//! banks above a broken reflection.
//!
//! Vector is field.c's `sea` and its `sounding`, drawn in the kit's order: the
//! scene's dust, the sun's rows inside its ring, three arcs and a dial, 46
//! profiles of 237 samples each, whatever residue a committed switch staked on
//! their banks, then the sounding path, its probes and the three detail banks. A
//! profile's height field is multiplied by two ramps — one that opens away from the
//! river, one that closes at the frame's own edges — so the centre channel keeps
//! its quiet space, and a profile fades in at the far end of the march and out
//! again at the near one.
//!
//! [`river_center`] is the one midline the drawing has: a profile's silhouette,
//! the sounding path that traces it and the pings that ride it all read the same
//! function, which is why a ping stays centred in the channel as both move.
//!
//! Pixel is disk.c's `sea`: a hazy sky, a striped sun and a second moon with its
//! offset crescent, a row-wise reflection, and then a march from the near ground
//! out to the horizon. [`River::march`] keeps the highest row the land has risen
//! to in each column and paints a span only where the land rises above it, so
//! each column is painted once from its own top down to the edge before it and
//! the whole width is covered without a depth test. The array starts every frame
//! at the bottom row, so no column can keep an edge from the frame before.

use super::glyphs::{self, Lettering};
use super::palette::{Ink, rgb};
use super::vector::Pos;
use super::{Rgba, Surface, blend, mask, math, phase, pixel, residue, vector};
use crate::about::model::Receipts;

/// The renderer id the kit draws Sea of RAM at: `field.c`'s `case 3`, which is
/// also the family its inks come from and the row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 3;

/// The scene's tempo, which the Pixel frame's beat is read at.
pub(in crate::about) const BPM: f32 = 120.;

/// The sun the valley's profiles are measured beside, and the radius its rows
/// are drawn across.
pub(in crate::about) const SUN: Pos = Pos { x: 585., y: 102. };
pub(in crate::about) const SUN_RADIUS: f32 = 55.;

/// How many profiles the valley is drawn with, and how many samples each has.
pub(in crate::about) const PROFILES: usize = 46;
pub(in crate::about) const SAMPLES: usize = 236;

/// Where the valley's profiles run from and to, across the frame.
pub(in crate::about) const PROFILE_LEFT: f32 = 40.;
pub(in crate::about) const PROFILE_RIGHT: f32 = 760.;

/// How many soundings ride the river, and how many steps the tracing path takes.
pub(in crate::about) const PINGS: usize = 5;
pub(in crate::about) const TRACE_STEPS: usize = 128;

/// The Vector treatment's dust: how many specks and how fast they drift.
const SPECKS: u32 = 136;
const SPECK_RATE: f32 = 0.001;

/// Where and how the scene sets its name: 1.66 units a step of the nine-line
/// lattice, in the quiet upper left the scene keeps for it, in the plain style.
pub(in crate::about) const NAME: Lettering = Lettering {
    face: glyphs::Face::Disc,
    hidden: false,
    origin: Pos { x: 238., y: 71. },
    scale: 1.66,
    style: glyphs::Style::Plain,
};

/// The Pixel sky's four-stop haze, drawn down `HAZE_ROWS` rows.
const HAZE: [Rgba; 4] = [rgb(0x101231), rgb(0x604580), rgb(0xf69599), rgb(0xffdfad)];
const HAZE_ROWS: f32 = 117.;

/// The Pixel starfield's ink, how many stars it holds and how fast they drift.
const STARS: u32 = 116;
const STAR_HEIGHT: f32 = 72.;
const STAR_SPEED: f32 = 1.;
const STAR_INK: Rgba = rgb(0x77577e);

/// The Pixel sun: its middle, its radius and its own colour.
const PIXEL_SUN: (i32, i32) = (305, 79);
pub(in crate::about) const PIXEL_SUN_RADIUS: i32 = 29;
const PIXEL_SUN_INK: Rgba = rgb(0xfff5bc);

/// The reflection's own rows, the row its reciprocal is measured from, and the
/// two ends of its colour.
pub(in crate::about) const WATER_TOP: i32 = 113;
const WATER_ORIGIN: i32 = 109;
const WATER_FAR: Rgba = rgb(0xffb094);
const WATER_NEAR: Rgba = rgb(0x251c51);
/// The broken glints laid across it: the two ends of their own ramp, and where
/// their rows begin.
const GLINT_FAR: Rgba = rgb(0xfff2af);
const GLINT_NEAR: Rgba = rgb(0xff9177);
const GLINT_TOP: i32 = 94;

/// The second moon, its radius, the crescent cut out of it, and how far the
/// cutting disc is set from the moon's own middle.
const MOON: (i32, i32) = (108, 84);
const MOON_RADIUS: i32 = 12;
const MOON_INK: Rgba = rgb(0xffc29f);
const CRESCENT: i32 = 114;

/// The land: the two ends of its own colour, the pale crest above 29 units of
/// elevation, and the haze its distance mixes in.
const LAND_DARK: Rgba = rgb(0x100e34);
const LAND_LIT: Rgba = rgb(0xd06883);
const LAND_CREST: Rgba = rgb(0xffddb0);
const LAND_HAZE: Rgba = rgb(0xffbba0);

/// The row the river's midline starts at and how far each profile of the march
/// takes it down the frame.
const RIVER_TOP: f32 = 192.;
const RIVER_STEP: f32 = 200.;

/// How far the valley's march has carried its profiles at `t`, in profile
/// spacings: the drawing and every mark that stands on a profile read this one
/// value.
pub(in crate::about) fn walked(t: f32) -> f32 {
    math::phase(t * 0.76)
}

/// How far down the valley the `index`th of the 46 profiles stands at `t`.
pub(in crate::about) fn profile_of(index: usize, t: f32) -> f32 {
    (index as f32 + walked(t)) / PROFILES as f32
}

/// The row the `f`th profile's own ground stands at, which its silhouette rises
/// from.
pub(in crate::about) fn ground(f: f32) -> f32 {
    RIVER_TOP + RIVER_STEP * f
}

/// How far down the valley the row `y` stands — the `f` of a profile whose ground
/// is that row, which is [`ground`] read the other way.
pub(in crate::about) fn reach(y: f32) -> f32 {
    (y - RIVER_TOP) / RIVER_STEP
}

/// The middle of the river at `f` of the way down the valley at `t`: the one line
/// a profile's silhouette, the tracing path and the pings are all measured from.
pub(in crate::about) fn river_center(f: f32, t: f32) -> f32 {
    535. - 175. * f + 43. * phase::sn(f * 6. + t * 0.25)
}

/// The point of the sounding path `f` of the way down the river at `t`.
pub(in crate::about) fn sounding(f: f32, t: f32) -> Pos {
    Pos {
        x: river_center(f, t),
        y: RIVER_TOP + RIVER_STEP * f,
    }
}

/// How far either side of the river's middle the open channel reaches at `f`: the
/// bank's own ramp is nothing inside it, which is the quiet water the valley keeps,
/// and where a survey stake is kept out.
pub(in crate::about) fn channel(f: f32) -> f32 {
    16. + f * 38.
}

/// How far out from the river's middle the valley is drawn before the frame's own
/// edge takes it.
pub(in crate::about) const SHOAL: f32 = 380.;

/// One sample of the `f`th survey profile at screen `x`: where the bank stands at
/// `t`, how far the ground has risen under it, and how far it is from the river.
/// It is one point of the valley's own silhouette, and the point a residue mark
/// takes as the bank its stake stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Profile {
    /// Where the bank is, in Vector's logical units.
    pub at: Pos,
    /// How far across the frame `x` is from the river's middle at this profile.
    pub apart: f32,
    /// How far the ground has risen above the profile's own row.
    pub rise: f32,
}

/// The point of the `f`th survey profile at screen `x` at `t`: the four-frequency
/// height field, multiplied by the ramp that opens away from the river and the one
/// that closes at the frame's own edges.
pub(in crate::about) fn profile(f: f32, x: f32, t: f32) -> Profile {
    let middle = river_center(f, t);
    let p = x * 0.018 + 3. * f + 0.35 * t;
    let apart = (x - middle).abs();
    // The kit takes the channel's two ends off one after the other rather than
    // subtracting [`channel`], and the ramp is kept in that order so the drawing
    // is still its own arithmetic.
    let bank = math::clamp((apart - 16. - f * 38.) * 0.011) * math::clamp((SHOAL - apart) / 96.);
    let rise = (60.
        + 31. * phase::cs(p)
        + 11. * phase::sn(2.56 * p + f * 6.)
        + 7. * phase::sn(5.1 * p + f * 11.)
        + 3. * phase::sn(8. * p + 0.23 * t))
        * bank;
    Profile {
        at: Pos {
            x,
            y: ground(f) - rise,
        },
        apart,
        rise,
    }
}

/// One of the soundings advancing down the river: where its ellipse sits and how
/// wide it is, which is narrower the further down the channel it has gone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Ping {
    /// How far across the ellipse reaches, against a channel half `26 + 52f`
    /// wide: a ping never leaves the river.
    pub across: f32,
    /// Where its middle is.
    pub at: Pos,
    /// How far down the ellipse reaches.
    pub down: f32,
}

/// The `index`th of the five soundings at `t`, a fifth of the river behind the
/// one before it.
pub(in crate::about) fn ping(index: usize, t: f32) -> Ping {
    let f = math::phase(0.083 * t + index as f32 * 0.2);
    Ping {
        across: 7. + 20. * f,
        at: sounding(f, t),
        down: 1. + 5. * f,
    }
}

/// The Vector treatment at `t`, drawn in `inks`, with whatever residue a
/// committed switch carried onto the valley's banks.
pub(in crate::about) fn draw_vector(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    receipts: &Receipts,
) {
    vector::specks(surface, SPECKS, SPECK_RATE, inks, t);
    sun(surface, inks, t);
    valley(surface, inks, t);
    // The stakes stand on the banks the valley draws, so the residue is laid down
    // over the profiles and under the sounding path and the name.
    residue::points(surface, receipts.iter(), inks.hot, inks.third);
    trace(surface, inks, t);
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

/// The Pixel treatment at `t`: the hazy sky, its stars, the striped sun, the
/// reflection, the second moon and the march between the banks — then the plate
/// wordmark and the palette's recolour of the finished picture.
pub(in crate::about) fn draw_pixel(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    plate: &mut mask::Cache,
    receipts: &Receipts,
) {
    for row in 0..pixel::HEIGHT as i32 {
        pixel::rect(
            surface,
            0,
            row,
            pixel::WIDTH as i32,
            1,
            pixel::ramp(&HAZE, row as f32 / HAZE_ROWS),
        );
    }
    pixel::stars(surface, STARS, STAR_HEIGHT, STAR_SPEED, STAR_INK, t);
    pixel_sun(surface);
    reflection(surface, t);
    moon(surface);
    River::new().march(surface, t);
    // The banks the stakes stand on are what the march has just painted, so the
    // residue is laid down over the finished valley and under the plate wordmark.
    residue::cells(surface, receipts, LAND_CREST);
    if lettering {
        mask::draw(surface, plate, &mask::ARTWORK, RENDERER, t);
    }
    for drawn in surface.pixels_mut() {
        *drawn = inks.recolour(*drawn);
    }
}

/// The sun: its rows inside the ring, the dial and the three arcs that turn
/// around them.
fn sun(surface: &mut Surface, inks: &Ink, t: f32) {
    vector::ring(surface, SUN, SUN_RADIUS, inks.third, 0.7);
    for row in (-53..55).step_by(3) {
        let half = (SUN_RADIUS * SUN_RADIUS - (row * row) as f32).sqrt();
        vector::ln(
            surface,
            SUN.x - half,
            SUN.y + row as f32,
            SUN.x + half,
            SUN.y + row as f32,
            inks.hot,
            0.76,
        );
    }
    for arc in 0..3 {
        vector::arc(
            surface,
            SUN,
            62. + 7. * arc as f32,
            t * 0.11 + arc as f32 * 0.82,
            2.28,
            inks.primary,
            0.65,
        );
    }
    vector::dial(surface, SUN, 76., -3.56, 4.12, 86, inks.hot);
}

/// The valley: 46 nested profiles, each at its strongest through the middle of
/// the march and drawn nothing at either end of it, so a profile arriving or
/// retiring never appears or vanishes on a hard edge.
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: field.c's own half turn under the profiles' fade, kept verbatim"
)]
fn valley(surface: &mut Surface, inks: &Ink, t: f32) {
    for index in 0..PROFILES {
        let f = profile_of(index, t);
        let fade = phase::sn(3.14159 * f);
        let mut last = Pos { x: 0., y: 0. };
        for step in 0..=SAMPLES {
            let x = PROFILE_LEFT + ((PROFILE_RIGHT - PROFILE_LEFT) * step as f32) / SAMPLES as f32;
            let sample = profile(f, x, t);
            let point = sample.at;
            let colour = if sample.apart < 26. + 52. * f {
                inks.hot
            } else {
                blend(
                    inks.primary,
                    inks.third,
                    math::clamp((sample.rise - 24.) * 0.017),
                )
            };
            if step > 0 {
                vector::seg(
                    surface,
                    last,
                    point,
                    colour,
                    (0.49 + 0.45 * fade) * math::clamp(27. * f) * math::clamp((1. - f) * 27.),
                );
            }
            if (step == 47 || step == 190) && index % 8 == 1 {
                vector::node(surface, point, 2.25, inks.hot, fade);
            }
            last = point;
        }
    }
}

/// The sounding path: 129 samples of the river's own middle, dashed, with a
/// probe every 24 of them — then the five pings riding the same line and the
/// three detail banks the scene keeps in its lower left.
fn trace(surface: &mut Surface, inks: &Ink, t: f32) {
    let mut last = Pos { x: 0., y: 0. };
    for step in 0..=TRACE_STEPS {
        let f = step as f32 / TRACE_STEPS as f32;
        let point = sounding(f, t);
        if step % 4 > 0 {
            vector::seg(surface, last, point, inks.front, 0.93);
        }
        if step % 24 == 0 {
            let up = point.y - 10. - f * 24.;
            vector::ln(surface, point.x, point.y, point.x, up, inks.hot, 0.84);
            vector::diamond(
                surface,
                Pos { x: point.x, y: up },
                3. + f * 3.,
                inks.hot,
                1.,
            );
            vector::dot(surface, point.x, point.y, 1.2 + f, inks.front, 1.);
        }
        last = point;
    }
    for index in 0..PINGS {
        let ping = ping(index, t);
        vector::ellipse(surface, ping.at, ping.across, ping.down, 0., inks.hot, 0.9);
        vector::dot(surface, ping.at.x, ping.at.y, 2.1, inks.front, 0.9);
    }
    for bank in 0..3 {
        let x = 68. + 140. * bank as f32;
        let y = 361. + 6. * bank as f32;
        for bar in 0..11 {
            vector::rect(
                surface,
                x + bar as f32 * 4.,
                y,
                2.,
                if bar % 5 != 0 { 4. } else { 9. },
                inks.third,
                0.53,
            );
        }
    }
}

/// The Pixel sun: a radius-29 disc, a row at a time.
fn pixel_sun(surface: &mut Surface) {
    for row in -PIXEL_SUN_RADIUS..=PIXEL_SUN_RADIUS {
        let half = ((PIXEL_SUN_RADIUS * PIXEL_SUN_RADIUS - row * row) as f32).sqrt() as i32;
        pixel::rect(
            surface,
            PIXEL_SUN.0 - half,
            PIXEL_SUN.1 + row,
            half * 2 + 1,
            1,
            PIXEL_SUN_INK,
        );
    }
}

/// The reflection: every row below the waterline shaded by the reciprocal of its
/// own depth, with the broken glints laid across it.
fn reflection(surface: &mut Surface, t: f32) {
    for row in WATER_TOP..pixel::HEIGHT as i32 {
        let depth = 1. / (row - WATER_ORIGIN) as f32;
        pixel::rect(
            surface,
            0,
            row,
            pixel::WIDTH as i32,
            1,
            blend(
                WATER_FAR,
                WATER_NEAR,
                (row - WATER_TOP) as f32 * 0.009 + 0.13 * phase::s(depth * 1611. + t * 3.),
            ),
        );
        let reach =
            (row - GLINT_TOP) as f32 * 0.45 * math::sample((row * 71 + (t * 7.) as i32) as u32);
        pixel::rect(
            surface,
            (304. - reach) as i32,
            row,
            (2. * reach) as i32,
            1,
            blend(GLINT_FAR, GLINT_NEAR, row as f32 / 320.),
        );
    }
}

/// The second moon and the offset crescent the sky cuts out of it.
fn moon(surface: &mut Surface) {
    for row in -MOON_RADIUS..=MOON_RADIUS {
        let half = ((MOON_RADIUS * MOON_RADIUS - row * row) as f32).sqrt() as i32;
        pixel::rect(
            surface,
            MOON.0 - half,
            MOON.1 + row,
            half * 2 + 1,
            1,
            MOON_INK,
        );
        let cut = row + 3;
        if !(-MOON_RADIUS..=MOON_RADIUS).contains(&cut) {
            continue;
        }
        let half = ((MOON_RADIUS * MOON_RADIUS - cut * cut) as f32).sqrt() as i32;
        pixel::rect(
            surface,
            CRESCENT - half,
            MOON.1 + row,
            half * 2 + 1,
            1,
            pixel::ramp(&HAZE, (MOON.1 + row) as f32 / HAZE_ROWS),
        );
    }
}

/// The highest row the land has risen to in each screen column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::about) struct River {
    edge: [i32; pixel::WIDTH],
}

impl River {
    /// A river that has drawn nothing yet: every column starts at the bottom row,
    /// which is what a frame's array is reset to before its march.
    pub(in crate::about) fn new() -> Self {
        Self {
            edge: [pixel::HEIGHT as i32; pixel::WIDTH],
        }
    }

    /// The row the land's top is at in `column`, or the bottom row where the
    /// march reached nothing.
    pub(in crate::about) fn top(&self, column: usize) -> i32 {
        self.edge[column]
    }

    /// The march from the near ground out to the horizon at `t`: a span per
    /// column wherever the land rises above the row that column already holds,
    /// from that row down to the edge before it, with the haze of its own
    /// distance mixed in. A column inside the open channel keeps the water it
    /// already shows, which is what leaves the river visible all the way out.
    pub(in crate::about) fn march(&mut self, surface: &mut Surface, t: f32) {
        self.edge.fill(pixel::HEIGHT as i32);
        let mut distance = 12.;
        while distance < 350. {
            let z = distance + t * 15.;
            let bank = 9. * phase::s(z * 0.037) + 11. * phase::s(z * 0.019);
            let horizon = 110. + 2490. / distance;
            for (column, edge) in self.edge.iter_mut().enumerate() {
                let u = (column as f32 - 240.) * distance / 242.
                    + 9. * phase::s(t * 15. * 0.037)
                    + 11. * phase::s(t * 15. * 0.019);
                let apart = (u - bank).abs() - 9. - distance * 0.095;
                if apart < 0. {
                    continue;
                }
                let height = (pixel::terrain(u * 0.031, z * 0.029) * 35.
                    + pixel::terrain(u * 0.118, z * 0.105) * 8.
                    + pixel::terrain(u * 0.34, z * 0.32) * 3.)
                    * math::clamp(apart / 31.)
                    * math::clamp((distance - 14.) * 0.022);
                let top = ((horizon - height * 120. / distance) as i32).max(0);
                if top >= *edge {
                    continue;
                }
                let mut colour = blend(
                    LAND_DARK,
                    LAND_LIT,
                    math::clamp(height * 0.022 + 0.27 * phase::s(u * 0.5 + z * 0.16)),
                );
                if height > 29. {
                    colour = blend(colour, LAND_CREST, (height - 29.) * 0.21);
                }
                let bottom = (*edge).min(horizon as i32 + 1);
                pixel::rect(
                    surface,
                    column as i32,
                    top,
                    1,
                    bottom - top,
                    blend(colour, LAND_HAZE, distance * 0.0027),
                );
                *edge = top;
            }
            distance += 0.62 + distance * 0.013;
        }
    }
}
