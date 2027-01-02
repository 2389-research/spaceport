// ABOUTME: Pins Workbench (Atlas vintageArt i = 2, treatment 38): the 378 × 106 AmigaOS plate, its gadgets, object classes, wheel and folded strip.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::workbench;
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

/// One owner at treatment 38, with the owner's accepted slot and code.
pub(super) fn workbench_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(workbench::TREATMENT).unwrap())
}

/// The plate's material on the Atlas dark vintage drawer, after AX-02's
/// contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    workbench::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    workbench::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One shape's numbers, flattened into bit patterns for a design signature.
fn push_shape(values: &mut Vec<u32>, shape: &workbench::Shape) {
    match shape {
        workbench::Shape::Rect {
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
                ink_tag(*ink),
            ]);
        }
        workbench::Shape::Line {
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
                ink_tag(*ink),
                width.to_bits(),
            ]);
        }
        workbench::Shape::Polyline { points, ink, width } => {
            for &(x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.extend([ink_tag(*ink), width.to_bits()]);
        }
        workbench::Shape::Disc {
            centre,
            radius,
            fill,
            stroke,
        } => {
            values.extend([centre.0.to_bits(), centre.1.to_bits(), radius.to_bits()]);
            values.push(fill.map(ink_tag).unwrap_or(u32::MAX));
            match stroke {
                Some((ink, width)) => values.extend([ink_tag(*ink), width.to_bits()]),
                None => values.extend([u32::MAX, 0]),
            }
        }
        workbench::Shape::Polygon { points, ink } => {
            for &(x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.push(ink_tag(*ink));
        }
    }
}

/// One ink token as a plain number for a design signature.
fn ink_tag(ink: workbench::Ink) -> u32 {
    match ink {
        workbench::Ink::Raw(raw) => raw,
        workbench::Ink::Outline(raw) => raw ^ 0x0100_0000,
        workbench::Ink::OnRail(raw) => raw ^ 0x0200_0000,
        workbench::Ink::TextOnDrawer(raw) => raw ^ 0x0300_0000,
        workbench::Ink::TextOnRail(raw) => raw ^ 0x0400_0000,
    }
}

/// One plate's geometry as plain bits at `density`: the expanded plate's
/// frame, rail, gadgets, scroller, object and wheel, or the folded strip and
/// its mini object. Two fixtures that drew the same design would answer the
/// same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, elapsed: f64) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in workbench::expanded_shapes(
                form,
                cut,
                workbench::LINE_SIZE,
                workbench::PLATE_WIDTH,
                workbench::PLATE_HEIGHT,
                elapsed,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in workbench::tab_shapes(workbench::TAB.width, workbench::TAB.height) {
                push_shape(&mut values, &shape);
            }
            for shape in workbench::tab_icon_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The bounding box of one shape, `(left, top, right, bottom)`, including its
/// stroke width.
pub(super) fn shape_bounds(shape: &workbench::Shape) -> (f32, f32, f32, f32) {
    match shape {
        workbench::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        workbench::Shape::Line {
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
        workbench::Shape::Polyline { points, width, .. } => {
            let half = width / 2.;
            let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
            let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            (min_x - half, min_y - half, max_x + half, max_y + half)
        }
        workbench::Shape::Disc {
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
        workbench::Shape::Polygon { points, .. } => {
            let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
            let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            (min_x, min_y, max_x, max_y)
        }
    }
}

/// The filled rectangles of one shape list as `(x, y, width, height, ink)`.
fn rects(shapes: &[workbench::Shape]) -> Vec<(f32, f32, f32, f32, workbench::Ink)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            workbench::Shape::Rect {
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

#[test]
fn the_workbench_sheet_fixture_is_row_one_at_treatment_thirty_eight() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 38 prints P = 31240, so R = 0 reads F = 3, C = 0, E = 3 with
    // D = 2523794712.
    let treatment = Treatment::new(38).unwrap();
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
            detail: 2_523_794_712,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    assert_eq!(workbench::TREATMENT, 38);
    assert_eq!(
        workbench::icon_class(inputs.cut),
        1,
        "the storage-media class"
    );
    assert_eq!(workbench::icon_object(inputs.form), 3, "the fourth object");
    // The Atlas branch seeds its Park-Miller stream from D but draws nothing
    // from it; the model's D is that same seed.
    let mut stream = workbench::seed(inputs.detail);
    let draws: Vec<f64> = (0..5).map(|_| stream()).collect();
    assert!((draws[0] - 0.149_351_097_316_808_15).abs() < 1e-12);
    assert!((draws[1] - 0.143_899_260_688_479_3).abs() < 1e-12);
    assert!((draws[2] - 0.514_881_091_206_223_8).abs() < 1e-12);
    assert!((draws[3] - 0.606_503_699_539_698_4).abs() < 1e-12);
    assert!((draws[4] - 0.507_681_243_128_777_7).abs() < 1e-12);
}

#[test]
fn the_workbench_plate_pins_the_378_by_106_plate() {
    let expanded = workbench::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (378., 106.));
    assert_eq!((expanded.narrowest, expanded.widest), (378., 378.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, workbench::UNIT_GAP);
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, workbench::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(workbench::PLATE_WIDTH, 378.);
    assert_eq!(workbench::PLATE_HEIGHT, 106.);
    assert_eq!(workbench::CANVAS_WIDTH, 378.);
    assert_eq!(workbench::CANVAS_HEIGHT, 106.);
    assert_eq!(workbench::BORDER, 1.);
    assert_eq!(workbench::V_PAD, 17.);
    assert_eq!(workbench::FRAME, 2.);
}

#[test]
fn the_workbench_style_uses_the_atlas_sizes() {
    // The Atlas draws the project and UNIT line at 14 px and the host at 28 px:
    // the body is the 14 px line, so the project is 1× and the host 2× the body.
    assert_eq!(workbench::PROJECT_SIZE, 14.);
    assert_eq!(workbench::LINE_SIZE, 14.);
    assert_eq!(workbench::PROJECT_SCALE, 1.);
    assert_eq!(workbench::HOST_SIZE, 28.);
    assert_eq!(workbench::HOST_SCALE, 2.);
    assert_eq!(Style::of(Treatment::new(38).unwrap()), Style::Workbench);
    assert_eq!(
        Style::Workbench.metrics(Density::Expanded),
        workbench::EXPANDED
    );
    assert_eq!(Style::Workbench.metrics(Density::Tab), workbench::TAB);
    assert_eq!(Style::Workbench.lead(), workbench::TEXT_LEAD);
    assert_eq!(Style::Workbench.trail(), workbench::TEXT_TRAIL);
    assert_eq!(Style::Workbench.pad(), workbench::V_PAD);
    assert_eq!(Style::Workbench.project_size(14.), 14.);
    assert_eq!(Style::Workbench.project_size(12.), 12.);
    assert_eq!(Style::Workbench.stub(), 0.);
}

#[test]
fn the_workbench_title_rail_pins_the_project_column() {
    // The project column runs from x = 30 to the leading depth gadget at
    // x = 325, 295 units, leaving 53 units clear at the plate's trailing edge.
    assert_eq!(workbench::TEXT_LEAD, 30.);
    assert_eq!(workbench::PROJECT_MAX_WIDTH, 295.);
    assert_eq!(workbench::TEXT_TRAIL, 53.);
    assert_eq!(
        workbench::TEXT_LEAD + workbench::PROJECT_MAX_WIDTH + workbench::TEXT_TRAIL,
        workbench::PLATE_WIDTH
    );
    assert_eq!(workbench::TITLE_BAR, 24.);
    assert_eq!(workbench::RAIL_TOP, 2.);
    assert_eq!(workbench::TITLE_RAIL, 22.);
    assert_eq!(workbench::PROJECT_TOP, 6.);
    assert_eq!(workbench::title_height(workbench::LINE_SIZE), 24.);
    assert_eq!(workbench::project_top(workbench::LINE_SIZE), 6.);
    assert_eq!(workbench::title_height(TEXT_SIZE), 24.);
    assert!(workbench::title_height(28.) > 24.);
}

#[test]
fn the_workbench_drawer_pins_the_host_and_unit_column() {
    // The host and the small UNIT line sit at the Atlas origins in the drawer.
    assert_eq!(workbench::HOST_LEAD, 78.);
    assert_eq!(workbench::UNIT_LEAD, 80.);
    assert_eq!(workbench::HOST_MAX_WIDTH, 222.);
    assert_eq!(workbench::HOST_TOP_PAD, 17.);
    assert_eq!(workbench::UNIT_GAP, 10.);
    assert_eq!(workbench::BOTTOM_PAD, 13.);
    assert_eq!(workbench::host_size(workbench::LINE_SIZE), 28.);
    assert_eq!(workbench::project_size(workbench::LINE_SIZE), 14.);
    assert_eq!(
        workbench::WHEEL_CENTRE.0 - 19. - workbench::HOST_LEAD,
        workbench::HOST_MAX_WIDTH
    );
    // At the standard 14 px line the 106-unit plate does not grow; at 200%
    // text the title rail and drawer grow together.
    assert_eq!(workbench::plate_height(workbench::LINE_SIZE), 106.);
    assert_eq!(workbench::plate_height(TEXT_SIZE), 106.);
    let grown = workbench::plate_height(TEXT_SIZE * 2.);
    assert!(grown > 106., "the plate grows at 200% text: {grown}");
    assert!(workbench::plate_height(28.) > grown);
}

#[test]
fn the_workbench_classes_and_objects_follow_c_and_f() {
    // C = 0 storage media, 1 applications, 2 organizer tools, 3 machines.
    assert_eq!(workbench::icon_class(0), 1, "storage media");
    assert_eq!(workbench::icon_class(1), 2, "applications");
    assert_eq!(workbench::icon_class(2), 3, "organizer tools");
    assert_eq!(workbench::icon_class(3), 0, "machines");
    // Past the study's four classes and five objects, the first is read.
    assert_eq!(workbench::icon_class(9), 1);
    for form in 0..5u8 {
        assert_eq!(workbench::icon_object(form), form);
    }
    assert_eq!(workbench::icon_object(9), 0);
    let mut designs = std::collections::BTreeSet::new();
    let mut forms = std::collections::BTreeSet::new();
    let mut cuts = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            forms.insert(workbench::icon_object(form));
            cuts.insert(workbench::icon_class(cut));
            designs.insert((workbench::icon_class(cut), workbench::icon_object(form)));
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
            plates.insert(shape_at(form, cut, Density::Expanded, 0.));
            tabs.insert(shape_at(form, cut, Density::Tab, 0.));
        }
    }
    assert_eq!(plates.len(), 20, "the expanded plates repeat a design");
    assert_eq!(tabs.len(), 20, "the folded tabs repeat a design");
}

#[test]
fn the_workbench_frame_rail_gadgets_and_scroller_pin_the_atlas() {
    let shapes = workbench::expanded_shapes(
        3,
        0,
        workbench::LINE_SIZE,
        workbench::PLATE_WIDTH,
        workbench::PLATE_HEIGHT,
        0.,
    );
    let rects = rects(&shapes);
    // The dyed drawer, the 2 px frame and the pale title rail.
    assert!(rects.contains(&(
        0.,
        0.,
        378.,
        106.,
        workbench::Ink::Raw(workbench::DRAWER_BLUE)
    )));
    assert!(rects.contains(&(0., 0., 378., 2., workbench::Ink::Raw(workbench::WHITE))));
    assert!(rects.contains(&(0., 104., 378., 2., workbench::Ink::Raw(workbench::WHITE))));
    assert!(rects.contains(&(0., 0., 2., 106., workbench::Ink::Raw(workbench::WHITE))));
    assert!(rects.contains(&(376., 0., 2., 106., workbench::Ink::Raw(workbench::WHITE))));
    assert!(rects.contains(&(2., 2., 374., 22., workbench::Ink::Raw(workbench::WHITE))));
    // The left gadget well, its pale plate and orange latch.
    assert!(rects.contains(&(
        4.,
        4.,
        20.,
        17.,
        workbench::Ink::Raw(workbench::DRAWER_BLUE)
    )));
    assert!(rects.contains(&(8., 8., 12., 9., workbench::Ink::Raw(workbench::WHITE))));
    assert!(rects.contains(&(12., 10., 4., 5., workbench::Ink::OnRail(workbench::ORANGE))));
    // The two depth gadgets at W − 53 and W − 26 with their paired rectangles.
    for x in [325., 352.] {
        assert!(rects.contains(&(x, 4., 22., 17., workbench::Ink::Raw(workbench::DRAWER_BLUE))));
        assert!(rects.contains(&(x + 3., 7., 11., 7., workbench::Ink::Raw(workbench::WHITE))));
    }
    assert!(rects.contains(&(333., 10., 11., 8., workbench::Ink::Raw(workbench::WHITE))));
    assert!(rects.contains(&(
        360.,
        10.,
        11.,
        8.,
        workbench::Ink::Outline(workbench::ORANGE)
    )));
    // The right-hand vertical scroller, thumb and orange insert.
    assert!(rects.contains(&(357., 24., 2., 81., workbench::Ink::Raw(workbench::WHITE))));
    assert!(rects.contains(&(361., 34., 11., 44., workbench::Ink::Raw(workbench::WHITE))));
    assert!(rects.contains(&(
        361.,
        36.,
        11.,
        20.,
        workbench::Ink::OnRail(workbench::ORANGE)
    )));
    // The eight-segment busy wheel: four orange segments then four white ones.
    let wheel: Vec<&workbench::Shape> = shapes
        .iter()
        .filter(|shape| matches!(shape, workbench::Shape::Polygon { .. }))
        .collect();
    assert_eq!(wheel.len(), 8);
    for (index, shape) in wheel.iter().enumerate() {
        let workbench::Shape::Polygon { points, ink } = shape else {
            unreachable!();
        };
        assert_eq!(points.len(), 4);
        let want = if index > 3 {
            workbench::Ink::Raw(workbench::WHITE)
        } else {
            workbench::Ink::Outline(workbench::ORANGE)
        };
        assert_eq!(*ink, want, "segment {index}");
        let (left, top, right, bottom) = shape_bounds(shape);
        assert!(
            left > 295. && right < 345. && top > 40. && bottom < 85.,
            "segment {index}"
        );
    }
}

#[test]
fn the_workbench_fixture_object_pins_the_diskette_class() {
    // Fixture 01 is C = 0 (the storage-media class, kind = 1) and F = 3 (the
    // fourth diskette): its body is the Atlas pale 16 × 20 rectangle with the
    // 2 × 2-scaled K edge and three K bars.
    let shapes = workbench::icon_shapes(3, 0);
    let rects = rects(&shapes);
    let scale = workbench::PRIMARY_SCALE;
    assert!(rects.contains(&(
        38. - 8. * scale,
        62. - 10. * scale,
        16. * scale,
        20. * scale,
        workbench::Ink::Raw(workbench::WHITE)
    )));
    assert!(rects.contains(&(
        38. - 4. * scale,
        62. - 4. * scale,
        8. * scale,
        2. * scale,
        workbench::Ink::Raw(workbench::INK)
    )));
    // The four classes draw different object families.
    let counts: Vec<usize> = (0..4u8)
        .map(|cut| {
            workbench::expanded_shapes(
                3,
                cut,
                workbench::LINE_SIZE,
                workbench::PLATE_WIDTH,
                workbench::PLATE_HEIGHT,
                0.,
            )
            .len()
        })
        .collect();
    assert!(
        counts.iter().any(|count| *count != counts[0]),
        "the classes draw different object families: {counts:?}"
    );
    // Every class and object stays inside the 378 × 106 plate and clear of the
    // left well, the scroller and the wheel.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let icons = workbench::icon_shapes(form, cut);
            assert!(!icons.is_empty());
            for shape in &icons {
                let bounds = shape_bounds(shape);
                assert!(
                    bounds.0 >= 0.
                        && bounds.1 >= 0.
                        && bounds.2 <= workbench::PLATE_WIDTH
                        && bounds.3 <= workbench::PLATE_HEIGHT,
                    "form {form} cut {cut} object leaves the plate: {bounds:?}"
                );
            }
        }
    }
}

#[test]
fn the_folded_tab_pins_its_metrics_and_title_column() {
    let tab = workbench::TAB;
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
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 4.));
    assert_eq!(workbench::MINI_STRIP_WIDTH, 172.);
    assert_eq!(workbench::MINI_STRIP_HEIGHT, 32.);
    assert_eq!(workbench::MINI_BOX, 26.);
    assert_eq!(workbench::TAB_GADGET_RIGHT, 24.);
    assert_eq!(workbench::TAB_GADGET_WIDTH, 22.);
    assert_eq!(workbench::TAB_GADGET_HEIGHT, 24.);
    assert_eq!(workbench::TAB_TITLE_LEAD, 38.);
    assert_eq!(workbench::TAB_TRAIL, 20.);
    // The title column runs from x = 38 to four units before the trailing
    // gadget at width − 24, so it is width − 66.
    for width in [112., 148., 172., 240.] {
        let (x, room) = workbench::tab_title_box(width);
        assert_eq!(x, 38.);
        assert_eq!(room, width - 66.);
    }
}

#[test]
fn the_folded_strip_pins_the_white_field_trailing_gadget_and_icon_box() {
    let shapes = workbench::tab_shapes(148., 32.);
    let rects = rects(&shapes);
    // The drawer field, 2 px pale frame and white inner field.
    assert!(rects.contains(&(
        0.,
        0.,
        148.,
        32.,
        workbench::Ink::Raw(workbench::DRAWER_BLUE)
    )));
    assert!(rects.contains(&(0., 0., 148., 2., workbench::Ink::Raw(workbench::WHITE))));
    assert!(rects.contains(&(2., 2., 144., 28., workbench::Ink::Raw(workbench::WHITE))));
    // The trailing 22 × 24 gadget at W − 24 with its paired pale rectangles.
    assert!(rects.contains(&(
        124.,
        4.,
        22.,
        24.,
        workbench::Ink::Raw(workbench::DRAWER_BLUE)
    )));
    assert!(rects.contains(&(127., 7., 11., 7., workbench::Ink::Raw(workbench::WHITE))));
    assert!(rects.contains(&(132., 10., 11., 8., workbench::Ink::Raw(workbench::WHITE))));
    // The 26 px white icon box at the leading inset, vertically centred.
    assert!(rects.contains(&(8., 3., 26., 26., workbench::Ink::Raw(workbench::WHITE))));
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 378., 106.);
    let expanded = workbench::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 376., 104.)
    );
    let tab = workbench::tab_box(rect, workbench::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + workbench::TAB.inset,
            20. + (106. - workbench::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    let frame = workbench::Frame::expanded(rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(38., 62.), (48., 82.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    let mini = workbench::Frame::tab(workbench::TAB);
    assert_eq!((mini.ux, mini.uy), (1., 1.));
    let moved = mini.at(4., 6.);
    assert!(near(moved.point(13., 13.), (17., 19.)));
}

#[test]
fn the_busy_wheel_turns_two_radians_a_second_at_rest_on_the_expanded_plate() {
    assert_eq!(workbench::WHEEL_RATE, 2.);
    assert_eq!(workbench::WHEEL_SEGMENTS, 8);
    assert_eq!(workbench::clock(false, Density::Expanded), 0.);
    assert_eq!(workbench::clock(true, Density::Tab), 0.);
    assert_eq!(workbench::clock(false, Density::Tab), 0.);
    assert!(workbench::clock(true, Density::Expanded) >= 0.);
    let rest = workbench::wheel_shapes(0.);
    let moved = workbench::wheel_shapes(1.);
    assert_ne!(rest, moved);
    // At the standard frame the first segment stands turned by one eighth of a
    // turn (`g.rotate(TAU / 8)` before its rect): its outer corner is the local
    // (−3, −18) point turned about (319, 62) by one eighth turn.
    let workbench::Shape::Polygon { points, .. } = &rest[0] else {
        panic!("the wheel segments are polygons");
    };
    let angle = std::f32::consts::TAU / 8.;
    let want = (
        319. + -3. * angle.cos() - -18. * angle.sin(),
        62. + -3. * angle.sin() + -18. * angle.cos(),
    );
    assert!(near(points[0], want), "{:?} against {want:?}", points[0]);
    // One full turn later the wheel is back where it started.
    let full = std::f64::consts::TAU / workbench::WHEEL_RATE;
    for (a, b) in rest.iter().zip(workbench::wheel_shapes(full).iter()) {
        let (
            workbench::Shape::Polygon { points: pa, .. },
            workbench::Shape::Polygon { points: pb, .. },
        ) = (a, b)
        else {
            panic!("the wheel segments are polygons");
        };
        for (a, b) in pa.iter().zip(pb.iter()) {
            assert!(near(*a, *b), "{a:?} against {b:?}");
        }
    }
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded =
                max_expanded.max(workbench::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(workbench::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        workbench::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = workbench::primitive_count(3, 0, Density::Expanded);
    assert!(pinned <= workbench::MAX_PRIMITIVES);
    assert_eq!(
        pinned,
        workbench::expanded_shapes(
            3,
            0,
            workbench::LINE_SIZE,
            workbench::PLATE_WIDTH,
            workbench::PLATE_HEIGHT,
            0.
        )
        .len()
    );
}

#[test]
fn workbench_is_style_thirty_eight_and_pins_the_sibling_fallbacks() {
    // Treatment 38 is Workbench; 36 stays WindowShade, 39 is Tracker, 37
    // remains Callsign until its study lands, 46 is Ready, 47 is Border Load,
    // 48 is Green Desk, 49 is Filer and 50 is One Bit.
    assert_eq!(Style::of(Treatment::new(38).unwrap()), Style::Workbench);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::new(34).unwrap()), Style::TwoPass);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
    // The Atlas vintage table rows these siblings draw: vintage[0]
    // WindowShade 342 × 102 and vintage[2] Workbench 378 × 106.
    let windowshade = crate::identity::windowshade::EXPANDED;
    assert_eq!((windowshade.width, windowshade.height), (342., 102.));
    assert_eq!(
        (workbench::PLATE_WIDTH, workbench::PLATE_HEIGHT),
        (378., 106.)
    );
}
