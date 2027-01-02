// ABOUTME: Pins Professional (Atlas vintageArt i = 5, treatment 41): the 373 × 111 Windows 2000 plate, its chassis, title rail, document, status rail and folded strip.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::professional;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::Reading;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests: the
/// Atlas's 12 px status line, which is Professional's body.
pub(super) const TEXT_SIZE: f32 = 12.;

/// Six-tenths of a character's size a character, ignoring bidi isolates, which
/// carry no width in the model's advance.
pub(super) fn advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * at
        * 0.6
}

/// The room of a pane that leaves `usable` with the preference starting at
/// `density`.
pub(super) fn room(usable: Rect, density: Density) -> Inputs<'static> {
    Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: density,
        text_size: TEXT_SIZE,
        usable,
    }
}

/// The placement one identity gets at one density, in a pane with room.
pub(super) fn placed(identity: &state::Commit, density: Density) -> measure::Placement {
    place(identity, &room(Rect::new(0., 0., 1200., 720.), density))
        .unwrap_or_else(|| panic!("{density:?} fits a 1200 × 720 pane"))
}

/// The roles of `display.line`, in painting order.
pub(super) fn roles(display: &Display) -> Vec<Role> {
    display.line.iter().map(|part| part.role).collect()
}

/// The text that states `role` in `display`.
pub(super) fn text(display: &Display, role: Role) -> Option<&str> {
    display
        .line
        .iter()
        .find(|part| part.role == role)
        .map(|part| part.text.as_str())
}

/// One owner at treatment 41, with the owner's accepted slot and code.
pub(super) fn professional_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(professional::TREATMENT).unwrap())
}

/// The plate's material on the Atlas pale vintage field, after AX-02's
/// contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    professional::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    professional::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One shape's numbers, flattened into bit patterns for a design signature.
fn push_shape(values: &mut Vec<u32>, shape: &professional::Shape) {
    match shape {
        professional::Shape::Rect {
            x,
            y,
            width,
            height,
            ink,
        } => {
            values.extend([
                x.to_bits(),
                y.to_bits(),
                width.to_bits(),
                height.to_bits(),
                *ink,
            ]);
        }
        professional::Shape::TitleRail {
            x,
            y,
            width,
            height,
        } => {
            values.extend([x.to_bits(), y.to_bits(), width.to_bits(), height.to_bits()]);
        }
        professional::Shape::Line {
            from,
            to,
            ink,
            width,
        } => {
            values.extend([
                from.0.to_bits(),
                from.1.to_bits(),
                to.0.to_bits(),
                to.1.to_bits(),
                *ink,
                width.to_bits(),
            ]);
        }
        professional::Shape::Polyline { points, ink, width } => {
            for &(x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.extend([*ink, width.to_bits()]);
        }
        professional::Shape::Disc {
            centre,
            radius,
            fill,
            stroke,
        } => {
            values.extend([centre.0.to_bits(), centre.1.to_bits(), radius.to_bits()]);
            values.push(fill.unwrap_or(u32::MAX));
            match stroke {
                Some((ink, width)) => values.extend([*ink, width.to_bits()]),
                None => values.extend([u32::MAX, 0]),
            }
        }
    }
}

/// One plate's geometry as plain bits at `density`: the expanded plate's
/// chassis, title rail, controls, machines, bars and status rail, or the folded
/// strip and its mini icon. Two fixtures that drew the same design would answer
/// the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, elapsed: f64) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in professional::expanded_shapes(
                form,
                cut,
                TEXT_SIZE,
                professional::PLATE_WIDTH,
                professional::PLATE_HEIGHT,
                elapsed,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in professional::tab_shapes(professional::TAB.width, professional::TAB.height)
            {
                push_shape(&mut values, &shape);
            }
            for shape in professional::tab_icon_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The bounding box of one shape, `(left, top, right, bottom)`, including its
/// stroke width.
pub(super) fn shape_bounds(shape: &professional::Shape) -> (f32, f32, f32, f32) {
    match shape {
        professional::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        }
        | professional::Shape::TitleRail {
            x,
            y,
            width,
            height,
        } => (*x, *y, x + width, y + height),
        professional::Shape::Line {
            from, to, width, ..
        } => {
            let half = width / 2.;
            (
                from.0.min(to.0) - half,
                from.1.min(to.1) - half,
                from.0.max(to.0) + half,
                from.1.max(to.1) + half,
            )
        }
        professional::Shape::Polyline { points, width, .. } => {
            let half = width / 2.;
            let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
            let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            (min_x - half, min_y - half, max_x + half, max_y + half)
        }
        professional::Shape::Disc {
            centre,
            radius,
            stroke,
            ..
        } => {
            let half = stroke.map_or(0., |(_, width)| width / 2.);
            (
                centre.0 - radius - half,
                centre.1 - radius - half,
                centre.0 + radius + half,
                centre.1 + radius + half,
            )
        }
    }
}

/// The rects of one shape list as `(x, y, width, height, ink)`.
fn rects(shapes: &[professional::Shape]) -> Vec<(f32, f32, f32, f32, u32)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            professional::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect()
}

/// Whether `rects` holds a rectangle within a hair of each number.
fn has_rect(rects: &[(f32, f32, f32, f32, u32)], want: (f32, f32, f32, f32, u32)) -> bool {
    rects.iter().any(|&(x, y, width, height, ink)| {
        (x - want.0).abs() < 0.01
            && (y - want.1).abs() < 0.01
            && (width - want.2).abs() < 0.01
            && (height - want.3).abs() < 0.01
            && ink == want.4
    })
}

/// The expanded plate's pinned fixture-01 shape list: F = 2, C = 0, the rest
/// frame.
fn fixture_shapes() -> Vec<professional::Shape> {
    professional::expanded_shapes(
        2,
        0,
        professional::LINE_SIZE,
        professional::PLATE_WIDTH,
        professional::PLATE_HEIGHT,
        0.,
    )
}

#[test]
fn the_professional_sheet_fixture_is_row_one_at_treatment_forty_one() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 41 prints P = 24310 (PRD §66), so P = [2, 4, 3, 1, 0] and R = 0
    // reads F = 2, C = 0, E = 2 with D = 3364263505.
    let treatment = Treatment::new(41).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 4, 3, 1, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "24310");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 3_364_263_505,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    assert_eq!(professional::TREATMENT, 41);
    assert_eq!(
        professional::icon_class(inputs.cut),
        0,
        "the computer class"
    );
    assert_eq!(
        professional::icon_object(inputs.form),
        2,
        "the third object"
    );
    assert_eq!(
        professional::secondary_form(inputs.form),
        3,
        "the secondary machine is (F + 1) mod 5, never the primary"
    );
}

#[test]
fn the_professional_plate_pins_the_373_by_111_plate() {
    let expanded = professional::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (373., 111.));
    assert_eq!((expanded.narrowest, expanded.widest), (373., 373.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, professional::LINE_GAP);
    assert_eq!(expanded.inset, professional::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(professional::PLATE_WIDTH, 373.);
    assert_eq!(professional::PLATE_HEIGHT, 111.);
    assert_eq!(professional::CANVAS_WIDTH, 373.);
    assert_eq!(professional::CANVAS_HEIGHT, 111.);
    assert_eq!(professional::BORDER, 1.);
}

#[test]
fn the_professional_style_uses_the_atlas_windows_sizes() {
    // The Atlas draws the title at 15 px and the status line at 12 px: the body
    // is the 12 px status line, so the title is 15/12 body and the host 30/12.
    assert_eq!(professional::PROJECT_SIZE, 15.);
    assert_eq!(professional::LINE_SIZE, 12.);
    assert!((professional::PROJECT_SCALE - 1.25).abs() < 1e-6);
    assert_eq!(professional::HOST_SIZE, 30.);
    assert!((professional::HOST_SCALE - 2.5).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(41).unwrap()), Style::Professional);
    assert_eq!(
        Style::Professional.metrics(Density::Expanded),
        professional::EXPANDED
    );
    assert_eq!(Style::Professional.metrics(Density::Tab), professional::TAB);
    assert_eq!(Style::Professional.lead(), professional::TEXT_LEAD);
    assert_eq!(Style::Professional.trail(), professional::TEXT_TRAIL);
    assert_eq!(Style::Professional.pad(), professional::V_PAD);
    assert_eq!(Style::Professional.project_size(12.), 15.);
    assert_eq!(Style::Professional.project_size(24.), 30.);
    assert_eq!(Style::Professional.stub(), 0.);
}

#[test]
fn the_professional_title_pins_its_column() {
    // The title line is `txt(project + '  –  ' + tag, 31, 20, 15, 'UI', 700,
    // W − 100)`: a 31 px lead of a 273-unit column, 69 px of trailing margin.
    assert_eq!(professional::TITLE_LEAD, 31.);
    assert_eq!(professional::TITLE_MARGIN, 100.);
    assert_eq!(professional::TITLE_MAX_WIDTH, 273.);
    assert_eq!(professional::TEXT_LEAD, 31.);
    assert_eq!(professional::TEXT_TRAIL, 69.);
    assert_eq!(
        professional::TEXT_LEAD + professional::TITLE_MAX_WIDTH + professional::TEXT_TRAIL,
        professional::PLATE_WIDTH
    );
    assert_eq!(
        professional::PLATE_WIDTH - professional::TEXT_LEAD - professional::TEXT_TRAIL,
        professional::TITLE_MAX_WIDTH
    );
    assert_eq!(professional::TITLE_LEFT, 3.);
    assert_eq!(professional::TITLE_TOP, 3.);
    assert_eq!(professional::TITLE_SIDE, 6.);
    assert_eq!(professional::TITLE_BAR, 22.);
    assert_eq!(professional::TITLE_PAD, 2.);
    // The Atlas separator is two spaces, an en dash and two spaces.
    assert_eq!(professional::SEPARATOR, "  \u{2013}  ");
    assert_eq!(professional::SEPARATOR.chars().count(), 5);
}

#[test]
fn the_professional_document_and_rail_pin_their_columns_and_growth() {
    // The host and the rules inside the white document, and the three-part
    // status rail under it.
    assert_eq!(professional::HOST_LEAD, 23.);
    assert_eq!(professional::HOST_MAX_WIDTH, 172.);
    assert_eq!(professional::V_PAD, 5.);
    assert_eq!(professional::LINE_GAP, 7.);
    assert_eq!(
        professional::V_PAD + professional::HOST_SIZE + professional::LINE_GAP,
        42.,
        "the Atlas first separator rule stands at y = 69 in a document at y = 27"
    );
    assert_eq!(professional::RULE_LEFT, 15.);
    assert_eq!(professional::RULE_COUNT, 3);
    assert_eq!(professional::RULE_PITCH, 3.);
    assert_eq!(professional::RULE_WIDTH, 150.);
    assert_eq!(professional::RULE_STRETCH, 41.);
    assert_eq!(professional::rule_band(), 7.);
    assert_eq!(
        professional::STATUS_BOXES,
        [(4., 108.), (113., 166.), (280., 89.)]
    );
    assert_eq!(professional::STATUS_LEADS, [11., 122., 289.]);
    assert_eq!(professional::STATUS_ROOM, 157.);
    assert_eq!(professional::status_room(1), 157.);
    assert_eq!(professional::status_room(2), 80.);
    // At the body every band is the Atlas's own, so the plate does not grow.
    assert_eq!(professional::title_height(professional::LINE_SIZE), 22.);
    assert_eq!(professional::document_height(professional::LINE_SIZE), 55.);
    assert_eq!(professional::rail_height(professional::LINE_SIZE), 22.);
    assert_eq!(professional::document_top(professional::LINE_SIZE), 27.);
    assert_eq!(professional::rail_top(professional::LINE_SIZE), 85.);
    assert_eq!(professional::plate_height(professional::LINE_SIZE), 111.);
    assert_eq!(
        professional::plate_height(TEXT_SIZE),
        professional::PLATE_HEIGHT
    );
}

#[test]
fn the_professional_icon_classes_and_objects_follow_c_and_f() {
    for cut in 0..4u8 {
        assert_eq!(professional::icon_class(cut), cut);
    }
    for form in 0..5u8 {
        assert_eq!(professional::icon_object(form), form);
        assert_ne!(
            professional::secondary_form(form),
            form,
            "the secondary machine is never the primary"
        );
        assert!((0..5).contains(&professional::secondary_form(form)));
    }
    // Past the study's four classes and five objects, the first is read.
    assert_eq!(professional::icon_class(9), 0);
    assert_eq!(professional::icon_object(9), 0);
    assert_eq!(professional::secondary_form(9), 1);
    let mut designs = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            designs.insert((
                professional::icon_class(cut),
                professional::icon_object(form),
                professional::secondary_form(form),
            ));
        }
    }
    assert_eq!(designs.len(), 20);
    // The twenty forms draw twenty distinct expanded plates and folded tabs.
    let mut plates = std::collections::BTreeSet::new();
    let mut tabs = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            plates.insert(shape_at(form, cut, Density::Expanded, 0.));
            tabs.insert(shape_at(form, cut, Density::Tab, 0.));
        }
    }
    assert_eq!(plates.len(), 20, "the expanded plates repeat a design");
    assert_eq!(tabs.len(), 20, "the folded tabs repeat a design");
}

#[test]
fn the_professional_chassis_pins_the_bevel_title_controls_and_document() {
    let shapes = fixture_shapes();
    let rects = rects(&shapes);
    // The chassis bevel(0, 0, 373, 111, '#d4d0c8'): its fill, its white/black
    // outer rail and its #dfdfdf/V inner rail.
    assert!(has_rect(
        &rects,
        (0., 0., 373., 111., professional::CHASSIS)
    ));
    assert!(has_rect(&rects, (0., 0., 373., 1., professional::WHITE)));
    assert!(has_rect(&rects, (372., 0., 1., 111., professional::BLACK)));
    assert!(has_rect(
        &rects,
        (1., 1., 371., 1., professional::BEVEL_LIGHT)
    ));
    assert!(has_rect(
        &rects,
        (1., 1., 1., 109., professional::BEVEL_LIGHT)
    ));
    assert!(has_rect(&rects, (371., 1., 1., 109., professional::GREY)));
    assert!(has_rect(&rects, (1., 109., 371., 1., professional::GREY)));
    // The graduated title rail `rect(3, 3, W − 6, 22)`.
    let rails: Vec<(f32, f32, f32, f32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            professional::Shape::TitleRail {
                x,
                y,
                width,
                height,
            } => Some((*x, *y, *width, *height)),
            _ => None,
        })
        .collect();
    assert_eq!(rails, vec![(3., 3., 367., 22.)]);
    // The icon well and the primary machine inside the title rail.
    assert!(has_rect(&rects, (5., 4., 23., 20., professional::WELL)));
    // The three window controls at (W − 63, 5) = (310, 5).
    assert!(has_rect(&rects, (310., 5., 18., 17., professional::SILVER)));
    assert!(has_rect(&rects, (314., 17., 8., 2., professional::INK)));
    assert!(has_rect(&rects, (328., 5., 18., 17., professional::SILVER)));
    assert!(has_rect(&rects, (332., 10., 10., 1., professional::INK)));
    assert!(has_rect(&rects, (349., 5., 18., 17., professional::SILVER)));
    // The white document, its nav strip and the three separator rules.
    assert!(has_rect(&rects, (4., 27., 365., 55., professional::WHITE)));
    assert!(has_rect(&rects, (4., 27., 7., 55., professional::NAV)));
    for (index, colour) in professional::RULES.iter().enumerate() {
        let step = index as f32;
        assert!(
            has_rect(
                &rects,
                (15., 69. + 3. * step, 150. + 41. * step, 1., *colour)
            ),
            "separator rule {index}"
        );
    }
    // The three-part status rail, its down-facing inner rail in the Atlas K.
    for (x, width) in professional::STATUS_BOXES {
        assert!(has_rect(
            &rects,
            (x, 85., width, 22., professional::CHASSIS)
        ));
        assert!(has_rect(&rects, (x, 85., width, 1., professional::GREY)));
        assert!(has_rect(
            &rects,
            (x + 1., 86., width - 2., 1., professional::INK)
        ));
    }
    // The grip's four diagonal rules in the plate's lower right corner.
    let grips: Vec<((f32, f32), (f32, f32))> = shapes
        .iter()
        .filter_map(|shape| match shape {
            professional::Shape::Line { from, to, ink, .. } if *ink == professional::GREY => {
                Some((*from, *to))
            }
            _ => None,
        })
        .collect();
    assert!(grips.contains(&((367., 106.), (367., 106.))));
    assert!(grips.contains(&((355., 106.), (367., 94.))));
}

#[test]
fn the_professional_fixture_pins_the_primary_and_secondary_machines() {
    // Fixture 01 is C = 0 (the computer class), F = 2 (the primary) and
    // (F + 1) mod 5 = 3 (the secondary). Every machine's body takes its object's
    // own colour, so the two bodies tell which object stands where.
    let shapes = fixture_shapes();
    let bodies = |shapes: &[professional::Shape], body: u32| -> Vec<(f32, f32, f32, f32)> {
        shapes
            .iter()
            .filter_map(|shape| match shape {
                professional::Shape::Rect {
                    x,
                    y,
                    width,
                    height,
                    ink,
                } if *ink == body => Some((*x, *y, *width, *height)),
                _ => None,
            })
            .collect()
    };
    let document_top = professional::document_top(professional::LINE_SIZE);
    let in_document = |parts: Vec<(f32, f32, f32, f32)>| -> Vec<(f32, f32, f32, f32)> {
        parts
            .into_iter()
            .filter(|&(_, y, _, _)| y >= document_top)
            .collect()
    };
    let well = bodies(&shapes, professional::COMPUTER_BODY[2])
        .into_iter()
        .filter(|&(_, y, _, _)| y < document_top)
        .count();
    assert!(well > 0, "the icon well holds the primary machine (F = 2)");
    let primary = in_document(bodies(&shapes, professional::COMPUTER_BODY[2]));
    let secondary = in_document(bodies(&shapes, professional::COMPUTER_BODY[3]));
    assert!(!primary.is_empty(), "the primary machine (F = 2) is drawn");
    assert!(!secondary.is_empty(), "the secondary machine (3) is drawn");
    // Both stand on the far right of the white document, the primary at
    // `computer(W − 69, 32, 1.88)` and the secondary beside it at
    // `computer(W − 34, 51, .92)`.
    for (name, parts) in [("primary", &primary), ("secondary", &secondary)] {
        for &(x, y, width, height) in parts {
            assert!(
                x >= 300. && x + width <= 361. && y >= 32. && y + height <= 77.,
                "{name} leaves the document's icon cluster: {x}, {y}, {width}, {height}"
            );
        }
    }
    let leftmost = |parts: &[(f32, f32, f32, f32)]| {
        parts
            .iter()
            .map(|&(x, _, _, _)| x)
            .fold(f32::INFINITY, f32::min)
    };
    assert!(
        leftmost(&primary) < leftmost(&secondary),
        "the primary machine leads the secondary on the document"
    );
    // The leading icon well and the folded tab draw the primary's object alone:
    // the secondary never replaces it on collapse.
    let icons = professional::tab_icon_shapes(2, 0);
    assert!(!bodies(&icons, professional::COMPUTER_BODY[2]).is_empty());
    assert!(
        bodies(&icons, professional::COMPUTER_BODY[3]).is_empty(),
        "the folded tab draws the primary machine, never the secondary"
    );
    // Every machine, well, control and bar stays inside the 373 × 111 plate,
    // for every icon class and object and at the rest frame.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for shape in professional::expanded_shapes(
                form,
                cut,
                professional::LINE_SIZE,
                professional::PLATE_WIDTH,
                professional::PLATE_HEIGHT,
                0.,
            ) {
                let (left, top, right, bottom) = shape_bounds(&shape);
                assert!(
                    left >= 0.
                        && top >= 0.
                        && right <= professional::PLATE_WIDTH
                        && bottom <= professional::PLATE_HEIGHT,
                    "form {form} cut {cut} leaves the plate: {left}..{right}, {top}..{bottom}"
                );
            }
            // The Atlas draws the mini icon over the 22-unit well and lets it
            // spill a fraction past it (the program class's magnifier handle
            // reaches 22.36 units), so the art box clips less than half a pixel
            // of one stroke; nothing reaches a whole unit past the well.
            let spill = professional::MINI_WELL + 0.5;
            let icons = professional::tab_icon_shapes(form, cut);
            assert!(!icons.is_empty());
            for shape in &icons {
                let (left, top, right, bottom) = shape_bounds(shape);
                assert!(
                    left >= 0. && top >= 0. && right <= spill && bottom <= spill,
                    "form {form} cut {cut} leaves the icon well: \
                     {left}..{right}, {top}..{bottom}"
                );
            }
        }
    }
}

#[test]
fn the_folded_tab_pins_its_metrics_and_title_column() {
    let tab = professional::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(
        (
            tab.corners_left,
            tab.corners_right,
            tab.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(professional::MINI_STRIP_WIDTH, 172.);
    assert_eq!(professional::MINI_STRIP_HEIGHT, 32.);
    assert_eq!(professional::MINI_WELL, 22.);
    assert_eq!(professional::TAB_TITLE_MAX, 111.);
    assert_eq!(professional::TAB_CONTROL_OUTER, 18.);
    assert_eq!(professional::TAB_CONTROL_GAP, 5.);
    assert_eq!(professional::TAB_TRAIL, 23.);
}

#[test]
fn the_folded_tab_never_lets_the_title_touch_either_control() {
    let tab = professional::TAB;
    // The title sits between the 26 px icon box and the 18 px control bevel
    // with the gaps on both sides, never exceeding 111 units.
    for width in [112., 148., 172., 178., 240.] {
        let (x, room) = professional::tab_title_box(width);
        let left_control = tab.inset + tab.mark;
        let right_control = width - tab.inset - professional::TAB_CONTROL_OUTER;
        assert!(
            x >= left_control + tab.mark_gap - 1e-4
                && x + room <= right_control - professional::TAB_CONTROL_GAP + 1e-4
                && room <= professional::TAB_TITLE_MAX + 1e-4,
            "width {width}: title {x}..{} against controls",
            x + room
        );
    }
    assert_eq!(professional::tab_title_box(112.).1, 40.);
    assert_eq!(professional::tab_title_box(148.).1, 76.);
    assert_eq!(professional::tab_title_box(172.).1, 100.);
    assert_eq!(professional::tab_title_box(178.).1, 106.);
    assert_eq!(professional::tab_title_box(240.).1, 111.);
}

#[test]
fn the_folded_strip_pins_the_title_well_and_the_one_control() {
    let shapes = professional::tab_shapes(148., 32.);
    let rects = rects(&shapes);
    assert!(has_rect(&rects, (0., 0., 148., 32., professional::CHASSIS)));
    assert!(has_rect(&rects, (8., 3., 26., 26., professional::WELL)));
    // One control bevel on the right: bevel(W − 8 − 18, 7, 18, 17) and its bar.
    assert!(has_rect(&rects, (122., 7., 18., 17., professional::SILVER)));
    assert!(has_rect(&rects, (126., 19., 8., 2., professional::INK)));
    // The graduated title fills the frame behind them.
    let rails: Vec<(f32, f32, f32, f32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            professional::Shape::TitleRail {
                x,
                y,
                width,
                height,
            } => Some((*x, *y, *width, *height)),
            _ => None,
        })
        .collect();
    assert_eq!(rails, vec![(3., 3., 142., 26.)]);
    // The folded tab never reads the clock: the strip is the rest frame's.
    assert_eq!(shapes, professional::tab_shapes(148., 32.));
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 373., 111.);
    let expanded = professional::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 371., 109.)
    );
    let tab = professional::tab_box(rect, professional::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + professional::TAB.inset,
            20. + (111. - professional::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    let frame = professional::Frame::expanded(rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(23., 27.), (33., 47.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    let mini = professional::Frame::tab(professional::TAB);
    let unit = 26. / professional::MINI_WELL;
    assert!((mini.ux - unit).abs() < 1e-6);
    assert!(near(mini.point(11., 11.), (11. * unit, 11. * unit)));
    let moved = mini.at(4., 6.);
    assert!(near(
        moved.point(11., 11.),
        (4. + 11. * unit, 6. + 11. * unit)
    ));
}

#[test]
fn the_signal_bars_vary_on_the_expanded_plate_only() {
    assert_eq!(professional::BAR_RATE, 2.);
    assert_eq!(professional::BAR_COUNT, 8);
    assert_eq!(professional::BAR_BASE, 3.);
    assert_eq!(professional::BAR_SPAN, 3.);
    // The rest frame lights bars 0 through 3.
    let rest: Vec<usize> = (0..professional::BAR_COUNT)
        .filter(|&index| professional::bar_lit(index, 0.))
        .collect();
    assert_eq!(rest, vec![0, 1, 2, 3]);
    // While sin(2t) climbs the meter lights more bars than at rest, and where
    // it drops below zero it lights fewer, so it reads differently as the clock
    // moves.
    let rising = (0..professional::BAR_COUNT)
        .filter(|&index| professional::bar_lit(index, 0.3))
        .count();
    let falling = (0..professional::BAR_COUNT)
        .filter(|&index| professional::bar_lit(index, 1.6))
        .count();
    assert!(rising > rest.len(), "{rising} lit");
    assert!(falling < rest.len(), "{falling} lit");
    assert_eq!(professional::clock(false, Density::Expanded), 0.);
    assert_eq!(professional::clock(true, Density::Tab), 0.);
    assert_eq!(professional::clock(false, Density::Tab), 0.);
    assert!(professional::clock(true, Density::Expanded) >= 0.);
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded =
                max_expanded.max(professional::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(professional::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        professional::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = professional::primitive_count(2, 0, Density::Expanded);
    assert!(pinned <= professional::MAX_PRIMITIVES);
    assert_eq!(pinned, fixture_shapes().len());
}

#[test]
fn professional_is_style_forty_one_and_pins_the_sibling_fallbacks() {
    // Treatment 41 is Professional; 35 is Raster Rush, 36 is WindowShade, 40 is
    // Pinstripe, 42 is Workplace, 46 is Ready, 47 is Border Load and 48 is
    // Green Desk.
    assert_eq!(Style::of(Treatment::new(41).unwrap()), Style::Professional);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(Style::of(Treatment::new(42).unwrap()), Style::Workplace);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
