//! The Pixel plate: the stencil expanded and outlined, the mask kept between
//! frames, and the chrome the scene draws over it. The sample counts here are
//! the ones the dev kit's own C measures for the same stencil.

use super::*;
use crate::about::render::mask;

/// A Pixel page at the kit's night ground.
fn page() -> Surface {
    Surface::filled(pixel::WIDTH, pixel::HEIGHT, [0x17, 0x14, 0x18, 0xff])
}

/// How many samples of the plate hold each role.
#[derive(Default)]
struct Measured {
    clear: usize,
    edge: usize,
    face: usize,
    outline: usize,
    rim: usize,
}

fn measured(mask: &mask::Mask) -> Measured {
    let mut measured = Measured::default();
    for y in 0..mask::HEIGHT as i32 {
        for x in 0..mask::WIDTH as i32 {
            match mask.sample(x, y) {
                mask::Sample::Clear => measured.clear += 1,
                mask::Sample::Edge => measured.edge += 1,
                mask::Sample::Face => measured.face += 1,
                mask::Sample::Outline => measured.outline += 1,
                mask::Sample::Rim => measured.rim += 1,
            }
        }
    }
    measured
}

/// The plate, its three outlines and the clear ground measure what disk.c
/// measures over the same 420 × 60 samples: 7,746 raised, and 2,415 / 1,963 /
/// 1,353 reaching out one, two and three samples.
#[test]
fn the_stencil_expands_to_the_plates_the_kit_measures() {
    let mut cache = mask::Cache::new(&mask::ARTWORK);
    let (plate, rebuilt) = cache.mask(&mask::ARTWORK);
    assert_eq!(rebuilt, mask::Rebuild::Reused);
    let measured = measured(plate);
    assert_eq!(measured.face, 7746);
    assert_eq!(measured.edge, 2415);
    assert_eq!(measured.rim, 1963);
    assert_eq!(measured.outline, 1353);
    assert_eq!(measured.clear, 11723);
    let total = measured.clear + measured.edge + measured.face + measured.outline + measured.rim;
    assert_eq!(total, mask::WIDTH * mask::HEIGHT);
}

/// The mask is measured once for the artwork and reused frame after frame,
/// until the artwork itself changes.
#[test]
fn the_mask_is_built_once_until_the_artwork_changes() {
    let mut cache = mask::Cache::new(&mask::ARTWORK);
    let mut surface = page();
    assert_eq!(
        mask::draw(&mut surface, &mut cache, &mask::ARTWORK, 0, 0.),
        mask::Rebuild::Reused
    );
    let first = surface.pixels().to_vec();
    assert_eq!(
        mask::draw(&mut surface, &mut cache, &mask::ARTWORK, 0, 0.),
        mask::Rebuild::Reused
    );
    assert_eq!(
        surface.pixels(),
        first,
        "an unchanged frame moved the plate"
    );

    let mut changed = mask::ARTWORK;
    changed[4][3] ^= 0x06;
    let mut other = page();
    assert_eq!(
        mask::draw(&mut other, &mut cache, &changed, 0, 0.),
        mask::Rebuild::Rebuilt
    );
    assert_ne!(other.pixels(), first, "new artwork drew the old mask");
}

/// The plate is drawn at the scene's base row, its left edge 34 samples in, and
/// nothing reaches past the rectangle it and its glints span.
#[test]
fn the_plate_lands_at_the_scenes_base_row() {
    let mut cache = mask::Cache::new(&mask::ARTWORK);
    let mut surface = page();
    mask::draw(&mut surface, &mut cache, &mask::ARTWORK, 0, 0.);
    let ground = page().pixels()[0];
    let drawn: Vec<(usize, usize)> = surface
        .pixels()
        .iter()
        .enumerate()
        .filter(|(_, pixel)| **pixel != ground)
        .map(|(at, _)| (at % surface.width(), at / surface.width()))
        .collect();
    assert!(drawn.len() > 6000, "{} samples drawn", drawn.len());
    // Scene 0's base row is 90: the plate's own samples start three rows down
    // and three columns in, and the glints reach ten either way.
    for (x, y) in drawn {
        assert!((24..470).contains(&x), "x {x}");
        assert!((80..167).contains(&y), "y {y}");
    }
}

/// Deep Packet's plate sits at its own base row (182), so a plate drawn for
/// scene 7 lands lower on the surface than scene 0's did.
#[test]
fn deep_packets_plate_lands_at_its_own_base_row() {
    let mut cache = mask::Cache::new(&mask::ARTWORK);
    let mut surface = page();
    mask::draw(&mut surface, &mut cache, &mask::ARTWORK, 7, 0.);
    let ground = page().pixels()[0];
    let drawn: Vec<(usize, usize)> = surface
        .pixels()
        .iter()
        .enumerate()
        .filter(|(_, pixel)| **pixel != ground)
        .map(|(at, _)| (at % surface.width(), at / surface.width()))
        .collect();
    assert!(drawn.len() > 6000, "{} samples drawn", drawn.len());
    for (x, y) in drawn {
        assert!((24..470).contains(&x), "x {x}");
        assert!((172..259).contains(&y), "y {y}");
    }
}

/// The chrome band, the sweeping highlight and the seven glints all move with
/// the clock, so two instants are two drawings of one plate.
#[test]
fn the_plate_changes_with_the_clock() {
    let mut cache = mask::Cache::new(&mask::ARTWORK);
    let mut now = page();
    let mut later = page();
    mask::draw(&mut now, &mut cache, &mask::ARTWORK, 3, 0.);
    mask::draw(&mut later, &mut cache, &mask::ARTWORK, 3, 1.7);
    assert_ne!(now.pixels(), later.pixels());
    // A scene past the table draws the first one rather than running off it.
    let mut past = page();
    let mut first = page();
    mask::draw(&mut past, &mut cache, &mask::ARTWORK, 10, 0.);
    mask::draw(&mut first, &mut cache, &mask::ARTWORK, 0, 0.);
    assert_eq!(past.pixels(), first.pixels());
}
