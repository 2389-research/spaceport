// ABOUTME: Pins Network Neighbor (Atlas vintageArt i = 1, treatment 37): the 359 × 108 Windows 95 plate, its controls, icon families, channel and folded strip.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::networkneighbor;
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

/// One owner at treatment 37, with the owner's accepted slot and code.
pub(super) fn networkneighbor_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(networkneighbor::TREATMENT).unwrap())
}

/// The plate's material on the Atlas pale vintage field, after AX-02's
/// contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    networkneighbor::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    networkneighbor::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// Whether two floats are within a hair of each other.
pub(super) fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

/// One shape's numbers, flattened into bit patterns for a design signature.
fn push_shape(values: &mut Vec<u32>, shape: &networkneighbor::Shape) {
    match shape {
        networkneighbor::Shape::Rect {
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
        networkneighbor::Shape::Line {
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
        networkneighbor::Shape::Polyline { points, ink, width } => {
            for &(x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.extend([*ink, width.to_bits()]);
        }
        networkneighbor::Shape::Disc {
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
/// frame, title bar, controls, connection diagram, channel and motion, or the
/// folded strip and its mini icon. Two fixtures that drew the same design would
/// answer the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, elapsed: f64) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in networkneighbor::expanded_shapes(
                form,
                cut,
                TEXT_SIZE,
                networkneighbor::PLATE_WIDTH,
                networkneighbor::PLATE_HEIGHT,
                elapsed,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in
                networkneighbor::tab_shapes(networkneighbor::TAB.width, networkneighbor::TAB.height)
            {
                push_shape(&mut values, &shape);
            }
            for shape in networkneighbor::tab_icon_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The bounding box of one shape, `(left, top, right, bottom)`, including its
/// stroke width.
pub(super) fn shape_bounds(shape: &networkneighbor::Shape) -> (f32, f32, f32, f32) {
    match shape {
        networkneighbor::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        networkneighbor::Shape::Line {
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
        networkneighbor::Shape::Polyline { points, width, .. } => {
            let half = width / 2.;
            let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
            let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            (min_x - half, min_y - half, max_x + half, max_y + half)
        }
        networkneighbor::Shape::Disc {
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

/// The expanded plate's shapes for one form, cut and clock instant.
fn expanded_at(form: u8, cut: u8, elapsed: f64) -> Vec<networkneighbor::Shape> {
    networkneighbor::expanded_shapes(
        form,
        cut,
        networkneighbor::LINE_SIZE,
        networkneighbor::PLATE_WIDTH,
        networkneighbor::PLATE_HEIGHT,
        elapsed,
    )
}

/// The raw inks of one plate's shapes, in painting order.
fn rects(shapes: &[networkneighbor::Shape]) -> Vec<(f32, f32, f32, f32, u32)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            networkneighbor::Shape::Rect {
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

/// How many channel segments in `rects` paint `ink`.
fn segment_count(rects: &[(f32, f32, f32, f32, u32)], ink: u32) -> usize {
    rects
        .iter()
        .filter(|&&(_, y, _, height, colour)| close(y, 76.) && close(height, 13.) && colour == ink)
        .count()
}

/// Whether a channel segment at `x` in `rects` paints `ink`.
fn has_segment(rects: &[(f32, f32, f32, f32, u32)], x: f32, ink: u32) -> bool {
    rects.iter().any(|&(left, y, width, height, colour)| {
        close(left, x) && close(y, 76.) && close(width, 9.) && close(height, 13.) && colour == ink
    })
}

#[test]
fn the_networkneighbor_sheet_fixture_is_row_one_at_treatment_thirty_seven() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 37 prints P = 21340, so P = [2, 1, 3, 4, 0] and R = 0 reads
    // F = 2, C = 0, E = 2 with D = 344500328.
    let treatment = Treatment::new(37).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 1, 3, 4, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "21340");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 344_500_328,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    assert_eq!(networkneighbor::TREATMENT, 37);
    assert_eq!(
        networkneighbor::icon_class(inputs.cut),
        0,
        "the computer class"
    );
    assert_eq!(
        networkneighbor::icon_object(inputs.form),
        2,
        "the third object"
    );
    assert_eq!(
        networkneighbor::companion_object(inputs.form),
        4,
        "the companion repeats the class at (F + 2) mod 5"
    );
}

#[test]
fn the_networkneighbor_plate_pins_the_359_by_108_plate() {
    let expanded = networkneighbor::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (359., 108.));
    assert_eq!((expanded.narrowest, expanded.widest), (359., 359.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 4.);
    assert_eq!(expanded.inset, networkneighbor::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(networkneighbor::PLATE_WIDTH, 359.);
    assert_eq!(networkneighbor::PLATE_HEIGHT, 108.);
    assert_eq!(networkneighbor::CANVAS_WIDTH, 359.);
    assert_eq!(networkneighbor::CANVAS_HEIGHT, 108.);
    assert_eq!(networkneighbor::BORDER, 1.);
    assert_eq!(networkneighbor::V_PAD, 10.);
    assert_eq!(networkneighbor::BOTTOM_MARGIN, 15.);
    assert_eq!(networkneighbor::TITLE_BAR, 22.);
}

#[test]
fn the_networkneighbor_style_uses_the_atlas_sizes() {
    // The Atlas draws the project at 15 px and the ordinal at 13 px: the body
    // is the 13 px line, so the project is 15/13 body and the host 27/13 body.
    assert_eq!(networkneighbor::PROJECT_SIZE, 15.);
    assert_eq!(networkneighbor::LINE_SIZE, 13.);
    assert!((networkneighbor::PROJECT_SCALE - 15. / 13.).abs() < 1e-6);
    assert_eq!(networkneighbor::HOST_SIZE, 27.);
    assert!((networkneighbor::HOST_SCALE - 27. / 13.).abs() < 1e-6);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(
        Style::NetworkNeighbor.metrics(Density::Expanded),
        networkneighbor::EXPANDED
    );
    assert_eq!(
        Style::NetworkNeighbor.metrics(Density::Tab),
        networkneighbor::TAB
    );
    assert_eq!(Style::NetworkNeighbor.lead(), networkneighbor::TEXT_LEAD);
    assert_eq!(Style::NetworkNeighbor.trail(), networkneighbor::TEXT_TRAIL);
    assert_eq!(Style::NetworkNeighbor.pad(), networkneighbor::V_PAD);
    assert_eq!(Style::NetworkNeighbor.project_size(13.), 15.);
    assert_eq!(Style::NetworkNeighbor.stub(), 0.);
}

#[test]
fn the_networkneighbor_title_pins_the_band_and_project_column() {
    // The project is `txt(project, 31, 20, 15, …, W − 100)` on the 359-unit
    // plate: 259 units from x = 31, leaving 69 to the trailing edge.
    assert_eq!(networkneighbor::TITLE_TOP, 3.);
    assert_eq!(networkneighbor::TITLE_BAR, 22.);
    assert_eq!(networkneighbor::TITLE_PAD, 3.);
    assert_eq!(networkneighbor::TITLE_LEAD, 31.);
    assert_eq!(networkneighbor::PROJECT_MAX_WIDTH, 259.);
    assert_eq!(networkneighbor::TEXT_LEAD, 31.);
    assert_eq!(networkneighbor::TEXT_TRAIL, 69.);
    assert_eq!(
        networkneighbor::TEXT_LEAD
            + networkneighbor::PROJECT_MAX_WIDTH
            + networkneighbor::TEXT_TRAIL,
        networkneighbor::PLATE_WIDTH
    );
    let room =
        networkneighbor::PLATE_WIDTH - networkneighbor::TEXT_LEAD - networkneighbor::TEXT_TRAIL;
    assert_eq!(room, networkneighbor::PROJECT_MAX_WIDTH);
    assert_eq!(networkneighbor::title_height(13.), 22.);
    assert!((networkneighbor::title_height(26.) - 36.).abs() < 1e-4);
    assert_eq!(networkneighbor::title_height(12.), 22.);
    assert_eq!(networkneighbor::plate_height(13.), 108.);
    assert_eq!(networkneighbor::plate_height(12.), 108.);
    assert!(networkneighbor::plate_height(24.) > 108.);
}

#[test]
fn the_networkneighbor_host_and_channel_pin_their_atlas_origins() {
    assert_eq!(networkneighbor::HOST_LEAD, 91.);
    assert_eq!(networkneighbor::HOST_MAX_WIDTH, 155.);
    assert_eq!(networkneighbor::ORDINAL_LEAD, 284.);
    assert_eq!(networkneighbor::HOST_BASELINE, 62.);
    assert_eq!(networkneighbor::ORDINAL_BASELINE, 57.);
    assert_eq!(networkneighbor::HOST_TOP, 35.);
    assert_eq!(networkneighbor::ORDINAL_TOP, 44.);
    assert_eq!(networkneighbor::CHANNEL_ORIGIN, (91., 72.));
    assert_eq!(networkneighbor::CHANNEL_WIDTH, 251.);
    assert_eq!(networkneighbor::CHANNEL_HEIGHT, 21.);
    assert_eq!(networkneighbor::CHANNEL_COUNT, 21);
    assert_eq!(networkneighbor::CHANNEL_TRAIL, 5);
    assert_eq!(networkneighbor::DATA_ORIGIN, (44., 34.));
    assert_eq!(networkneighbor::DATA_STEPS, 9);
    assert_eq!(networkneighbor::PRIMARY_ICON, (10., 32.));
    assert_eq!(networkneighbor::COMPANION_ICON, (52., 58.));
    assert_eq!(networkneighbor::CONNECTOR_VERTICAL, (24., 72., 3., 13.));
    assert_eq!(networkneighbor::CONNECTOR_HORIZONTAL, (24., 84., 28., 3.));
}

#[test]
fn the_networkneighbor_icon_classes_objects_and_companion_follow_c_and_f() {
    for cut in 0..4u8 {
        assert_eq!(networkneighbor::icon_class(cut), cut);
    }
    for form in 0..5u8 {
        assert_eq!(networkneighbor::icon_object(form), form);
        assert_eq!(
            networkneighbor::companion_object(form),
            (form + 2) % 5,
            "form {form}"
        );
    }
    // Past the study's four classes and five objects, the first is read.
    assert_eq!(networkneighbor::icon_class(9), 0);
    assert_eq!(networkneighbor::icon_object(9), 0);
    assert_eq!(networkneighbor::companion_object(9), 2);
    let mut plates = std::collections::BTreeSet::new();
    let mut tabs = std::collections::BTreeSet::new();
    let mut forms = std::collections::BTreeSet::new();
    let mut cuts = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            forms.insert(networkneighbor::icon_object(form));
            cuts.insert(networkneighbor::icon_class(cut));
            plates.insert(shape_at(form, cut, Density::Expanded, 0.));
            tabs.insert(shape_at(form, cut, Density::Tab, 0.));
        }
    }
    assert_eq!(forms.len(), 5);
    assert_eq!(cuts.len(), 4);
    assert_eq!(plates.len(), 20, "the expanded plates repeat a design");
    assert_eq!(tabs.len(), 20, "the folded tabs repeat a design");
}

#[test]
fn the_networkneighbor_icon_families_draw_distinct_objects_inside_the_plate() {
    // The title icon is always the primary, while the companion repeats the
    // selected class with `(F + 2) mod 5`; fixture 01's form 2 draws screen 2
    // in the title icon and primary, and companion body 4.
    let shapes = expanded_at(2, 0, 0.);
    let inks: Vec<u32> = shapes.iter().flat_map(|shape| shape.inks()).collect();
    assert!(inks.contains(&networkneighbor::COMPUTER_SCREEN[2]));
    assert!(inks.contains(&networkneighbor::COMPUTER_BODY[2]));
    assert!(inks.contains(&networkneighbor::COMPUTER_BODY[4]));
    assert!(!inks.contains(&networkneighbor::COMPUTER_BODY[0]));
    // Each cut selects a different icon class: the four classes' shape counts
    // differ and a diskette class draws stroked discs.
    let counts: Vec<usize> = (0..4u8).map(|cut| expanded_at(2, cut, 0.).len()).collect();
    assert!(
        counts.iter().any(|count| *count != counts[0]),
        "the cutting classes draw different icon families: {counts:?}"
    );
    let diskettes = expanded_at(1, 1, 0.);
    assert!(
        diskettes
            .iter()
            .any(|shape| matches!(shape, networkneighbor::Shape::Disc { .. }))
    );
    // Every icon class and object stays inside the 359 × 108 plate.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            check_plate_bounds(form, cut);
        }
    }
}

/// Whether every shape of `form` and `cut` lies inside the 359 × 108 plate.
fn check_plate_bounds(form: u8, cut: u8) {
    let shapes = expanded_at(form, cut, 0.);
    assert!(!shapes.is_empty());
    for shape in &shapes {
        let bounds = shape_bounds(shape);
        assert!(
            bounds.0 >= 0.
                && bounds.1 >= 0.
                && bounds.2 <= networkneighbor::PLATE_WIDTH
                && bounds.3 <= networkneighbor::PLATE_HEIGHT,
            "form {form} cut {cut} leaves the plate: {bounds:?}"
        );
    }
}

#[test]
fn the_networkneighbor_frame_and_controls_pin_the_title_bar() {
    let shapes = expanded_at(2, 0, 0.);
    let rects = rects(&shapes);
    // The outer frame's rails without a fill, and the 3..356 title bar.
    for rect in [
        (0., 0., 359., 1., networkneighbor::WHITE),
        (0., 0., 1., 108., networkneighbor::WHITE),
        (358., 0., 1., 108., networkneighbor::BLACK),
        (0., 107., 359., 1., networkneighbor::BLACK),
        (1., 1., 357., 1., networkneighbor::BEVEL_LIGHT),
        (1., 1., 1., 106., networkneighbor::BEVEL_LIGHT),
        (357., 1., 1., 106., networkneighbor::GREY),
        (1., 106., 357., 1., networkneighbor::GREY),
        (3., 3., 353., 22., networkneighbor::NAVY),
        (5., 4., 23., 20., networkneighbor::WELL),
    ] {
        assert!(rects.contains(&rect), "missing frame rect {rect:?}");
    }
    assert!(!rects.contains(&(0., 0., 359., 108., networkneighbor::SILVER)));
    // The three window controls at x = 296, their bevel faces, the minimize
    // bar, the maximize box and the close xmark.
    for x in [296., 314., 335.] {
        assert!(rects.contains(&(x, 5., 18., 17., networkneighbor::SILVER)));
    }
    for rect in [
        (300., 17., 8., 2., networkneighbor::INK),
        (318., 9., 10., 1., networkneighbor::INK),
        (318., 17., 10., 1., networkneighbor::INK),
        (318., 9., 1., 9., networkneighbor::INK),
        (327., 9., 1., 9., networkneighbor::INK),
        (318., 10., 10., 1., networkneighbor::INK),
        (339., 9., 2., 1., networkneighbor::INK),
        (346., 9., 2., 1., networkneighbor::INK),
        (339., 16., 2., 1., networkneighbor::INK),
    ] {
        assert!(rects.contains(&rect), "missing control rect {rect:?}");
    }
}

#[test]
fn the_networkneighbor_connector_and_channel_pin_the_bars_and_segments() {
    let shapes = expanded_at(2, 0, 0.);
    let rects = rects(&shapes);
    // The connector bars and the recessed channel bevel.
    for rect in [
        (24., 72., 3., 13., networkneighbor::GREY),
        (24., 84., 28., 3., networkneighbor::GREY),
        (91., 72., 251., 21., networkneighbor::SILVER),
        (91., 72., 251., 1., networkneighbor::GREY),
        (341., 72., 1., 21., networkneighbor::WHITE),
        (92., 73., 249., 1., networkneighbor::INK),
        (340., 73., 1., 19., networkneighbor::BEVEL_SHADE),
        (44., 34., 6., 4., networkneighbor::NAVY),
        (44., 34., 4., 1., networkneighbor::WHITE),
        (95., 76., 9., 13., networkneighbor::NAVY),
    ] {
        assert!(rects.contains(&rect), "missing diagram rect {rect:?}");
    }
    // The first channel segment is lit at the rest frame and the remaining 20
    // are dimmed.
    let step = (networkneighbor::CHANNEL_WIDTH - 2. * networkneighbor::CHANNEL_INSET)
        / networkneighbor::CHANNEL_COUNT as f32;
    assert!(has_segment(
        &rects,
        95. + step,
        networkneighbor::CHANNEL_DIM
    ));
    assert_eq!(segment_count(&rects, networkneighbor::CHANNEL_DIM), 20);
    assert_eq!(segment_count(&rects, networkneighbor::NAVY), 1);
    assert_eq!(rects.len(), shapes.len());
    // The activity channel stays at the 72 origin at the body size and the
    // plate never paints a field fill of its own.
    assert!(rects.contains(&(91., 72., 251., 21., networkneighbor::SILVER)));
}

#[test]
fn the_data_block_and_channel_sweep_move_while_the_static_plate_stays_fixed() {
    let base = networkneighbor::expanded_shapes(
        2,
        0,
        networkneighbor::LINE_SIZE,
        networkneighbor::PLATE_WIDTH,
        networkneighbor::PLATE_HEIGHT,
        0.,
    );
    let moved = networkneighbor::expanded_shapes(
        2,
        0,
        networkneighbor::LINE_SIZE,
        networkneighbor::PLATE_WIDTH,
        networkneighbor::PLATE_HEIGHT,
        0.5,
    );
    assert_eq!(base.len(), moved.len());
    let motion = 2 + networkneighbor::CHANNEL_COUNT;
    assert_eq!(
        base[..base.len() - motion],
        moved[..moved.len() - motion],
        "only the motion callbacks change with the clock"
    );
    assert_ne!(base, moved);
    let rects = rects(&moved);
    // At t = 0.5, floor(8t) = 4 and floor(5t) = 2: the block sits at
    // (44 + 8, 34 + 8) and segments 0..2 are lit.
    assert!(rects.contains(&(52., 42., 6., 4., networkneighbor::NAVY)));
    assert!(rects.contains(&(52., 42., 4., 1., networkneighbor::WHITE)));
    let step = (networkneighbor::CHANNEL_WIDTH - 2. * networkneighbor::CHANNEL_INSET)
        / networkneighbor::CHANNEL_COUNT as f32;
    assert_eq!(
        segment_count(&rects, networkneighbor::NAVY),
        3,
        "segments 0, 1 and 2 are lit"
    );
    assert!(has_segment(
        &rects,
        95. + 3. * step,
        networkneighbor::CHANNEL_DIM
    ));
}

#[test]
fn the_folded_tab_pins_its_metrics_and_key_column() {
    let tab = networkneighbor::TAB;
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
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (4., 22., 2.));
    assert_eq!(tab.gap, 7.);
    assert_eq!(networkneighbor::MINI_STRIP_WIDTH, 172.);
    assert_eq!(networkneighbor::MINI_BOX, 22.);
    assert_eq!(networkneighbor::TAB_TITLE_MAX, 111.);
    assert_eq!(networkneighbor::TAB_TRAIL, 27.);
    assert_eq!(networkneighbor::TAB_BEVEL_WIDTH, 18.);
    assert_eq!(networkneighbor::TAB_BEVEL_GAP, 9.);
    assert_eq!(networkneighbor::TAB_TITLE_LEAD, 28.);
}

#[test]
fn the_folded_tab_never_lets_the_key_touch_the_well_or_right_bevel() {
    let tab = networkneighbor::TAB;
    // The key starts at x = 28, is capped at 111 units, and stops 9 units
    // short of the reserved 18 px bevel.
    for width in [112., 148., 170., 200., 240.] {
        let (x, room) = networkneighbor::tab_title_box(width);
        let right_bevel = width - tab.inset - networkneighbor::TAB_BEVEL_WIDTH;
        assert_eq!(x, 28.);
        assert!(
            x + room <= right_bevel - networkneighbor::TAB_BEVEL_GAP + 1e-4,
            "width {width}: key {x}..{} against bevel at {right_bevel}",
            x + room
        );
        assert!(room <= networkneighbor::TAB_TITLE_MAX + 1e-4);
    }
    assert_eq!(networkneighbor::tab_title_box(112.).1, 53.);
    assert_eq!(networkneighbor::tab_title_box(148.).1, 89.);
    assert_eq!(networkneighbor::tab_title_box(170.).1, 111.);
    assert_eq!(networkneighbor::tab_title_box(240.).1, 111.);
}

#[test]
fn the_folded_strip_pins_the_running_title_well_and_bevel() {
    let shapes = networkneighbor::tab_shapes(148., 32.);
    let rects = rects(&shapes);
    assert!(rects.contains(&(0., 0., 148., 1., networkneighbor::WHITE)));
    assert!(rects.contains(&(147., 0., 1., 32., networkneighbor::BLACK)));
    assert!(rects.contains(&(3., 3., 142., 26., networkneighbor::NAVY)));
    assert!(rects.contains(&(4., 5., 22., 22., networkneighbor::WELL)));
    assert!(rects.contains(&(126., 7., 18., 17., networkneighbor::SILVER)));
    assert!(rects.contains(&(130., 19., 8., 2., networkneighbor::INK)));
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_well() {
    let rect = Rect::new(10., 20., 359., 108.);
    let expanded = networkneighbor::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 357., 106.)
    );
    let tab = networkneighbor::tab_box(rect, networkneighbor::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + networkneighbor::TAB.inset,
            20. + (108. - networkneighbor::TAB.mark) / 2.,
            22.,
            22.
        )
    );
    let frame = networkneighbor::Frame::expanded(rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(14., 35.), (24., 55.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    let mini = networkneighbor::Frame::tab(networkneighbor::TAB);
    assert_eq!((mini.ux, mini.uy), (1., 1.));
    assert!(near(mini.point(16., 16.), (16., 16.)));
    let moved = mini.at(4., 5.);
    assert!(near(moved.point(0., 1.), (4., 6.)));
}

#[test]
fn the_data_block_and_channel_sweep_stand_at_the_rest_frame() {
    assert_eq!(networkneighbor::DATA_RATE, 8.);
    assert_eq!(networkneighbor::CHANNEL_RATE, 5.);
    assert_eq!(networkneighbor::data_step(0.), 0.);
    assert_eq!(networkneighbor::data_step(0.13), 1.);
    assert_eq!(networkneighbor::data_step(0.5), 4.);
    assert_eq!(networkneighbor::data_step(1.0), 8.);
    assert_eq!(
        networkneighbor::data_step(1.2),
        0.,
        "wraps after nine steps"
    );
    assert_eq!(networkneighbor::channel_sweep(0.), 0);
    assert_eq!(networkneighbor::channel_sweep(0.2), 1);
    assert_eq!(networkneighbor::channel_sweep(0.5), 2);
    assert_eq!(networkneighbor::channel_sweep(5.0), 0, "wraps after 25");
    assert_eq!(networkneighbor::clock(false, Density::Expanded), 0.);
    assert_eq!(networkneighbor::clock(true, Density::Tab), 0.);
    assert_eq!(networkneighbor::clock(false, Density::Tab), 0.);
    assert!(networkneighbor::clock(true, Density::Expanded) >= 0.);
    assert_eq!(
        networkneighbor::data_step(networkneighbor::clock(false, Density::Expanded)),
        0.
    );
    assert_eq!(
        networkneighbor::channel_sweep(networkneighbor::clock(true, Density::Tab)),
        0
    );
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded = max_expanded.max(networkneighbor::primitive_count(
                form,
                cut,
                Density::Expanded,
            ));
            max_tab = max_tab.max(networkneighbor::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        networkneighbor::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = networkneighbor::primitive_count(2, 0, Density::Expanded);
    assert!(pinned <= networkneighbor::MAX_PRIMITIVES);
    assert_eq!(
        pinned,
        networkneighbor::expanded_shapes(
            2,
            0,
            networkneighbor::LINE_SIZE,
            networkneighbor::PLATE_WIDTH,
            networkneighbor::PLATE_HEIGHT,
            0.
        )
        .len()
    );
}

#[test]
fn networkneighbor_is_style_thirty_seven_and_pins_the_sibling_fallbacks() {
    // Treatment 37 is Network Neighbor; 36 is WindowShade, 35 is Raster Rush,
    // 38 is Workbench, 39 is Tracker, 40 is Pinstripe, 42 is Workplace, 44 is
    // Inspector, 46 is Ready, 47 is Border Load and 48 is Green Desk; 45
    // still falls back to Callsign at this head.
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::new(34).unwrap()), Style::TwoPass);
    assert_eq!(Style::of(Treatment::new(38).unwrap()), Style::Workbench);
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(Style::of(Treatment::new(42).unwrap()), Style::Workplace);
    assert_eq!(Style::of(Treatment::new(44).unwrap()), Style::Inspector);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
