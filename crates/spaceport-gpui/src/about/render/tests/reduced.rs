//! The Vector raster with its supersampling dropped: one sample a logical unit
//! on the 800 × 450 surface, the same boxes, lines and dots in logical space,
//! and the same clipping.

use super::*;

const WHITE: Rgba = [0xff, 0xff, 0xff, 0xff];

/// A transparent reduced page, so a sample the drawing never reached carries
/// no alpha while one it reached at zero weight still carries 255.
fn page() -> Surface {
    Surface::filled(vector::REDUCED_WIDTH, vector::REDUCED_HEIGHT, [0, 0, 0, 0])
}

fn sample(page: &Surface, x: usize, y: usize) -> Rgba {
    page.pixels()[y * page.width() + x]
}

fn ink(page: &Surface, x: usize, y: usize) -> u8 {
    sample(page, x, y)[0]
}

fn reached(page: &Surface, x: usize, y: usize) -> bool {
    sample(page, x, y)[3] == 0xff
}

/// A box is filled at its logical size on the reduced raster: two units either
/// way are two samples, not four.
#[test]
fn a_box_is_filled_at_its_logical_size() {
    let mut page = page();
    vector::rect(&mut page, 10., 10., 2., 2., WHITE, 1.);
    for y in 10..12 {
        for x in 10..12 {
            assert_eq!(sample(&page, x, y), WHITE, "({x}, {y})");
        }
    }
    assert!(!reached(&page, 9, 10));
    assert!(!reached(&page, 12, 10));
    assert!(!reached(&page, 10, 12));
}

/// A line still splits its coverage between the two rows either side of it,
/// and its end attenuates over the last sample it crosses.
#[test]
fn a_line_splits_its_coverage_at_one_sample_a_unit() {
    let mut page = page();
    vector::ln(&mut page, 10., 10., 12.5, 10., WHITE, 1.);
    for x in 10..12 {
        assert_eq!(ink(&page, x, 9), 0xad, "({x}, 9)");
        assert_eq!(ink(&page, x, 10), 0xad, "({x}, 10)");
    }
    assert_eq!(ink(&page, 12, 9), 0x56);
    assert_eq!(ink(&page, 12, 10), 0x56);
    assert!(!reached(&page, 13, 9));
    assert!(!reached(&page, 9, 9));
}

/// A dot covers its radius in logical units, with the rim faded between full
/// coverage and none.
#[test]
fn a_dot_covers_its_logical_radius() {
    let mut page = page();
    vector::dot(&mut page, 10., 10., 1.5, WHITE, 1.);
    for (x, y) in [(9, 9), (10, 9), (9, 10), (10, 10)] {
        assert_eq!(sample(&page, x, y), WHITE, "({x}, {y})");
    }
    let rim = ink(&page, 8, 9);
    assert!(rim > 0 && rim < 0xff, "the rim drew {rim}");
    assert_eq!(ink(&page, 7, 9), 0, "a sample outside the radius took ink");
    assert!(!reached(&page, 6, 9), "the dot reached past its bounds");
    assert!(!reached(&page, 9, 6), "the dot reached past its bounds");
}

/// Clipping is unchanged: a box that starts off the surface keeps the part
/// that shows, and one entirely off draws nothing.
#[test]
fn a_box_is_clipped_to_the_reduced_surface() {
    let mut page = page();
    vector::rect(&mut page, -2., -2., 5., 5., WHITE, 1.);
    vector::rect(&mut page, 797., 447., 5., 5., WHITE, 1.);
    vector::rect(&mut page, -10., -10., 5., 5., WHITE, 1.);
    let drawn = page
        .pixels()
        .iter()
        .filter(|pixel| pixel[3] == 0xff)
        .count();
    // Three samples either way from the top-left corner, and three from 797, 447.
    assert_eq!(drawn, 3 * 3 + 3 * 3);
    assert_eq!(sample(&page, 0, 0), WHITE);
    assert_eq!(sample(&page, 2, 2), WHITE);
    assert!(!reached(&page, 3, 2));
    assert_eq!(sample(&page, 797, 447), WHITE);
    assert_eq!(sample(&page, 799, 449), WHITE);
    assert!(!reached(&page, 796, 447));
}
