//! The Vector raster: what a line covers, how a dot falls off, and what is
//! dropped for being off the surface. Every expected value here is the one the
//! dev kit's own C produces for the same call.

use super::*;

const WHITE: Rgba = [0xff, 0xff, 0xff, 0xff];

/// A transparent page, so a sample the drawing never reached carries no alpha
/// while one it reached at zero weight still carries 255.
fn page() -> Surface {
    Surface::filled(vector::WIDTH, vector::HEIGHT, [0, 0, 0, 0])
}

fn sample(page: &Surface, x: usize, y: usize) -> Rgba {
    page.pixels()[y * page.width() + x]
}

/// How bright the sample at `x`, `y` came out; 0 where nothing was drawn.
fn ink(page: &Surface, x: usize, y: usize) -> u8 {
    sample(page, x, y)[0]
}

/// Whether the raster reached the sample at all, however faintly.
fn reached(page: &Surface, x: usize, y: usize) -> bool {
    sample(page, x, y)[3] == 0xff
}

#[test]
fn a_box_is_filled_at_twice_its_logical_size() {
    let mut page = page();
    vector::rect(&mut page, 10., 10., 2., 2., WHITE, 1.);
    // Two logical units either way are four samples: 20..24 on both axes.
    for y in 20..24 {
        for x in 20..24 {
            assert_eq!(sample(&page, x, y), WHITE, "({x}, {y})");
        }
    }
    assert!(!reached(&page, 19, 20));
    assert!(!reached(&page, 24, 20));
}

/// A box is clipped while its edges are still signed: one that starts off the
/// surface keeps only the part that shows, and one entirely off draws nothing.
#[test]
fn a_box_is_clipped_to_the_surface() {
    let mut page = page();
    vector::rect(&mut page, -2., -2., 5., 5., WHITE, 1.);
    vector::rect(&mut page, 797., 447., 5., 5., WHITE, 1.);
    vector::rect(&mut page, -10., -10., 5., 5., WHITE, 1.);
    let drawn = page
        .pixels()
        .iter()
        .filter(|pixel| pixel[3] == 0xff)
        .count();
    // Six samples either way from the top-left corner, and six from 1594, 894.
    assert_eq!(drawn, 6 * 6 + 6 * 6);
    assert_eq!(sample(&page, 0, 0), WHITE);
    assert_eq!(sample(&page, 5, 5), WHITE);
    assert!(!reached(&page, 6, 5));
    assert_eq!(sample(&page, 1594, 894), WHITE);
    assert_eq!(sample(&page, 1599, 899), WHITE);
    assert!(!reached(&page, 1593, 894));
}

/// A line between two samples is centred between them, so its 1.36 of alpha is
/// split evenly over the two rows either side, and the sample past its end is
/// attenuated to nothing.
#[test]
fn a_line_splits_its_coverage_between_two_rows() {
    let mut page = page();
    vector::ln(&mut page, 10., 10., 12.5, 10., WHITE, 1.);
    for x in 20..25 {
        assert_eq!(ink(&page, x, 19), 0xad, "({x}, 19)");
        assert_eq!(ink(&page, x, 20), 0xad, "({x}, 20)");
    }
    // The end falls between two samples: the last sample is reached at no
    // weight at all, and the row above and the column past it never are.
    assert!(reached(&page, 25, 19));
    assert_eq!(ink(&page, 25, 19), 0);
    assert!(!reached(&page, 19, 19));
    assert!(!reached(&page, 20, 18));
    assert!(!reached(&page, 20, 21));
}

/// The coverage is conserved when a line falls between two rows: the two are
/// drawn in the share of the distance each one has, and together they are what
/// a line centred between them would have put down.
#[test]
fn a_line_between_two_rows_divides_what_one_would_have_taken() {
    let mut centred = page();
    vector::ln(&mut centred, 10., 10., 20., 10., WHITE, 1.);
    let mut between = page();
    vector::ln(&mut between, 10., 10.1, 20., 10.1, WHITE, 1.);
    let whole = 2 * u32::from(ink(&centred, 25, 19));
    let split = u32::from(ink(&between, 25, 19)) + u32::from(ink(&between, 25, 20));
    assert!(ink(&between, 25, 19) < ink(&between, 25, 20));
    assert!(ink(&between, 25, 19) > 0);
    assert!(whole.abs_diff(split) <= 2, "{split} from {whole}");
}

/// A line's weight is scaled by `1.36 + 0.41 slope²`, so a diagonal covers more
/// than a horizontal line at the same alpha.
#[test]
fn a_line_is_scaled_by_its_slope() {
    let mut flat = page();
    vector::ln(&mut flat, 10., 10., 20., 10., WHITE, 0.5);
    let mut diagonal = page();
    vector::ln(&mut diagonal, 10., 10., 20., 20., WHITE, 0.5);
    // 256 × 1.36 × 0.5 over two rows, against 256 × 1.77 × 0.5 over one.
    assert_eq!(ink(&flat, 30, 19), 0x56);
    assert_eq!(ink(&flat, 30, 20), 0x56);
    assert_eq!(ink(&diagonal, 30, 30), 0xe1);
    assert_eq!(ink(&diagonal, 30, 29), 0);
}

/// The two samples at a line's ends are attenuated, so a join does not show a
/// bright seam: a half-sample endpoint is drawn at half the interior's weight.
#[test]
fn a_line_fades_at_its_ends() {
    let mut page = page();
    vector::ln(&mut page, 10.25, 10., 20.25, 10., WHITE, 1.);
    assert_eq!(ink(&page, 20, 19), 0x56, "first sample");
    assert_eq!(ink(&page, 30, 19), 0xad, "interior sample");
    assert_eq!(ink(&page, 40, 19), 0x56, "last sample");
}

/// A steep line is turned onto its longer axis and drawn as if it were a
/// shallow one: the same line transposed covers the same samples transposed.
#[test]
fn a_steep_line_is_turned_onto_its_long_axis() {
    let mut steep = page();
    vector::ln(&mut steep, 10., 10., 12., 30., WHITE, 1.);
    let mut shallow = page();
    vector::ln(&mut shallow, 10., 10., 30., 12., WHITE, 1.);
    for y in 15..55 {
        for x in 15..55 {
            assert_eq!(sample(&steep, x, y), sample(&shallow, y, x), "({x}, {y})");
        }
    }
}

#[test]
fn a_vertical_line_covers_a_column() {
    let mut page = page();
    vector::ln(&mut page, 10., 10., 10., 20., WHITE, 1.);
    let mut columns = (0..vector::WIDTH).filter(|x| reached(&page, *x, 30));
    assert_eq!(columns.clone().count(), 2, "{columns:?}");
    assert_eq!(columns.next(), Some(19));
    assert_eq!(columns.next(), Some(20));
    assert!(reached(&page, 19, 20));
    assert!(reached(&page, 19, 40));
    assert!(!reached(&page, 19, 41));
}

#[test]
fn a_line_drawn_backwards_is_the_same_line() {
    let mut forwards = page();
    vector::ln(&mut forwards, 10.3, 10.7, 25.9, 14.1, WHITE, 1.);
    let mut backwards = page();
    vector::ln(&mut backwards, 25.9, 14.1, 10.3, 10.7, WHITE, 1.);
    assert_eq!(forwards, backwards);
}

/// A line shorter than a sample has no length to spread: its two ends are the
/// same sample, and their attenuations add up to the whole of its weight.
#[test]
fn a_zero_length_line_draws_nothing() {
    let mut page = page();
    vector::ln(&mut page, 10., 10., 10., 10., WHITE, 1.);
    assert!(page.pixels().iter().all(|pixel| pixel[..3] == [0, 0, 0]));
    assert!(reached(&page, 20, 20));
}

#[test]
fn a_line_off_the_surface_draws_nothing() {
    let mut page = page();
    vector::ln(&mut page, -50., -20., -10., 5., WHITE, 1.);
    vector::ln(&mut page, 900., 500., 899., 500., WHITE, 1.);
    assert!(page.pixels().iter().all(|pixel| pixel[3] == 0));
}

/// A line that starts off the surface is clipped before any sample is indexed,
/// and the part that shows is not attenuated at the clipped end.
#[test]
fn a_line_from_off_the_surface_shows_only_its_visible_part() {
    let mut page = page();
    vector::ln(&mut page, -10., 10., 10., 10., WHITE, 1.);
    assert_eq!(ink(&page, 0, 19), 0xad);
    assert_eq!(ink(&page, 19, 19), 0xad);
    assert_eq!(ink(&page, 20, 19), 0);
    assert!(!reached(&page, 21, 19));
}

/// A logical point falls on the corner between four samples, so a dot is
/// brightest in those four and falls off with its distance from them.
#[test]
fn a_dot_falls_off_from_its_middle() {
    let mut page = page();
    vector::dot(&mut page, 10., 10., 1., WHITE, 1.);
    for (x, y) in [(19, 19), (20, 19), (19, 20), (20, 20)] {
        assert_eq!(ink(&page, x, y), 0xff, "({x}, {y})");
    }
    let rim = ink(&page, 18, 18);
    assert!(rim > 0 && rim < 0xff, "{rim}");
    // The walk reaches its bounding box even where the coverage has fallen to
    // nothing, and stops just outside it.
    assert!(reached(&page, 16, 16));
    assert_eq!(ink(&page, 16, 16), 0);
    assert!(!reached(&page, 15, 15));
    assert!(!reached(&page, 23, 19));
}

#[test]
fn a_dot_off_the_surface_draws_nothing() {
    let mut page = page();
    vector::dot(&mut page, -100., -100., 2., WHITE, 1.);
    vector::dot(&mut page, 900., 500., 20., WHITE, 1.);
    assert!(page.pixels().iter().all(|pixel| pixel[3] == 0));
}

/// An arc is short segments around a circle: every sample it reaches is about a
/// radius away from the centre, and the middle is left alone.
#[test]
fn a_ring_covers_its_radius_and_its_middle() {
    let mut page = page();
    vector::ring(&mut page, vector::Pos { x: 10., y: 10. }, 5., WHITE, 1.);
    let centre = (19.5, 19.5);
    let mut drawn = 0;
    for (index, pixel) in page.pixels().iter().enumerate() {
        if pixel[..3] == [0, 0, 0] {
            continue;
        }
        drawn += 1;
        let dx = (index % page.width()) as f32 - centre.0;
        let dy = (index / page.width()) as f32 - centre.1;
        let radius = (dx * dx + dy * dy).sqrt();
        assert!((9. ..=11.).contains(&radius), "{radius} at {index}");
    }
    assert!(drawn > 60, "{drawn}");
    assert!(!reached(&page, 19, 19));
}

/// An arc is the span it is given, not the whole circle: a half turn from
/// angle zero runs from +x round to +y and leaves the other two quadrants alone.
#[test]
fn an_arc_covers_only_the_quarter_it_spans() {
    let mut page = page();
    let centre = vector::Pos { x: 10., y: 10. };
    vector::arc(&mut page, centre, 5., 0., math::TAU / 2., WHITE, 1.);
    assert!(reached(&page, 30, 20), "the start of the arc");
    assert!(reached(&page, 19, 30), "the end of the arc");
    assert!(!reached(&page, 11, 19));
    assert!(!reached(&page, 19, 11));
}

#[test]
fn a_ring_is_its_own_arc_of_a_whole_turn() {
    let mut ring = page();
    vector::ring(&mut ring, vector::Pos { x: 20., y: 20. }, 3., WHITE, 1.);
    let mut arc = page();
    vector::arc(
        &mut arc,
        vector::Pos { x: 20., y: 20. },
        3.,
        0.,
        math::TAU,
        WHITE,
        1.,
    );
    assert_eq!(ring, arc);
}
