//! The ticker: one shaped strip, moved past as one image, each column lifted by
//! its own sine.

use super::*;
use crate::about::render::ticker;

/// A line shaped into the strip's sixteen rows: one white sample in every
/// column of row 5.
fn strip(width: usize) -> Surface {
    let mut strip = Surface::filled(width, ticker::STRIP_HEIGHT, [0, 0, 0, 0]);
    for x in 0..width {
        pixel::dot(&mut strip, x as i32, 5, [0xff, 0xff, 0xff, 0xff]);
    }
    strip
}

fn ticker(width: usize) -> ticker::Ticker {
    match ticker::Ticker::new(strip(width)) {
        Some(ticker) => ticker,
        None => panic!("a strip of the ticker's own height was refused"),
    }
}

#[test]
fn a_column_rides_the_sine_of_its_place() {
    // `3 + round(3 sin(.038x + 3t))`: the middle row at the line's start, and
    // the crest and trough either side of it.
    assert_eq!(ticker::lift(0, 0.), 3);
    assert_eq!(ticker::lift(5, 0.), 4);
    assert_eq!(ticker::lift(10, 0.5), 6);
    assert_eq!(ticker::lift(100, 0.), 1);
}

#[test]
fn the_source_moves_at_forty_six_columns_a_second() {
    let ticker = ticker(100);
    assert_eq!(ticker.source(0, 0.), 0);
    assert_eq!(ticker.source(0, 1.), 46);
    assert_eq!(ticker.source(60, 1.), 6);
    assert_eq!(ticker.source(10, 0.5), 33);
}

/// The shaped line is kept: a frame moves it and never shapes it again.
#[test]
fn the_shaped_strip_is_kept_across_frames() {
    let ticker = ticker(64);
    let shaped = ticker.strip().clone();
    let _ = ticker.image(480, 0.);
    let _ = ticker.image(480, 1.7);
    assert_eq!(ticker.strip(), &shaped);
}

/// A strip of another height is not a ticker.
#[test]
fn a_strip_of_another_height_is_refused() {
    let strip = Surface::filled(64, ticker::STRIP_HEIGHT - 1, [0, 0, 0, 0]);
    assert!(ticker::Ticker::new(strip.clone()).is_none());
}

/// A column of the image is the strip's own column, placed at that column's
/// lift.
#[test]
fn a_column_carries_the_strip_at_its_lift() {
    let ticker = ticker(64);
    let image = ticker.image(480, 0.7);
    assert_eq!(image.width(), 480);
    assert_eq!(image.height(), ticker::HEIGHT);
    for x in 0..image.width() {
        let row = 5 + ticker::lift(x, 0.7);
        assert_eq!(
            image.pixels()[row as usize * image.width() + x],
            [0xff, 0xff, 0xff, 0xff],
            "column {x}"
        );
    }
}

/// One image, however far the line has scrolled: a frame draws as many samples
/// at every instant, and only where they sit changes.
#[test]
fn the_ticker_is_one_image_however_far_it_scrolled() {
    let ticker = ticker(64);
    let mut drawn = Vec::new();
    for t in [0., 0.35, 1.7, 4.2] {
        let image = ticker.image(480, t);
        assert_eq!(image.width(), 480);
        assert_eq!(image.height(), ticker::HEIGHT);
        let samples: Vec<(usize, usize)> = image
            .pixels()
            .iter()
            .enumerate()
            .filter(|(_, pixel)| pixel[3] == 0xff)
            .map(|(at, _)| (at % image.width(), at / image.width()))
            .collect();
        // One sample for each of the image's columns, and no text element a
        // column: the count is the image's, not the line's.
        assert_eq!(samples.len(), image.width());
        drawn.push(samples);
    }
    assert_ne!(drawn[0], drawn[1], "the ticker did not move");
    assert_ne!(drawn[1], drawn[3]);
}
