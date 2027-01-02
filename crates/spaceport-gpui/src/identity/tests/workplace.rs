// ABOUTME: Pins Workplace (Atlas vintageArt i = 6, treatment 42): the 370 × 118 OS/2 Warp 3 notebook, its controls, index tabs, binding, icon classes and folded tab.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::workplace;
use display::{Density, Display, Metrics, Role, Style};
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

/// One owner at treatment 42, with the owner's accepted slot and code.
pub(super) fn workplace_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(workplace::TREATMENT).unwrap())
}

/// The plate's material on the Atlas pale chassis field, after AX-02's
/// contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    workplace::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    workplace::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One shape's numbers, flattened into bit patterns for a design signature.
fn push_shape(values: &mut Vec<u32>, shape: &workplace::Shape) {
    match shape {
        workplace::Shape::Rect {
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
        workplace::Shape::Line {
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
        workplace::Shape::Polyline { points, ink, width } => {
            for &(x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.extend([*ink, width.to_bits()]);
        }
        workplace::Shape::Disc {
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
        workplace::Shape::Polygon { points, ink } => {
            for &(x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.push(*ink);
        }
    }
}

/// One plate's geometry as plain bits at `density`: the expanded plate's
/// notebook at the pointer's `tri_y`, or the folded strip and its mini icon.
/// Two fixtures that drew the same design would answer the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, tri_y: f32) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in workplace::expanded_shapes(
                form,
                cut,
                TEXT_SIZE,
                workplace::PLATE_WIDTH,
                workplace::PLATE_HEIGHT,
                tri_y,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in
                workplace::tab_shapes(TEXT_SIZE, workplace::TAB.width, workplace::TAB.height)
            {
                push_shape(&mut values, &shape);
            }
            for shape in workplace::tab_icon_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The rest-frame pointer y, as a plate that may not animate draws it.
pub(super) fn rest_y() -> f32 {
    workplace::triangle_y(0.)
}

#[test]
fn the_workplace_sheet_fixture_is_row_one_at_treatment_forty_two() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 42 prints P = 24310, so P = [2, 4, 3, 1, 0] and R = 0 reads
    // F = 2, C = 0, E = 2 with D = 4068277231.
    let treatment = Treatment::new(42).unwrap();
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
            detail: 4_068_277_231,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    assert_eq!(workplace::TREATMENT, 42);
    assert_eq!(workplace::icon_class(inputs.cut), 0, "the computer class");
    assert_eq!(workplace::icon_object(inputs.form), 2, "the third object");
}

#[test]
fn the_workplace_plate_pins_the_370_by_118_plate() {
    let expanded = workplace::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (370., 118.));
    assert_eq!((expanded.narrowest, expanded.widest), (370., 370.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, workplace::LINE_GAP);
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, workplace::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(workplace::PLATE_WIDTH, 370.);
    assert_eq!(workplace::PLATE_HEIGHT, 118.);
    assert_eq!(workplace::CANVAS_WIDTH, 370.);
    assert_eq!(workplace::CANVAS_HEIGHT, 118.);
    assert_eq!(workplace::BORDER, 1.);
    assert_eq!(workplace::V_PAD, 10.);
}

#[test]
fn the_workplace_style_uses_the_atlas_blood_sizes() {
    // The Atlas draws the project at 15 px, the host at 30 px, the index labels
    // at 12 px and the ordinal at 14 px: the body is the 14 px line.
    assert_eq!(workplace::TITLE_SIZE, 15.);
    assert_eq!(workplace::LINE_SIZE, 14.);
    assert!((workplace::PROJECT_SCALE - 15. / 14.).abs() < 1e-6);
    assert_eq!(workplace::HOST_SIZE, 30.);
    assert!((workplace::HOST_SCALE - 30. / 14.).abs() < 1e-6);
    assert_eq!(workplace::INDEX_LABEL_SIZE, 12.);
    assert!((workplace::INDEX_LABEL_SCALE - 12. / 14.).abs() < 1e-6);
    assert_eq!(workplace::project_size(14.), 15.);
    assert_eq!(workplace::host_size(14.), 30.);
    assert_eq!(workplace::index_label_size(14.), 12.);
    assert_eq!(Style::of(Treatment::new(42).unwrap()), Style::Workplace);
    assert_eq!(
        Style::Workplace.metrics(Density::Expanded),
        workplace::EXPANDED
    );
    assert_eq!(Style::Workplace.metrics(Density::Tab), workplace::TAB);
    assert_eq!(Style::Workplace.lead(), workplace::TEXT_LEAD);
    assert_eq!(Style::Workplace.trail(), workplace::TEXT_TRAIL);
    assert_eq!(Style::Workplace.pad(), workplace::V_PAD);
    assert_eq!(Style::Workplace.project_size(14.), 15.);
    assert_eq!(Style::Workplace.stub(), 0.);
}

#[test]
fn the_workplace_title_pins_the_left_column() {
    // The project line starts at x = 32 and is elided to the Atlas 250-unit
    // maximum, leaving the plate's 88-unit trailing margin.
    assert_eq!(workplace::TITLE_LEAD, 32.);
    assert_eq!(workplace::PROJECT_MAX_WIDTH, 250.);
    assert_eq!(workplace::TEXT_LEAD, 32.);
    assert_eq!(workplace::TEXT_TRAIL, 88.);
    assert_eq!(
        workplace::TEXT_LEAD + workplace::PROJECT_MAX_WIDTH + workplace::TEXT_TRAIL,
        workplace::PLATE_WIDTH
    );
    let room = workplace::PLATE_WIDTH - workplace::TEXT_LEAD - workplace::TEXT_TRAIL;
    assert_eq!(room, workplace::PROJECT_MAX_WIDTH);
    assert_eq!(workplace::TITLE_BAR, 21.);
    assert_eq!(workplace::TITLE_PAD, 3.);
    assert_eq!(workplace::BAR_INSET, 4.);
    assert_eq!(workplace::title_height(workplace::LINE_SIZE), 21.);
}

#[test]
fn the_workplace_sheet_pins_the_host_column_and_its_growth() {
    // The host and ordinal sit on the paper at the Atlas origins.
    assert_eq!(workplace::HOST_LEAD, 52.);
    assert_eq!(workplace::HOST_MAX_WIDTH, 186.);
    assert_eq!(workplace::ORDINAL_LEAD, 54.);
    assert_eq!(workplace::BASELINE_SPAN, 20.);
    assert_eq!(workplace::LINE_GAP, 6.);
    assert_eq!(workplace::PAGE_LEAD, 26.);
    assert_eq!(workplace::PAGE_WIDTH, 287.);
    assert_eq!(workplace::PAGE_TOP_GAP, 5.);
    assert_eq!(workplace::PAGE_FOOT, 6.);
    assert_eq!(workplace::NOTEBOOK_GAP, 9.);
    assert_eq!(workplace::NOTEBOOK_SIDE, 7.);
    assert_eq!(workplace::NOTEBOOK_RIGHT, 8.);
    assert_eq!(workplace::PLATE_MARGIN, 7.);
    assert_eq!(workplace::PAGE_HEIGHT, 70.);
    // At the body the title bar stays its 21 units, the paper its 70 and the
    // plate its 118, so the 118-unit plate does not grow.
    assert_eq!(workplace::page_top(workplace::LINE_SIZE), 35.);
    assert_eq!(workplace::page_height(workplace::LINE_SIZE), 70.);
    assert_eq!(workplace::plate_height(workplace::LINE_SIZE), 118.);
    assert_eq!(workplace::plate_height(TEXT_SIZE), workplace::PLATE_HEIGHT);
    // The host line box starts at page_top + 10 = 45 and the ordinal at 81,
    // giving the Atlas 74 and 94 baselines with the size − 1 ascent.
    let host_top = workplace::page_top(workplace::LINE_SIZE) + workplace::V_PAD;
    let ordinal_top = host_top + workplace::host_size(workplace::LINE_SIZE) + workplace::LINE_GAP;
    assert_eq!(host_top, 45.);
    assert_eq!(ordinal_top, 81.);
    assert_eq!(
        host_top + workplace::host_size(workplace::LINE_SIZE) - 1.,
        74.
    );
    assert_eq!(ordinal_top + workplace::LINE_SIZE - 1., 94.);
}

#[test]
fn the_workplace_title_bar_pins_its_controls_and_glyphs() {
    let shapes = workplace::expanded_shapes(
        2,
        0,
        workplace::LINE_SIZE,
        workplace::PLATE_WIDTH,
        workplace::PLATE_HEIGHT,
        rest_y(),
    );
    let rects: Vec<(f32, f32, f32, f32, u32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            workplace::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect();
    assert!(rects.contains(&(4., 4., 362., 21., workplace::VIOLET)));
    assert!(rects.contains(&(4., 4., 22., 21., workplace::CHASSIS)));
    assert!(rects.contains(&(9., 13., 12., 3., workplace::INK)));
    // The two title buttons at x = 345 and 323.
    assert!(rects.contains(&(345., 4., 21., 21., workplace::CHASSIS)));
    assert!(rects.contains(&(323., 4., 21., 21., workplace::CHASSIS)));
    // The close edge at (351, 9.5) and the square at (331, 12.5).
    assert!(rects.contains(&(351., 9.5, 10., 1., workplace::INK)));
    assert!(rects.contains(&(351., 18.5, 10., 1., workplace::INK)));
    assert!(rects.contains(&(351., 9.5, 1., 10., workplace::INK)));
    assert!(rects.contains(&(360., 9.5, 1., 10., workplace::INK)));
    assert!(rects.contains(&(331., 12.5, 5., 4., workplace::INK)));
    // The sunken notebook bevel and the paper.
    assert!(rects.contains(&(7., 30., 355., 81., workplace::CHASSIS)));
    assert!(rects.contains(&(26., 35., 287., 70., workplace::PAPER)));
    assert!(rects.contains(&(26., 35., 287., 1., workplace::GREY)));
    assert!(rects.contains(&(26., 104., 287., 1., workplace::GREY)));
    assert!(rects.contains(&(26., 35., 1., 70., workplace::GREY)));
    assert!(rects.contains(&(312., 35., 1., 70., workplace::GREY)));
}

#[test]
fn the_workplace_index_tabs_pin_their_places_stocks_and_labels() {
    assert_eq!(workplace::INDEX_X, 313.);
    assert_eq!(workplace::INDEX_TOP_GAP, 2.);
    assert_eq!(workplace::INDEX_PITCH, 23.);
    assert_eq!(workplace::INDEX_WIDTH, 43.);
    assert_eq!(workplace::INDEX_HEIGHT, 22.);
    assert_eq!(workplace::INDEX_LABELS, ["Host", "Tab", "ID"]);
    assert_eq!(workplace::INDEX, [0x00F9_E469, 0x0094_D9F7, 0x00E5_A5B6]);
    let shapes = workplace::expanded_shapes(
        2,
        0,
        workplace::LINE_SIZE,
        workplace::PLATE_WIDTH,
        workplace::PLATE_HEIGHT,
        rest_y(),
    );
    let rects: Vec<(f32, f32, f32, f32, u32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            workplace::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect();
    for (index, ink) in workplace::INDEX.iter().enumerate() {
        let q = 37. + 23. * index as f32;
        assert!(rects.contains(&(313., q, 43., 22., *ink)), "tab {index}");
        assert!(rects.contains(&(313., q, 43., 1., workplace::GREY)));
        assert!(rects.contains(&(313., q, 1., 22., workplace::GREY)));
    }
    assert_eq!(workplace::INDEX_LABELS.len(), workplace::INDEX.len());
}

#[test]
fn the_workplace_binding_rows_pin_the_holes_and_rings() {
    let holes = |text_size: f32| -> Vec<f32> {
        let height = workplace::plate_height(text_size);
        workplace::expanded_shapes(2, 0, text_size, workplace::PLATE_WIDTH, height, rest_y())
            .iter()
            .filter_map(|shape| match shape {
                workplace::Shape::Rect {
                    x,
                    y,
                    width,
                    height,
                    ink,
                } if (*x - 28.).abs() < 0.01
                    && (*width - 7.).abs() < 0.01
                    && (*height - 6.).abs() < 0.01
                    && *ink == workplace::INK =>
                {
                    Some(*y)
                }
                _ => None,
            })
            .collect()
    };
    // The body plate binds seven rows at 40..100 step 10.
    let body = holes(workplace::LINE_SIZE);
    assert_eq!(body, vec![40., 50., 60., 70., 80., 90., 100.]);
    let shapes = workplace::expanded_shapes(
        2,
        0,
        workplace::LINE_SIZE,
        workplace::PLATE_WIDTH,
        workplace::PLATE_HEIGHT,
        rest_y(),
    );
    let rects: Vec<(f32, f32, f32, f32, u32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            workplace::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect();
    for row in 0..7 {
        let y = 40. + 10. * row as f32;
        assert!(rects.contains(&(16., y, 17., 5., workplace::SILVER)));
    }
    // At 200% text the paper grows and the binding repeats every 10 units to
    // page_top + page_height − 1.
    let big = workplace::LINE_SIZE * 2.;
    let grown = holes(big);
    assert!(grown.len() > body.len(), "{grown:?}");
    let top = workplace::page_top(big);
    let bottom = top + workplace::page_height(big) - 1.;
    let mut expected = Vec::new();
    let mut y = top + workplace::BINDING_TOP_GAP;
    while y < bottom {
        expected.push(y);
        y += workplace::BINDING_PITCH;
    }
    assert_eq!(grown, expected);
}

#[test]
fn the_workplace_icon_classes_and_objects_follow_c_and_f() {
    for cut in 0..4u8 {
        assert_eq!(workplace::icon_class(cut), cut);
    }
    for form in 0..5u8 {
        assert_eq!(workplace::icon_object(form), form);
    }
    // Past the study's four classes and five objects, the first is read.
    assert_eq!(workplace::icon_class(9), 0);
    assert_eq!(workplace::icon_object(9), 0);
    let mut designs = std::collections::BTreeSet::new();
    let mut forms = std::collections::BTreeSet::new();
    let mut cuts = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            forms.insert(workplace::icon_object(form));
            cuts.insert(workplace::icon_class(cut));
            designs.insert((workplace::icon_class(cut), workplace::icon_object(form)));
        }
    }
    assert_eq!(forms.len(), 5);
    assert_eq!(cuts.len(), 4);
    assert_eq!(designs.len(), 20);
    // The twenty forms draw twenty distinct expanded plates and folded tabs.
    let mut plates = std::collections::BTreeSet::new();
    let mut tabs = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            plates.insert(shape_at(form, cut, Density::Expanded, rest_y()));
            tabs.insert(shape_at(form, cut, Density::Tab, rest_y()));
        }
    }
    assert_eq!(plates.len(), 20, "the expanded plates repeat a design");
    assert_eq!(tabs.len(), 20, "the folded tabs repeat a design");
    // Every icon class and object stays on the paper (x 26..313, y 35..105).
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let icons = workplace::icon_shapes(form, cut, workplace::LINE_SIZE);
            assert!(!icons.is_empty());
            for shape in &icons {
                let bounds = shape_bounds(shape);
                assert!(
                    bounds.0 >= 26. && bounds.2 <= 313. && bounds.1 >= 35. && bounds.3 <= 105.,
                    "form {form} cut {cut} icon leaves the paper: {bounds:?}"
                );
            }
        }
    }
}

/// The bounding box of one shape, `(left, top, right, bottom)`, including its
/// stroke width.
pub(super) fn shape_bounds(shape: &workplace::Shape) -> (f32, f32, f32, f32) {
    match shape {
        workplace::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        workplace::Shape::Line {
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
        workplace::Shape::Polyline { points, width, .. } => {
            let half = width / 2.;
            let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
            let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            (min_x - half, min_y - half, max_x + half, max_y + half)
        }
        workplace::Shape::Disc {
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
        workplace::Shape::Polygon { points, .. } => {
            let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
            let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            (min_x, min_y, max_x, max_y)
        }
    }
}

#[test]
fn the_folded_tab_pins_its_metrics_and_title_column() {
    let tab = workplace::TAB;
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
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 22., 6.));
    assert_eq!(tab.gap, 4.);
    assert_eq!(workplace::TAB_TITLE_MAX, 115.);
    assert_eq!(workplace::TAB_TRAIL, 21.);
    assert_eq!(workplace::TAB_BUTTON_WIDTH, 22.);
    assert_eq!(workplace::TAB_BUTTON_MARGIN, 4.);
    assert_eq!(workplace::TAB_BAR_INSET, 4.);
    assert_eq!(workplace::TAB_ICON, (5., 6.));
    assert_eq!(workplace::TAB_ICON_SCALE, 0.87);
}

#[test]
fn the_folded_tab_never_lets_the_title_touch_either_control() {
    let tab = workplace::TAB;
    // The title sits between the 22 px system button (with a 6 px gap) and the
    // 21 px right title button, never exceeding 115 units.
    for width in [112., 148., 172., 240.] {
        let (x, room) = workplace::tab_title_box(width);
        let left_control = tab.inset + tab.mark + tab.mark_gap;
        let right_button = width - tab.inset - workplace::TAB_TRAIL;
        assert!(
            x >= left_control - 1e-4
                && x + room <= right_button + 1e-4
                && room <= workplace::TAB_TITLE_MAX + 1e-4,
            "width {width}: title {x}..{} against controls",
            x + room
        );
    }
    assert_eq!(workplace::tab_title_box(112.), (36., 47.));
    assert_eq!(workplace::tab_title_box(148.), (36., 83.));
    assert_eq!(workplace::tab_title_box(172.), (36., 107.));
    assert_eq!(workplace::tab_title_box(240.), (66., 115.));
}

#[test]
fn the_folded_tab_shapes_pin_the_bar_and_buttons() {
    let shapes = workplace::tab_shapes(TEXT_SIZE, 148., 32.);
    let rects: Vec<(f32, f32, f32, f32, u32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            workplace::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect();
    assert!(rects.contains(&(0., 0., 148., 32., workplace::CHASSIS)));
    assert!(rects.contains(&(4., 4., 140., 24., workplace::VIOLET)));
    assert!(rects.contains(&(8., 4., 22., 24., workplace::CHASSIS)));
    assert!(rects.contains(&(119., 4., 21., 24., workplace::CHASSIS)));
    // The right title button's close edge at (125, 11), 10 × 10.
    assert!(rects.contains(&(125., 11., 10., 1., workplace::INK)));
    assert!(rects.contains(&(125., 20., 10., 1., workplace::INK)));
    assert!(rects.contains(&(125., 11., 1., 10., workplace::INK)));
    assert!(rects.contains(&(134., 11., 1., 10., workplace::INK)));
    // No paper and no pointer on the folded tab.
    assert!(
        shapes
            .iter()
            .all(|shape| !shape.inks().contains(&workplace::PAPER))
    );
    assert!(
        shapes
            .iter()
            .all(|shape| !matches!(shape, workplace::Shape::Polygon { .. }))
    );
    // The mini icon inside the raised system button sits in its 22 × 24 box
    // (the Atlas mini's (4, 4) button); the palm's check-mark stroke tip
    // reaches a hair past the right rail and is clipped by the art box.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let icons = workplace::tab_icon_shapes(form, cut);
            assert!(!icons.is_empty());
            for shape in &icons {
                let bounds = shape_bounds(shape);
                assert!(
                    bounds.0 >= 3. && bounds.2 <= 27. && bounds.1 >= 3. && bounds.3 <= 29.,
                    "form {form} cut {cut} mini icon leaves the button: {bounds:?}"
                );
            }
        }
    }
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 370., 118.);
    let expanded = workplace::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 368., 116.)
    );
    let tab = workplace::tab_box(rect, workplace::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + workplace::TAB.inset,
            20. + workplace::TAB_BUTTON_MARGIN,
            22.,
            110.
        )
    );
    let frame = workplace::Frame::expanded(rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(245., 42.), (255., 62.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    let mini = workplace::Frame::tab(workplace::TAB);
    assert_eq!((mini.ux, mini.uy), (1., 1.));
    assert!(near(mini.point(4., 4.), (0., 0.)));
    assert!(near(mini.point(15.44, 16.44), (11.44, 12.44)));
    let moved = mini.at(4., 6.);
    assert!(near(moved.point(4., 4.), (4., 6.)));
    let scaled = workplace::Frame::tab(Metrics {
        mark: 11.,
        ..workplace::TAB
    });
    assert!((scaled.ux - 0.5).abs() < 1e-6);
    assert!(near(scaled.point(4., 4.), (0., 0.)));
    assert!(near(scaled.point(5., 6.), (0.5, 1.)));
}

#[test]
fn the_workplace_pointer_bobs_on_the_expanded_plate_only() {
    assert_eq!(workplace::POINTER_X, 304.);
    assert_eq!(workplace::POINTER_TIP_X, 310.);
    assert_eq!(workplace::POINTER_HEIGHT, 8.);
    assert_eq!(workplace::POINTER_Y, 44.);
    assert_eq!(workplace::POINTER_RATE, 2.);
    assert_eq!(workplace::POINTER_SWING, 3.);
    // The rest frame t = 0 stands at y = 44, and the swing reaches 41..47.
    assert_eq!(workplace::triangle_y(0.), 44.);
    assert_eq!(workplace::triangle_y(std::f64::consts::FRAC_PI_4), 47.);
    assert_eq!(workplace::triangle_y(3. * std::f64::consts::FRAC_PI_4), 41.);
    for step in 0..200 {
        let elapsed = step as f64 * 0.01;
        let y = workplace::triangle_y(elapsed);
        assert!((41. ..=47.).contains(&y), "t = {elapsed}: y = {y}");
    }
    assert_eq!(workplace::clock(false, Density::Expanded), 0.);
    assert_eq!(workplace::clock(true, Density::Tab), 0.);
    assert_eq!(workplace::clock(false, Density::Tab), 0.);
    assert!(workplace::clock(true, Density::Expanded) >= 0.);
    // The expanded plate carries one violet pointer polygon at tri_y, and the
    // folded tab carries none.
    let shapes = workplace::expanded_shapes(
        2,
        0,
        workplace::LINE_SIZE,
        workplace::PLATE_WIDTH,
        workplace::PLATE_HEIGHT,
        rest_y(),
    );
    let pointers: Vec<&workplace::Shape> = shapes
        .iter()
        .filter(|shape| matches!(shape, workplace::Shape::Polygon { .. }))
        .collect();
    assert_eq!(pointers.len(), 1);
    match pointers[0] {
        workplace::Shape::Polygon { points, ink } => {
            assert_eq!(*ink, workplace::VIOLET);
            assert_eq!(points.len(), 3);
            assert!(near(points[0], (304., 44.)));
            assert!(near(points[1], (310., 48.)));
            assert!(near(points[2], (304., 52.)));
        }
        _ => unreachable!(),
    }
    assert!(
        workplace::tab_shapes(workplace::LINE_SIZE, 148., 32.)
            .iter()
            .all(|shape| !matches!(shape, workplace::Shape::Polygon { .. }))
    );
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded =
                max_expanded.max(workplace::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(workplace::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        workplace::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = workplace::primitive_count(2, 0, Density::Expanded);
    assert!(pinned <= workplace::MAX_PRIMITIVES);
    assert_eq!(
        pinned,
        workplace::expanded_shapes(
            2,
            0,
            workplace::LINE_SIZE,
            workplace::PLATE_WIDTH,
            workplace::PLATE_HEIGHT,
            rest_y()
        )
        .len()
    );
}

#[test]
fn workplace_is_style_forty_two_and_pins_the_sibling_fallbacks() {
    // Treatment 42 is Workplace; 41 is Professional, 43 is Photon, 46 is
    // Ready, 47 is Border Load, 48 is Green Desk, and 36 is WindowShade.
    assert_eq!(Style::of(Treatment::new(42).unwrap()), Style::Workplace);
    assert_eq!(Style::of(Treatment::new(41).unwrap()), Style::Professional);
    assert_eq!(Style::of(Treatment::new(43).unwrap()), Style::Photon);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(34).unwrap()), Style::TwoPass);
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
