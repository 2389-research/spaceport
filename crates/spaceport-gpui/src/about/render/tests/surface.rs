//! The surface both rasters paint on: its byte order, its bounds, and the one
//! blend that lays a colour over what is already there.

use super::*;
use crate::about::render::{pixel, vector};

const RED: Rgba = [0xff, 0x00, 0x00, 0xff];
const BLUE: Rgba = [0x00, 0x00, 0xff, 0xff];

/// A pixel is red, green, blue, alpha in that order — the order the stage is
/// uploaded in, before any GPUI swizzle — so a red patch and a blue patch come
/// out as themselves and never as each other.
#[test]
fn a_pixel_is_red_green_blue_alpha() {
    let mut page = Surface::filled(4, 1, [0, 0, 0, 0xff]);
    pixel::rect(&mut page, 0, 0, 2, 1, RED);
    pixel::rect(&mut page, 2, 0, 2, 1, BLUE);
    assert_eq!(
        page.pixels(),
        [
            [0xff, 0x00, 0x00, 0xff],
            [0xff, 0x00, 0x00, 0xff],
            [0x00, 0x00, 0xff, 0xff],
            [0x00, 0x00, 0xff, 0xff]
        ]
    );

    let mut page = Surface::filled(2, 2, [0, 0, 0, 0xff]);
    vector::px(&mut page, 0, 0, RED, 1.);
    vector::px(&mut page, 1, 0, BLUE, 1.);
    assert_eq!(page.pixels()[0], RED);
    assert_eq!(page.pixels()[1], BLUE);
}

#[test]
fn a_surface_holds_one_pixel_a_column() {
    let page = Surface::filled(3, 2, [0x11, 0x22, 0x33, 0xff]);
    assert_eq!(page.width(), 3);
    assert_eq!(page.height(), 2);
    assert_eq!(page.pixels().len(), 6);
    assert!(
        page.pixels()
            .iter()
            .all(|pixel| *pixel == [0x11, 0x22, 0x33, 0xff])
    );
}

/// A signed point is clipped before an index into the surface is formed, so a
/// point one row past the right edge is not the pixel at the start of the next
/// one, and a point below the floor is not the end of the surface.
#[test]
fn a_signed_point_is_clipped_before_it_is_indexed() {
    let mut page = Surface::filled(3, 2, [0, 0, 0, 0xff]);
    assert!(page.pixel_mut(3, 0).is_none());
    assert!(page.pixel_mut(0, 2).is_none());
    assert!(page.pixel_mut(-1, 0).is_none());
    assert!(page.pixel_mut(0, -1).is_none());
    assert!(page.pixel_mut(i32::MIN, i32::MAX).is_none());
    page.blend_at(3, 0, RED, 1.);
    page.blend_at(0, 2, RED, 1.);
    page.blend_at(-1, -1, RED, 1.);
    assert!(page.pixels().iter().all(|pixel| *pixel == [0, 0, 0, 0xff]));
}

/// The blend is on the destination in draw order: the weight is clamped to
/// 0..1 and scaled to 0..256, so nothing is written brighter or darker than the
/// two colours it is mixed from.
#[test]
fn a_blend_runs_between_the_two_colours() {
    let black = [0x00, 0x00, 0x00, 0xff];
    let white = [0xff, 0xff, 0xff, 0xff];
    assert_eq!(blend(black, white, 0.), black);
    assert_eq!(blend(black, white, -1.), black);
    assert_eq!(blend(black, white, 1.), white);
    assert_eq!(blend(black, white, 2.), white);
    assert_eq!(blend(black, white, 0.5), [0x7f, 0x7f, 0x7f, 0xff]);
    // Every channel is mixed on its own, and alpha stays opaque.
    assert_eq!(
        blend([0x10, 0x20, 0x30, 0xff], [0xf0, 0xe0, 0xd0, 0x00], 0.5),
        [0x80, 0x80, 0x80, 0xff]
    );
}

/// A pixel written at no weight still reaches the surface, so a drawing can be
/// told apart from one that never arrived.
#[test]
fn a_pixel_reached_at_no_weight_is_still_written() {
    let mut page = Surface::filled(1, 1, [0, 0, 0, 0]);
    page.blend_at(0, 0, RED, 0.);
    assert_eq!(page.pixels()[0], [0, 0, 0, 0xff]);
}
