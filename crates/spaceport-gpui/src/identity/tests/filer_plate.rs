// ABOUTME: Pins Filer's plate geometry shape by shape: the drawing order, the stipple, the bevels, the object bank, the folded strip and the primitive bound.
// ABOUTME: Headless: every rect is the Atlas vintageArt i = 13 branch's own.
use super::*;

use super::filer::{
    TEXT_SIZE, fixture_shapes, has_rect, near, push_shape, rect_list, shape_bounds,
};
use crate::identity::filer;
use display::{Density, Style};
use spaceport_settings::Treatment;

/// The rects of the standard plate's shape list, for the plate pins.
fn plate_rects() -> Vec<(f32, f32, f32, f32, filer::Tone)> {
    let shapes = filer::plate_shapes(
        2,
        0,
        filer::SAMPLE_DETAIL,
        TEXT_SIZE,
        filer::PLATE_WIDTH,
        filer::PLATE_HEIGHT,
        0.,
    );
    rect_list(&shapes)
}

/// The four rails of one up-flavour Atlas `bevel` at `(x, y)` of `w × h` in
/// `fill`: its fill and its two rings, the outer one white over black and the
/// inner one `#dfdfdf` over `#808080`.
fn check_bevel(
    rects: &[(f32, f32, f32, f32, filer::Tone)],
    (x, y, width, height, fill): (f32, f32, f32, f32, filer::Tone),
) {
    let white = filer::Tone::Raw(filer::WHITE);
    let black = filer::Tone::Raw(filer::BLACK);
    let light = filer::Tone::Raw(filer::BEVEL_LIGHT);
    let grey = filer::Tone::Raw(filer::GREY);
    assert!(has_rect(rects, (x, y, width, height, fill)), "fill {x} {y}");
    for bar in [
        (x, y, width, 1., white),
        (x, y, 1., height, white),
        (x + width - 1., y, 1., height, black),
        (x, y + height - 1., width, 1., black),
    ] {
        assert!(
            has_rect(rects, (bar.0, bar.1, bar.2, bar.3, bar.4)),
            "outer rail {bar:?}"
        );
    }
    for bar in [
        (x + 1., y + 1., width - 2., 1., light),
        (x + 1., y + 1., 1., height - 2., light),
        (x + width - 2., y + 1., 1., height - 2., grey),
        (x + 1., y + height - 2., width - 2., 1., grey),
    ] {
        assert!(
            has_rect(rects, (bar.0, bar.1, bar.2, bar.3, bar.4)),
            "inner rail {bar:?}"
        );
    }
}

#[test]
fn the_filer_plate_pins_its_stone_field_edge_and_stipple() {
    // The Atlas `vintageArt` i = 13 branch at the standard plate: the stone
    // field, the stipple hidden under nothing, and the 1 px `K` plate edge.
    let rects = plate_rects();
    let stone = filer::Tone::Raw(filer::STONE);
    let ink = filer::Tone::Raw(filer::INK);
    let dark = filer::Tone::Raw(filer::STIP_DARK);
    let pale = filer::Tone::Raw(filer::STIP_PALE);
    assert!(has_rect(&rects, (0., 0., 377., 103., stone)));
    for bar in [
        (0., 0., 377., 1.),
        (0., 102., 377., 1.),
        (0., 0., 1., 103.),
        (376., 0., 1., 103.),
    ] {
        assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, ink)));
    }
    // One fixed dither sample per three surface pixels: every dot is a 1 px
    // square in one of the two branch inks, and none falls under the opaque
    // warm bar or white directory the painter lays over them.
    let dots: Vec<(f32, f32, filer::Tone)> = rects
        .iter()
        .filter(|&&(_, _, width, height, tone)| {
            width == 1. && height == 1. && (tone == dark || tone == pale)
        })
        .map(|&(x, y, _, _, tone)| (x, y, tone))
        .collect();
    assert!(!dots.is_empty());
    assert!(dots.len() < filer::stipple_count(377., 103.));
    for (x, y, _) in &dots {
        assert!((0. ..377.).contains(x) && (0. ..103.).contains(y));
        let under_bar = *x >= 2. && *x < 375. && *y >= 2. && *y < 26.;
        let under_panel = *x >= 3. && *x < 352. && *y >= 27. && *y < 100.;
        assert!(
            !under_bar && !under_panel,
            "a covered dot was painted at {x}, {y}"
        );
    }
    // The same seed always draws the same stipple.
    assert_eq!(
        plate_rects(),
        rects,
        "the plate's geometry changed between two draws"
    );
}

#[test]
fn the_plate_pins_its_warm_bar_its_four_buttons_and_their_glyphs() {
    // `bevel(2, 2, W − 4, 24, '#eece97')` and the four bevel buttons at
    // `[2, 25, W − 50, W − 26]` with their glyphs and xmark.
    let rects = plate_rects();
    let stone = filer::Tone::Raw(filer::STONE);
    let title = filer::Tone::Raw(filer::TITLE);
    let ink = filer::Tone::Raw(filer::INK);
    let paper = filer::Tone::Raw(filer::PAPER);
    check_bevel(&rects, (2., 2., 373., 24., title));
    for x in [2., 25., 327., 351.] {
        check_bevel(&rects, (x, 2., 23., 24., stone));
    }
    // The three square glyphs `edge(x + 5, 8, 12, 11, K)` with the pale
    // `rect(x + 6, 9, 8, 2, L)` bar inside.
    for x in [2., 327., 351.] {
        for bar in [
            (x + 5., 8., 12., 1.),
            (x + 5., 18., 12., 1.),
            (x + 5., 8., 1., 11.),
            (x + 16., 8., 1., 11.),
        ] {
            assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, ink)));
        }
        assert!(has_rect(&rects, (x + 6., 9., 8., 2., paper)));
    }
    // The close square at x = 25 carries no glyph box: it takes the
    // `xmark(32, 10)`, eight rows of two 2 × 1 dashes.
    assert!(!has_rect(&rects, (30., 8., 12., 1., ink)));
    for q in 0..8u8 {
        let row = 10. + f32::from(q);
        assert!(has_rect(&rects, (32. + f32::from(q), row, 2., 1., ink)));
        assert!(has_rect(&rects, (39. - f32::from(q), row, 2., 1., ink)));
    }
}

#[test]
fn the_plate_pins_its_white_directory_and_the_plants_edge() {
    // `rect(3, 27, W − 28, H − 30, L)` with its 1 px `K` edge: the interior is
    // lighter than its inset edge.
    let rects = plate_rects();
    let paper = filer::Tone::Raw(filer::PAPER);
    let ink = filer::Tone::Raw(filer::INK);
    assert!(has_rect(&rects, (3., 27., 349., 73., paper)));
    for bar in [
        (3., 27., 349., 1.),
        (3., 99., 349., 1.),
        (3., 27., 1., 73.),
        (351., 27., 1., 73.),
    ] {
        assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, ink)));
    }
    assert!(
        palette::tone(filer::PAPER) > palette::tone(filer::INK),
        "the directory's interior is lighter than its inset edge"
    );
}

#[test]
fn the_plate_pins_the_scroll_column_and_the_thumb_at_rest() {
    // The up bevel `bevel(354, 30, 21, 20, G)` with `arrow(364, 36, true)`, the
    // down bevel `bevel(354, 78, 21, 21, G)` with `arrow(364, 91, false)` and
    // the thumb `bevel(354, 54, 21, 18, G)` at rest.
    let rects = plate_rects();
    let stone = filer::Tone::Raw(filer::STONE);
    let ink = filer::Tone::Raw(filer::INK);
    check_bevel(&rects, (354., 30., 21., 20., stone));
    check_bevel(&rects, (354., 78., 21., 21., stone));
    check_bevel(&rects, (354., 54., 21., 18., stone));
    // The up arrow's five rows widen downward from its apex at (364, 36).
    for j in 0..=4u32 {
        let span = j as f32;
        assert!(has_rect(
            &rects,
            (364. - span, 36. + span, 2. * span + 1., 1., ink)
        ));
    }
    // The down arrow's five rows widen upward from its apex at (364, 91).
    for j in 0..=4u32 {
        let span = j as f32;
        assert!(has_rect(
            &rects,
            (364. - span, 91. - span, 2. * span + 1., 1., ink)
        ));
    }
}

#[test]
fn the_scroll_thumb_rides_its_track_and_only_it_moves() {
    // `bevel(354, 54 + round(3·sin(1.65·t)), 21, 18, G)`: the thumb visits seven
    // tops from 51 to 57 and rests at 54, inside the 50..78 track.
    let quarter = std::f64::consts::FRAC_PI_2 / filer::THUMB_RATE;
    let shapes = |elapsed: f64| {
        filer::plate_shapes(
            2,
            0,
            filer::SAMPLE_DETAIL,
            TEXT_SIZE,
            filer::PLATE_WIDTH,
            filer::PLATE_HEIGHT,
            elapsed,
        )
    };
    let rest = shapes(0.);
    let moved = shapes(quarter);
    assert_eq!(rest.len(), moved.len());
    let thumbs = |list: &[filer::Shape]| -> Vec<(f32, f32)> {
        rect_list(list)
            .iter()
            .filter(|&&(x, y, width, height, ink)| {
                x == 354.
                    && width == 21.
                    && height == 18.
                    && ink == filer::Tone::Raw(filer::STONE)
                    && (51. ..=57.).contains(&y)
            })
            .map(|&(_, y, ..)| (354., y))
            .collect()
    };
    assert_eq!(thumbs(&rest), vec![(354., 54.)]);
    assert_eq!(thumbs(&moved), vec![(354., 57.)]);
    // Every shape outside the thumb's own track band is the same at both
    // frames: only the thumb, its bevel rails included, moves.
    let in_track = |shape: &filer::Shape| -> bool {
        let (left, top, right, bottom) = shape_bounds(shape);
        left >= 353. && right <= 376. && top >= 50. && bottom <= 76.
    };
    let fixed = |list: &[filer::Shape]| -> Vec<filer::Shape> {
        list.iter()
            .filter(|shape| !in_track(shape))
            .cloned()
            .collect()
    };
    assert_eq!(
        fixed(&rest),
        fixed(&moved),
        "a shape outside the scroll thumb moved with the clock"
    );
}

#[test]
fn the_object_bank_pins_its_class_and_object() {
    // `program(46, 64, 2.6)` is the Atlas `desktopIcon` bank `B = 2`, whose
    // class is `kind = (2 + C) % 4` and whose object is `who = F`. The bank's
    // frames and rails are held to the graphic floor over the paper; its fills
    // stay raw.
    assert!(!filer::object_bank_uses_text_token());
    let shapes = filer::object_shapes(2, 0, 46., 64., 2.6);
    assert!(!shapes.is_empty());
    // Fixture 01's class is `C = 0`, so `kind = (2 + 0) % 4 = 2`: the program
    // class, and `F = 2` its pale envelope — a 20z × 14z white rectangle with
    // its 1.6z dark edge and its navy flap.
    let rects = rect_list(&shapes);
    assert!(has_rect(
        &rects,
        (
            46. - 26.,
            64. - 18.2,
            52.,
            36.4,
            filer::Tone::Raw(filer::WHITE)
        )
    ));
    assert!(has_rect(
        &rects,
        (
            46. - 26.,
            64. - 18.2,
            52.,
            4.16,
            filer::Tone::Held(filer::INK)
        )
    ));
    assert!(
        shapes
            .iter()
            .any(|shape| matches!(shape, filer::Shape::Polyline { .. })),
        "the envelope's navy flap is a polyline"
    );
}

#[test]
fn the_object_bank_draws_twenty_distinct_objects_inside_the_directory() {
    // All four classes draw four different objects for the same F, and the five
    // objects draw five different silhouettes for the same C.
    let mut classes = std::collections::BTreeSet::new();
    for cut in 0..4u8 {
        let mut bits = Vec::new();
        for shape in &filer::object_shapes(2, cut, 46., 64., 2.6) {
            push_shape(&mut bits, shape);
        }
        classes.insert(bits);
    }
    assert_eq!(classes.len(), 4, "the four classes repeat a silhouette");
    let mut objects = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        let mut bits = Vec::new();
        for shape in &filer::object_shapes(form, 0, 46., 64., 2.6) {
            push_shape(&mut bits, shape);
        }
        objects.insert(bits);
    }
    assert_eq!(objects.len(), 5, "the five objects repeat a silhouette");
    // The class shift: `C = 1` reaches the palm class `(2 + 1) % 4 = 3`, whose
    // `F = 1` object is the ruled palm square in the dark ink.
    let palm = filer::object_shapes(1, 1, 46., 64., 2.6);
    assert!(has_rect(
        &rect_list(&palm),
        (
            46. - 23.4,
            64. - 26.,
            46.8,
            52.,
            filer::Tone::Held(filer::INK)
        )
    ));
    // The program class `C = 0` brings the converter's stroked line, disc and
    // polyline with it: `F = 1` is the magnifier and `F = 2` the envelope.
    let magnifier = filer::object_shapes(1, 0, 46., 64., 2.6);
    assert!(
        magnifier
            .iter()
            .any(|shape| matches!(shape, filer::Shape::Disc { .. }))
    );
    assert!(
        magnifier
            .iter()
            .any(|shape| matches!(shape, filer::Shape::Line { .. }))
    );
    // The computer class `C = 2` draws four machine silhouettes, and the
    // diskette class `C = 3` its discs and rules.
    let computer = filer::object_shapes(0, 2, 46., 64., 2.6);
    assert!(!computer.is_empty());
    let diskette = filer::object_shapes(1, 3, 46., 64., 2.6);
    assert!(
        diskette
            .iter()
            .any(|shape| matches!(shape, filer::Shape::Disc { .. }))
    );
    let held = filer::object_shapes(2, 0, 46., 64., 2.6)
        .iter()
        .filter(|shape| {
            matches!(
                shape,
                filer::Shape::Rect {
                    ink: filer::Tone::Held(_),
                    ..
                }
            )
        })
        .count();
    assert!(held > 0, "the object's outlines are held over the paper");
    // Every object sits inside the white directory at the standard plate.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for shape in &filer::object_shapes(form, cut, 46., 64., 2.6) {
                let (left, top, right, bottom) = shape_bounds(shape);
                assert!(
                    left >= 3. && top >= 27. && right <= 352. && bottom <= 100.,
                    "object {form}/{cut} leaves the directory: {left}..{right}, {top}..{bottom}"
                );
            }
        }
    }
}

/// The rects of the folded strip at its preferred width and the 32 px Atlas
/// height.
fn tab_rects(width: f32, height: f32) -> Vec<(f32, f32, f32, f32, filer::Tone)> {
    rect_list(&filer::tab_shapes(width, height, filer::SAMPLE_DETAIL))
}

#[test]
fn the_folded_strip_pins_its_field_bar_bevels_and_depth_glyph() {
    let rects = tab_rects(filer::TAB.width, filer::TAB.height);
    let stone = filer::Tone::Raw(filer::STONE);
    let title = filer::Tone::Raw(filer::TITLE);
    let ink = filer::Tone::Raw(filer::INK);
    let paper = filer::Tone::Raw(filer::PAPER);
    // The stone field and the 1 px plate edge.
    assert!(has_rect(&rects, (0., 0., 148., 32., stone)));
    for bar in [
        (0., 0., 148., 1.),
        (0., 31., 148., 1.),
        (0., 0., 1., 32.),
        (147., 0., 1., 32.),
    ] {
        assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, ink)));
    }
    // The warm bar `bevel(4, 2, w − 8, 28, '#eece97')`, the leading 23 × 28
    // object bevel at the 4 px inset, and the trailing depth bevel
    // `bevel(121, 2, 23, 28, G)` with its `edge(126, 11, 12, 11, K)` glyph and
    // pale `rect(127, 12, 8, 2, L)` bar.
    check_bevel(&rects, (4., 2., 140., 28., title));
    check_bevel(&rects, (4., 2., 23., 28., stone));
    check_bevel(&rects, (121., 2., 23., 28., stone));
    for bar in [
        (126., 11., 12., 1.),
        (126., 21., 12., 1.),
        (126., 11., 1., 11.),
        (137., 11., 1., 11.),
    ] {
        assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, ink)));
    }
    assert!(has_rect(&rects, (127., 12., 8., 2., paper)));
    // The leading bevel carries no glyph: the repaint erases it and the object
    // stands alone in the box.
    assert!(!has_rect(&rects, (9., 11., 12., 1., ink)));
    // A squeezed tab draws no depth bevel at all.
    let narrow = tab_rects(130., filer::TAB.height);
    assert!(narrow.len() < rects.len());
    check_bevel(&narrow, (4., 2., 122., 28., title));
    assert!(
        !narrow
            .iter()
            .any(|&(x, _, _, _, tone)| x == 103. && tone == stone),
        "the squeezed tab keeps only its leading bevel"
    );
}

#[test]
fn the_folded_strip_draws_the_grown_height_and_the_centred_glyph() {
    // At 44 px the warm bar, both bevels and the depth glyph follow the
    // measured height; the object box carries the same bank-2 object centred.
    let rects = tab_rects(filer::TAB.width, 44.);
    let stone = filer::Tone::Raw(filer::STONE);
    let title = filer::Tone::Raw(filer::TITLE);
    let ink = filer::Tone::Raw(filer::INK);
    check_bevel(&rects, (4., 2., 140., 40., title));
    check_bevel(&rects, (4., 2., 23., 40., stone));
    check_bevel(&rects, (121., 2., 23., 40., stone));
    // The glyph centres in the grown bevel: 17, not the 32 px strip's 11.
    assert!(has_rect(&rects, (126., 17., 12., 1., ink)));
    assert!(has_rect(&rects, (126., 27., 12., 1., ink)));
    assert!(has_rect(
        &rects,
        (127., 18., 8., 2., filer::Tone::Raw(filer::PAPER))
    ));
    // The strip's stipple never lands under the opaque warm bar.
    let dark = filer::Tone::Raw(filer::STIP_DARK);
    let pale = filer::Tone::Raw(filer::STIP_PALE);
    for &(x, y, width, height, tone) in &rects {
        if width == 1. && height == 1. && (tone == dark || tone == pale) {
            assert!(
                !((4. ..144.).contains(&x) && (2. ..42.).contains(&y)),
                "a covered dot was painted at {x}, {y}"
            );
        }
    }
}

#[test]
fn the_folded_object_bevel_carries_the_object_at_ninety_one_percent() {
    // `program(13, 16, .91)`: the same bank-2 object at the mini's 0.91× scale,
    // centred in the 23 × 28 bevel box.
    let icon = filer::tab_icon_shapes(2, 0, filer::TAB.height);
    assert!(!icon.is_empty());
    for shape in &icon {
        let (left, top, right, bottom) = shape_bounds(shape);
        assert!(
            left >= -0.01 && top >= -0.01 && right <= 23.01 && bottom <= 28.01,
            "the mini object leaves its bevel: {left}..{right}, {top}..{bottom}"
        );
    }
    // The envelope sits on the bevel's centre: its 20z × 14z white body centred
    // at the bevel-local `(11.5, 14)`, which is the Atlas mini's
    // `program(13, 16, .91)` at window y = 16.
    let envelope = rect_list(&icon);
    assert!(
        has_rect(
            &envelope,
            (
                11.5 - 9.1,
                14. - 6.37,
                18.2,
                12.74,
                filer::Tone::Raw(filer::WHITE)
            )
        ),
        "the object does not sit on the bevel's centre: {envelope:?}"
    );
    assert_eq!(
        filer::tab_mark_box(filer::TAB.height).1 + filer::tab_object_centre(filer::TAB.height).1,
        filer::MINI_OBJECT.1
    );
    // The grown tab re-centres its object on the taller bevel: the 40 px bevel
    // at 44 puts the envelope's centre at y = 20, not at 14 or 22.
    let grown = filer::tab_icon_shapes(2, 0, 44.);
    let upright = filer::tab_icon_shapes(2, 0, filer::TAB.height);
    assert_ne!(grown, upright, "the grown tab re-centres its object");
    assert!(near(filer::tab_object_centre(44.), (11.5, 20.)));
    assert!(has_rect(
        &rect_list(&grown),
        (
            11.5 - 9.1,
            20. - 6.37,
            18.2,
            12.74,
            filer::Tone::Raw(filer::WHITE)
        )
    ));
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded = max_expanded.max(filer::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(filer::primitive_count(form, cut, Density::Tab));
        }
    }
    assert!(
        max_expanded <= filer::MAX_PRIMITIVES,
        "the published bound is the largest expanded plate: {max_expanded} > {}",
        filer::MAX_PRIMITIVES
    );
    assert!(max_tab <= max_expanded);
    let pinned = filer::primitive_count(2, 0, Density::Expanded);
    assert!(pinned <= filer::MAX_PRIMITIVES);
    assert!(fixture_shapes().len() <= filer::MAX_PRIMITIVES);
}

#[test]
fn filer_is_style_forty_nine_and_pins_the_sibling_fallbacks() {
    // Treatment 49 is Filer; 48 is Green Desk, 47 is Border Load, 46 is Ready,
    // 50 is One Bit, 51 keeps Callsign until D5.51, and 36 is WindowShade.
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::new(51).unwrap()), Style::Callsign);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}

#[test]
fn the_filer_plate_grows_at_two_hundred_percent_text() {
    // At 200% text the warm bar grows by half its header line's growth and the
    // white directory follows it down; the shape list grows its panel and its
    // bar with them while every x lead stays the Atlas's.
    let big = TEXT_SIZE * 2.;
    let tall = filer::plate_height(big);
    assert!(tall > filer::PLATE_HEIGHT);
    let shapes = filer::plate_shapes(
        2,
        0,
        filer::SAMPLE_DETAIL,
        big,
        filer::PLATE_WIDTH,
        tall,
        0.,
    );
    let rects = rect_list(&shapes);
    let title = filer::Tone::Raw(filer::TITLE);
    let paper = filer::Tone::Raw(filer::PAPER);
    // The field and the edge span the grown plate.
    assert!(has_rect(
        &rects,
        (0., 0., 377., tall, filer::Tone::Raw(filer::STONE))
    ));
    check_bevel(&rects, (2., 2., 373., 39., title));
    assert!(has_rect(
        &rects,
        (3., 42., 349., filer::panel_height(big), paper)
    ));
    // The object follows the directory's top and keeps its 2.6× cells.
    assert!(has_rect(
        &rects,
        (
            46. - 26.,
            79. - 18.2,
            52.,
            36.4,
            filer::Tone::Raw(filer::WHITE)
        )
    ));
    // The scroll column stays at its Atlas coordinates at every height.
    let stone = filer::Tone::Raw(filer::STONE);
    check_bevel(&rects, (354., 30., 21., 20., stone));
    check_bevel(&rects, (354., 78., 21., 21., stone));
}
