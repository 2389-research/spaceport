//! Sprite Rider: a delta-wing courier tracked through a three-layer skyline, and
//! the same courier — a sprite three pixels to a cell — flown over the Pixel
//! sunset.
//!
//! Vector is field.c's `city` and its `nav`, drawn in the kit's order: 180
//! specks, three rows of buildings whose roofs and windows are hashed from the
//! world column each one stands at, then the courier's two mirrored halves with
//! their exhaust trails, the radius-122 registration circle and its 58-tick dial,
//! the docking sight, `nav`'s wings and the rain behind them, and the slanted
//! name at the courier's own height.
//!
//! A building is drawn where its world column has scrolled to, so the roof it
//! stands at ([`tower`]) and the windows it lights ([`windows`]) are the column's
//! own: a building crosses the frame with one shape and one set of lit windows,
//! never re-hashed as it moves. The pan is the fractional part of the row's
//! scroll, so the rows slide by less than a building's width at a time; the
//! column starts at -1, and the leading column's id is a negative integer that
//! wraps to an unsigned one — which is the kit's arithmetic and is kept.
//!
//! Pixel is disk.c's `city`: a four-stop dusk, 195 stars, a moon, 32 cloud
//! streaks, five rows of walls, 13 lane lights, the courier's 22 exhaust strips
//! and a 15-row sprite in 3 × 3 cells, ahead of the plate wordmark. The sprite
//! rows are decoded into runs once ([`sprite`]), so a frame lays down whole
//! blocks and a block never straddles a cell boundary.

use super::glyphs::{self, Lettering};
use super::palette::{Ink, rgb};
use super::vector::Pos;
use super::{Rgba, Surface, blend, mask, math, phase, pixel, residue, score, vector};
use crate::about::model::Receipts;
use std::sync::OnceLock;

/// The renderer id the kit draws Sprite Rider at: `field.c`'s `case 6`, which is
/// also the family its inks come from, its row in the score's tables, and the
/// row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 6;

/// The scene's tempo: the beat its exhaust boxes breathe on.
pub(in crate::about) const BPM: f32 = 162.;

/// The three rows of the Vector skyline: how wide a building is and how fast its
/// row travels, in scene units and in units a second.
const LAYERS: usize = 3;
const WIDTH_BASE: f32 = 17.;
const WIDTH_STEP: f32 = 13.;
pub(in crate::about) const SPEED_BASE: f32 = 6.;
const SPEED_STEP: f32 = 13.;

/// Where a row's first column starts, how far above its own base the tallest of
/// its buildings rises, and the base every one of them stands on.
const FIRST_COLUMN: f32 = 38.;
const ROOF_BASE: f32 = 336.;
const ROOF_STEP: f32 = 17.;
const SCATTER: f32 = 63.;
const GROUND: f32 = 395.;

/// The columns the kit walks, the one before the first included: a building whose
/// left edge has scrolled off the frame is skipped, and the leading column's id
/// has wrapped.
pub(in crate::about) const COLUMNS: core::ops::Range<i32> = -1..47;
/// The id each row offsets its world columns by, so no two rows share a scatter.
/// The pace the far row of the skyline scrolls at, in units a second: the pace
/// distant air traffic drifts across the sky at.
pub(in crate::about) const DRIFT: f32 = SPEED_BASE;

/// The lowest height distant traffic flies at: the highest roof the far row of
/// the skyline can stand at ([`ROOF_BASE`] less its own [`SCATTER`]), so a mark
/// in the sky never lands on a building.
pub(in crate::about) const SKY_FLOOR: f32 = ROOF_BASE - SCATTER;

const LAYER_ID: i32 = 355;
/// The first row of windows under a roof, the first column in from a building's
/// edge, the step both walks take, and the row the last window stops above.
const WINDOW_INSET: i32 = 4;
const WINDOW_STEP: i32 = 6;
const WINDOW_ROOF: f32 = 6.;
const WINDOW_FLOOR: i32 = 390;

/// The courier at the middle of the drawing: where its origin sits at rest, how
/// far it wanders from there, and how fast.
const COURIER: Pos = Pos { x: 554., y: 162. };
const COURIER_SWAY: f32 = 15.;
const COURIER_BOB: f32 = 9.;
const COURIER_RATE: f32 = 0.56;
const COURIER_TILT: f32 = 1.2;

/// The courier's two halves: ten exhaust streaks each, an eight-point outline,
/// 17 wing ribs, four fuselage stripes and 17 exhaust boxes.
const STREAKS: usize = 10;
const OUTLINE: [Pos; 8] = [
    Pos { x: -98., y: 0. },
    Pos { x: -111., y: 14. },
    Pos { x: -63., y: 17. },
    Pos { x: -95., y: 99. },
    Pos { x: -70., y: 94. },
    Pos { x: 20., y: 28. },
    Pos { x: 73., y: 20. },
    Pos { x: 143., y: 0. },
];
const RIBS: usize = 17;
const STRIPES: usize = 4;
const EXHAUST: usize = 17;

/// The registration circle around the courier, the dial that rings it, and the
/// docking sight the nose is registered against.
const REGISTER: f32 = 122.;
const REGISTER_DIAL: f32 = 126.;
const SIGHT: f32 = 61.;
const SIGHT_RADIUS: f32 = 14.;
const SIGHT_NODE: f32 = 9.;

/// `nav`'s collar: six strokes either side of the nose, four vanes ahead of it,
/// eight dots along a wing, and the 40 strokes of rain.
const COLLAR: usize = 6;
const VANES: usize = 4;
const WING_DOTS: usize = 8;
const RAIN: usize = 40;

/// Where and how the scene sets its name: 1.54 units a step of the nine-line
/// lattice, in the slanted style, in the disc face, at the courier's own height.
pub(in crate::about) const NAME: Lettering = Lettering {
    face: glyphs::Face::Disc,
    hidden: false,
    origin: Pos { x: 235., y: 162. },
    scale: 1.54,
    style: glyphs::Style::Slant,
};

/// The Vector dust: how many specks and how fast they drift.
const SPECKS: u32 = 180;
const SPECK_RATE: f32 = 0.026;

/// The four stops of the Pixel dusk, and how many rows each stop spans.
const DUSK: [Rgba; 4] = [rgb(0x111445), rgb(0x5432a3), rgb(0xf04a9e), rgb(0xff996b)];
const DUSK_ROWS: f32 = 190.;

/// The Pixel stars, the moon and the clouds.
const STARS: u32 = 195;
const STAR_HEIGHT: f32 = 140.;
const STAR_SPEED: f32 = 21.;
const STAR_INK: Rgba = rgb(0xb28dcc);
const MOON: Rgba = rgb(0xffcf9e);
const MOON_CENTRE: (i32, i32) = (362, 75);
const MOON_RADIUS: i32 = 37;
const CLOUDS: u32 = 32;
const CLOUD_INK: Rgba = rgb(0xff91b2);
const CLOUD_RATE: f32 = 0.047;

/// The five rows of the Pixel skyline: their widths, their speeds, the row each
/// one's base sits at, and the two scatters a roof is drawn from.
const WALLS: usize = 5;
const WALL_WIDTH: i32 = 11;
const WALL_WIDTH_STEP: i32 = 2;
const WALL_SPEED: f32 = 10.;
const WALL_SPEED_STEP: f32 = 10.;
const WALL_BASE: i32 = 162;
const WALL_STEP: i32 = 20;
const WALL_SCATTER: f32 = 75.;
const WALL_FAR_SCATTER: f32 = 37.;
/// The id each row offsets its world columns by, then the window grid its walls
/// are lit on: two pixels in from the left edge and four under the roof, four
/// pixels apart across and five down, stopping four short of the right edge.
const WALL_ID: i32 = 200;
const WALL_WINDOW_INSET: i32 = 2;
const WALL_WINDOW_STEP: i32 = 4;
const WALL_WINDOW_TOP: i32 = 4;
const WALL_WINDOW_ROWS: i32 = 5;

/// The five wall colours, the warm edge each building takes down its right-hand
/// side, the two window inks its columns alternate between, and the aerial a
/// third of them carry.
const WALL_INK: [Rgba; 5] = [
    rgb(0x824caa),
    rgb(0x552798),
    rgb(0x311975),
    rgb(0x141443),
    rgb(0x090c29),
];
const WALL_EDGE: Rgba = rgb(0xff8fb0);
const WINDOW_DOWN: Rgba = rgb(0xffb567);
const WINDOW_ACROSS: Rgba = rgb(0x37efff);
const AERIAL: Rgba = rgb(0xff806b);

/// The lane lights crossing the distant sky, and the row and depth they cross at.
const LANES: usize = 13;
const LANE_ROW: f32 = 189.;
const LANE_STEP: f32 = 55.;
const LANE_INK: [Rgba; 2] = [rgb(0xff4885), rgb(0xab62ff)];
const LANE_TIP: Rgba = rgb(0xffefa9);

/// The Pixel courier: where it flies about, how far it swings on each axis, its
/// 22 exhaust strips, and the glint at its nose.
const FLIGHT: (f32, f32) = (207., 117.);
const FLIGHT_ACROSS: f32 = 61.;
const FLIGHT_DRIFT: f32 = 23.;
const STRIPS: usize = 22;
const STRIP_INK: [Rgba; 2] = [rgb(0xfe397d), rgb(0xffab8c)];
const NOSE_GLINT: Rgba = rgb(0x6ddfff);
/// The ink the Pixel plate's distant traffic is drawn in before the palette
/// recolours it: the lane lights' own amber.
const TRAFFIC: Rgba = rgb(0xffefa9);

/// The 15 rows of the kit's sprite, exactly as disk.c carries them: one digit a
/// cell, the index of the ink the cell is drawn in, and a space for a cell left
/// empty.
pub(in crate::about) const PLANE: [&str; 15] = [
    "     22                              ",
    "     4722                            ",
    "      46622                          ",
    "      4466622         22222          ",
    "       44466622     22777522         ",
    "   222224444666222227777555222       ",
    "   211122444666666666666666666222    ",
    "  2111122444444466666666666666666222 ",
    "  23333223333333333333333333333333222",
    "   21112222244444466664444222222222  ",
    "    22222444666666622222222          ",
    "       244666662222                  ",
    "     246666222                       ",
    "  222662222                          ",
    "  33322                              ",
];

/// The eight inks the sprite's cells are drawn in. The first is the kit's own
/// placeholder: no row names it.
pub(in crate::about) const PLANE_INK: [Rgba; 8] = [
    rgb(0x000000),
    rgb(0xffef8a),
    rgb(0x151338),
    rgb(0xff466e),
    rgb(0x6760be),
    rgb(0x197ac7),
    rgb(0xfff8df),
    rgb(0x62ffff),
];

/// A cell of the sprite is three pixels square, so a run of cells is one
/// rectangle three pixels tall.
const CELL: i32 = 3;
/// Where the sprite's own top left cell sits from the courier's centre: 53
/// pixels back and 11 up.
const PLANE_LEFT: i32 = 53;
const PLANE_TOP: i32 = 11;

/// One building of the Vector skyline at an instant: the world column it stands
/// at, the frame's left edge where it has scrolled to, its width and its roof.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Tower {
    pub column: i32,
    pub left: f32,
    pub roof: f32,
    pub width: f32,
}

/// How wide the `layer`th row's buildings are, in scene units.
pub(in crate::about) fn width(layer: usize) -> f32 {
    WIDTH_BASE + WIDTH_STEP * layer as f32
}

/// The `index`th column of the `layer`th row at `t`, or `None` while its left
/// edge stands outside the frame. The row's scroll is a whole number of columns
/// plus a fraction of one, so a building slides by less than its own width at a
/// time; the column it stands at is that whole number, and the roof and the
/// windows are the column's own.
pub(in crate::about) fn tower(layer: usize, index: i32, t: f32) -> Option<Tower> {
    let width = width(layer);
    let step = t * (SPEED_BASE + SPEED_STEP * layer as f32);
    let left = FIRST_COLUMN + index as f32 * width - math::phase(step / width) * width;
    if left < 0. || left > 800. {
        return None;
    }
    let column = (step / width) as i32 + index + LAYER_ID * layer as i32;
    Some(Tower {
        column,
        left,
        roof: ROOF_BASE + ROOF_STEP * layer as f32 - math::sample(column as u32) * SCATTER,
        width,
    })
}

/// Whether world column `column` lights the window `across` units in from its
/// left edge and `down` units under its roof. The answer is the column's, the
/// row's and the offset's, and nothing else — no instant, no screen position —
/// so a building's windows are fixed to it as it crosses the frame.
pub(in crate::about) fn lit(column: i32, down: i32, across: i32) -> bool {
    math::sample(
        column
            .wrapping_mul(33)
            .wrapping_add(down)
            .wrapping_add(across) as u32,
    ) > 0.5
}

/// The windows `tower` lights, in the kit's own order, as points in scene units.
/// The rows start six units under the roof and the columns four units in from the
/// building's edge, both walking the inside six units at a step.
pub(in crate::about) fn windows(tower: Tower) -> impl Iterator<Item = Pos> {
    let first = (tower.roof + WINDOW_ROOF) as i32;
    let inset = (tower.width - WINDOW_ROOF) as i32;
    (first..WINDOW_FLOOR)
        .step_by(WINDOW_STEP as usize)
        .flat_map(move |down| {
            (WINDOW_INSET..inset)
                .step_by(WINDOW_STEP as usize)
                .filter(move |across| lit(tower.column, down, *across))
                .map(move |across| Pos {
                    x: tower.left + across as f32,
                    y: down as f32,
                })
        })
}

/// Where the courier's origin sits at `t`: the point its halves, its registration
/// circle, `nav` and its own name are all measured from, so nothing of it can
/// part company with the rest at any instant or any stage size.
pub(in crate::about) fn ship(t: f32) -> Pos {
    Pos {
        x: COURIER.x + COURIER_SWAY * phase::cs(t * COURIER_RATE),
        y: COURIER.y + COURIER_BOB * phase::sn(t * COURIER_TILT),
    }
}

/// One building of the Pixel skyline: the world column it stands at, the pixel
/// its left edge has scrolled to, its width and the row its roof sits at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Wall {
    pub column: u32,
    pub left: i32,
    pub roof: i32,
    pub width: i32,
}

/// How wide the `layer`th row's buildings are, in pixels.
pub(in crate::about) fn wall_width(layer: usize) -> i32 {
    WALL_WIDTH + WALL_WIDTH_STEP * (layer * layer) as i32
}

/// The `index`th building of the `layer`th row of the Pixel skyline at `t`. The
/// kit walks one column past the width of the surface, so a building whose left
/// edge has scrolled off the frame is still drawn — clipped by the raster.
///
/// Unlike Vector's, this row scrolls in whole pixels: the kit holds the scroll in
/// an integer, so a wall steps from one column to the next and its id is the
/// whole-number column it stands at.
pub(in crate::about) fn wall(layer: usize, index: i32, t: f32) -> Wall {
    let width = wall_width(layer);
    let step = (t * (WALL_SPEED + WALL_SPEED_STEP * (layer * layer) as f32)) as i32;
    let scatter = if layer == WALLS - 1 {
        WALL_FAR_SCATTER
    } else {
        WALL_SCATTER
    };
    let column = (step / width + index + WALL_ID * layer as i32) as u32;
    Wall {
        column,
        left: width * index - step % width,
        roof: (WALL_BASE as f32 + WALL_STEP as f32 * layer as f32 - math::sample(column) * scatter)
            as i32,
        width,
    }
}

/// Whether the world column `column` lights the window `across` pixels in from
/// its left edge and `down` pixels under its roof: the column's own scatter, so a
/// wall's windows are fixed to it as it crosses the frame.
pub(in crate::about) fn wall_lit(column: u32, down: i32, across: i32) -> bool {
    math::sample(
        column
            .wrapping_mul(338)
            .wrapping_add(down as u32)
            .wrapping_add(across as u32),
    ) > 0.56
}

/// The windows `wall` lights, in the kit's own order, as pixels on the frame.
pub(in crate::about) fn wall_windows(wall: Wall) -> impl Iterator<Item = (i32, i32)> {
    let inset = wall.width - WALL_WINDOW_STEP;
    (wall.roof + WALL_WINDOW_TOP..pixel::HEIGHT as i32)
        .step_by(WALL_WINDOW_ROWS as usize)
        .flat_map(move |down| {
            (WALL_WINDOW_INSET..inset)
                .step_by(WALL_WINDOW_STEP as usize)
                .filter(move |across| wall_lit(wall.column, down, *across))
                .map(move |across| (wall.left + across, down))
        })
}

/// Where the Pixel courier's centre is at `t`, in whole pixels.
pub(in crate::about) fn flight(t: f32) -> (i32, i32) {
    (
        (FLIGHT.0 + phase::s(0.9 * t) * FLIGHT_ACROSS) as i32,
        (FLIGHT.1 + phase::s(t * 2.) * FLIGHT_DRIFT) as i32,
    )
}

/// One run of the courier's sprite: the empty cells it follows, the ink it is
/// drawn in, and how many cells it spans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::about) struct Run {
    pub gap: usize,
    pub ink: usize,
    pub span: usize,
}

/// The rows of the courier's sprite, decoded once into runs so a frame lays down
/// whole three-pixel blocks rather than a cell at a time.
pub(in crate::about) fn sprite() -> &'static [Vec<Run>] {
    static SPRITE: OnceLock<Vec<Vec<Run>>> = OnceLock::new();
    SPRITE.get_or_init(|| PLANE.iter().map(|row| decode(row)).collect())
}

/// The runs of one row of the sprite, with the empty cells each one follows.
fn decode(row: &str) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut gap = 0;
    let mut span = 0;
    let mut ink = 0;
    for cell in row.chars() {
        let Some(index) = cell.to_digit(10).map(|digit| digit as usize) else {
            if span > 0 {
                runs.push(Run { gap, ink, span });
                gap = 0;
                span = 0;
            }
            gap += 1;
            continue;
        };
        if span > 0 && index == ink {
            span += 1;
            continue;
        }
        if span > 0 {
            runs.push(Run { gap, ink, span });
            gap = 0;
        }
        ink = index;
        span = 1;
    }
    if span > 0 {
        runs.push(Run { gap, ink, span });
    }
    runs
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
    let kick = score::kick(score::beat(t, BPM));
    vector::specks(surface, SPECKS, SPECK_RATE, inks, t);
    // The traffic flies in the sky the specks sit in, so it is laid down with them
    // and under the skyline: the buildings, the courier and the name are the
    // scene's foreground and stay over it.
    residue::points(surface, receipts.iter(), inks.hot, inks.primary);
    for layer in 0..LAYERS {
        skyline(surface, inks, layer, t);
    }
    let courier = ship(t);
    for side in [-1., 1.] {
        half(surface, inks, courier, side, t, kick);
    }
    register(surface, inks, courier);
    nav(surface, inks, courier, t, kick);
    glyphs::draw(
        surface,
        Lettering {
            hidden: !lettering,
            origin: Pos {
                x: NAME.origin.x,
                y: courier.y,
            },
            ..NAME
        },
        inks,
        t,
    );
}

/// One row of the skyline: every building whose left edge is on the frame, with
/// its own roof, its three drawn edges, its aerial and its lit windows.
fn skyline(surface: &mut Surface, inks: &Ink, layer: usize, t: f32) {
    let edge_ink = if layer == 1 { inks.third } else { inks.primary };
    for index in COLUMNS {
        let Some(tower) = tower(layer, index, t) else {
            continue;
        };
        let (left, roof) = (tower.left, tower.roof);
        let right = left + tower.width - 3.;
        vector::rect(
            surface,
            left,
            roof,
            tower.width - 3.,
            GROUND - roof,
            inks.ground,
            0.84,
        );
        vector::ln(surface, left, roof, left, GROUND, edge_ink, 0.58);
        vector::ln(surface, left, roof, right, roof, edge_ink, 0.7);
        vector::ln(surface, right, roof, right, GROUND, edge_ink, 0.44);
        if tower.column % 4 == 0 {
            vector::ln(
                surface,
                left + 5.,
                roof,
                left + 5.,
                roof - 19.,
                inks.hot,
                0.76,
            );
            vector::dot(surface, left + 5., roof - 19., 1.12, inks.hot, 0.95);
        }
        let window_ink = if tower.column % 4 == 0 {
            inks.hot
        } else {
            inks.primary
        };
        for at in windows(tower) {
            vector::rect(surface, at.x, at.y, 2.5, 1.25, window_ink, 0.47);
        }
    }
}

/// One half of the courier, mirrored about its own centre line: `side` is the
/// kit's `h`, -1 for the half above the line and 1 for the half below it. Every
/// point of it is an offset from the courier's origin, so the two halves keep
/// their register at any stage size.
fn half(surface: &mut Surface, inks: &Ink, ship: Pos, side: f32, t: f32, kick: f32) {
    for streak in 0..STREAKS {
        let row = ship.y + side * (23. + streak as f32 * 2.);
        vector::ln(
            surface,
            42.,
            row,
            ship.x - 76.,
            row,
            if streak == 0 { inks.hot } else { inks.primary },
            0.19 + 0.3 * math::sample(streak as u32),
        );
        // The trail's own dashes run back from the same row, on the courier's
        // clock, so they read as one stream per streak.
        let back = math::phase(t * COURIER_RATE + streak as f32 * 0.72) * 384.;
        vector::ln(
            surface,
            ship.x - 84. - back,
            row,
            ship.x - 67. - back,
            row,
            inks.hot,
            0.83,
        );
    }
    for pair in OUTLINE.windows(2) {
        vector::seg(
            surface,
            Pos {
                x: ship.x + pair[0].x,
                y: ship.y + side * pair[0].y,
            },
            Pos {
                x: ship.x + pair[1].x,
                y: ship.y + side * pair[1].y,
            },
            inks.primary,
            1.,
        );
    }
    for rib in 0..RIBS {
        let f = rib as f32 / RIBS as f32;
        vector::ln(
            surface,
            ship.x - 58. + f * 72.,
            ship.y + 19. * side,
            ship.x - 86. + f * 99.,
            ship.y + (92. - 63. * f) * side,
            inks.primary,
            0.56,
        );
    }
    for stripe in 0..STRIPES {
        let row = ship.y + side * (4. + stripe as f32 * 3.);
        vector::ln(
            surface,
            ship.x - 87.,
            ship.y + side * (3. + stripe as f32 * 3.),
            ship.x + 74.,
            row,
            inks.third,
            0.67,
        );
        vector::ln(
            surface,
            ship.x + 74.,
            row,
            ship.x + 141.,
            ship.y,
            inks.hot,
            0.87,
        );
    }
    for boxed in 0..EXHAUST {
        let fade = 1. - boxed as f32 / EXHAUST as f32;
        vector::rect(
            surface,
            ship.x - 116. - 3. * boxed as f32,
            ship.y + side * 10.,
            1.5,
            3.,
            inks.hot,
            fade * (0.74 + 0.26 * kick),
        );
    }
}

/// The radius-122 circle the courier is registered to, the 58 ticks ringing it,
/// and the node the docking sight is centred on.
fn register(surface: &mut Surface, inks: &Ink, ship: Pos) {
    vector::ring(surface, ship, REGISTER, inks.primary, 0.35);
    vector::dial(surface, ship, REGISTER_DIAL, -1.58, 3.16, 58, inks.hot);
    vector::node(
        surface,
        Pos {
            x: ship.x + SIGHT,
            y: ship.y,
        },
        SIGHT_NODE,
        inks.hot,
        1.,
    );
}

/// `nav`: the collar either side of the nose, the four vanes ahead of it, the dots
/// along the wing, the docking sight and the rain behind it.
fn nav(surface: &mut Surface, inks: &Ink, ship: Pos, t: f32, kick: f32) {
    for side in [-1., 1.] {
        for collar in 0..COLLAR {
            let p = 60. + collar as f32 * 12.;
            vector::ln(
                surface,
                ship.x - p,
                ship.y + side * 29.,
                ship.x - p - 12.,
                ship.y + side * 53.,
                inks.primary,
                0.93,
            );
        }
        for vane in 0..VANES {
            let p = ship.x + 148. + 13. * vane as f32;
            let q = side * (14. + 4. * vane as f32);
            vector::ln(surface, p, ship.y + q, p + 8., ship.y, inks.hot, 0.9);
            vector::ln(surface, p + 8., ship.y, p, ship.y - q, inks.hot, 0.9);
        }
        for dot in 0..WING_DOTS {
            vector::dot(
                surface,
                ship.x - 85. + 8. * dot as f32,
                ship.y + side * (65. - 4. * dot as f32),
                1.45,
                inks.hot,
                0.98,
            );
        }
    }
    vector::flare(
        surface,
        Pos {
            x: ship.x + 143.,
            y: ship.y,
        },
        8. + kick * 2.,
        inks.hot,
        inks,
    );
    vector::ring(
        surface,
        Pos {
            x: ship.x + SIGHT,
            y: ship.y,
        },
        SIGHT_RADIUS,
        inks.third,
        0.86,
    );
    vector::cross(
        surface,
        Pos {
            x: ship.x + SIGHT,
            y: ship.y,
        },
        6.,
        inks.hot,
        0.98,
    );
    for streak in 0..RAIN {
        let x = 40. + 8. * streak as f32;
        let top = 65. + 14. * phase::sn(streak as f32 * 0.19 + t * 0.49);
        vector::ln(
            surface,
            x,
            top,
            x,
            top + 3. + 7. * math::sample(streak as u32 + 8),
            inks.primary,
            0.54,
        );
    }
}

/// The Pixel treatment at `t`: the dusk, its stars and moon, the clouds, the five
/// rows of walls, the lane lights and the courier — then the plate wordmark and
/// the palette's recolour of the finished picture.
pub(in crate::about) fn draw_pixel(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    plate: &mut mask::Cache,
    receipts: &Receipts,
) {
    let pulse = score::kick(score::beat(t, BPM));
    dusk(surface);
    pixel::stars(surface, STARS, STAR_HEIGHT, STAR_SPEED, STAR_INK, t);
    moon(surface);
    clouds(surface, t);
    // The traffic crosses the same dusk band as the clouds, so the marks go down
    // with them, over the finished sky and under the walls and the plate wordmark.
    residue::cells(surface, receipts, TRAFFIC);
    for layer in 0..WALLS {
        walls(surface, layer, t);
    }
    lanes(surface, t);
    courier(surface, t, pulse);
    if lettering {
        mask::draw(surface, plate, &mask::ARTWORK, RENDERER, t);
    }
    for drawn in surface.pixels_mut() {
        *drawn = inks.recolour(*drawn);
    }
}

/// The four-stop dusk, a row at a time.
fn dusk(surface: &mut Surface) {
    for row in 0..pixel::HEIGHT as i32 {
        pixel::rect(
            surface,
            0,
            row,
            pixel::WIDTH as i32,
            1,
            pixel::ramp(&DUSK, row as f32 / DUSK_ROWS),
        );
    }
}

/// The moon: one row of the disc at a time, wide as the circle at that row
/// reaches either side of its middle.
fn moon(surface: &mut Surface) {
    for down in -MOON_RADIUS..=MOON_RADIUS {
        let across = ((MOON_RADIUS * MOON_RADIUS - down * down) as f32).sqrt() as i32;
        pixel::rect(
            surface,
            MOON_CENTRE.0 - across,
            MOON_CENTRE.1 + down,
            across * 2 + 1,
            1,
            MOON,
        );
    }
}

/// The 32 cloud streaks drifting across the sky at their own depths.
fn clouds(surface: &mut Surface, t: f32) {
    for cloud in 0..CLOUDS {
        let x = (math::phase(math::sample(cloud) - t * CLOUD_RATE) * pixel::WIDTH as f32) as i32;
        pixel::rect(
            surface,
            x,
            (42. + math::sample(cloud + 82) * 106.) as i32,
            (12. + math::sample(cloud + 74) * 58.) as i32,
            1,
            CLOUD_INK,
        );
    }
}

/// One row of the Pixel skyline: a wall, the warm edge down its right-hand side,
/// the block over its middle, an aerial every third column, and its windows.
fn walls(surface: &mut Surface, layer: usize, t: f32) {
    let ink = WALL_INK[layer];
    let edge = blend(ink, WALL_EDGE, 0.25);
    // The kit walks one column past the surface and lets the raster clip it.
    for index in 0..=pixel::WIDTH as i32 / wall_width(layer) + 1 {
        let built = wall(layer, index, t);
        let (left, roof, width) = (built.left, built.roof, built.width);
        let rows = pixel::HEIGHT as i32 - roof;
        pixel::rect(surface, left, roof, width - 1, rows, ink);
        pixel::rect(surface, left + width / 3, roof - 6, width / 3, 7, ink);
        pixel::rect(surface, left + width - 3, roof, 2, rows, edge);
        if built.column.is_multiple_of(3) {
            pixel::rect(surface, left + 5, roof - 19, 1, 19, ink);
            pixel::dot(surface, left + 5, roof - 19, AERIAL);
        }
        // Every second column lights its windows warm and the rest cold.
        let window_ink = blend(
            ink,
            if built.column % 2 == 1 {
                WINDOW_DOWN
            } else {
                WINDOW_ACROSS
            },
            0.19 * layer as f32,
        );
        for (x, y) in wall_windows(built) {
            pixel::rect(surface, x, y, 2, 2, window_ink);
        }
    }
}

/// The 13 lane lights crossing the distant sky, each with its own warm tip.
fn lanes(surface: &mut Surface, t: f32) {
    for lane in 0..LANES {
        let drift = if lane % 2 == 1 { 0.18 } else { -0.11 };
        let x =
            (math::phase(math::sample(512 + lane as u32) + t * drift) * pixel::WIDTH as f32) as i32;
        let y = (LANE_ROW + math::sample(lane as u32 + 99) * LANE_STEP) as i32;
        pixel::rect(surface, x, y, 9, 1, LANE_INK[lane % 2]);
        pixel::rect(
            surface,
            x + if lane % 2 == 1 { 8 } else { 0 },
            y,
            2,
            1,
            LANE_TIP,
        );
    }
}

/// The courier's sprite, centred on `at`: one rectangle per decoded run, three
/// pixels to a cell, so a cell is a square block and no block straddles a cell
/// boundary.
pub(in crate::about) fn plane(surface: &mut Surface, at: (i32, i32)) {
    for (row, runs) in sprite().iter().enumerate() {
        let mut across = at.0 - PLANE_LEFT;
        let down = at.1 - PLANE_TOP + CELL * row as i32;
        for run in runs {
            across += CELL * run.gap as i32;
            pixel::rect(
                surface,
                across,
                down,
                CELL * run.span as i32,
                CELL,
                PLANE_INK[run.ink],
            );
            across += CELL * run.span as i32;
        }
    }
}

/// The courier: 22 exhaust strips trailing from it, its sprite, and the glint on
/// its nose. All three are measured from [`flight`], so no part of it can drift
/// off the others.
fn courier(surface: &mut Surface, t: f32, pulse: f32) {
    let (x, y) = flight(t);
    for strip in 0..STRIPS {
        pixel::rect(
            surface,
            (x as f32 - 43. - math::sample(strip as u32 + 18) * 132.) as i32,
            y + 10 + (strip % 9) as i32,
            (28. + math::sample(strip as u32) * 39.) as i32,
            1,
            if strip % 3 == 0 {
                STRIP_INK[1]
            } else {
                STRIP_INK[0]
            },
        );
    }
    plane(surface, (x, y));
    pixel::glint(surface, x + 19, y + 2, (4. + 3. * pulse) as i32, NOSE_GLINT);
}
