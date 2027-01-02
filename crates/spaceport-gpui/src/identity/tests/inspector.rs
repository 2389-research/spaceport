// ABOUTME: Pins Inspector (Atlas vintageArt i = 8, treatment 44): the 345 × 98 NeXTSTEP plate, its tile, icon classes, recess, white plate and folded strip.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::inspector;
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

/// One owner at treatment 44, with the owner's accepted slot and code.
pub(super) fn inspector_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(inspector::TREATMENT).unwrap())
}

/// The plate's material on the Atlas deep field, after AX-02's contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    inspector::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    inspector::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One shape's numbers, flattened into bit patterns for a design signature.
fn push_shape(values: &mut Vec<u32>, shape: &inspector::Shape) {
    match shape {
        inspector::Shape::Rect {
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
        inspector::Shape::Line {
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
        inspector::Shape::Polyline { points, ink, width } => {
            for &(x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.extend([*ink, width.to_bits()]);
        }
        inspector::Shape::Disc {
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

/// One plate's geometry as plain bits at `density` and `step`: the expanded
/// plate's panel, tile, icon, close box, recess, white plate and status light,
/// or the folded strip and its mini icon. Two fixtures that drew the same
/// design would answer the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, step: u8) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in inspector::expanded_shapes(
                form,
                cut,
                TEXT_SIZE,
                inspector::PLATE_WIDTH,
                inspector::PLATE_HEIGHT,
                step,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in inspector::tab_shapes(inspector::TAB.width, inspector::TAB.height) {
                push_shape(&mut values, &shape);
            }
            for shape in inspector::tab_icon_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

#[test]
fn the_inspector_fixture_is_row_one_at_treatment_forty_four() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 44 prints P = 13420, so P = [1, 3, 4, 2, 0] and R = 0 reads
    // F = 1, C = 0, E = 1 with D = 1473909739.
    let treatment = Treatment::new(44).unwrap();
    assert_eq!(permutation::permutation(treatment), [1, 3, 4, 2, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "13420");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_473_909_739,
            dye: 0,
            form: 1,
            index: 1,
        }
    );
    assert_eq!(inspector::TREATMENT, 44);
    assert_eq!(inspector::icon_class(inputs.cut), 0, "the computer class");
    assert_eq!(inspector::icon_object(inputs.form), 1, "the second object");
}

#[test]
fn the_inspector_plate_pins_the_345_by_98_plate() {
    let expanded = inspector::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (345., 98.));
    assert_eq!((expanded.narrowest, expanded.widest), (345., 345.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, inspector::HEAD_GAP);
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, inspector::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(inspector::PLATE_WIDTH, 345.);
    assert_eq!(inspector::PLATE_HEIGHT, 98.);
    assert_eq!(inspector::BORDER, 1.);
    assert_eq!(inspector::HOST_PAD, 8.);
    assert_eq!(inspector::PAGE_FOOT, 2.);
    assert_eq!(inspector::RECESS_H, 70.);
    assert_eq!(inspector::HOST_PLATE_H, 52.);
}

#[test]
fn the_inspector_style_uses_the_atlas_sizes() {
    // The Atlas draws the project at 15 px, the host at 28 px and the ordinal
    // at 22 px against its 13 px folded line.
    assert_eq!(inspector::PROJECT_SIZE, 15.);
    assert_eq!(inspector::LINE_SIZE, 13.);
    assert!((inspector::PROJECT_SCALE - 15. / 13.).abs() < 1e-6);
    assert_eq!(inspector::HOST_SIZE, 28.);
    assert!((inspector::HOST_SCALE - 28. / 13.).abs() < 1e-6);
    assert_eq!(inspector::ORDINAL_SIZE, 22.);
    assert!((inspector::ORDINAL_SCALE - 22. / 13.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(44).unwrap()), Style::Inspector);
    assert_eq!(
        Style::Inspector.metrics(Density::Expanded),
        inspector::EXPANDED
    );
    assert_eq!(Style::Inspector.metrics(Density::Tab), inspector::TAB);
    assert_eq!(Style::Inspector.lead(), inspector::TEXT_LEAD);
    assert_eq!(Style::Inspector.trail(), inspector::TEXT_TRAIL);
    assert_eq!(Style::Inspector.pad(), inspector::HOST_PAD);
    assert_eq!(Style::Inspector.project_size(13.), 15.);
    assert_eq!(Style::Inspector.stub(), 0.);
    assert!((inspector::host_size(13.) - 28.).abs() < 1e-4);
    assert!((inspector::ordinal_size(13.) - 22.).abs() < 1e-4);
}

#[test]
fn the_inspector_title_pins_the_centred_column() {
    // The project is centred at x = 220 in a 180-unit column from 130 to 310,
    // leaving 35 units to the plate's right edge.
    assert_eq!(inspector::INSPECTOR_LEFT, 89.);
    assert_eq!(inspector::PROJECT_CENTRE_X, 220.);
    assert_eq!(inspector::PROJECT_MAX_WIDTH, 180.);
    assert_eq!(inspector::TEXT_LEAD, 130.);
    assert_eq!(inspector::TEXT_TRAIL, 35.);
    assert_eq!(
        inspector::TEXT_LEAD + inspector::PROJECT_MAX_WIDTH + inspector::TEXT_TRAIL,
        inspector::PLATE_WIDTH
    );
    assert_eq!(
        inspector::PLATE_WIDTH - inspector::TEXT_LEAD - inspector::TEXT_TRAIL,
        inspector::PROJECT_MAX_WIDTH
    );
    assert_eq!(
        inspector::TEXT_LEAD + inspector::PROJECT_MAX_WIDTH / 2.,
        inspector::PROJECT_CENTRE_X
    );
    assert_eq!(inspector::PROJECT_BASELINE, 19.);
    assert_eq!(inspector::HEAD_GAP, 6.);
}

#[test]
fn the_inspector_sheet_pins_the_host_and_ordinal() {
    // The host sits on the white plate at x = 111 with a 171-unit maximum and
    // an 8-unit pad; the ordinal sits on the grey recess at x = 300 with a
    // 43-unit room (W − 300 − 2).
    assert_eq!(inspector::HOST_LEAD, 111.);
    assert_eq!(inspector::HOST_MAX_WIDTH, 171.);
    assert_eq!(inspector::HOST_PAD, 8.);
    assert_eq!(inspector::ORDINAL_LEAD, 300.);
    assert_eq!(inspector::ORDINAL_BASELINE, 68.);
    assert_eq!(inspector::ORDINAL_TRAIL, 2.);
    assert_eq!(inspector::ORDINAL_ROOM, 43.);
    assert_eq!(
        inspector::ORDINAL_LEAD + inspector::ORDINAL_ROOM + inspector::ORDINAL_TRAIL,
        inspector::PLATE_WIDTH
    );
}

#[test]
fn the_inspector_sheet_pins_the_tile_plate_and_body_heights() {
    assert_eq!(inspector::TILE_BOX, (0., 8., 80., 80.));
    assert_eq!(inspector::TILE_RAIL, (2., 10., 76., 76., 2.));
    assert_eq!(inspector::ICON_ORIGIN, (8., 14., 2.7));
    assert_eq!(inspector::CLOSE, (16., 21., 4.));
    assert_eq!(inspector::RECESS_INSET, (91., 26.));
    assert_eq!(inspector::HOST_PLATE, (100., 192.));
    assert_eq!(inspector::LIGHT, (10., 80., 6., 3.));
    // At the body the recess top stays 26, the white plate starts at 35 (head
    // + 9) and the 98-unit plate does not grow.
    assert_eq!(inspector::project_baseline(13.), 19.);
    assert_eq!(inspector::project_top(13.), 5.);
    assert_eq!(inspector::head(13.), 26.);
    assert_eq!(inspector::host_plate_top(13.), 35.);
    assert_eq!(inspector::host_plate_height(13.), 52.);
    assert_eq!(inspector::recess_height(13.), 70.);
    assert_eq!(inspector::ordinal_baseline(13.), 68.);
    assert_eq!(inspector::plate_height(TEXT_SIZE), 98.);
}

#[test]
fn the_inspector_sheet_grows_with_larger_text() {
    let big = 24.;
    assert!(inspector::project_baseline(big) > 19.);
    assert!(inspector::head(big) > 26.);
    assert!(inspector::host_plate_top(big) > 35.);
    assert!(inspector::host_plate_height(big) > 52.);
    assert!(inspector::recess_height(big) > 70.);
    assert!(inspector::plate_height(big) > 98.);
    assert_eq!(
        inspector::plate_height(big),
        inspector::head(big) + inspector::recess_height(big) + inspector::PAGE_FOOT
    );
}

#[test]
fn the_inspector_icon_classes_and_objects_follow_c_and_f() {
    for cut in 0..4u8 {
        assert_eq!(inspector::icon_class(cut), cut);
    }
    for form in 0..5u8 {
        assert_eq!(inspector::icon_object(form), form);
    }
    // Past the study's four classes and five objects, the first is read.
    assert_eq!(inspector::icon_class(9), 0);
    assert_eq!(inspector::icon_object(9), 0);
    let mut designs = std::collections::BTreeSet::new();
    let mut forms = std::collections::BTreeSet::new();
    let mut cuts = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            forms.insert(inspector::icon_object(form));
            cuts.insert(inspector::icon_class(cut));
            designs.insert((inspector::icon_class(cut), inspector::icon_object(form)));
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
            plates.insert(shape_at(form, cut, Density::Expanded, 0));
            tabs.insert(shape_at(form, cut, Density::Tab, 0));
        }
    }
    assert_eq!(plates.len(), 20, "the expanded plates repeat a design");
    assert_eq!(tabs.len(), 20, "the folded tabs repeat a design");
    // Every icon class and object stays inside the 80 × 80 application tile.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let icons = inspector::icon_shapes(form, cut);
            assert!(!icons.is_empty());
            for shape in &icons {
                let bounds = shape_bounds(shape);
                assert!(
                    bounds.0 >= 0.
                        && bounds.1 >= inspector::TILE_BOX.1
                        && bounds.2 <= inspector::TILE_BOX.2
                        && bounds.3 <= inspector::TILE_BOX.1 + inspector::TILE_BOX.3,
                    "form {form} cut {cut} icon leaves the tile: {bounds:?}"
                );
            }
        }
    }
}

/// The filled rectangles of `shapes` as `(x, y, width, height, ink)`.
fn rects_of(shapes: &[inspector::Shape]) -> Vec<(f32, f32, f32, f32, u32)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            inspector::Shape::Rect {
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

/// Fixture 01's expanded shapes at the standard text size and rest step.
fn fixture_shapes(step: u8) -> Vec<inspector::Shape> {
    inspector::expanded_shapes(
        1,
        0,
        inspector::LINE_SIZE,
        inspector::PLATE_WIDTH,
        inspector::PLATE_HEIGHT,
        step,
    )
}

#[test]
fn the_inspector_shapes_pin_the_panel_and_tile() {
    let rects = rects_of(&fixture_shapes(0));
    // The black inspector panel `rect(89, 0, W − 89, H, K)` and its rail.
    assert!(rects.contains(&(89., 0., 256., 98., inspector::INK)));
    assert!(rects.contains(&(90., 1., 254., 1., inspector::RAIL)));
    assert!(rects.contains(&(90., 1., 1., 96., inspector::RAIL)));
    assert!(rects.contains(&(343., 1., 1., 96., inspector::BLACK)));
    assert!(rects.contains(&(90., 96., 254., 1., inspector::BLACK)));
    // The application tile `bevel(0, 8, 80, 80, #aaaaaa)` and its 2-unit rail.
    assert!(rects.contains(&(0., 8., 80., 80., inspector::TILE)));
    assert!(rects.contains(&(0., 8., 80., 1., inspector::WHITE)));
    assert!(rects.contains(&(0., 87., 80., 1., inspector::BLACK)));
    assert!(rects.contains(&(1., 9., 78., 1., inspector::BEVEL_LIGHT)));
    assert!(rects.contains(&(1., 86., 78., 1., inspector::GREY)));
    assert!(rects.contains(&(2., 10., 76., 2., inspector::WHITE)));
    assert!(rects.contains(&(2., 10., 2., 76., inspector::WHITE)));
    assert!(rects.contains(&(76., 10., 2., 76., inspector::TILE_SHADE)));
    assert!(rects.contains(&(2., 84., 76., 2., inspector::TILE_SHADE)));
}

#[test]
fn the_inspector_shapes_pin_the_close_box_and_cross() {
    let rects = rects_of(&fixture_shapes(0));
    // The close box `bevel(W − 21, 5, 16, 16, #c0c0c0)` and its cross.
    assert!(rects.contains(&(324., 5., 16., 16., inspector::SILVER)));
    assert!(rects.contains(&(324., 5., 16., 1., inspector::WHITE)));
    assert!(rects.contains(&(325., 19., 14., 1., inspector::GREY)));
    assert!(rects.contains(&(327., 9., 2., 1., inspector::INK)));
    assert!(rects.contains(&(334., 9., 2., 1., inspector::INK)));
    let cross = rects
        .iter()
        .filter(|&&(x, y, _, _, ink)| {
            ink == inspector::INK && (327. ..=334.).contains(&x) && (9. ..=16.).contains(&y)
        })
        .count();
    assert_eq!(cross, 16, "the close box's xmark draws sixteen 2 × 1 rects");
}

#[test]
fn the_inspector_shapes_pin_the_recess_white_plate_and_light() {
    let shapes = fixture_shapes(0);
    let rects = rects_of(&shapes);
    // The right recess `bevel(91, 26, 252, 70, #aaaaaa)`.
    assert!(rects.contains(&(91., 26., 252., 70., inspector::TILE)));
    assert!(rects.contains(&(91., 26., 252., 1., inspector::WHITE)));
    assert!(rects.contains(&(91., 95., 252., 1., inspector::BLACK)));
    assert!(rects.contains(&(92., 27., 250., 1., inspector::BEVEL_LIGHT)));
    assert!(rects.contains(&(92., 94., 250., 1., inspector::GREY)));
    // The recessed white host plate `bevel(100, 35, 192, 52, L, true)`.
    assert!(rects.contains(&(100., 35., 192., 52., inspector::WHITE)));
    assert!(rects.contains(&(100., 35., 192., 1., inspector::GREY)));
    assert!(rects.contains(&(100., 35., 1., 52., inspector::GREY)));
    assert!(rects.contains(&(291., 35., 1., 52., inspector::WHITE)));
    assert!(rects.contains(&(100., 86., 192., 1., inspector::WHITE)));
    assert!(rects.contains(&(101., 36., 190., 1., inspector::INK)));
    assert!(rects.contains(&(101., 36., 1., 50., inspector::INK)));
    assert!(rects.contains(&(290., 36., 1., 50., inspector::BEVEL_SHADE)));
    assert!(rects.contains(&(101., 85., 190., 1., inspector::BEVEL_SHADE)));
    // The status light at rest, and stepping along the tile's base.
    assert!(rects.contains(&(10., 80., 6., 3., inspector::YELLOW)));
    let stepped = fixture_shapes(3);
    assert!(!rects.contains(&(34., 80., 6., 3., inspector::YELLOW)));
    assert!(rects_of(&stepped).contains(&(34., 80., 6., 3., inspector::YELLOW)));
    assert_eq!(stepped.len(), shapes.len());
}

/// The bounding box of one shape, `(left, top, right, bottom)`, including its
/// stroke width.
pub(super) fn shape_bounds(shape: &inspector::Shape) -> (f32, f32, f32, f32) {
    match shape {
        inspector::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        inspector::Shape::Line {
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
        inspector::Shape::Polyline { points, width, .. } => {
            let half = width / 2.;
            let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
            let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            (min_x - half, min_y - half, max_x + half, max_y + half)
        }
        inspector::Shape::Disc {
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
fn the_status_light_steps_five_positions_a_second_only_expanded() {
    assert_eq!(inspector::LIGHT_RATE, 5.);
    assert_eq!(inspector::LIGHT_STEPS, 8);
    assert_eq!(inspector::LIGHT_STEP, 8.);
    assert_eq!(inspector::light_step(0.), 0);
    assert_eq!(inspector::light_step(0.19), 0);
    assert_eq!(inspector::light_step(0.2), 1);
    assert_eq!(inspector::light_step(0.4), 2);
    assert_eq!(inspector::light_step(1.6), 0);
    assert_eq!(inspector::light_step(1.8), 1);
    assert_eq!(inspector::light_x(0), 10.);
    let xs: Vec<f32> = (0..inspector::LIGHT_STEPS)
        .map(inspector::light_x)
        .collect();
    assert_eq!(xs.first().copied(), Some(10.));
    assert_eq!(xs.last().copied(), Some(66.));
    for pair in xs.windows(2) {
        assert!((pair[1] - pair[0] - 8.).abs() < 1e-6);
    }
    // The 6-wide light stays inside the 80-unit tile across its eight steps.
    assert!(inspector::light_x(inspector::LIGHT_STEPS - 1) + inspector::LIGHT.2 <= 80.);
    assert_eq!(inspector::clock(false, Density::Expanded), 0.);
    assert_eq!(inspector::clock(true, Density::Tab), 0.);
    assert_eq!(inspector::clock(false, Density::Tab), 0.);
    assert!(inspector::clock(true, Density::Expanded) >= 0.);
    // Only the light's x moves with the step: the rest of the plate is a
    // step-independent prefix of the signature.
    let rest = inspector::expanded_shapes(
        1,
        0,
        inspector::LINE_SIZE,
        inspector::PLATE_WIDTH,
        inspector::PLATE_HEIGHT,
        0,
    );
    let moved = inspector::expanded_shapes(
        1,
        0,
        inspector::LINE_SIZE,
        inspector::PLATE_WIDTH,
        inspector::PLATE_HEIGHT,
        7,
    );
    assert_eq!(rest.len(), moved.len());
    assert_eq!(rest[..rest.len() - 1], moved[..moved.len() - 1]);
    assert_eq!(
        rest.last(),
        Some(&inspector::Shape::Rect {
            x: 10.,
            y: 80.,
            width: 6.,
            height: 3.,
            ink: inspector::YELLOW,
        })
    );
    assert_eq!(
        moved.last(),
        Some(&inspector::Shape::Rect {
            x: 66.,
            y: 80.,
            width: 6.,
            height: 3.,
            ink: inspector::YELLOW,
        })
    );
}

#[test]
fn the_folded_tab_pins_its_metrics_and_title_column() {
    let tab = inspector::TAB;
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
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 25., 2.));
    assert_eq!(tab.gap, 4.);
    assert_eq!(inspector::TAB_TILE_X, 2.);
    assert_eq!(inspector::TAB_TILE_Y, 3.);
    assert_eq!(inspector::TAB_TILE_WIDTH, 25.);
    assert_eq!(inspector::TAB_TILE_HEIGHT, 26.);
    assert_eq!(inspector::TAB_CLOSE_Y, 8.);
    assert_eq!(inspector::TAB_TITLE_MAX, 123.);
    assert_eq!(inspector::TAB_TRAIL, 16.);
}

#[test]
fn the_folded_tab_never_lets_the_title_touch_either_control() {
    let tab = inspector::TAB;
    // The title sits between the 25 px tile box and the 16 px close box, never
    // exceeding the Atlas 123 units.
    for width in [112., 148., 172., 182., 240.] {
        let (x, room) = inspector::tab_title_box(width);
        let left_control = tab.inset + tab.mark;
        let right_close = width - tab.inset - inspector::TAB_TRAIL;
        assert!(
            x >= left_control + tab.mark_gap - 1e-4
                && x + room <= right_close + 1e-4
                && room <= inspector::TAB_TITLE_MAX + 1e-4,
            "width {width}: title {x}..{} against controls",
            x + room
        );
    }
    assert_eq!(inspector::tab_title_box(112.), (35., 53.));
    assert_eq!(inspector::tab_title_box(148.), (35., 89.));
    assert_eq!(inspector::tab_title_box(172.), (35., 113.));
    assert_eq!(inspector::tab_title_box(182.), (35., 123.));
    assert_eq!(inspector::tab_title_box(240.), (64., 123.));
}

#[test]
fn the_folded_strip_pins_the_tile_bevel_and_close_box() {
    let shapes = inspector::tab_shapes(148., 32.);
    let rects: Vec<(f32, f32, f32, f32, u32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            inspector::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect();
    // The black panel and its rail.
    assert!(rects.contains(&(0., 0., 148., 32., inspector::INK)));
    assert!(rects.contains(&(1., 1., 146., 1., inspector::RAIL)));
    assert!(rects.contains(&(1., 1., 1., 30., inspector::RAIL)));
    assert!(rects.contains(&(146., 1., 1., 30., inspector::BLACK)));
    assert!(rects.contains(&(1., 30., 146., 1., inspector::BLACK)));
    // The 25 × 26 tile bevel at the 8 px inset, y = 3.
    assert!(rects.contains(&(8., 3., 25., 26., inspector::SILVER)));
    assert!(rects.contains(&(8., 3., 25., 1., inspector::WHITE)));
    assert!(rects.contains(&(8., 28., 25., 1., inspector::BLACK)));
    assert!(rects.contains(&(9., 4., 23., 1., inspector::BEVEL_LIGHT)));
    // The 16 px close box at the trailing inset, y = 8, and its cross.
    assert!(rects.contains(&(124., 8., 16., 16., inspector::SILVER)));
    assert!(rects.contains(&(127., 12., 2., 1., inspector::INK)));
    assert!(rects.contains(&(134., 12., 2., 1., inspector::INK)));
    // The folded strip draws no status light and no recess.
    assert!(
        !rects
            .iter()
            .any(|&(_, _, _, _, ink)| ink == inspector::YELLOW)
    );
    assert!(!rects.contains(&(91., 26., 252., 70., inspector::TILE)));
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 345., 98.);
    let expanded = inspector::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 343., 96.)
    );
    let tab = inspector::tab_box(rect, inspector::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (18., 23., 25., 26.)
    );
    let frame = inspector::Frame::expanded(rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(8., 14.), (18., 34.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    let mini = inspector::Frame::tab(inspector::TAB);
    let unit = 25. / inspector::TAB_TILE_WIDTH;
    assert!((mini.ux - unit).abs() < 1e-6);
    assert!(near(mini.point(2., 3.), (0., 0.)));
    assert!(near(mini.point(15., 16.), (13., 13.)));
    let moved = mini.at(4., 6.);
    assert!(near(moved.point(2., 3.), (4., 6.)));
    assert!(near(moved.point(15., 16.), (17., 19.)));
    assert_eq!(inspector::ordinal_scale(20., 12., 43., 22.), 1.);
    assert!((inspector::ordinal_scale(86., 20., 43., 22.) - 0.5).abs() < 1e-6);
    assert!((inspector::ordinal_scale(20., 44., 43., 22.) - 0.5).abs() < 1e-6);
    assert_eq!(inspector::ordinal_scale(0., 0., 43., 22.), 1.);
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded =
                max_expanded.max(inspector::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(inspector::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        inspector::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = inspector::primitive_count(1, 0, Density::Expanded);
    assert!(pinned <= inspector::MAX_PRIMITIVES);
    assert_eq!(
        pinned,
        inspector::expanded_shapes(
            1,
            0,
            inspector::LINE_SIZE,
            inspector::PLATE_WIDTH,
            inspector::PLATE_HEIGHT,
            0
        )
        .len()
    );
}

#[test]
fn inspector_is_style_forty_four_and_pins_the_sibling_fallbacks() {
    // Treatment 44 is Inspector; 36 is WindowShade, 43 is Photon, 45 is
    // Callsign until its study lands, 46 is Ready, 47 is Border Load, 48
    // is Green Desk.
    assert_eq!(Style::of(Treatment::new(44).unwrap()), Style::Inspector);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(43).unwrap()), Style::Photon);
    assert_eq!(Style::of(Treatment::new(45).unwrap()), Style::Callsign);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
