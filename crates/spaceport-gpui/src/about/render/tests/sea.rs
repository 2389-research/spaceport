//! Sea of RAM: the one midline both Vector passes read, the soundings that ride
//! it, the Pixel march between the banks, both treatments' frames, and §03's three
//! Checks as named tests.

use super::*;
use crate::about::model::Receipts;
use crate::about::render::glyphs;
use crate::about::render::mask::{ARTWORK, Cache};
use crate::about::render::palette::Ink;
use crate::about::render::sea::{self, River, WATER_TOP};
use crate::about::render::vector;
use crate::about::session::Palette;

/// The reader's tint. Sea of RAM is drawn in Full color, which resolves its inks
/// without reading it; the kit's own capture passes the same neutral.
const TINT: u32 = 0x95_d9_cd;

/// A surface the march leaves alone: every sample of it that survives a frame is
/// water the land never reached.
const WATER: Rgba = [0, 0, 0, 0xff];

/// The inks the scene is drawn in.
fn inks(mode: Palette, pixel: bool) -> Ink {
    Ink::resolve(sea::RENDERER, mode, false, pixel, TINT)
}

/// A Vector frame of the scene alone at `t`, on the ground the stage clears it
/// to. The edge scales and the score strips the frame wears are drawn outside
/// everything these checks measure.
fn vector(t: f32, lettering: bool) -> Surface {
    let inks = inks(Palette::FullColor, false);
    let mut surface = Surface::filled(vector::WIDTH, vector::HEIGHT, inks.ground);
    sea::draw_vector(&mut surface, &inks, t, lettering, &Receipts::default());
    surface
}

/// A Pixel frame of the scene at `t`, plate and all.
fn pixel(t: f32) -> Surface {
    let inks = inks(Palette::FullColor, true);
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, inks.ground);
    let mut plate = Cache::new(&ARTWORK);
    sea::draw_pixel(
        &mut surface,
        &inks,
        t,
        true,
        &mut plate,
        &Receipts::default(),
    );
    surface
}

/// A surface the land has marched over at `t`: nothing but the land is painted,
/// so a sample still holding [`WATER`] is a column of water the march left.
fn marched(t: f32, river: &mut River) -> Surface {
    let mut surface = Surface::filled(pixel::WIDTH, pixel::HEIGHT, WATER);
    river.march(&mut surface, t);
    surface
}

/// The colour the sample nearest the logical point `x`, `y` holds.
fn sample_at(surface: &Surface, x: f32, y: f32) -> Rgba {
    surface.pixels()[(y * 2.) as usize * surface.width() + (x * 2.) as usize]
}

/// How far a colour's channels spread: the kit's near-neutral foreground ink
/// spreads almost not at all, where a scene's own inks are strongly tinted.
fn spread(colour: Rgba) -> u8 {
    let (low, high) = colour[..3]
        .iter()
        .fold((255u8, 0u8), |(low, high), c| (low.min(*c), high.max(*c)));
    high - low
}

/// The row the scene's three detail banks are drawn from, above which a
/// sounding's own dot is the last mark on the surface.
const BANKS_TOP: f32 = 355.;

/// §03's Check: pings remain centred in the moving channel. Every sounding is on
/// the one midline the profiles are drawn from, its ellipse fits inside the
/// channel's own half width at its depth, and the drawing puts its dot exactly
/// there.
#[test]
fn the_pings_stay_centred_in_the_moving_channel() {
    for step in 0..12 {
        let t = step as f32 * 0.37;
        let surface = vector(t, false);
        let mut shown = 0;
        for index in 0..sea::PINGS {
            let ping = sea::ping(index, t);
            let f = math::phase(0.083 * t + index as f32 * 0.2);
            // The sounding sits on the midline itself, and on the row its depth
            // gives it.
            assert_eq!(ping.at.x, sea::river_center(f, t));
            assert_eq!(ping.at.y, 192. + 200. * f);
            // The channel is `26 + 52f` wide either side of that line and the
            // ellipse reaches `7 + 20f`, so a ping never leaves the river.
            let across = 7. + 20. * f;
            assert_eq!(ping.across, across);
            assert_eq!(ping.down, 1. + 5. * f);
            assert!(
                across < 26. + 52. * f,
                "the ping at {f} is {across} wide in a {:.1} channel",
                26. + 52. * f
            );
            // Drawn, the ping's middle is the foreground ink's own dot, which is
            // the only near-neutral mark the scene has. The three detail banks
            // are drawn over the lower left afterwards, so a sounding that deep
            // in the valley is checked by the line it sits on rather than by its
            // own dot.
            if ping.at.y >= BANKS_TOP {
                continue;
            }
            let dot = sample_at(&surface, ping.at.x, ping.at.y);
            assert!(
                spread(dot) < 40,
                "no sounding at ({:.1}, {:.1}) at {t}: {dot:?}",
                ping.at.x,
                ping.at.y
            );
            shown += 1;
        }
        assert!(shown >= 2, "only {shown} soundings clear the banks at {t}");
    }
    // The channel moves, so the pings move with it rather than sitting still.
    assert_ne!(sea::river_center(0.5, 2.), sea::river_center(0.5, 2.25));
    assert_ne!(sea::ping(0, 2.), sea::ping(0, 2.25));
}

/// §03's Check: the Pixel river stays visible from foreground to horizon. The
/// march leaves the open channel alone, so every row from the waterline to the
/// bottom of the frame shows one unbroken band of water, opening out as it comes
/// toward the viewer.
#[test]
fn the_pixel_river_stays_visible_from_foreground_to_horizon() {
    for t in [0., 1.25, 2., 2.25, 7.5] {
        let mut river = River::new();
        let surface = marched(t, &mut river);
        // Every row from the waterline down shows the water, and in every one of
        // them it is a single unbroken band rather than two banks of it.
        let mut horizon: Option<Vec<usize>> = None;
        let mut near = 0;
        for row in WATER_TOP..pixel::HEIGHT as i32 {
            let band: Vec<usize> = (0..pixel::WIDTH)
                .filter(|column| surface.pixels()[row as usize * pixel::WIDTH + column] == WATER)
                .collect();
            assert!(!band.is_empty(), "row {row} shows no water at {t}");
            assert!(
                band.windows(2).all(|pair| pair[1] == pair[0] + 1),
                "the water is not one band at row {row}, {t}"
            );
            if row == WATER_TOP {
                horizon = Some(band.clone());
            }
            near = band.len();
        }
        // It leaves the horizon at the middle of the frame and opens out toward
        // the viewer, which is the channel running the whole length of it.
        let horizon = horizon.unwrap_or_default();
        assert!(
            horizon.iter().any(|column| (200..=280).contains(column)),
            "the river leaves the horizon at {horizon:?}"
        );
        assert!(
            near > horizon.len() * 3,
            "the river is {} columns at the waterline and {near} at the bottom",
            horizon.len()
        );
    }
}

/// §03's Check: there are no holes where old column edges survived a redraw. The
/// edge array starts every frame at the bottom row, so marching the frame before
/// leaves nothing behind, and the row a column ends at is the top of its own
/// land.
#[test]
fn no_column_keeps_an_old_edge_across_a_redraw() {
    let mut used = River::new();
    let _ = marched(2.25, &mut used);
    // The same array takes the next frame, and the frame after it comes back to
    // the one before: nothing of the earlier march is left to skip a span.
    let again = marched(2., &mut used);
    let mut fresh = River::new();
    let first = marched(2., &mut fresh);
    assert_eq!(again.pixels(), first.pixels());
    assert_eq!(used, fresh);
    // A column's edge is the top of its own land: that row is painted and
    // everything above it is not.
    for column in 0..pixel::WIDTH {
        let top = used.top(column);
        assert!((0..=pixel::HEIGHT as i32).contains(&top), "{top}");
        if top == pixel::HEIGHT as i32 {
            continue;
        }
        let painted = |row: i32| again.pixels()[row as usize * pixel::WIDTH + column] != WATER;
        assert!(painted(top), "column {column} does not start at {top}");
        for row in 0..top {
            assert!(!painted(row), "column {column} rises above {top} at {row}");
        }
    }
}

/// The midpoint is one line: the tracing path, its probes and the pings all read
/// `river_center`, so the three cannot drift apart as the channel moves.
#[test]
fn the_midline_is_the_one_line_every_sounding_reads() {
    for t in [0., 1.25, 2., 2.25] {
        for step in 0..=sea::TRACE_STEPS {
            let f = step as f32 / sea::TRACE_STEPS as f32;
            let point = sea::sounding(f, t);
            assert_eq!(point.x, sea::river_center(f, t));
            assert_eq!(point.y, 192. + 200. * f);
        }
        for index in 0..sea::PINGS {
            let ping = sea::ping(index, t);
            assert_eq!(
                ping.at.x,
                sea::river_center(0.083 * t + index as f32 * 0.2, t)
            );
        }
    }
    // The river is the low frequency that moves the whole channel: 175 units of
    // drop across the valley with the kit's 43-unit sway either side of it.
    for step in 0..256 {
        let f = step as f32 / 256.;
        for t in [0., 2., 2.25] {
            let centre = sea::river_center(f, t);
            assert!((317. ..=578.).contains(&centre), "{centre} at {f}, {t}");
        }
    }
    assert_ne!(sea::river_center(0.5, 2.), sea::river_center(0.5, 2.25));
}

/// The name is the kit's: in the quiet upper left the scene keeps for it, in the
/// plain style, 1.66 units a step of the nine-line lattice — and hidden, it is
/// not drawn at all.
#[test]
fn the_name_is_the_kits_plain_in_the_sky_it_keeps_clear() {
    assert_eq!(sea::NAME.origin, vector::Pos { x: 238., y: 71. });
    assert_eq!(sea::NAME.scale, 1.66);
    assert_eq!(sea::NAME.style, glyphs::Style::Plain);
    let shown = vector(2., true);
    let hidden = vector(2., false);
    assert_ne!(shown.pixels(), hidden.pixels());
    let drawn = shown
        .pixels()
        .iter()
        .zip(hidden.pixels())
        .filter(|(one, other)| one != other)
        .count();
    assert!(drawn > 4_000, "the name draws {drawn} samples");
    // It sits well above the valley's own topmost row, where the profiles never
    // reach.
    assert!(sea::NAME.origin.y < sea::sounding(0., 2.).y - 40.);
}

/// A frame is a pure function of the instant it is asked for, and the valley
/// moves with it: holding the scene holds the profiles, the path and the pings.
#[test]
fn a_pause_freezes_the_valley_with_the_scene() {
    assert_eq!(vector(2., true).pixels(), vector(2., true).pixels());
    assert_ne!(vector(2., true).pixels(), vector(2.25, true).pixels());
    assert_eq!(pixel(2.).pixels(), pixel(2.).pixels());
    assert_ne!(pixel(2.).pixels(), pixel(2.25).pixels());
    assert_ne!(sea::river_center(0.5, 2.), sea::river_center(0.5, 2.25));
    assert_ne!(sea::ping(3, 2.), sea::ping(3, 2.25));
}
