// ABOUTME: Pins Green Desk's plate geometry shape by shape: the drawing order, the object bank, the folded strip and the primitive bound.
// ABOUTME: Headless: every rect is the Atlas vintageArt i = 12 branch's own.
use super::*;

use super::greendesk::{
    TEXT_SIZE, fixture_shapes, has_rect, near, push_shape, rect_list, shape_bounds,
};
use crate::identity::greendesk;
use display::{Density, Style};
use measure::Rect;
use spaceport_settings::Treatment;

#[test]
fn the_greendesk_plate_grows_at_two_hundred_percent_text() {
    // At 200% text the plate grows: the rule, the head, the divider, the track
    // and the band tops follow their lines while every x lead stays the Atlas's.
    let big = TEXT_SIZE * 2.;
    assert_eq!(greendesk::bitmap_unit(big), 4.);
    assert_eq!(greendesk::row_height(big), 28.);
    assert_eq!(greendesk::rule_top(big), 38.);
    assert_eq!(greendesk::head_height(big), 35.);
    assert_eq!(greendesk::band_top(big), 52.5);
    assert_eq!(greendesk::object_centre_y(big), 75.);
    assert_eq!(greendesk::host_top(big), 55.);
    assert_eq!(greendesk::disk_top(big), 120.);
    assert_eq!(greendesk::light_top(big), 145.);
    assert_eq!(greendesk::content_bottom(big), 148.);
    assert_eq!(greendesk::window_height(big), 156.);
    assert_eq!(greendesk::plate_height(big), 164.);
    assert!(greendesk::plate_height(big) > greendesk::PLATE_HEIGHT);
    assert_eq!(greendesk::plate_height(14.), greendesk::PLATE_HEIGHT);
    assert_eq!(greendesk::divider_top(big), 39.);
    assert_eq!(greendesk::track_top(big), 40.);
    assert_eq!(greendesk::track_height(big), 115.);
    assert_eq!(greendesk::thumb_top(big), 54.);
}

/// The rects of the standard plate's shape list, for the window and track
/// pins.
fn plate_rects() -> Vec<(f32, f32, f32, f32, greendesk::Tone)> {
    let shapes = greendesk::plate_shapes(
        4,
        0,
        TEXT_SIZE,
        greendesk::PLATE_WIDTH,
        greendesk::PLATE_HEIGHT,
        0.,
    );
    rect_list(&shapes)
}

/// One gadget's pale square, its 1 px edge and its inner 11 × 11 edge at x.
fn check_gadget(rects: &[(f32, f32, f32, f32, greendesk::Tone)], x: f32) {
    let black = greendesk::Tone::Raw(greendesk::BLACK);
    assert!(has_rect(
        rects,
        (x, 2., 21., 22., greendesk::Tone::Raw(greendesk::PAPER))
    ));
    for bar in [
        (x, 2., 21., 1.),
        (x, 23., 21., 1.),
        (x, 2., 1., 22.),
        (x + 20., 2., 1., 22.),
    ] {
        assert!(has_rect(rects, (bar.0, bar.1, bar.2, bar.3, black)));
    }
    for bar in [
        (x + 5., 7., 11., 2.),
        (x + 5., 16., 11., 2.),
        (x + 5., 7., 2., 11.),
        (x + 14., 7., 2., 11.),
    ] {
        assert!(has_rect(rects, (bar.0, bar.1, bar.2, bar.3, black)));
    }
}

#[test]
fn the_plate_pins_the_window_its_hatch_clearing_and_gadgets() {
    // The Atlas `vintageArt` i = 12 branch, shape by shape, at the standard
    // plate: the desktop dye, the file window and its 2 px edge, the 11 hatch
    // rows, the clearing and both square gadgets.
    let rects = plate_rects();
    let black = greendesk::Tone::Raw(greendesk::BLACK);
    assert!(has_rect(
        &rects,
        (0., 0., 361., 108., greendesk::Tone::Raw(greendesk::DESK))
    ));
    assert!(has_rect(
        &rects,
        (0., 0., 352., 100., greendesk::Tone::Raw(greendesk::PAPER))
    ));
    // The window's 2 px black edge: four 2-unit bars.
    for bar in [
        (0., 0., 352., 2.),
        (0., 98., 352., 2.),
        (0., 0., 2., 100.),
        (350., 0., 2., 100.),
    ] {
        assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, black)));
    }
    // The hatch `hatch(2, 3, 348, 21, Z)`: 1 px rows at y = 3, 5, …, 23.
    let hatch: Vec<f32> = rects
        .iter()
        .filter(|&&(x, y, width, height, ink)| {
            x == 2. && width == 348. && height == 1. && ink == black && (3. ..24.).contains(&y)
        })
        .map(|&(_, y, ..)| y)
        .collect();
    assert_eq!(hatch.len(), 11, "eleven hatch rows: {hatch:?}");
    assert_eq!(hatch[0], 3.);
    assert_eq!(hatch[10], 23.);
    // The clearing `rect(w / 2 − 78, 3, 156, 21, L)`.
    assert!(has_rect(
        &rects,
        (98., 3., 156., 21., greendesk::Tone::Raw(greendesk::PAPER))
    ));
    // The two square gadgets at x = 1 and x = 330.
    check_gadget(&rects, 1.);
    check_gadget(&rects, 330.);
}

#[test]
fn the_plate_pins_the_rule_divider_track_thumb_and_drive_light() {
    // The rule, the divider, the stippled track, the pale thumb and the drive
    // light at rest.
    let rects = plate_rects();
    let black = greendesk::Tone::Raw(greendesk::BLACK);
    assert!(has_rect(&rects, (0., 24., 352., 2., black)));
    assert!(has_rect(
        &rects,
        (331., 25., 2., 75., greendesk::Tone::Raw(greendesk::INK))
    ));
    // The thumb `rect(333, 40, 17, 25, L)` and its 1 px edge.
    assert!(has_rect(
        &rects,
        (333., 40., 17., 25., greendesk::Tone::Raw(greendesk::PAPER))
    ));
    for bar in [(333., 40., 17., 1.), (333., 64., 17., 1.)] {
        assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, black)));
    }
    // The stippled track `stip(333, 26, 17, 73, Z)`: every other 1 px dot, so
    // 9 dots on each even row and 8 on each odd one — 621 in all.
    let stipple: Vec<(f32, f32)> = rects
        .iter()
        .filter(|&&(x, y, width, height, ink)| {
            (333. ..=349.).contains(&x)
                && (26. ..=98.).contains(&y)
                && width == 1.
                && height == 1.
                && ink == black
        })
        .map(|&(x, y, ..)| (x, y))
        .collect();
    assert!(stipple.contains(&(333., 26.)), "the track's first dot");
    assert!(
        !stipple.contains(&(334., 26.)),
        "the dot beside it is stip's blank"
    );
    assert!(
        stipple.contains(&(334., 27.)),
        "the dot below it is the next painted one"
    );
    assert!(stipple.contains(&(349., 98.)), "the track's last dot");
    assert_eq!(stipple.len(), 621, "the 17 × 73 field's painted dots");
    // The drive light at rest: `rect(28, 89, 6, 3, K)`.
    assert!(has_rect(
        &rects,
        (28., 89., 6., 3., greendesk::Tone::Raw(greendesk::INK))
    ));
}

#[test]
fn the_drive_light_pins_its_five_positions_and_only_it_moves() {
    // `rect(28 + floor(t · 6) % 5 · 5, 89, 6, 3, K)`: the light visits five
    // positions six times a second and rests at x = 28.
    assert_eq!(greendesk::light_x(0.), 28.);
    assert_eq!(greendesk::light_x(0.1), 28.);
    assert_eq!(greendesk::light_x(1. / 6.), 33.);
    assert_eq!(greendesk::light_x(2. / 6.), 38.);
    assert_eq!(greendesk::light_x(3. / 6.), 43.);
    assert_eq!(greendesk::light_x(4. / 6.), 48.);
    assert_eq!(greendesk::light_x(5. / 6.), 28.);
    assert_eq!(greendesk::light_x(1.), 33.);
    // A second and a half runs nine steps past the rest frame: 9 % 5 = 4.
    assert_eq!(greendesk::light_x(1.5), 48.);
    let shapes = |elapsed: f64| {
        greendesk::plate_shapes(
            4,
            0,
            TEXT_SIZE,
            greendesk::PLATE_WIDTH,
            greendesk::PLATE_HEIGHT,
            elapsed,
        )
    };
    let rest = shapes(0.);
    let moved = shapes(2. / 6.);
    assert_eq!(rest.len(), moved.len());
    let lights = |list: &[greendesk::Shape]| -> Vec<(f32, f32)> {
        rect_list(list)
            .iter()
            .filter(|&&(_, y, width, height, ink)| {
                y == 89.
                    && width == 6.
                    && height == 3.
                    && ink == greendesk::Tone::Raw(greendesk::INK)
            })
            .map(|&(x, ..)| (x, 89.))
            .collect()
    };
    assert_eq!(lights(&rest), vec![(28., 89.)]);
    assert_eq!(lights(&moved), vec![(38., 89.)]);
    let fixed = |list: &[greendesk::Shape]| -> Vec<greendesk::Shape> {
        list.iter()
            .filter(|shape| {
                !matches!(
                    shape,
                    greendesk::Shape::Rect {
                        y,
                        width,
                        height,
                        ink: greendesk::Tone::Raw(greendesk::INK),
                        ..
                    } if *y == 89. && *width == 6. && *height == 3.
                )
            })
            .cloned()
            .collect()
    };
    assert_eq!(
        fixed(&rest),
        fixed(&moved),
        "a shape outside the drive light moved with the clock"
    );
    assert_eq!(greendesk::clock(false, Density::Expanded), 0.);
    assert_eq!(greendesk::clock(true, Density::Tab), 0.);
}

#[test]
fn the_object_bank_pins_its_class_and_object() {
    // `diskette(41, 61, 2.25)` = `desktopIcon(1, …)`: `kind = (1 + C) % 4` picks
    // the class and `who = F` the object. The bank's frames and stipples are
    // held to the graphic floor over the paper; its fills stay raw.
    assert!(!greendesk::object_bank_uses_text_token());
    let shapes = greendesk::object_shapes(4, 0, 41., 61., 2.25);
    assert!(!shapes.is_empty());
    // Fixture 01's object is the twin-reel cartridge (the diskette bank's F = 4):
    // its dark body `rect(x − 11z, y − 7z, 22z, 14z, K)`, its two pale reels at
    // `±5z` with radius `3.3z`, and its grey base.
    let rects = rect_list(&shapes);
    assert!(has_rect(
        &rects,
        (
            41. - 24.75,
            61. - 15.75,
            49.5,
            31.5,
            greendesk::Tone::Held(greendesk::INK)
        )
    ));
    assert!(has_rect(
        &rects,
        (
            41. - 18.,
            61. + 11.25,
            36.,
            4.5,
            greendesk::Tone::Raw(0x0080_8080)
        )
    ));
    let discs: Vec<(f32, f32, f32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            greendesk::Shape::Disc { centre, radius, .. } => Some((centre.0, centre.1, *radius)),
            _ => None,
        })
        .collect();
    assert_eq!(discs.len(), 2);
    assert!(near((discs[0].0, discs[0].1), (41. - 11.25, 61.)));
    assert!(near((discs[1].0, discs[1].1), (41. + 11.25, 61.)));
    assert!((discs[0].2 - 3.3 * 2.25).abs() < 1e-4);
    // The four classes draw four different objects for the same F, and the
    // five objects draw five different silhouettes for the same C.
    let mut classes = std::collections::BTreeSet::new();
    for cut in 0..4u8 {
        let mut bits = Vec::new();
        for shape in &greendesk::object_shapes(4, cut, 41., 61., 2.25) {
            push_shape(&mut bits, shape);
        }
        classes.insert(bits);
    }
    assert_eq!(classes.len(), 4, "the four classes repeat a silhouette");
    let mut objects = std::collections::BTreeSet::new();
    let mut shapes_by_object = Vec::new();
    for form in 0..5u8 {
        let list = greendesk::object_shapes(form, 0, 41., 61., 2.25);
        let mut bits = Vec::new();
        for shape in &list {
            push_shape(&mut bits, shape);
        }
        shapes_by_object.push(list);
        objects.insert(bits);
    }
    assert_eq!(objects.len(), 5, "the five objects repeat a silhouette");
    // The program class's magnifier and envelope bring the converter's stroked
    // line, disc and polyline with them: `C = 1` selects the program class
    // (`(1 + 1) % 4 = 2`), `F = 1` its magnifier and `F = 2` its envelope.
    let magnifier = greendesk::object_shapes(1, 1, 41., 61., 2.25);
    assert!(
        magnifier
            .iter()
            .any(|shape| matches!(shape, greendesk::Shape::Disc { .. }))
    );
    assert!(
        magnifier
            .iter()
            .any(|shape| matches!(shape, greendesk::Shape::Line { .. }))
    );
    let envelope = greendesk::object_shapes(2, 1, 41., 61., 2.25);
    assert!(
        envelope
            .iter()
            .any(|shape| matches!(shape, greendesk::Shape::Polyline { .. }))
    );
    // The computer class `C = 3` draws the four machine silhouettes.
    let computer = greendesk::object_shapes(1, 3, 41., 61., 2.25);
    assert!(!computer.is_empty());
    // The held tokens stand over the paper, not raw: the diskette's frames take
    // `Tone::Held` while its pale label takes the raw white.
    let held = shapes
        .iter()
        .filter(|shape| {
            matches!(
                shape,
                greendesk::Shape::Rect {
                    ink: greendesk::Tone::Held(_),
                    ..
                }
            )
        })
        .count();
    assert!(held > 0, "the object's outlines are held over the paper");
}

#[test]
fn the_folded_tab_pins_its_metrics() {
    let tab = greendesk::TAB;
    assert_eq!((tab.width, tab.height), (148., 32.));
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 4.));
    assert_eq!(tab.gap, 4.);
    assert_eq!(
        (
            tab.corners_left,
            tab.corners_right,
            tab.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(greendesk::TAB_TITLE_LEAD, 38.);
    assert_eq!(greendesk::TAB_TRAIL, 21.);
    assert_eq!(greendesk::MINI_STRIP_WIDTH, 172.);
    assert_eq!(greendesk::MINI_STRIP_HEIGHT, 32.);
    assert_eq!(greendesk::MINI_CLEAR, (22., 3., 128., 26.));
    assert_eq!((greendesk::MINI_KEY.0, greendesk::MINI_KEY.1), (86., 9.));
    assert_eq!(
        greendesk::MINI_KEY_FACE,
        greendesk::PixFace {
            h: 2.,
            w: 1.,
            heavy: 1.
        }
    );
    assert_eq!(
        (greendesk::MINI_OBJECT.0, greendesk::MINI_OBJECT.1),
        (11., 16.)
    );
    assert_eq!(greendesk::MINI_OBJECT_SCALE, 0.8);
    assert_eq!(greendesk::TAB_MARK_TOP, 3.);
    assert_eq!(greendesk::TAB_HATCH_TOP, 3.);
    assert_eq!(greendesk::TAB_HATCH_HEIGHT, 26.);
    assert_eq!(greendesk::TAB_GADGET_TOP, 2.);
    assert_eq!(greendesk::TAB_GADGET_HEIGHT, 28.);
    assert_eq!(greendesk::TAB_GADGET_INNER_TOP, 10.);
    assert_eq!(greendesk::TAB_GADGET_INNER_DROP, 8.);
    // A 32 px strip is the Atlas mini's own height, so the inner band is its
    // 26-unit clearing and hatch.
    assert_eq!(greendesk::tab_inner_height(greendesk::TAB.height), 26.);
}

#[test]
fn the_folded_tab_pins_its_gadget_reservation_and_trim() {
    // The preferred 148 px tab reserves the trailing gadget, and the shared
    // line fits in the column it leaves.
    assert!(greendesk::tab_keeps_gadget(148.));
    assert!(greendesk::tab_keeps_gadget(200.));
    assert!(!greendesk::tab_keeps_gadget(147.));
    assert_eq!(greendesk::tab_column_box(148.), (38., 81.));
    assert_eq!(
        greendesk::tab_column_box(148.).0 + greendesk::tab_column_box(148.).1,
        119.
    );
    assert_eq!(
        greendesk::tab_gadget_box(148., greendesk::TAB.height),
        (119., 2., 21., 28.)
    );
    assert_eq!(
        greendesk::tab_clear_box(148., greendesk::TAB.height),
        (38., 3., 81., 26.)
    );
    assert_eq!(
        greendesk::tab_mark_box(greendesk::TAB.height),
        (8., 3., 26., 26.)
    );
    // A squeezed tab drops the gadget first and gives the line the whole column.
    assert_eq!(greendesk::tab_column_box(130.), (38., 84.));
    assert_eq!(
        greendesk::tab_clear_box(130., greendesk::TAB.height),
        (38., 3., 84., 26.)
    );
    // A wider tab keeps the gadget at its trailing inset.
    assert_eq!(
        greendesk::tab_gadget_box(200., greendesk::TAB.height),
        (171., 2., 21., 28.)
    );
}

/// The hatch rows' y positions in `rects` on a `height`-tall strip: 1 px rows
/// at x = 2 across `w − 4`, inside the 3 px margins.
fn tab_hatch_rows(rects: &[(f32, f32, f32, f32, greendesk::Tone)], height: f32) -> Vec<f32> {
    let black = greendesk::Tone::Raw(greendesk::BLACK);
    rects
        .iter()
        .filter(|&&(x, y, width, row, ink)| {
            x == greendesk::HATCH_LEAD
                && width == greendesk::TAB.width - 2. * greendesk::HATCH_LEAD
                && row == 1.
                && ink == black
                && (greendesk::TAB_HATCH_TOP..height - greendesk::TAB_HATCH_TOP).contains(&y)
        })
        .map(|&(_, y, ..)| y)
        .collect()
}

#[test]
fn the_folded_tab_boxes_follow_the_grown_tab_height() {
    // The shared measure grows the folded tab taller than its 32 px Atlas strip
    // when the body line does: 36 px at the 14 px body and 56 px at 200% text
    // (AX-02). The object box and the trailing gadget centre on the actual
    // height, the gadget's inner edge drops 8 below its own top, and the hatch
    // and clearing fill the inner band between the 3 px margins.
    assert_eq!(greendesk::tab_inner_height(36.), 30.);
    assert_eq!(greendesk::tab_inner_height(56.), 50.);
    assert_eq!(greendesk::tab_mark_box(36.), (8., 5., 26., 26.));
    assert_eq!(greendesk::tab_mark_box(56.), (8., 15., 26., 26.));
    assert_eq!(greendesk::tab_gadget_box(148., 36.), (119., 4., 21., 28.));
    assert_eq!(greendesk::tab_gadget_box(148., 56.), (119., 14., 21., 28.));
    assert_eq!(greendesk::tab_clear_box(148., 36.), (38., 3., 81., 30.));
    assert_eq!(greendesk::tab_clear_box(148., 56.), (38., 3., 81., 50.));
    // At 56 px the clearing spans y = 3..53, which holds the 40 px shared line
    // the painter centres at y = 8..48, and the object box sits at 15..41.
    let (_, clear_top, _, clear_height) = greendesk::tab_clear_box(148., 56.);
    assert!(clear_top <= 8. && clear_top + clear_height >= 48.);
}

#[test]
fn the_folded_strip_draws_the_grown_height_and_the_atlas_inner_edge() {
    // The strip at 56 px draws the taller hatch, the centred object box, the
    // taller clearing and the centred gadget with its inner edge carried down.
    let rects = rect_list(&greendesk::tab_shapes(greendesk::TAB.width, 56.));
    let black = greendesk::Tone::Raw(greendesk::BLACK);
    let paper = greendesk::Tone::Raw(greendesk::PAPER);
    let hatch = tab_hatch_rows(&rects, 56.);
    assert_eq!(hatch.len(), 25, "25 hatch rows on the 56 px tab: {hatch:?}");
    assert_eq!(hatch[0], 3.);
    assert_eq!(hatch[24], 51.);
    assert!(has_rect(&rects, (8., 15., 26., 26., paper)));
    assert!(has_rect(&rects, (8., 15., 26., 1., black)));
    assert!(has_rect(&rects, (8., 40., 26., 1., black)));
    assert!(has_rect(&rects, (38., 3., 81., 50., paper)));
    assert!(has_rect(&rects, (119., 14., 21., 28., paper)));
    assert!(has_rect(&rects, (119., 14., 21., 1., black)));
    assert!(has_rect(&rects, (119., 41., 21., 1., black)));
    // The inner edge is 8 below the gadget's top, never the gadget's top plus
    // the Atlas mini's absolute 10: 22 on the 56 px tab and 12 on the 36 px
    // one, where the gadget sits at 4.
    assert!(has_rect(&rects, (124., 22., 11., 2., black)));
    assert!(has_rect(&rects, (124., 22., 2., 11., black)));
    let grown = rect_list(&greendesk::tab_shapes(greendesk::TAB.width, 36.));
    assert!(has_rect(&grown, (124., 12., 11., 2., black)));
    assert!(has_rect(&grown, (124., 12., 2., 11., black)));
    // The 32 px strip is the Atlas mini: its inner edge sits at the branch's
    // absolute `edge(x + 5, 10, 11, 11, Z, 2)`, y = 10, not 12.
    let atlas = rect_list(&greendesk::tab_shapes(
        greendesk::TAB.width,
        greendesk::TAB.height,
    ));
    assert!(has_rect(&atlas, (124., 10., 11., 2., black)));
    assert!(has_rect(&atlas, (124., 10., 2., 11., black)));
    assert!(!has_rect(&atlas, (124., 12., 11., 2., black)));
}

#[test]
fn the_folded_strip_pins_its_window_hatch_box_clearing_and_gadget() {
    let shapes = greendesk::tab_shapes(greendesk::TAB.width, greendesk::TAB.height);
    let rects = rect_list(&shapes);
    // The desktop dye under the white window paper.
    assert!(has_rect(
        &rects,
        (0., 0., 148., 32., greendesk::Tone::Raw(greendesk::DESK))
    ));
    assert!(has_rect(
        &rects,
        (0., 0., 148., 32., greendesk::Tone::Raw(greendesk::PAPER))
    ));
    // `hatch(2, 3, w − 4, 26, Z)`: thirteen rows from y = 3 to y = 27.
    let hatch: Vec<f32> = rects
        .iter()
        .filter(|&&(x, y, width, height, ink)| {
            x == 2.
                && width == 144.
                && height == 1.
                && ink == greendesk::Tone::Raw(greendesk::BLACK)
                && (3. ..29.).contains(&y)
        })
        .map(|&(_, y, ..)| y)
        .collect();
    assert_eq!(hatch.len(), 13, "thirteen hatch rows: {hatch:?}");
    assert_eq!(hatch[0], 3.);
    assert_eq!(hatch[12], 27.);
    // The 26 px object box at the leading inset with its 1 px edge.
    assert!(has_rect(
        &rects,
        (8., 3., 26., 26., greendesk::Tone::Raw(greendesk::PAPER))
    ));
    assert!(has_rect(
        &rects,
        (8., 3., 26., 1., greendesk::Tone::Raw(greendesk::BLACK))
    ));
    assert!(has_rect(
        &rects,
        (8., 28., 26., 1., greendesk::Tone::Raw(greendesk::BLACK))
    ));
    // The clearing across the measured title column.
    assert!(has_rect(
        &rects,
        (38., 3., 81., 26., greendesk::Tone::Raw(greendesk::PAPER))
    ));
    // The trailing gadget `rect(119, 2, 21, 28, L)` at the trailing inset with
    // its 1 px edge and its 11 × 11 inner edge at the Atlas mini's absolute
    // `edge(x + 5, 10, 11, 11, Z, 2)` — y = 10, not the gadget's top plus 10.
    assert!(has_rect(
        &rects,
        (119., 2., 21., 28., greendesk::Tone::Raw(greendesk::PAPER))
    ));
    assert!(has_rect(
        &rects,
        (119., 2., 21., 1., greendesk::Tone::Raw(greendesk::BLACK))
    ));
    assert!(has_rect(
        &rects,
        (119., 29., 21., 1., greendesk::Tone::Raw(greendesk::BLACK))
    ));
    assert!(has_rect(
        &rects,
        (124., 10., 11., 2., greendesk::Tone::Raw(greendesk::BLACK))
    ));
    assert!(has_rect(
        &rects,
        (124., 10., 2., 11., greendesk::Tone::Raw(greendesk::BLACK))
    ));
    assert!(
        !has_rect(
            &rects,
            (124., 12., 11., 2., greendesk::Tone::Raw(greendesk::BLACK))
        ),
        "the inner edge takes the branch's absolute y = 10"
    );
    // A squeezed tab draws no gadget layer.
    let narrow = greendesk::tab_shapes(130., greendesk::TAB.height);
    let narrow_rects = rect_list(&narrow);
    assert!(
        !has_rect(
            &narrow_rects,
            (101., 2., 21., 28., greendesk::Tone::Raw(greendesk::PAPER))
        ),
        "the squeezed tab trims the trailing gadget first"
    );
    assert!(narrow.len() < shapes.len());
    // The object box carries the same bank-1 object at 0.8× about (13, 13).
    let icon = greendesk::tab_icon_shapes(4, 0);
    assert!(!icon.is_empty());
    for shape in &icon {
        let (left, top, right, bottom) = shape_bounds(shape);
        assert!(
            left >= -0.01 && top >= -0.01 && right <= 26.01 && bottom <= 26.01,
            "the mini object leaves its box: {left}..{right}, {top}..{bottom}"
        );
    }
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(100., 50., 361., 108.);
    assert_eq!(greendesk::art_box(rect), Rect::new(101., 51., 359., 106.));
    // The folded tab's object box centres on the tab's actual height, as
    // Ready's and Border Load's do: 3 at the 32 px strip, 5 at 36 and 15 at 56.
    let strip = Rect::new(100., 50., 148., 32.);
    assert_eq!(
        greendesk::tab_box(strip, greendesk::TAB),
        Rect::new(108., 53., 26., 26.)
    );
    let body = Rect::new(100., 50., 148., 36.);
    assert_eq!(
        greendesk::tab_box(body, greendesk::TAB),
        Rect::new(108., 55., 26., 26.)
    );
    let big = Rect::new(100., 50., 148., 56.);
    assert_eq!(
        greendesk::tab_box(big, greendesk::TAB),
        Rect::new(108., 65., 26., 26.)
    );
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded =
                max_expanded.max(greendesk::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(greendesk::primitive_count(form, cut, Density::Tab));
        }
    }
    assert!(
        max_expanded <= greendesk::MAX_PRIMITIVES,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = greendesk::primitive_count(4, 0, Density::Expanded);
    assert!(pinned <= greendesk::MAX_PRIMITIVES);
    assert!(fixture_shapes().len() <= greendesk::MAX_PRIMITIVES);
}

#[test]
fn greendesk_is_style_forty_eight_and_pins_the_sibling_fallbacks() {
    // Treatment 48 is Green Desk; 47 is Border Load, 46 is Ready, 49 is Filer,
    // 50 is One Bit, and 36 is WindowShade.
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
