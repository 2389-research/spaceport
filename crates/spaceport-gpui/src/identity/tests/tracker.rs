// ABOUTME: Pins Tracker (Atlas vintageArt i = 3, treatment 39): the 326 × 100 BeOS plate, its dyed tab, depth squares, icon classes and folded strip.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::tracker;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::Reading;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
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

/// One owner at treatment 39, with the owner's accepted slot and code.
pub(super) fn tracker_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(tracker::TREATMENT).unwrap())
}

/// The plate's material on the Atlas pale vintage field, after AX-02's
/// contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    tracker::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    tracker::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One shape's numbers, flattened into bit patterns for a design signature.
fn push_shape(values: &mut Vec<u32>, shape: &tracker::Shape) {
    match shape {
        tracker::Shape::Rect {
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
        tracker::Shape::Gradient {
            x,
            y,
            width,
            height,
            from,
            to,
            angle,
        } => {
            values.extend([
                x.to_bits(),
                y.to_bits(),
                width.to_bits(),
                height.to_bits(),
                *from,
                *to,
                angle.to_bits(),
            ]);
        }
        tracker::Shape::Line {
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
        tracker::Shape::Polyline { points, ink, width } => {
            for &(x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.extend([*ink, width.to_bits()]);
        }
        tracker::Shape::Disc {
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

/// The Atlas stop the pinned fixture's host gives the expanded tab.
pub(super) fn fixture_stop() -> f32 {
    tracker::tab_stop("tinyboi", tracker::LINE_SIZE)
}

/// One plate's geometry as plain bits at `density`: the expanded plate's tab,
/// depth squares, document, icon, rules and meter, or the folded strip, its
/// well and gadget and its mini icon. Two fixtures that drew the same design
/// would answer the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, lit: usize) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in tracker::expanded_shapes(
                form,
                cut,
                tracker::LINE_SIZE,
                tracker::PLATE_WIDTH,
                tracker::PLATE_HEIGHT,
                fixture_stop(),
                lit,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in tracker::tab_shapes(tracker::TAB.width, tracker::TAB.height) {
                push_shape(&mut values, &shape);
            }
            for shape in tracker::tab_icon_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The bounding box of one shape, `(left, top, right, bottom)`, including its
/// stroke width.
pub(super) fn shape_bounds(shape: &tracker::Shape) -> (f32, f32, f32, f32) {
    match shape {
        tracker::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        }
        | tracker::Shape::Gradient {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        tracker::Shape::Line {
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
        tracker::Shape::Polyline { points, width, .. } => {
            let half = width / 2.;
            let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
            let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            (min_x - half, min_y - half, max_x + half, max_y + half)
        }
        tracker::Shape::Disc {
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

#[test]
fn the_tracker_sheet_fixture_is_row_one_at_treatment_thirty_nine() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 39 prints P = 31240, so P = [3, 1, 2, 4, 0] and R = 0 reads
    // F = 3, C = 0, E = 3 with D = 357207785.
    let treatment = Treatment::new(39).unwrap();
    assert_eq!(permutation::permutation(treatment), [3, 1, 2, 4, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "31240");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 357_207_785,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    assert_eq!(tracker::TREATMENT, 39);
    assert_eq!(tracker::icon_class(inputs.cut), 2, "the program class");
    assert_eq!(tracker::icon_object(inputs.form), 3, "the fourth object");
}

#[test]
fn the_tracker_plate_pins_the_326_by_100_plate() {
    let expanded = tracker::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (326., 100.));
    assert_eq!((expanded.narrowest, expanded.widest), (326., 326.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, tracker::TAG_GAP);
    assert_eq!(expanded.gap, 12.);
    assert_eq!(expanded.inset, tracker::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(tracker::PLATE_WIDTH, 326.);
    assert_eq!(tracker::PLATE_HEIGHT, 100.);
    assert_eq!(tracker::CANVAS_WIDTH, 326.);
    assert_eq!(tracker::CANVAS_HEIGHT, 100.);
    assert_eq!(tracker::BORDER, 1.);
    assert_eq!(tracker::V_PAD, 17.);
    assert_eq!(tracker::SHEET_BEVEL, 2.);
}

#[test]
fn the_tracker_style_uses_the_atlas_blood_sizes() {
    // The Atlas draws the folded key at 13 px, the host at 17, the ordinal at
    // 22 and the project at 24: the body is the 13 px line, so the project is
    // 24/13 of the body, the host 17/13 and the ordinal 22/13.
    assert_eq!(tracker::LINE_SIZE, 13.);
    assert_eq!(tracker::PROJECT_SIZE, 24.);
    assert!((tracker::PROJECT_SCALE - 24. / 13.).abs() < 1e-6);
    assert_eq!(tracker::HOST_SIZE, 17.);
    assert!((tracker::HOST_SCALE - 17. / 13.).abs() < 1e-6);
    assert_eq!(tracker::ORDINAL_SIZE, 22.);
    assert!((tracker::ORDINAL_SCALE - 22. / 13.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::Tracker.metrics(Density::Expanded), tracker::EXPANDED);
    assert_eq!(Style::Tracker.metrics(Density::Tab), tracker::TAB);
    assert_eq!(Style::Tracker.lead(), tracker::TEXT_LEAD);
    assert_eq!(Style::Tracker.trail(), tracker::TEXT_TRAIL);
    assert_eq!(Style::Tracker.pad(), tracker::V_PAD);
    assert_eq!(Style::Tracker.project_size(13.), 24.);
    assert_eq!(Style::Tracker.stub(), 0.);
    assert_eq!(tracker::project_size(13.), 24.);
    assert_eq!(tracker::host_size(13.), 17.);
    assert_eq!(tracker::ordinal_size(13.), 22.);
    assert_eq!(tracker::project_size(TEXT_SIZE), 24. / 13. * TEXT_SIZE);
}

#[test]
fn the_tracker_document_pins_the_project_column_and_tag() {
    // The project column is `txt(project, 81, 71, 24, K, 'UI', 700, 165)`, the
    // 165-unit room leaves 80 trailing units and the ordinal stands 12 units
    // after it at x = 258.
    assert_eq!(tracker::TEXT_LEAD, 81.);
    assert_eq!(tracker::PROJECT_MAX_WIDTH, 165.);
    assert_eq!(tracker::TEXT_TRAIL, 80.);
    assert_eq!(tracker::TAG_LEAD, 258.);
    assert_eq!(tracker::TAG_GAP, 12.);
    assert_eq!(
        tracker::TEXT_LEAD + tracker::PROJECT_MAX_WIDTH + tracker::TAG_GAP,
        tracker::TAG_LEAD
    );
    assert_eq!(
        tracker::TEXT_LEAD + tracker::PROJECT_MAX_WIDTH + tracker::TEXT_TRAIL,
        tracker::PLATE_WIDTH
    );
    let room = tracker::PLATE_WIDTH - tracker::TEXT_LEAD - tracker::TEXT_TRAIL;
    assert_eq!(room, tracker::PROJECT_MAX_WIDTH);
    // The ordinal's 31 units stop at the activity meter's first bar.
    assert_eq!(tracker::TAG_MAX_WIDTH, 31.);
    assert_eq!(
        tracker::TAG_LEAD + tracker::TAG_MAX_WIDTH,
        tracker::MOTION_X
    );
    assert_eq!(tracker::HOST_LEAD, 28.);
    assert_eq!(tracker::HOST_BASELINE, 20.);
    assert_eq!(tracker::HOST_MAX_WIDTH, 150.);
    assert_eq!(tracker::PROJECT_BASELINE, 71.);
}

#[test]
fn the_tracker_tab_pins_the_stop_and_the_growth() {
    // The Atlas `stop = Math.min(234, 93 + host.length * 9)` is 156 for the
    // seven-character fixture host and caps at 234.
    assert_eq!(tracker::STOP_BASE, 93.);
    assert_eq!(tracker::STOP_PER_CHAR, 9.);
    assert_eq!(tracker::STOP_MAX, 234.);
    assert_eq!(tracker::tab_stop("tinyboi", tracker::LINE_SIZE), 156.);
    assert_eq!(tracker::tab_stop("t", tracker::LINE_SIZE), 102.);
    assert_eq!(
        tracker::tab_stop("sixteen-char-hst", tracker::LINE_SIZE),
        234.
    );
    assert_eq!(tracker::TAB_HEIGHT, 27.);
    assert_eq!(tracker::DOCUMENT_TOP, 26.);
    assert_eq!(tracker::TAB_OVERLAP, 1.);
    assert_eq!(tracker::TAB_PAD, 5.);
    // At the body the tab stays its 27 units, the document starts at 26 and
    // the 100-unit plate does not grow.
    assert_eq!(tracker::tab_height(tracker::LINE_SIZE), 27.);
    assert_eq!(tracker::document_top(tracker::LINE_SIZE), 26.);
    assert_eq!(tracker::row_top(tracker::LINE_SIZE), 48.);
    assert_eq!(tracker::row_height(tracker::LINE_SIZE), 24.);
    assert_eq!(tracker::row_bottom(tracker::LINE_SIZE), tracker::ROW_BOTTOM);
    assert_eq!(tracker::ROW_BOTTOM, 72.);
    assert_eq!(tracker::plate_height(tracker::LINE_SIZE), 100.);
    assert_eq!(tracker::plate_height(TEXT_SIZE), tracker::PLATE_HEIGHT);
    // At 200% text the band, the document and the plate all grow.
    let big = tracker::LINE_SIZE * 2.;
    assert!(tracker::tab_height(big) > tracker::TAB_HEIGHT);
    assert!(tracker::document_top(big) > tracker::DOCUMENT_TOP);
    assert!(tracker::plate_height(big) > tracker::PLATE_HEIGHT);
    assert_eq!(
        tracker::plate_height(big),
        tracker::document_top(big)
            + tracker::BEVEL_INSET
            + tracker::ROW_PAD_TOP
            + tracker::row_height(big)
            + tracker::ROW_PAD_BOTTOM
            + tracker::BEVEL_INSET
    );
}

#[test]
fn the_tracker_icon_classes_and_objects_follow_c_and_f() {
    // `program(x, y, z)` is the Atlas bank B = 2: `kind = (2 + C) % 4`.
    for cut in 0..4u8 {
        assert_eq!(tracker::icon_class(cut), (2 + cut) % 4);
    }
    for form in 0..5u8 {
        assert_eq!(tracker::icon_object(form), form);
    }
    // Past the study's four classes and five objects, the first is read.
    assert_eq!(tracker::icon_class(9), 2);
    assert_eq!(tracker::icon_object(9), 0);
    let mut forms = std::collections::BTreeSet::new();
    let mut cuts = std::collections::BTreeSet::new();
    let mut designs = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            forms.insert(tracker::icon_object(form));
            cuts.insert(tracker::icon_class(cut));
            designs.insert((tracker::icon_class(cut), tracker::icon_object(form)));
        }
    }
    assert_eq!(forms.len(), 5);
    assert_eq!(cuts.len(), 4);
    assert_eq!(designs.len(), 20);
    // Every icon class and object stays inside the raised sheet on the
    // document (x 5..321, y 31..95 at the body).
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let icons = tracker::icon_shapes(form, cut, tracker::LINE_SIZE);
            assert!(!icons.is_empty());
            for shape in &icons {
                let bounds = shape_bounds(shape);
                assert!(
                    bounds.0 >= 5. && bounds.2 <= 321. && bounds.1 >= 31. && bounds.3 <= 95.,
                    "form {form} cut {cut} icon leaves the sheet: {bounds:?}"
                );
            }
        }
    }
    // The twenty forms draw twenty distinct expanded plates and folded tabs.
    let mut plates = std::collections::BTreeSet::new();
    let mut tabs = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            plates.insert(shape_at(form, cut, Density::Expanded, 0));
            tabs.insert(shape_at(form, cut, Density::Tab, 0));
        }
    }
    assert_eq!(plates.len(), 20, "the expanded plates repeat a design");
    assert_eq!(tabs.len(), 20, "the folded tabs repeat a design");
}

#[test]
fn the_tracker_tab_pins_the_rail_the_depth_square_the_gadget_and_the_document() {
    let stop = fixture_stop();
    let shapes = tracker::expanded_shapes(
        3,
        0,
        tracker::LINE_SIZE,
        tracker::PLATE_WIDTH,
        tracker::PLATE_HEIGHT,
        stop,
        0,
    );
    let rects: Vec<(f32, f32, f32, f32, u32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            tracker::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect();
    // The dyed tab's light/shade rail, at 156 units wide and 27 tall.
    assert!(rects.contains(&(1., 1., 154., 1., tracker::RAIL_LIGHT)));
    assert!(rects.contains(&(1., 1., 1., 25., tracker::RAIL_LIGHT)));
    assert!(rects.contains(&(154., 1., 1., 25., tracker::RAIL_SHADE)));
    assert!(rects.contains(&(1., 25., 154., 1., tracker::RAIL_SHADE)));
    // The beveled depth square's `#644507` edge, its four rails.
    assert!(rects.contains(&(6., 6., 15., 1., tracker::DEPTH_EDGE)));
    assert!(rects.contains(&(6., 20., 15., 1., tracker::DEPTH_EDGE)));
    // The stepped gadget at the tab's trailing 23 units: `stop − 23 = 133`.
    assert!(rects.contains(&(133., 8., 13., 1., tracker::INK)));
    assert!(rects.contains(&(145., 8., 1., 11., tracker::INK)));
    assert!(rects.contains(&(139., 6., 9., 7., tracker::YELLOW)));
    assert!(rects.contains(&(139., 6., 9., 1., tracker::INK)));
    // The tab's trailing edge and the document's top edge.
    assert!(rects.contains(&(155., 1., 1., 26., tracker::INK)));
    assert!(rects.contains(&(1., 26., 324., 1., tracker::INK)));
    // The document's inner rail and the raised sheet's bevel.
    assert!(rects.contains(&(1., 27., 324., 1., tracker::WHITE)));
    assert!(rects.contains(&(324., 27., 1., 72., tracker::GREY)));
    assert!(rects.contains(&(5., 31., 316., 64., tracker::WHITE)));
    assert!(rects.contains(&(6., 32., 314., 1., tracker::INK)));
    // The three activity bars: the rest frame lights the first.
    assert!(rects.contains(&(289., 58., 4., 13., tracker::BAR_LIT)));
    assert!(rects.contains(&(295., 58., 4., 13., tracker::BAR_IDLE)));
    assert!(rects.contains(&(301., 58., 4., 13., tracker::BAR_IDLE)));
    // The two gradients: the vertical tab and the diagonal depth square.
    let gradients: Vec<(f32, f32, f32, f32, u32, f32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            tracker::Shape::Gradient {
                x,
                y,
                width,
                height,
                from,
                angle,
                ..
            } => Some((*x, *y, *width, *height, *from, *angle)),
            _ => None,
        })
        .collect();
    assert_eq!(
        gradients,
        vec![
            (1., 1., 155., 26., tracker::TAB_TOP, tracker::VERTICAL),
            (6., 6., 15., 15., tracker::DEPTH_TOP, tracker::DIAGONAL),
        ]
    );
}

#[test]
fn the_tracker_corner_rules_and_meter_step_one_bar_at_a_time() {
    let stop = fixture_stop();
    let shapes = tracker::expanded_shapes(
        3,
        0,
        tracker::LINE_SIZE,
        tracker::PLATE_WIDTH,
        tracker::PLATE_HEIGHT,
        stop,
        0,
    );
    // The three corner rules at the lower right:
    // `rule(W − 9 − 4j, H − 7, W − 7, H − 9 − 4j, V)`.
    let rules: Vec<((f32, f32), (f32, f32))> = shapes
        .iter()
        .filter_map(|shape| match shape {
            tracker::Shape::Line { from, to, ink, .. } if *ink == tracker::GREY => {
                Some((*from, *to))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        rules,
        vec![
            ((317., 93.), (319., 91.)),
            ((313., 93.), (319., 87.)),
            ((309., 93.), (319., 83.)),
        ]
    );
    // Stepping the meter lights each bar in turn and never draws fewer shapes.
    for lit in 0..3usize {
        let stepped = tracker::expanded_shapes(
            3,
            0,
            tracker::LINE_SIZE,
            tracker::PLATE_WIDTH,
            tracker::PLATE_HEIGHT,
            stop,
            lit,
        );
        assert_eq!(stepped.len(), shapes.len());
        assert_eq!(
            stepped
                .iter()
                .filter(|shape| matches!(
                    shape,
                    tracker::Shape::Rect { ink, .. } if *ink == tracker::BAR_LIT
                ))
                .count(),
            1,
            "one bar is lit at a time"
        );
    }
}

#[test]
fn the_folded_tab_pins_its_metrics_and_title_column() {
    let tab = tracker::TAB;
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
    assert_eq!(tracker::MINI_STRIP_WIDTH, 172.);
    assert_eq!(tracker::MINI_STRIP_HEIGHT, 32.);
    assert_eq!(tracker::TAB_TITLE_MAX, 121.);
    assert_eq!(tracker::TAB_TRAIL, 23.);
}

#[test]
fn the_folded_tab_never_lets_the_title_touch_either_control() {
    let tab = tracker::TAB;
    // The line sits between the 26 px art box and the 23-unit trailing depth
    // gadget, never exceeding the Atlas 121 units.
    for width in [112., 148., 172., 193., 240.] {
        let (x, room) = tracker::tab_title_box(width);
        let left_control = tab.inset + tab.mark;
        let right_gadget = width - tracker::TAB_TRAIL;
        assert!(
            x >= left_control + tab.mark_gap - 1e-4
                && x + room <= right_gadget + 1e-4
                && room <= tracker::TAB_TITLE_MAX + 1e-4,
            "width {width}: line {x}..{} against its controls",
            x + room
        );
    }
    assert_eq!(tracker::tab_title_box(112.), (41., 40.));
    assert_eq!(tracker::tab_title_box(148.), (41., 76.));
    assert_eq!(tracker::tab_title_box(172.), (41., 100.));
    assert_eq!(tracker::tab_title_box(193.), (41., 121.));
    assert_eq!(tracker::tab_title_box(240.), (64.5, 121.));
}

#[test]
fn the_folded_strip_pins_the_object_well_and_the_gadget() {
    // The folded strip draws the dyed gradient, its rail, the 23 × 26 object
    // well as the 26 px art box and the trailing stepped gadget.
    let shapes = tracker::tab_shapes(148., 32.);
    let rects: Vec<(f32, f32, f32, f32, u32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            tracker::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect();
    assert!(rects.contains(&(1., 1., 146., 1., tracker::RAIL_LIGHT)));
    assert!(rects.contains(&(146., 1., 1., 30., tracker::RAIL_SHADE)));
    assert!(rects.contains(&(8., 3., 26., 26., tracker::YELLOW)));
    // The gadget at the trailing edge: `edge(148 − 23, 11, 13, 11, K)` with
    // its 9 × 7 `yellow` body at `(148 − 17, 9)`.
    assert!(rects.contains(&(125., 11., 13., 1., tracker::INK)));
    assert!(rects.contains(&(125., 21., 13., 1., tracker::INK)));
    assert!(rects.contains(&(137., 11., 1., 11., tracker::INK)));
    assert!(rects.contains(&(131., 9., 9., 7., tracker::YELLOW)));
    let gradients: Vec<(f32, f32, f32, f32, f32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            tracker::Shape::Gradient {
                x,
                y,
                width,
                height,
                angle,
                ..
            } => Some((*x, *y, *width, *height, *angle)),
            _ => None,
        })
        .collect();
    assert_eq!(gradients, vec![(1., 1., 146., 30., tracker::VERTICAL)]);
}

#[test]
fn the_art_boxes_pin_the_plate_the_tab_box_and_the_well_frame() {
    let rect = Rect::new(10., 20., 326., 100.);
    let expanded = tracker::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 324., 98.)
    );
    let tab = tracker::tab_box(rect, tracker::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + tracker::TAB.inset,
            20. + (100. - tracker::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    let frame = tracker::Frame::expanded(rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(40., 62.), (50., 82.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    // The 23 × 26 object well is drawn at one scale into the 26 px art box,
    // centred in it: one unit per pixel, moved (1.5, 3) left and up.
    let mini = tracker::Frame::tab(tracker::TAB);
    assert!((mini.ux - 1.).abs() < 1e-6);
    assert!(near(mini.point(14., 16.), (12.5, 13.)));
    assert!(near(
        mini.point(tracker::WELL_X, tracker::WELL_Y),
        (1.5, 0.)
    ));
    let moved = mini.at(4., 6.);
    assert!(near(moved.point(14., 16.), (16.5, 19.)));
    // The art box centred: the well's own 1.5 and 0 corners.
    assert!(near(
        mini.point(tracker::WELL_X + tracker::WELL_WIDTH, tracker::WELL_Y),
        (24.5, 0.)
    ));
    assert!(near(
        mini.point(
            tracker::WELL_X + tracker::WELL_WIDTH,
            tracker::WELL_Y + tracker::WELL_HEIGHT
        ),
        (24.5, 26.)
    ));
}

#[test]
fn the_activity_meter_steps_on_the_expanded_plate_only() {
    assert_eq!(tracker::MOTION_RATE, 4.);
    assert_eq!(tracker::MOTION_BARS, 3);
    assert_eq!(tracker::MOTION_BAR_WIDTH, 4.);
    assert_eq!(tracker::MOTION_BAR_HEIGHT, 13.);
    assert_eq!(tracker::MOTION_PITCH, 6.);
    assert_eq!(tracker::MOTION_X, 289.);
    assert_eq!(tracker::MOTION_Y, 58.);
    assert_eq!(
        tracker::lit_bar(0.),
        0,
        "the rest frame lights the first bar"
    );
    assert_eq!(tracker::lit_bar(0.24), 0);
    assert_eq!(tracker::lit_bar(0.25), 1);
    assert_eq!(tracker::lit_bar(0.5), 2);
    assert_eq!(tracker::lit_bar(0.75), 0);
    assert_eq!(tracker::clock(false, Density::Expanded), 0.);
    assert_eq!(tracker::clock(true, Density::Tab), 0.);
    assert_eq!(tracker::clock(false, Density::Tab), 0.);
    assert!(tracker::clock(true, Density::Expanded) >= 0.);
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded = max_expanded.max(tracker::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(tracker::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        tracker::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = tracker::primitive_count(3, 0, Density::Expanded);
    assert!(pinned <= tracker::MAX_PRIMITIVES);
    assert_eq!(
        pinned,
        tracker::expanded_shapes(
            3,
            0,
            tracker::LINE_SIZE,
            tracker::PLATE_WIDTH,
            tracker::PLATE_HEIGHT,
            fixture_stop(),
            0
        )
        .len()
    );
}

#[test]
fn tracker_is_style_thirty_nine_and_pins_the_sibling_fallbacks() {
    // Treatment 39 is Tracker; 36 is WindowShade, 38 is Workbench, 37 falls
    // back to Callsign, 40 is Pinstripe, 41 is Professional, 42 is Workplace,
    // 44 is Inspector, 46 is Ready, 47 is Border Load and 48 is Green Desk,
    // and 43 and 45 remain Callsign.
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(Style::of(Treatment::new(41).unwrap()), Style::Professional);
    assert_eq!(Style::of(Treatment::new(38).unwrap()), Style::Workbench);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
