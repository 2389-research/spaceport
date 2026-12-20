//! The channel order the handoff hands the window, before GPUI's own swizzle,
//! and the sample each treatment is resampled by.

use super::*;
use crate::about::render::Surface;

/// A red pixel: the colour a channel-order test can watch move.
const RED: [u8; 4] = [0xff, 0x00, 0x00, 0xff];
/// A blue pixel.
const BLUE: [u8; 4] = [0x00, 0x00, 0xff, 0xff];

/// A one-row surface with `patches` painted left to right, one pixel each.
fn patches(patches: &[[u8; 4]]) -> Surface {
    let mut surface = Surface::filled(patches.len(), 1, [0, 0, 0, 0]);
    for (x, patch) in patches.iter().enumerate() {
        *surface
            .pixel_mut(x as i32, 0)
            .expect("the surface holds the patch") = *patch;
    }
    surface
}

/// A destination `width` by one pixel.
fn row(width: u32) -> Destination {
    Destination::bounded(width, 1).expect("a row holds pixels")
}

#[test]
fn the_window_is_handed_bgra() {
    // A known red patch and a known blue one, asserted in the bytes the texture
    // takes rather than eyeballed on a screen: red leads with two channels that
    // are not its own, because blue is the byte GPUI reads first.
    let surface = patches(&[RED, BLUE]);
    assert_eq!(surface.pixels()[0], RED, "the raster holds RGBA");
    for filter in [draw::Filter::Filtered, draw::Filter::Nearest] {
        let picture = draw::resample(&surface, row(2), filter).expect("the picture holds its box");
        assert_eq!(
            &picture.as_raw()[0..4],
            &[0x00, 0x00, 0xff, 0xff],
            "{filter:?}"
        );
        assert_eq!(
            &picture.as_raw()[4..8],
            &[0xff, 0x00, 0x00, 0xff],
            "{filter:?}"
        );
    }
}

#[test]
fn pixel_is_pre_scaled_by_the_nearest_sample() {
    // Two pixels grown to four stay two blocks: a Pixel treatment is not
    // filtered into something it is not.
    let surface = patches(&[RED, BLUE]);
    let picture =
        draw::resample(&surface, row(4), draw::Filter::Nearest).expect("the picture holds its box");
    assert_eq!(
        picture.as_raw(),
        &[
            0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0x00,
            0x00, 0xff,
        ]
    );
}

#[test]
fn vector_is_reduced_by_the_samples_a_texel_covers() {
    // Four pixels reduced to one: the two halves average.
    let surface = patches(&[RED, RED, BLUE, BLUE]);
    let picture = draw::resample(&surface, row(1), draw::Filter::Filtered)
        .expect("the picture holds its box");
    assert_eq!(&picture.as_raw()[0..4], &[0x80, 0x00, 0x80, 0xff]);
}

#[test]
fn a_texel_keeps_the_picture_opaque_whatever_it_averaged() {
    let mut surface = Surface::filled(3, 3, [0x10, 0x20, 0x30, 0xff]);
    *surface.pixel_mut(1, 1).expect("the centre is on it") = [0xe0, 0xd0, 0xc0, 0x00];
    for destination in [row(1), row(2), row(7)] {
        for filter in [draw::Filter::Filtered, draw::Filter::Nearest] {
            let picture =
                draw::resample(&surface, destination, filter).expect("the picture holds its box");
            assert!(
                picture.as_raw().chunks(4).all(|texel| texel[3] == 0xff),
                "{filter:?} at {}: a frame is opaque",
                destination.width
            );
        }
    }
}

#[test]
fn the_taps_of_a_fractional_scale_sum_to_one() {
    for (source, destination) in [(1600, 766), (480, 1000), (3, 2), (5, 7), (1, 1)] {
        for taps in draw::taps(source, destination) {
            let total: f32 = taps.iter().map(|(_, weight)| weight).sum();
            assert!(
                (total - 1.).abs() < 1e-5,
                "{source} to {destination}: weights sum to {total}"
            );
            assert!(taps.iter().all(|(sample, _)| *sample < source));
        }
    }
}
