//! The Pixel raster: integer spans, clipped points, Bresenham's walk, the
//! palette ramps, value noise and the lit sprite — every expected value the one
//! the dev kit's own C produces for the same call.

use super::*;

const WHITE: Rgba = [0xff, 0xff, 0xff, 0xff];
const EMPTY: Rgba = [0, 0, 0, 0];

fn page() -> Surface {
    Surface::filled(pixel::WIDTH, pixel::HEIGHT, EMPTY)
}

fn sample(page: &Surface, x: usize, y: usize) -> Rgba {
    page.pixels()[y * page.width() + x]
}

fn drawn(page: &Surface) -> usize {
    page.pixels()
        .iter()
        .filter(|pixel| **pixel != EMPTY)
        .count()
}

/// Every pixel this raster writes is opaque: the kit carries its alpha through
/// the top byte of a packed word and sets it at the final swap.
#[test]
fn every_colour_written_is_opaque() {
    let mut page = page();
    pixel::rect(&mut page, 0, 0, 4, 4, [0x12, 0x34, 0x56, 0xff]);
    pixel::dot(&mut page, 10, 10, [0x65, 0x43, 0x21, 0xff]);
    for pixel in page.pixels().iter().filter(|pixel| **pixel != EMPTY) {
        assert_eq!(pixel[3], 0xff);
    }
}

#[test]
fn a_rectangle_is_clipped_to_the_surface() {
    let mut page = page();
    pixel::rect(&mut page, -2, 3, 5, 2, WHITE);
    assert_eq!(drawn(&page), 3 * 2);
    assert_eq!(sample(&page, 0, 3), WHITE);
    assert_eq!(sample(&page, 2, 4), WHITE);
    assert_eq!(sample(&page, 3, 3), EMPTY);

    let mut page = self::page();
    pixel::rect(&mut page, 478, 268, 10, 10, WHITE);
    assert_eq!(drawn(&page), 2 * 2);
    assert_eq!(sample(&page, 479, 269), WHITE);

    let mut page = self::page();
    pixel::rect(&mut page, -5, -5, 3, 3, WHITE);
    pixel::rect(&mut page, 0, 0, 0, 0, WHITE);
    assert_eq!(drawn(&page), 0);
}

#[test]
fn a_point_off_the_surface_is_dropped() {
    let mut page = page();
    pixel::dot(&mut page, -1, 0, WHITE);
    pixel::dot(&mut page, 0, -1, WHITE);
    pixel::dot(&mut page, pixel::WIDTH as i32, 0, WHITE);
    pixel::dot(&mut page, 0, pixel::HEIGHT as i32, WHITE);
    assert_eq!(drawn(&page), 0);
    pixel::dot(&mut page, 0, 0, WHITE);
    pixel::dot(
        &mut page,
        pixel::WIDTH as i32 - 1,
        pixel::HEIGHT as i32 - 1,
        WHITE,
    );
    assert_eq!(drawn(&page), 2);
}

/// Bresenham's walk steps the long axis every time and the short one when the
/// error is shared, so a line across the surface is one sample wide and a
/// vertical line is one per row.
#[test]
fn a_line_walks_one_pixel_at_a_time() {
    let mut page = page();
    pixel::line(&mut page, 0, 0, 479, 269, WHITE);
    assert_eq!(drawn(&page), pixel::WIDTH);
    let mut page = self::page();
    pixel::line(&mut page, 10, 10, 10, 40, WHITE);
    assert_eq!(drawn(&page), 31);
    let mut page = self::page();
    pixel::line(&mut page, 5, 5, 5, 5, WHITE);
    assert_eq!(drawn(&page), 1);
    assert_eq!(sample(&page, 5, 5), WHITE);
}

#[test]
fn a_line_from_off_the_surface_keeps_what_shows() {
    let mut page = page();
    pixel::line(&mut page, -9, -9, 9, 9, WHITE);
    assert_eq!(drawn(&page), 10);
    assert_eq!(sample(&page, 0, 0), WHITE);
    assert_eq!(sample(&page, 9, 9), WHITE);
}

/// A ramp runs from its first stop to its last and mixes the two stops either
/// side in between; outside 0..1 it is held at the ends.
#[test]
fn a_ramp_runs_from_one_stop_to_the_other() {
    let stops = [
        [0x06, 0x17, 0x2e, 0xff],
        [0x09, 0x94, 0x87, 0xff],
        [0xff, 0xff, 0xff, 0xff],
        [0xb4, 0xff, 0xf0, 0xff],
    ];
    assert_eq!(pixel::ramp(&stops, 0.), stops[0]);
    assert_eq!(pixel::ramp(&stops, 1.), stops[3]);
    assert_eq!(pixel::ramp(&stops, -2.), stops[0]);
    assert_eq!(pixel::ramp(&stops, 2.), stops[3]);
    // Half way along four stops is the middle of the second and third.
    assert_eq!(pixel::ramp(&stops, 0.5), [0x84, 0xc9, 0xc3, 0xff]);
    // A palette of two stops is the shortest a ramp can run.
    assert_eq!(pixel::ramp(&stops[..2], 0.5), [0x07, 0x55, 0x5a, 0xff]);
}

/// A ramp with fewer than two stops has no span to run along, so it refuses
/// the malformed input rather than wrapping an index.
#[test]
#[should_panic(expected = "a ramp needs at least two stops")]
fn a_ramp_needs_two_stops() {
    let one = [[0x06, 0x17, 0x2e, 0xff]];
    let _ = pixel::ramp(&one, 0.5);
}

/// The integer raster is opaque: a point written with a transparent colour
/// still lands with alpha 255.
#[test]
fn a_point_is_written_opaque() {
    let mut page = page();
    pixel::dot(&mut page, 4, 5, [0x12, 0x34, 0x56, 0x00]);
    assert_eq!(sample(&page, 4, 5), [0x12, 0x34, 0x56, 0xff]);
}

/// Value noise is the fixed scatter read either side of `x` and mixed by how
/// far between them `x` sits, so it never reads a new number.
#[test]
fn noise_is_the_scatter_between_two_whole_numbers() {
    assert_eq!(pixel::noise(0, 0.), math::sample(0));
    assert_eq!(pixel::noise(0, 1.), math::sample(1));
    assert_eq!(pixel::noise(7, 3.), math::sample(10));
    for x in [0., 0.5, 1.25, -3.75, 12.5, 100.125] {
        let value = pixel::noise(33, x);
        assert!((0. ..1.).contains(&value), "{x}");
        assert_eq!(value, pixel::noise(33, x));
    }
    let half = (math::sample(33) + math::sample(34)) / 2.;
    assert!((pixel::noise(33, 0.5) - half).abs() < 1e-6);
    // A whole number below zero reads the scatter at the index below it.
    assert_eq!(pixel::noise(0, -1.), math::sample(u32::MAX));
}

/// The kit's lit sprite: a plus of the colour lightened toward white, its arms
/// running out from the middle and fading to the colour itself.
#[test]
fn a_glint_is_a_plus_of_light() {
    let mut page = page();
    pixel::glint(&mut page, 240, 135, 3, [0x30, 0x60, 0xc0, 0xff]);
    assert_eq!(drawn(&page), 13);
    assert_eq!(sample(&page, 240, 135), WHITE);
    assert_eq!(sample(&page, 243, 135), [0x36, 0x64, 0xc1, 0xff]);
    assert_eq!(sample(&page, 240, 132), [0x36, 0x64, 0xc1, 0xff]);
    assert_eq!(sample(&page, 240, 131), EMPTY);
    assert_eq!(sample(&page, 241, 136), EMPTY);
}

/// A sprite at the edge loses only the arm that falls off it.
#[test]
fn a_glint_at_the_edge_keeps_the_arm_that_shows() {
    let mut page = page();
    pixel::glint(&mut page, 0, 0, 2, WHITE);
    // The two arms pointing off the surface are dropped, not wrapped.
    assert_eq!(drawn(&page), 5);
    assert_eq!(sample(&page, 0, 0), WHITE);
    assert_eq!(sample(&page, 2, 0), WHITE);
    assert_eq!(sample(&page, 0, 2), WHITE);
}
