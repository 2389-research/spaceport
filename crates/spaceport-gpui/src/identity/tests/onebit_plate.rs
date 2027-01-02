// ABOUTME: Pins One Bit's plate geometry shape by shape: the drawing order, the dotted shadow, hatch, title box, object bank, watch hand, folded strip and primitive bound.
// ABOUTME: Headless: every rect is the Atlas vintageArt i = 14 branch's own.
use super::*;

use super::onebit::{
    TEXT_SIZE, fixture_shapes, has_rect, near, push_shape, rect_list, shape_bounds,
};
use crate::identity::onebit;
use display::{Density, Style};
use spaceport_settings::Treatment;

/// The rects of the standard plate's shape list, for the plate pins.
fn plate_rects() -> Vec<(f32, f32, f32, f32, onebit::Tone)> {
    let shapes = onebit::plate_shapes(
        2,
        0,
        TEXT_SIZE,
        onebit::PLATE_WIDTH,
        onebit::PLATE_HEIGHT,
        0.,
    );
    rect_list(&shapes)
}

#[test]
fn the_onebit_plate_pins_its_dotted_shadow_white_plate_edge_hatch_and_head() {
    // The Atlas `vintageArt` i = 14 branch at the standard plate: the dotted
    // three-unit shadow `stip(3, 3, 324, 93, K)`, the white plate and its 2 px
    // black edge, the hatch, the clearing, the rule and the title box.
    let rects = plate_rects();
    let ink = onebit::Tone::Raw(onebit::INK);
    let black = onebit::Tone::Raw(onebit::BLACK);
    let paper = onebit::Tone::Raw(onebit::PAPER);
    // The checkerboard's visible dots: only those outside the opaque white
    // plate, in the 3 px right and foot bands.
    let dots: Vec<(f32, f32)> = rects
        .iter()
        .filter(|&&(_, _, width, height, tone)| width == 1. && height == 1. && tone == ink)
        .map(|&(x, y, _, _, _)| (x, y))
        .collect();
    // The 621 shadow cells in the right and foot bands, plus the two 1 × 1
    // arrow apex cells the ink filter also meets at (314, 29) and (314, 83).
    assert_eq!(dots.len(), 623, "the checkerboard and two arrow apexes");
    let shadow: Vec<(f32, f32)> = dots
        .iter()
        .copied()
        .filter(|&(x, y)| x >= 324. || y >= 93.)
        .collect();
    assert_eq!(
        shadow.len(),
        621,
        "the visible checkerboard's {shadow:?} dots"
    );
    for &(x, y) in &shadow {
        assert!(
            (3. ..327.).contains(&x) && (3. ..96.).contains(&y),
            "{x}, {y}"
        );
        assert_eq!((x + y) as u32 % 2, 0, "the checkerboard parity at {x}, {y}");
    }
    for &(x, y) in &dots {
        assert!(
            x >= 324. || y >= 93. || (x, y) == (314., 29.) || (x, y) == (314., 83.),
            "a dot under the white plate was painted at {x}, {y}"
        );
    }
    // The white plate `rect(0, 0, 324, 93, L)` and its 2 px black edge.
    assert!(has_rect(&rects, (0., 0., 324., 93., paper)));
    for bar in [
        (0., 0., 324., 2.),
        (0., 91., 324., 2.),
        (0., 0., 2., 93.),
        (322., 0., 2., 93.),
    ] {
        assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, black)));
    }
    // The hatch `hatch(4, 5, 316, 14, Z, 3)`: rows at y = 5, 8, 11, 14, 17.
    for y in [5., 8., 11., 14., 17.] {
        assert!(has_rect(&rects, (4., y, 316., 1., black)));
    }
    assert!(!has_rect(&rects, (4., 20., 316., 1., black)));
    // The title clearing `rect(89, 3, 146, 18, L)` and the rule
    // `rect(0, 22, 324, 2, Z)`.
    assert!(has_rect(&rects, (89., 3., 146., 18., paper)));
    assert!(has_rect(&rects, (0., 22., 324., 2., black)));
    // The title box `rect(8, 4, 14, 16, L)` and its `edge(9, 5, 12, 12, Z)`.
    assert!(has_rect(&rects, (8., 4., 14., 16., paper)));
    for bar in [
        (9., 5., 12., 1.),
        (9., 16., 12., 1.),
        (9., 5., 1., 12.),
        (20., 5., 1., 12.),
    ] {
        assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, black)));
    }
    // The atlas order: the shadow is painted first, the white plate over it.
    // The first visible dot is the top of the right band at (325, 3).
    let shapes = fixture_shapes();
    assert!(matches!(
        shapes[0],
        onebit::Shape::Rect {
            x: 325.,
            y: 3.,
            width: 1.,
            height: 1.,
            ..
        }
    ));
    assert!(matches!(
        shapes[shadow.len()],
        onebit::Shape::Rect {
            x: 0.,
            y: 0.,
            width: 324.,
            height: 93.,
            ink: onebit::Tone::Raw(onebit::PAPER),
        }
    ));
    // The same plate always draws the same geometry.
    assert_eq!(plate_rects(), rects, "the plate changed between two draws");
}

#[test]
fn the_onebit_plate_pins_the_rule_arrows_edge_box_and_watch() {
    // `rect(w − 19, 24, 1, 68, Z)`, `arrow(w − 10, 29, true)`,
    // `arrow(w − 10, 83, false)`, `edge(w − 18, 40, 18, 30, Z)`, the watch's
    // strap `rect(272, 40, 10, 32, Z)` and its dial `disk(277, 56, 11, L, Z,
    // 2)`.
    let rects = plate_rects();
    let ink = onebit::Tone::Raw(onebit::INK);
    let black = onebit::Tone::Raw(onebit::BLACK);
    let paper = onebit::Tone::Raw(onebit::PAPER);
    assert!(has_rect(&rects, (305., 24., 1., 68., black)));
    // The up arrow's five rows at (314, 29), widening down from its apex.
    for j in 0..=4u32 {
        let span = j as f32;
        assert!(has_rect(
            &rects,
            (314. - span, 29. + span, 2. * span + 1., 1., ink)
        ));
    }
    // The down arrow's five rows at (314, 83), widening up from its apex.
    for j in 0..=4u32 {
        let span = j as f32;
        assert!(has_rect(
            &rects,
            (314. - span, 83. - span, 2. * span + 1., 1., ink)
        ));
    }
    for bar in [
        (306., 40., 18., 1.),
        (306., 69., 18., 1.),
        (306., 40., 1., 30.),
        (323., 40., 1., 30.),
    ] {
        assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, black)));
    }
    assert!(has_rect(&rects, (272., 40., 10., 32., black)));
    let shapes = fixture_shapes();
    let dial = shapes.iter().find_map(|shape| match shape {
        onebit::Shape::Disc {
            centre,
            radius,
            fill,
            stroke,
        } => Some((*centre, *radius, *fill, *stroke)),
        _ => None,
    });
    assert_eq!(
        dial,
        Some(((277., 56.), 11., Some(paper), Some((black, 2.)))),
        "the dial is the 11-unit pale disc with its 2 px black ring"
    );
}

#[test]
fn the_watch_hand_steps_in_twelfths_and_only_it_moves() {
    // `at(277, 56, floor(t · 4) · TAU / 12, () => { rect(−1, −8, 2, 9, K);
    // rect(−1, 0, 7, 2, K) })`: the hand visits twelve positions at four steps
    // a second and rests at angle zero.
    let shapes = |elapsed: f64| {
        onebit::plate_shapes(
            2,
            0,
            TEXT_SIZE,
            onebit::PLATE_WIDTH,
            onebit::PLATE_HEIGHT,
            elapsed,
        )
    };
    let rest = shapes(0.);
    let moved = shapes(0.25);
    assert_eq!(rest.len(), moved.len());
    let hands = |list: &[onebit::Shape]| -> Vec<Vec<(f32, f32)>> {
        list.iter()
            .filter_map(|shape| match shape {
                onebit::Shape::Polygon { points, .. } => Some(points.clone()),
                _ => None,
            })
            .collect()
    };
    assert_eq!(hands(&rest).len(), 2);
    assert_ne!(
        hands(&rest),
        hands(&moved),
        "the watch hand reads the clock"
    );
    // Every shape outside the watch's own box is the same at both frames.
    let in_watch = |shape: &onebit::Shape| -> bool {
        let (left, top, right, bottom) = shape_bounds(shape);
        left >= 265. && right <= 289. && top >= 44. && bottom <= 68.
    };
    let fixed = |list: &[onebit::Shape]| -> Vec<onebit::Shape> {
        list.iter()
            .filter(|shape| !in_watch(shape))
            .cloned()
            .collect()
    };
    assert_eq!(
        fixed(&rest),
        fixed(&moved),
        "a shape outside the watch moved with the clock"
    );
    // The folded tab never reads the clock.
    assert_eq!(onebit::clock(true, Density::Tab), 0.);
}

#[test]
fn the_object_bank_pins_its_class_object_and_the_mono_two_value_case() {
    // `computer(12, 29, 2.38, true)` is the Atlas `desktopIcon` bank `B = 0`,
    // whose class is `kind = C % 4` and whose object is `who = F`, with the
    // branch's `mono = true` two-value case on the computer class.
    assert!(!onebit::object_bank_uses_text_token());
    // Fixture 01 is `C = 0` and `F = 2`: the computer class, and the two-value
    // case draws its frame in `WHITE` with `INK` highlights and details.
    assert!(onebit::expanded_object_shapes(2, 0, TEXT_SIZE).len() > 10);
    // With the object at the origin and `z = 1`, the `who == 2` frame's fill
    // `r(3, 4, 18, 13, L)` lands at `(-8.1, -7.2, 16.2, 11.7)`.
    let mono = onebit::object_shapes(2, 0, 0., 0., 1., true);
    let rects = rect_list(&mono);
    assert!(
        has_rect(
            &rects,
            (-8.1, -7.2, 16.2, 11.7, onebit::Tone::Raw(onebit::PAPER))
        ),
        "the computer class's two-value fill: {rects:?}"
    );
    let mut raw: Vec<u32> = mono.iter().flat_map(|shape| shape.branch_inks()).collect();
    raw.sort_unstable();
    raw.dedup();
    assert_eq!(
        raw,
        vec![onebit::BLACK, onebit::INK, onebit::WHITE],
        "the mono computer is the two-value case, with no colour body"
    );
    // The colour call for the same class draws the body's own colours.
    let colour = onebit::object_shapes(2, 0, 0., 0., 1., false);
    let mut colour_raw: Vec<u32> = colour
        .iter()
        .flat_map(|shape| shape.branch_inks())
        .collect();
    colour_raw.sort_unstable();
    colour_raw.dedup();
    assert!(
        colour_raw.len() > raw.len(),
        "the colour computer keeps its body colours"
    );
    // All four classes draw four different objects for the same F, and the
    // five objects draw five different silhouettes for the same C.
    let mut classes = std::collections::BTreeSet::new();
    for cut in 0..4u8 {
        let mut bits = Vec::new();
        for shape in &onebit::object_shapes(2, cut, 0., 0., 1., true) {
            push_shape(&mut bits, shape);
        }
        classes.insert(bits);
    }
    assert_eq!(classes.len(), 4, "the four classes repeat a silhouette");
    let mut objects = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        let mut bits = Vec::new();
        for shape in &onebit::object_shapes(form, 0, 0., 0., 1., true) {
            push_shape(&mut bits, shape);
        }
        objects.insert(bits);
    }
    assert_eq!(objects.len(), 5, "the five objects repeat a silhouette");
    // The diskette class `C = 1` brings its discs and rules; the program class
    // `C = 2` its folder and apexes; the palm class `C = 3` its white square and
    // dark pen.
    let diskette = onebit::object_shapes(1, 1, 0., 0., 1., true);
    assert!(
        diskette
            .iter()
            .any(|shape| matches!(shape, onebit::Shape::Disc { .. }))
    );
    let program = onebit::object_shapes(1, 2, 0., 0., 1., true);
    assert!(
        program
            .iter()
            .any(|shape| matches!(shape, onebit::Shape::Line { .. }))
    );
    let palm = onebit::object_shapes(1, 3, 0., 0., 1., true);
    assert!(has_rect(
        &rect_list(&palm),
        (-11., -11., 22., 22., onebit::Tone::Raw(onebit::PAPER))
    ));
    // Every object sits inside the plate at the standard plate.
    let plate_w = onebit::WINDOW_WIDTH;
    let plate_h = onebit::WINDOW_HEIGHT;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for shape in &onebit::expanded_object_shapes(form, cut, TEXT_SIZE) {
                let (left, top, right, bottom) = shape_bounds(shape);
                assert!(
                    left >= 0. && top >= 0. && right <= plate_w && bottom <= plate_h,
                    "object {form}/{cut} leaves the plate: {left}..{right}, {top}..{bottom}"
                );
                assert!(
                    top >= onebit::RULE_TOP + onebit::RULE_HEIGHT,
                    "object {form}/{cut} crosses the rule: {top}"
                );
            }
        }
    }
}

/// The rects of the folded strip at its preferred width and the 32 px Atlas
/// height.
fn tab_rects(width: f32, height: f32) -> Vec<(f32, f32, f32, f32, onebit::Tone)> {
    rect_list(&onebit::tab_shapes(width, height))
}

#[test]
fn the_folded_strip_pins_its_dotted_band_plate_hatch_clearing_and_title_well() {
    // The Atlas mini at the shared 148 × 32 tab: the dotted shadow in the 3 px
    // right and foot bands, the white plate `rect(0, 0, 145, 29, L)` and its
    // 2 px black edge, the hatch `hatch(4, 5, 137, 20, Z, 3)`, the clearing
    // over the title column and the 23 × 20 title well at (4, 3).
    let rects = tab_rects(onebit::TAB.width, onebit::TAB.height);
    let ink = onebit::Tone::Raw(onebit::INK);
    let black = onebit::Tone::Raw(onebit::BLACK);
    let paper = onebit::Tone::Raw(onebit::PAPER);
    let dots: Vec<(f32, f32)> = rects
        .iter()
        .filter(|&&(_, _, width, height, tone)| width == 1. && height == 1. && tone == ink)
        .map(|&(x, y, _, _, _)| (x, y))
        .collect();
    assert_eq!(dots.len(), 257, "the folded strip's visible checkerboard");
    for &(x, y) in &dots {
        assert!(
            x >= 145. || y >= 29.,
            "a dot under the white plate was painted at {x}, {y}"
        );
        assert!((3. ..148.).contains(&x) && (3. ..32.).contains(&y));
    }
    assert!(has_rect(&rects, (0., 0., 145., 29., paper)));
    for bar in [
        (0., 0., 145., 2.),
        (0., 27., 145., 2.),
        (0., 0., 2., 29.),
        (143., 0., 2., 29.),
    ] {
        assert!(has_rect(&rects, (bar.0, bar.1, bar.2, bar.3, black)));
    }
    for y in [5., 8., 11., 14., 17., 20., 23.] {
        assert!(has_rect(&rects, (4., y, 137., 1., black)));
    }
    assert!(has_rect(&rects, (31., 3., 110., 23., paper)));
    assert!(has_rect(&rects, (4., 3., 23., 20., paper)));
    // The mini's key text and its object are the shared line and the separate
    // icon canvas; the strip itself carries no glyphs.
    let icon = onebit::tab_icon_shapes(2, 0, onebit::TAB.height);
    assert!(!icon.is_empty());
    for shape in &icon {
        let (left, top, right, bottom) = shape_bounds(shape);
        assert!(
            left >= -0.01 && top >= -0.01 && right <= 23.01 && bottom <= 20.01,
            "the mini object leaves its title well: {left}..{right}, {top}..{bottom}"
        );
    }
}

#[test]
fn the_folded_strip_draws_the_grown_height_and_the_centred_object() {
    // At 48 px the dotted bands, plate edge, hatch and clearing follow the
    // measured height; the title well grows downward and the object centres on
    // it.
    let rects = tab_rects(onebit::TAB.width, 48.);
    let ink = onebit::Tone::Raw(onebit::INK);
    let black = onebit::Tone::Raw(onebit::BLACK);
    let paper = onebit::Tone::Raw(onebit::PAPER);
    assert!(has_rect(&rects, (0., 0., 145., 45., paper)));
    assert!(has_rect(&rects, (0., 43., 145., 2., black)));
    // The hatch's 36 units: rows 5 through 38 every 3.
    let mut y = 5.;
    while y < 5. + 36. {
        assert!(has_rect(&rects, (4., y, 137., 1., black)), "hatch row {y}");
        y += 3.;
    }
    // The clearing and the well follow the grown height.
    assert!(has_rect(&rects, (31., 3., 110., 39., paper)));
    assert!(has_rect(&rects, (4., 3., 23., 36., paper)));
    // The dots never land under the opaque plate.
    for &(x, y, width, height, tone) in &rects {
        if width == 1. && height == 1. && tone == ink {
            assert!(
                !(x < 145. && y < 45.),
                "a covered dot was painted at {x}, {y}"
            );
        }
    }
    // The grown object re-centres on the 36 px well's centre at y = 18.
    let upright = onebit::tab_icon_shapes(2, 0, onebit::TAB.height);
    let grown = onebit::tab_icon_shapes(2, 0, 48.);
    assert_ne!(grown, upright, "the grown tab re-centres its object");
    assert!(near(onebit::tab_object_centre(48.), (11.5, 18.)));
    let top_of = |shapes: &[onebit::Shape]| -> f32 {
        shapes
            .iter()
            .map(|shape| shape_bounds(shape).1)
            .fold(f32::INFINITY, f32::min)
    };
    assert!(
        (top_of(&grown) - top_of(&upright) - 8.).abs() < 0.01,
        "the object moved {} down, not half the well's growth",
        top_of(&grown) - top_of(&upright)
    );
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded = max_expanded.max(onebit::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(onebit::primitive_count(form, cut, Density::Tab));
        }
    }
    assert!(
        max_expanded <= onebit::MAX_PRIMITIVES,
        "the published bound is the largest expanded plate: {max_expanded} > {}",
        onebit::MAX_PRIMITIVES
    );
    assert!(max_tab <= max_expanded);
    let pinned = onebit::primitive_count(2, 0, Density::Expanded);
    assert!(pinned <= onebit::MAX_PRIMITIVES);
    assert!(fixture_shapes().len() <= onebit::MAX_PRIMITIVES);
}

#[test]
fn onebit_is_style_fifty_and_pins_the_sibling_fallbacks() {
    // Treatment 50 is One Bit; 49 is Filer, 48 is Green Desk, 47 is Border
    // Load, 46 is Ready, 51 keeps Callsign until D5.51, and 36 is WindowShade.
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(51).unwrap()), Style::Callsign);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}

#[test]
fn the_onebit_plate_grows_at_two_hundred_percent_text() {
    // At 200% text the title's pixel rows grow the clearing, the hatch and the
    // rule down; the object follows the rule's growth, the words stand below
    // it and the plate grows with them while every x lead stays the Atlas's.
    let big = TEXT_SIZE * 2.;
    let tall = onebit::plate_height(big);
    assert!(tall > onebit::PLATE_HEIGHT);
    assert_eq!(tall, 121.);
    let shapes = onebit::plate_shapes(2, 0, big, onebit::PLATE_WIDTH, tall, 0.);
    let rects = rect_list(&shapes);
    let ink = onebit::Tone::Raw(onebit::INK);
    let black = onebit::Tone::Raw(onebit::BLACK);
    let paper = onebit::Tone::Raw(onebit::PAPER);
    // The white plate spans the grown height less the 3 px dotted shadow.
    assert!(has_rect(&rects, (0., 0., 324., tall - 3., paper)));
    // The clearing, the rule and the title box.
    assert!(has_rect(&rects, (89., 3., 146., 32., paper)));
    assert!(has_rect(&rects, (0., 36., 324., 2., black)));
    // The divider reaches the grown foot.
    assert!(has_rect(&rects, (305., 24., 1., 93., black)));
    // The watch stays at its Atlas coordinates.
    assert!(has_rect(&rects, (272., 40., 10., 32., black)));
    // The dotted shadow follows the grown plate's foot.
    let dots = rects
        .iter()
        .filter(|&&(_, _, width, height, tone)| width == 1. && height == 1. && tone == ink)
        .count();
    assert!(dots > 621, "the grown shadow band has more dots: {dots}");
}
