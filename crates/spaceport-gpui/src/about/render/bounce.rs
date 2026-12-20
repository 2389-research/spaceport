//! Bounce Test: three balls thrown across a rayed floor, each with a guide, a
//! shadow, an expanding ring pinned to where it landed and nine arcs of its own
//! past — and the same three flights over the Pixel chequer.
//!
//! Vector is field.c's `bounce` and its `impact`, drawn in the kit's order: 17
//! floor rows and 33 rays, then for each ball its parabola's guide, the shadow
//! narrowing as it climbs, the three rings the last contact threw off, the nine
//! arcs behind it, the tail up to the frame's title row and 14 lag bars — then
//! its disc erased out of the floor, its outline, and a 16 × 8 spherical grid
//! projected onto the visible hemisphere and spun at .82 radians a second.
//!
//! The motion is analytic ([`height`] and [`phase_of`]) and nothing accumulates, so
//! a frame that was skipped cannot leave a ball anywhere but where the clock
//! puts it. A ball's flight is a parabola over its own phase, and the contact it
//! last left the floor at is `t − p/q` ([`contact`]): the rings are drawn about
//! [`landing`], the sway at that instant, so they stay where the ball landed
//! rather than following it up.
//!
//! Pixel is disk.c's `bounce`: a sky above a wall of grid lines, a perspective
//! chequer floor that switches at the horizon, and three balls at their own
//! ground levels with their own radii, each over a shadow that narrows with
//! height and a launch ring that closes a third of the way into its flight. The
//! balls are the kit's checked stamp ([`pixel::checked`]).
//!
//! The globe projection and the sphere stamp are the kit's own and are shared
//! with Outer Track and Chrome Relay rather than copied: [`outer::project_globe`]
//! turns a longitude and a latitude onto the disc, and the sphere's shell is the
//! raster's.

use super::glyphs::{self, Lettering};
use super::outer::project_globe;
use super::palette::{Ink, rgb};
use super::vector::Pos;
use super::{Rgba, Surface, mask, math, phase, pixel, residue, vector};
use crate::about::model::Receipts;

/// The renderer id the kit draws Bounce Test at: `field.c`'s `case 8`, which is
/// also the family its inks come from, its row in the score's tables, and the
/// row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 8;

/// The row the balls land on, and the guide's own row.
pub(in crate::about) const FLOOR: f32 = 341.;

/// The three flights, in the order the kit draws them.
pub(in crate::about) const BALLS: usize = 3;

/// A flight's rate, where its lane starts and how far apart the lanes sit: ball
/// `i` flies at `0.31 + 0.036i` a second from `164 + 236i`.
const RATE_BASE: f32 = 0.31;
const RATE_STEP: f32 = 0.036;
const LANE_BASE: f32 = 164.;
const LANE_STEP: f32 = 236.;

/// The phase each flight starts its clock at: `0.29i + 0.17`, so the three are
/// never at the same point of their parabolas.
const OFFSET_STEP: f32 = 0.29;
const OFFSET: f32 = 0.17;

/// A ball's radius and the peak its parabola reaches, either of which narrows with
/// the index: `47 + 9i` across and `116 − 8i` up.
const RADIUS_BASE: f32 = 47.;
const RADIUS_STEP: f32 = 9.;
const PEAK_BASE: f32 = 116.;
const PEAK_STEP: f32 = 8.;

/// How far a ball's lane sways and at what rate: `48cos(.59t + i)`.
const SWAY: f32 = 48.;
const SWAY_RATE: f32 = 0.59;

/// The floor: 17 rows spaced by the square of their index, and 33 rays fanning
/// out from the row the balls land on.
pub(in crate::about) const FLOOR_ROWS: usize = 17;
const FLOOR_CURVE: f32 = 81.;
const FLOOR_SPAN: f32 = 256.;
const FLOOR_LEFT: f32 = 36.;
const FLOOR_RIGHT: f32 = 764.;
pub(in crate::about) const RAYS: i32 = 16;
pub(in crate::about) const RAY_TOP: f32 = 311.;
pub(in crate::about) const RAY_FOOT: f32 = 393.;
const RAY_NEAR: f32 = 11.;
const RAY_FAR: f32 = 23.;

/// The guide's 73 samples across the lane, and the shadow's 11 rows.
const GUIDE: i32 = 72;
const GUIDE_SPAN: f32 = 180.;
const SHADOW_ROWS: i32 = 5;
const SHADOW_PROFILE: f32 = 26.;

/// The rings an impact throws off: one every .06 of the flight, each growing
/// 2.18 times as fast as the flight's own phase.
const RINGS: usize = 3;
const RING_STEP: f32 = 0.06;
const RING_GROWTH: f32 = 2.18;
const RING_WIDE: f32 = 23.;
const RING_GROWTH_WIDE: f32 = 75.;
const RING_TALL: f32 = 3.;
/// The floor echo a residue mark draws: a ripple on the floor plane, its own small
/// ellipse — never the size of a ball's impact ring — that widens from
/// [`ECHO_WIDE`] by [`ECHO_GROWTH`] at [`ECHO_RATE`] turns a second, and fades as
/// it widens. Its widest is 6 units, inside a residue mark's own reach.
const ECHO_WIDE: f32 = 2.6;
const ECHO_GROWTH: f32 = 3.4;
const ECHO_TALL: f32 = 0.9;
const ECHO_GROWTH_TALL: f32 = 1.1;
const ECHO_RATE: f32 = 1.1;
/// The ink the Pixel floor's echoes are drawn in before the palette recolours them.
const ECHO_INK: Rgba = rgb(0xffdc96);

const RING_GROWTH_TALL: f32 = 13.;

/// The nine arcs behind each ball, the step back each one was drawn at, and the
/// sweep each arc spans.
const ARCS: usize = 9;
const ARC_STEP: f32 = 0.008;
const ARC_FROM: f32 = -2.96;
const ARC_SPAN: f32 = 2.6;

/// The tail up to the title row and the 14 lag bars beside it.
const TAIL_ROW: f32 = 120.;
const BARS: i32 = 14;
const BAR_FIRST: f32 = -80.;
const BAR_STEP: f32 = 12.;
const BAR_ROW: f32 = 113.;

/// The sphere's grid: 16 longitudes and 8 latitudes, spun at .82 radians a
/// second, sampled 8 times along a stroke, and its lean.
const LONGITUDES: usize = 16;
const LATITUDES: usize = 8;
const SPIN: f32 = 0.82;
const GRID_SAMPLES: usize = 8;
const LEAN: f32 = 0.39;
/// The turn the grid is measured in, which is the same 16 whether it divides a
/// longitude, a latitude or a tile's own stroke spacing.
const GRID_TURN: f32 = 16.;

/// Where and how the scene sets its name: squared blocks, 2.1 units a step of
/// the nine-line lattice, in the plain style.
pub(in crate::about) const NAME: Lettering = Lettering {
    face: glyphs::Face::Bounce,
    hidden: false,
    origin: Pos { x: 400., y: 79. },
    scale: 2.1,
    style: glyphs::Style::Plain,
};

/// The Pixel sky above the wall, the wall's own grid, and the two colours the
/// floor's perspective chequer alternates between: the light tile where the
/// parity is zero and the dark one where it is one.
const SKY: [Rgba; 2] = [rgb(0x362b84), rgb(0x9975dc)];
const WALL: Rgba = rgb(0x241763);
const TILES: [Rgba; 2] = [rgb(0x9d7fd9), rgb(0x50399b)];

/// The Pixel floor: the row the skyline gives way at, the two distances that
/// spread its chequer, and the steps its columns and rows are ruled at.
const HORIZON: i32 = 207;
const FLOOR_COLUMNS: i32 = 19;
const FLOOR_COLUMN_STEP: i32 = 27;
const FLOOR_ROW_STEP: i32 = 23;
const TILE_SPREAD: f32 = 27.;
const TILE_DEPTH: f32 = 0.83;
const TILE_REACH: f32 = 420.;
const TILE_ORIGIN: f32 = 176.;

/// The three Pixel balls: their radii, the ground level each bounces on, the
/// rates they fly at and the sway each lane has.
const PIXEL_RADIUS_BASE: i32 = 28;
const PIXEL_RADIUS_STEP: i32 = 17;
const GROUND_BASE: i32 = 213;
const GROUND_STEP: i32 = 17;
const PIXEL_RATE_BASE: f32 = 0.71;
const PIXEL_RATE_STEP: f32 = 0.07;
const PIXEL_OFFSET_STEP: f32 = 0.34;
const PIXEL_PEAK: f32 = 156.;
const PIXEL_PEAK_STEP: f32 = 12.;
const PIXEL_SWAY: f32 = 201.;
const PIXEL_SWAY_STEP: f32 = 22.;
const PIXEL_SWING: f32 = 0.85;
const PIXEL_SWING_STEP: f32 = 0.12;
const PIXEL_DRIFT: f32 = 2.1;
const PIXEL_CENTRE: i32 = 240;

/// The launch ring's own ellipse, its 64 dots and the share of the flight it is
/// drawn for.
const LAUNCH_DOTS: usize = 64;
const LAUNCH_SPAN: f32 = 0.3;
const LAUNCH_ACROSS: f32 = 70.;
const LAUNCH_DOWN: f32 = 22.;
const LAUNCH_LIFT: f32 = 4.;

/// The shadow, the ring and the chequer's two colours.
const SHADOW: Rgba = rgb(0x332066);
const LAUNCH: Rgba = rgb(0xffc1c0);

/// How far into its flight the `index`th ball is at `t`: `fract(t(.31 + .036i) +
/// .29i + .17)`.
pub(in crate::about) fn phase_of(index: usize, t: f32) -> f32 {
    math::phase(t * (RATE_BASE + RATE_STEP * index as f32) + OFFSET_STEP * index as f32 + OFFSET)
}

/// How often the `index`th ball flies: `0.31 + 0.036i` a second.
pub(in crate::about) fn rate(index: usize) -> f32 {
    RATE_BASE + RATE_STEP * index as f32
}

/// The radius the `index`th ball is drawn at.
pub(in crate::about) fn radius(index: usize) -> f32 {
    RADIUS_BASE + RADIUS_STEP * index as f32
}

/// The middle of the `index`th ball's lane.
pub(in crate::about) fn lane(index: usize) -> f32 {
    LANE_BASE + LANE_STEP * index as f32
}

/// How high the `index`th ball's centre stands at `phase` of its flight: the
/// floor less its radius, less the parabola's own lift. At `phase` 0 the ball
/// rests on the floor — its lower edge on [`FLOOR`] — and at .5 it is at the top
/// of its arc.
pub(in crate::about) fn height(index: usize, phase: f32) -> f32 {
    FLOOR - radius(index) - (PEAK_BASE - PEAK_STEP * index as f32) * 4. * phase * (1. - phase)
}

/// Where the `index`th ball's centre is at `t`: the sway of its lane and the
/// height its phase has reached.
pub(in crate::about) fn ball(index: usize, t: f32) -> Pos {
    Pos {
        x: lane(index) + SWAY * phase::cs(SWAY_RATE * t + index as f32),
        y: height(index, phase_of(index, t)),
    }
}

/// The instant the `index`th ball last left the floor: `t − p/q`, where `p` is how
/// far into its flight it is and `q` how often it flies. The impact's rings are
/// pinned to the lane at that instant.
pub(in crate::about) fn contact(index: usize, t: f32) -> f32 {
    t - phase_of(index, t) / rate(index)
}

/// Where the `index`th ball last landed: the sway of its lane at [`contact`], the
/// point its expanding rings are drawn about.
pub(in crate::about) fn landing(index: usize, t: f32) -> f32 {
    lane(index) + SWAY * phase::cs(SWAY_RATE * contact(index, t) + index as f32)
}

/// The `ring`th of the three an impact throws off at `t`: how wide and how tall
/// it has grown, and how faint it has become. `None` before it opens and once it
/// has closed.
pub(in crate::about) fn ring(index: usize, ring: usize, t: f32) -> Option<(f32, f32, f32)> {
    let grown = math::clamp((phase_of(index, t) - ring as f32 * RING_STEP) * RING_GROWTH);
    if grown <= 0. || grown >= 1. {
        return None;
    }
    Some((
        RING_WIDE + RING_GROWTH_WIDE * grown,
        RING_TALL + RING_GROWTH_TALL * grown,
        1. - grown,
    ))
}

/// The point of the `index`th ball's grid at `longitude`, `latitude` on the disc
/// of `radius` about `centre`: the shared orthographic projection, leaned.
pub(in crate::about) fn grid(centre: Pos, radius: f32, longitude: f32, latitude: f32) -> Pos {
    project_globe(centre, radius, longitude, latitude, LEAN)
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
    floor(surface, inks);
    // The echoes land on the floor the rows and rays have just laid down, and the
    // balls, their shadows and the name are drawn after them.
    echoes(surface, inks, receipts, t);
    for index in 0..BALLS {
        flight(surface, inks, index, t);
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

/// The height the floor's `row`th line runs at: the 17 rows of the floor, from the
/// far one at [`RAY_TOP`] to the near one just above the ground.
pub(in crate::about) fn floor_row(row: usize) -> f32 {
    RAY_TOP + FLOOR_CURVE * (row * row) as f32 / FLOOR_SPAN
}

/// Where the floor's `ray`th line stands at height `down`: the 33 rays fan from
/// `400 ± RAY_NEAR · ray` at [`RAY_TOP`] to `400 ± RAY_FAR · ray` at [`RAY_FOOT`],
/// and this is that fan read at any height between them.
pub(in crate::about) fn ray_x(ray: i32, down: f32) -> f32 {
    let along = (down - RAY_TOP) / (RAY_FOOT - RAY_TOP);
    400. + ray as f32 * (RAY_NEAR + (RAY_FAR - RAY_NEAR) * along)
}

/// The 17 rows and 33 rays of the floor.
fn floor(surface: &mut Surface, inks: &Ink) {
    for row in 0..FLOOR_ROWS {
        let down = floor_row(row);
        vector::ln(
            surface,
            FLOOR_LEFT,
            down,
            FLOOR_RIGHT,
            down,
            inks.primary,
            0.38,
        );
    }
    for ray in -RAYS..=RAYS {
        vector::ln(
            surface,
            ray_x(ray, RAY_TOP),
            RAY_TOP,
            ray_x(ray, RAY_FOOT),
            RAY_FOOT,
            inks.primary,
            0.37,
        );
    }
}

/// The floor echoes a committed switch into the scene draws: a ripple on the floor
/// plane at each mark's crossing, widening as it goes and fading as it widens. The
/// floor's own rows and rays are drawn first, so the echoes lie over them; the
/// balls, their shadows and the name are drawn after and stay over the echoes.
fn echoes(surface: &mut Surface, inks: &Ink, receipts: &Receipts, t: f32) {
    let grown = math::phase(t * ECHO_RATE);
    for receipt in receipts.iter() {
        vector::ellipse(
            surface,
            receipt.at,
            ECHO_WIDE + ECHO_GROWTH * grown,
            ECHO_TALL + ECHO_GROWTH_TALL * grown,
            0.,
            inks.hot,
            receipt.opacity * (1. - grown),
        );
    }
}

/// One ball's whole flight at `t`: its guide, its shadow, the rings of its last
/// impact, the arcs behind it, its tail and its bars, and then the ball itself.
fn flight(surface: &mut Surface, inks: &Ink, index: usize, t: f32) {
    let ink = match index {
        0 => inks.hot,
        1 => inks.primary,
        _ => inks.third,
    };
    let phase = phase_of(index, t);
    let centre = ball(index, t);
    let radius = radius(index);
    for sample in 0..=GUIDE {
        let at = sample as f32 / GUIDE as f32;
        vector::dot(
            surface,
            lane(index) + GUIDE_SPAN * (at - 0.5),
            height(index, at),
            0.75,
            ink,
            0.65,
        );
    }
    for row in -SHADOW_ROWS..=SHADOW_ROWS {
        // The shadow narrows as the ball climbs: its half-width is the disc's
        // own profile, scaled by how high off the floor the ball is.
        let across = radius
            * (1. - (row * row) as f32 / SHADOW_PROFILE).sqrt()
            * (0.64 + (centre.y - 167.) * 0.003);
        vector::ln(
            surface,
            centre.x - across,
            FLOOR + row as f32 * 2.,
            centre.x + across,
            FLOOR + row as f32 * 2.,
            ink,
            0.44,
        );
    }
    for thrown in 0..RINGS {
        if let Some((wide, tall, alpha)) = ring(index, thrown, t) {
            vector::ellipse(
                surface,
                Pos {
                    x: landing(index, t),
                    y: FLOOR,
                },
                wide,
                tall,
                0.,
                ink,
                alpha,
            );
        }
    }
    for arc in 1..=ARCS {
        let back = arc as f32 * ARC_STEP;
        let from = math::phase(phase - back);
        vector::arc(
            surface,
            Pos {
                x: lane(index)
                    + SWAY * phase::cs(SWAY_RATE * (t - back / rate(index)) + index as f32),
                y: height(index, from),
            },
            radius,
            arc as f32 * 0.01 + ARC_FROM,
            ARC_SPAN,
            ink,
            (10 - arc) as f32 * 0.045,
        );
    }
    vector::ln(
        surface,
        centre.x,
        TAIL_ROW,
        centre.x,
        centre.y - radius - 3.,
        ink,
        0.22,
    );
    for bar in 0..BARS {
        vector::rect(
            surface,
            lane(index) + BAR_FIRST + bar as f32 * BAR_STEP,
            BAR_ROW,
            5.,
            1.9,
            ink,
            if phase * 14. > bar as f32 { 0.93 } else { 0.25 },
        );
    }
    sphere(surface, inks, centre, radius, index, t);
}

/// The ball itself: its disc erased out of the floor, its outline, and the
/// spherical grid spun on it — only the hemisphere facing the reader is drawn,
/// because that is the only one a solid sphere shows.
fn sphere(surface: &mut Surface, inks: &Ink, centre: Pos, radius: f32, index: usize, t: f32) {
    let ink = match index {
        0 => inks.hot,
        1 => inks.primary,
        _ => inks.third,
    };
    vector::dot(surface, centre.x, centre.y, radius, inks.ground, 1.);
    vector::ring(surface, centre, radius, ink, 1.);
    for longitude in 0..LONGITUDES {
        for latitude in 0..LATITUDES {
            let u = math::TAU * longitude as f32 / LONGITUDES as f32 + t * SPIN + index as f32;
            let v = math::TAU * (latitude as i32 - 4) as f32 / GRID_TURN;
            // Every other tile carries one stroke and the rest thirteen, so the
            // grid thickens and thins as it turns.
            let strokes = if (longitude + latitude) % 2 == 1 {
                1
            } else {
                13
            };
            for stroke in 0..strokes {
                let along = v + stroke as f32 * math::TAU / (GRID_TURN * strokes as f32);
                let mut last = Pos { x: 0., y: 0. };
                for sample in 0..=GRID_SAMPLES {
                    let turn = u + math::TAU * sample as f32 / 128.;
                    let point = grid(centre, radius, turn, along);
                    if sample > 0 && phase::cs(turn) > 0. {
                        vector::seg(
                            surface,
                            last,
                            point,
                            ink,
                            if stroke == 0 { 0.94 } else { 0.61 },
                        );
                    }
                    last = point;
                }
            }
            // The latitude's own strokes, drawn across the tilt rather than along
            // it, and only while the longitude faces the reader.
            if phase::cs(u) > 0. {
                for step in 0..8 {
                    let from = v + step as f32 * math::TAU / 128.;
                    let to = v + (step + 1) as f32 * math::TAU / 128.;
                    vector::seg(
                        surface,
                        grid(centre, radius, u, from),
                        grid(centre, radius, u, to),
                        ink,
                        0.96,
                    );
                }
            }
        }
    }
}

/// The `index`th Pixel ball at `t`: how far into its flight it is, the radius it is
/// stamped at, where its centre is and the ground row it bounces on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct PixelBall {
    pub centre: (i32, i32),
    pub ground: i32,
    pub phase: f32,
    pub radius: i32,
}

/// The `index`th Pixel flight at `t`.
pub(in crate::about) fn pixel_ball(index: usize, t: f32) -> PixelBall {
    let phase = math::phase(
        t * (PIXEL_RATE_BASE - PIXEL_RATE_STEP * index as f32) + PIXEL_OFFSET_STEP * index as f32,
    );
    let lift = 4. * phase * (1. - phase);
    let radius = PIXEL_RADIUS_BASE + PIXEL_RADIUS_STEP * index as i32;
    let ground = GROUND_BASE + GROUND_STEP * index as i32;
    let across = PIXEL_CENTRE as f32
        + (PIXEL_SWAY - PIXEL_SWAY_STEP * index as f32)
            * phase::s(
                t * (PIXEL_SWING + PIXEL_SWING_STEP * index as f32) + index as f32 * PIXEL_DRIFT,
            );
    let down = (ground - radius) as f32 - lift * (PIXEL_PEAK - PIXEL_PEAK_STEP * index as f32);
    PixelBall {
        centre: (across as i32, down as i32),
        ground,
        phase,
        radius,
    }
}

/// The vertical spin the `index`th Pixel ball's chequer is stamped at.
pub(in crate::about) fn pixel_spin(index: usize, t: f32) -> f32 {
    index as f32 * 2. - t * (2.6 + index as f32 * 0.4)
}

/// Whether the `index`th Pixel ball's launch ring is still open: the kit draws it
/// through the first .30 of a flight and closes it after that.
pub(in crate::about) fn launch_open(phase: f32) -> bool {
    phase < LAUNCH_SPAN
}

/// The Pixel treatment at `t`: the sky over the grid wall, the chequer floor, the
/// three flights — then the plate wordmark and the palette's recolour of the
/// finished picture.
pub(in crate::about) fn draw_pixel(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    plate: &mut mask::Cache,
    receipts: &Receipts,
) {
    pixel::sky(surface, SKY[0], SKY[1], pixel::HEIGHT as f32);
    wall(surface);
    chequer(surface);
    // The echoes are drawn after the chequer, over whatever it and the wall painted,
    // and before the balls, their shadows and the plate wordmark. Their rows are the
    // Vector floor's own: the highest of them land on the wall above the horizon,
    // which the Pixel floor starts under.
    residue::cells(surface, receipts, ECHO_INK);
    for index in 0..BALLS {
        flight_pixel(surface, index, t);
    }
    if lettering {
        mask::draw(surface, plate, &mask::ARTWORK, RENDERER, t);
    }
    for drawn in surface.pixels_mut() {
        *drawn = inks.recolour(*drawn);
    }
}

/// The wall above the horizon: 19 uprights and a row every 23 pixels.
fn wall(surface: &mut Surface) {
    for column in 0..FLOOR_COLUMNS {
        pixel::rect(surface, column * FLOOR_COLUMN_STEP, 0, 1, HORIZON, WALL);
    }
    for row in (0..HORIZON).step_by(FLOOR_ROW_STEP as usize) {
        pixel::rect(surface, 0, row, pixel::WIDTH as i32, 1, WALL);
    }
}

/// The floor below the horizon: perspective squares, the two colours alternated
/// on the parity of the whole numbers the two spreading distances land on.
fn chequer(surface: &mut Surface) {
    for row in HORIZON..pixel::HEIGHT as i32 {
        let down = row as f32;
        let spread = TILE_SPREAD + (down - HORIZON as f32) * TILE_DEPTH;
        let depth = TILE_REACH / (down - TILE_ORIGIN);
        for column in 0..pixel::WIDTH as i32 {
            let across = (column as f32 - PIXEL_CENTRE as f32) / spread;
            let parity = ((across.floor() as i32) ^ (depth as i32)) & 1;
            pixel::dot(surface, column, row, TILES[parity as usize]);
        }
    }
}

/// One Pixel flight: its shadow, the launch ring while the flight is young, and
/// the ball stamped in the kit's chequer.
fn flight_pixel(surface: &mut Surface, index: usize, t: f32) {
    let flight = pixel_ball(index, t);
    let (x, ground, radius, phase) = (flight.centre.0, flight.ground, flight.radius, flight.phase);
    let lift = 4. * phase * (1. - phase);
    for row in -6..=6 {
        let across = ((36 - row * row) as f32).sqrt() * radius as f32 * (1.19 - 0.6 * lift) / 6.;
        pixel::rect(
            surface,
            x - across as i32,
            ground + row,
            2 * across as i32,
            1,
            SHADOW,
        );
    }
    if launch_open(phase) {
        for dot in 0..LAUNCH_DOTS {
            let angle = dot as f32 * math::TAU_PIXEL / LAUNCH_DOTS as f32;
            pixel::dot(
                surface,
                (x as f32 + (radius as f32 + LAUNCH_ACROSS * phase) * phase::c(angle)) as i32,
                (ground as f32 + (LAUNCH_LIFT + LAUNCH_DOWN * phase) * phase::s(angle)) as i32,
                LAUNCH,
            );
        }
    }
    let (_, y) = flight.centre;
    for down in -radius..=radius {
        for across in -radius..=radius {
            if let Some(shade) = pixel::checked(across, down, radius, pixel_spin(index, t)) {
                pixel::dot(surface, x + across, y + down, shade);
            }
        }
    }
}
