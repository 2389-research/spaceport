// ABOUTME: Pins WindowShade (Atlas vintageArt i = 0, treatment 36): the 342 × 102 Mac OS 9 plate, its controls, icon classes and folded strip.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::windowshade;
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

/// One owner at treatment 36, with the owner's accepted slot and code.
pub(super) fn windowshade_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(windowshade::TREATMENT).unwrap())
}

/// The plate's material on the Atlas pale vintage field, after AX-02's
/// contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    windowshade::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    windowshade::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One shape's numbers, flattened into bit patterns for a design signature.
fn push_shape(values: &mut Vec<u32>, shape: &windowshade::Shape) {
    match shape {
        windowshade::Shape::Rect {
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
        windowshade::Shape::Gradient {
            x,
            y,
            width,
            height,
            from,
            to,
        } => {
            values.extend([
                x.to_bits(),
                y.to_bits(),
                width.to_bits(),
                height.to_bits(),
                *from,
                *to,
            ]);
        }
        windowshade::Shape::Line {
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
        windowshade::Shape::Polyline { points, ink, width } => {
            for &(x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.extend([*ink, width.to_bits()]);
        }
        windowshade::Shape::Disc {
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
/// window, controls, icon, folder and light, or the folded strip and its mini
/// icon. Two fixtures that drew the same design would answer the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, lit: bool) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in windowshade::expanded_shapes(
                form,
                cut,
                TEXT_SIZE,
                windowshade::PLATE_WIDTH,
                windowshade::PLATE_HEIGHT,
                lit,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in
                windowshade::tab_shapes(TEXT_SIZE, windowshade::TAB.width, windowshade::TAB.height)
            {
                push_shape(&mut values, &shape);
            }
            for shape in windowshade::tab_icon_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

#[test]
fn the_windowshade_sheet_fixture_is_row_one_at_treatment_thirty_six() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 36 prints P = 21430, so P = [2, 1, 4, 3, 0] and R = 0 reads
    // F = 2, C = 0, E = 2 with D = 2694560382.
    let treatment = Treatment::new(36).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 1, 4, 3, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "21430");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 2_694_560_382,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    assert_eq!(windowshade::TREATMENT, 36);
    assert_eq!(windowshade::icon_class(inputs.cut), 0, "the computer class");
    assert_eq!(windowshade::icon_object(inputs.form), 2, "the third object");
    assert_eq!(
        windowshade::folder_ink(inputs.form),
        windowshade::FOLDER_BLUE
    );
}

#[test]
fn the_windowshade_plate_pins_the_342_by_102_plate() {
    let expanded = windowshade::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (342., 102.));
    assert_eq!((expanded.narrowest, expanded.widest), (342., 342.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, windowshade::LINE_GAP);
    assert_eq!(expanded.gap, 5.);
    assert_eq!(expanded.inset, windowshade::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(windowshade::PLATE_WIDTH, 342.);
    assert_eq!(windowshade::PLATE_HEIGHT, 102.);
    assert_eq!(windowshade::CANVAS_WIDTH, 342.);
    assert_eq!(windowshade::CANVAS_HEIGHT, 102.);
    assert_eq!(windowshade::BORDER, 1.);
    assert_eq!(windowshade::V_PAD, 10.);
    assert_eq!(windowshade::SHEET_BEVEL, 2.);
}

#[test]
fn the_windowshade_style_uses_the_atlas_blood_sizes() {
    // The Atlas draws the project at 16 px and the ordinal at 13 px: the body
    // is the 13 px line, so the project is 16/13 body and the host 31/13 body.
    assert_eq!(windowshade::PROJECT_SIZE, 16.);
    assert_eq!(windowshade::LINE_SIZE, 13.);
    assert!((windowshade::PROJECT_SCALE - 16. / 13.).abs() < 1e-6);
    assert_eq!(windowshade::HOST_SIZE, 31.);
    assert!((windowshade::HOST_SCALE - 31. / 13.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(
        Style::WindowShade.metrics(Density::Expanded),
        windowshade::EXPANDED
    );
    assert_eq!(Style::WindowShade.metrics(Density::Tab), windowshade::TAB);
    assert_eq!(Style::WindowShade.lead(), windowshade::TEXT_LEAD);
    assert_eq!(Style::WindowShade.trail(), windowshade::TEXT_TRAIL);
    assert_eq!(Style::WindowShade.pad(), windowshade::V_PAD);
    assert_eq!(Style::WindowShade.project_size(13.), 16.);
    assert_eq!(Style::WindowShade.stub(), 0.);
}

#[test]
fn the_windowshade_title_pins_the_centred_column() {
    // The title box is `rect((342 − 128) / 2, 3, 128, 24)` with the Atlas
    // text maximum 123, centred to the 109.5 px column margins.
    assert_eq!(windowshade::TITLE_WIDTH, 128.);
    assert_eq!(windowshade::PROJECT_MAX_WIDTH, 123.);
    assert_eq!(windowshade::TEXT_CENTRE_X, 171.);
    assert_eq!(windowshade::TEXT_LEAD, 109.5);
    assert_eq!(windowshade::TEXT_TRAIL, 109.5);
    assert_eq!(
        windowshade::TEXT_LEAD + windowshade::PROJECT_MAX_WIDTH + windowshade::TEXT_TRAIL,
        windowshade::PLATE_WIDTH
    );
    let room = windowshade::PLATE_WIDTH - windowshade::TEXT_LEAD - windowshade::TEXT_TRAIL;
    assert_eq!(room, windowshade::PROJECT_MAX_WIDTH);
    assert_eq!(windowshade::TITLE_BAR, 28.);
    assert_eq!(windowshade::TITLE_TOP, 3.);
    assert_eq!(windowshade::TITLE_BOX_HEIGHT, 24.);
    assert_eq!(windowshade::TITLE_PAD, 3.);
}

#[test]
fn the_windowshade_sheet_pins_the_host_column_and_its_growth() {
    // The host and ordinal lines sit at the Atlas origins inside the sheet.
    assert_eq!(windowshade::HOST_LEAD, 85.);
    assert_eq!(windowshade::MONO_LEAD, 86.);
    assert_eq!(windowshade::MONO_INDENT, 1.);
    assert_eq!(windowshade::HOST_MAX_WIDTH, 180.);
    assert_eq!(
        (
            windowshade::HOST_BASELINE,
            windowshade::ORDINAL_BASELINE,
            windowshade::BASELINE_SPAN
        ),
        (68., 86., 18.)
    );
    assert_eq!(windowshade::LINE_GAP, 5.);
    assert_eq!(windowshade::SHEET_MARGIN, 5.);
    assert_eq!(windowshade::STRIPE_COUNT, 6);
    assert_eq!(windowshade::STRIPE_TOP, 6.);
    assert_eq!(windowshade::STRIPE_SIDE, 29.);
    assert_eq!(windowshade::STRIPE_FULL, 58.);
    // At the body the title bar stays its 28 units and the sheet its 69, so
    // the 102-unit plate does not grow.
    assert_eq!(windowshade::title_height(windowshade::LINE_SIZE), 28.);
    assert_eq!(windowshade::plate_height(windowshade::LINE_SIZE), 102.);
    assert_eq!(
        windowshade::plate_height(TEXT_SIZE),
        windowshade::PLATE_HEIGHT
    );
}

#[test]
fn the_windowshade_icon_classes_and_objects_follow_c_and_f() {
    for cut in 0..4u8 {
        assert_eq!(windowshade::icon_class(cut), cut);
    }
    for form in 0..5u8 {
        assert_eq!(windowshade::icon_object(form), form);
        let want = if form % 2 == 1 {
            windowshade::FOLDER_LILAC
        } else {
            windowshade::FOLDER_BLUE
        };
        assert_eq!(windowshade::folder_ink(form), want, "form {form}");
    }
    // Past the study's four classes and five objects, the first is read.
    assert_eq!(windowshade::icon_class(9), 0);
    assert_eq!(windowshade::icon_object(9), 0);
    assert_eq!(windowshade::folder_ink(9), windowshade::FOLDER_BLUE);
    let mut designs = std::collections::BTreeSet::new();
    let mut forms = std::collections::BTreeSet::new();
    let mut cuts = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            forms.insert(windowshade::icon_object(form));
            cuts.insert(windowshade::icon_class(cut));
            designs.insert((
                windowshade::icon_class(cut),
                windowshade::icon_object(form),
                windowshade::folder_ink(form),
            ));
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
            plates.insert(shape_at(form, cut, Density::Expanded, false));
            tabs.insert(shape_at(form, cut, Density::Tab, false));
        }
    }
    assert_eq!(plates.len(), 20, "the expanded plates repeat a design");
    assert_eq!(tabs.len(), 20, "the folded tabs repeat a design");
}

#[test]
fn the_windowshade_controls_pin_the_title_bar_and_shade() {
    let shapes = windowshade::expanded_shapes(
        2,
        0,
        windowshade::LINE_SIZE,
        windowshade::PLATE_WIDTH,
        windowshade::PLATE_HEIGHT,
        false,
    );
    let rects: Vec<(f32, f32, f32, f32, u32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            windowshade::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect();
    assert!(rects.contains(&(1., 1., 340., 1., windowshade::WHITE)));
    assert!(rects.contains(&(1., 1., 1., 100., windowshade::WHITE)));
    assert!(rects.contains(&(340., 1., 1., 100., windowshade::GREY)));
    assert!(rects.contains(&(1., 100., 340., 1., windowshade::GREY)));
    // Six paired rules across the title bar at x = 29, 284 wide.
    for j in 0..6u8 {
        let y = 6. + 3. * f32::from(j);
        assert!(rects.contains(&(29., y, 284., 1., windowshade::WHITE)));
        assert!(rects.contains(&(29., y + 1., 284., 1., windowshade::GREY)));
    }
    // The centred title patch interrupts the rules.
    assert!(rects.contains(&(107., 3., 128., 24., windowshade::PLATINUM)));
    // The trailing control's 17 × 17 outer white edge and the shade bar.
    assert!(rects.contains(&(319., 5., 17., 1., windowshade::WHITE)));
    assert!(rects.contains(&(319., 5., 1., 17., windowshade::WHITE)));
    assert!(rects.contains(&(322., 9., 11., 3., windowshade::INK)));
    // The raised sheet bevel and the two window-control gradients.
    assert!(rects.contains(&(5., 28., 332., 69., windowshade::WHITE)));
    let gradients: Vec<(f32, f32, f32, f32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            windowshade::Shape::Gradient {
                x,
                y,
                width,
                height,
                ..
            } => Some((*x, *y, *width, *height)),
            _ => None,
        })
        .collect();
    assert_eq!(gradients, vec![(7., 6., 15., 15.), (320., 6., 15., 15.)]);
    // The trailing panel, its recess and the folder's corner.
    assert!(rects.contains(&(276., 36., 52., 51., windowshade::PANEL)));
    assert!(rects.contains(&(282., 42., 40., 39., windowshade::SHEET)));
    assert!(
        rects.iter().any(|&(x, y, width, height, ink)| {
            (x - 284.).abs() < 0.01
                && (y - 51.4).abs() < 0.01
                && (width - 28.9).abs() < 0.01
                && (height - 20.4).abs() < 0.01
                && ink == windowshade::INK
        }),
        "the folder's outline rect at (284, 51.4)"
    );
    // The activity light stands unlit at rest.
    assert!(rects.contains(&(26., 76., 5., 5., windowshade::LEAF_OFF)));
    // Lit it keeps the same 5 × 5 box and switches to the leaf ink.
    let lit = windowshade::expanded_shapes(
        2,
        0,
        windowshade::LINE_SIZE,
        windowshade::PLATE_WIDTH,
        windowshade::PLATE_HEIGHT,
        true,
    );
    assert!(lit.iter().any(|shape| matches!(
        shape,
        windowshade::Shape::Rect {
            x,
            y,
            width,
            height,
            ink
        } if (*x, *y, *width, *height, *ink) == (26., 76., 5., 5., windowshade::LEAF)
    )));
    assert_eq!(lit.len(), shapes.len());
}

#[test]
fn the_windowshade_fixture_icon_pins_the_computer_class() {
    // Fixture 01 is C = 0 (the computer class) and F = 2 (the third computer):
    // its first frame rectangle is the Atlas `frame(2, 3, 20, 15)` black edge.
    let shapes = windowshade::expanded_shapes(
        2,
        0,
        windowshade::LINE_SIZE,
        windowshade::PLATE_WIDTH,
        windowshade::PLATE_HEIGHT,
        false,
    );
    let first_icon = shapes
        .iter()
        .find(|shape| {
            matches!(
                shape,
                windowshade::Shape::Rect { x, y, ink, .. }
                    if (*x - 19.5458).abs() < 0.02 && (*y - 45.0526).abs() < 0.02 && *ink == windowshade::BLACK
            )
        })
        .expect("the C = 0, F = 2 computer's outer frame");
    match first_icon {
        windowshade::Shape::Rect { width, height, .. } => {
            assert!((*width - 45.0684).abs() < 0.05, "{width}");
            assert!((*height - 29.2945).abs() < 0.05, "{height}");
        }
        _ => unreachable!(),
    }
    // Each cut selects a different icon class: the four classes' shapes do not
    // share their icon-family record counts.
    let counts: Vec<usize> = (0..4u8)
        .map(|cut| {
            windowshade::expanded_shapes(
                2,
                cut,
                windowshade::LINE_SIZE,
                windowshade::PLATE_WIDTH,
                windowshade::PLATE_HEIGHT,
                false,
            )
            .len()
        })
        .collect();
    assert!(
        counts.iter().any(|count| *count != counts[0]),
        "the cutting classes draw different icon families: {counts:?}"
    );
    // A diskette class (the second object) draws stroked discs rather than
    // only rects.
    let diskettes = windowshade::expanded_shapes(
        1,
        1,
        windowshade::LINE_SIZE,
        windowshade::PLATE_WIDTH,
        windowshade::PLATE_HEIGHT,
        false,
    );
    assert!(
        diskettes
            .iter()
            .any(|shape| matches!(shape, windowshade::Shape::Disc { .. }))
    );
    // Every icon class and object stays inside the raised sheet
    // (x 5..337, y 28..97).
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let icons = windowshade::icon_shapes(form, cut);
            assert!(!icons.is_empty());
            for shape in &icons {
                let bounds = shape_bounds(shape);
                assert!(
                    bounds.0 >= 5. && bounds.2 <= 337. && bounds.1 >= 28. && bounds.3 <= 97.,
                    "form {form} cut {cut} icon leaves the sheet: {bounds:?}"
                );
            }
        }
    }
}

/// The bounding box of one shape, `(left, top, right, bottom)`, including its
/// stroke width.
pub(super) fn shape_bounds(shape: &windowshade::Shape) -> (f32, f32, f32, f32) {
    match shape {
        windowshade::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        }
        | windowshade::Shape::Gradient {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        windowshade::Shape::Line {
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
        windowshade::Shape::Polyline { points, width, .. } => {
            let half = width / 2.;
            let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
            let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            (min_x - half, min_y - half, max_x + half, max_y + half)
        }
        windowshade::Shape::Disc {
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
fn the_folded_tab_pins_its_metrics_and_title_column() {
    let tab = windowshade::TAB;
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
    assert_eq!(windowshade::MINI_STRIP_WIDTH, 172.);
    assert_eq!(windowshade::TAB_TITLE_MAX, 107.);
    assert_eq!(windowshade::TAB_SHADE_OUTER, 17.);
    assert_eq!(windowshade::TAB_SHADE_GAP, 5.);
    assert_eq!(windowshade::TAB_TRAIL, 22.);
}

#[test]
fn the_folded_tab_never_lets_the_title_touch_either_control() {
    let tab = windowshade::TAB;
    // The title sits between the 26 px icon box and the 17 px shade square
    // with the 5 px gaps on both sides, never exceeding 107 units.
    for width in [112., 148., 172., 178., 240.] {
        let (x, room) = windowshade::tab_title_box(width);
        let left_control = tab.inset + tab.mark;
        let right_shade = width - tab.inset - windowshade::TAB_SHADE_OUTER;
        assert!(
            x >= left_control + tab.mark_gap - 1e-4
                && x + room <= right_shade - windowshade::TAB_SHADE_GAP + 1e-4
                && room <= windowshade::TAB_TITLE_MAX + 1e-4,
            "width {width}: title {x}..{} against controls",
            x + room
        );
    }
    assert_eq!(windowshade::tab_title_box(112.).1, 41.);
    assert_eq!(windowshade::tab_title_box(148.).1, 77.);
    assert_eq!(windowshade::tab_title_box(172.).1, 101.);
    assert_eq!(windowshade::tab_title_box(178.).1, 107.);
    assert_eq!(windowshade::tab_title_box(240.).1, 107.);
}

#[test]
fn the_folded_strip_pins_the_running_title_and_shade() {
    // The folded strip draws the running title patch, the leading icon field
    // patch and the trailing shade square at the reserved places.
    let shapes = windowshade::tab_shapes(TEXT_SIZE, 148., 32.);
    let rects: Vec<(f32, f32, f32, f32, u32)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            windowshade::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect();
    assert!(rects.contains(&(41., 4., 77., 24., windowshade::PLATINUM)));
    assert!(rects.contains(&(8., 3., 26., 26., windowshade::PLATINUM)));
    assert!(rects.contains(&(126., 11., 11., 3., windowshade::INK)));
    // Six paired rules at x = 29, W − 58 wide, from y = 8 in the 32-unit strip.
    for j in 0..6u8 {
        let y = 8. + 3. * f32::from(j);
        assert!(rects.contains(&(29., y, 90., 1., windowshade::WHITE)));
        assert!(rects.contains(&(29., y + 1., 90., 1., windowshade::GREY)));
    }
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 342., 102.);
    let expanded = windowshade::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 340., 100.)
    );
    let tab = windowshade::tab_box(rect, windowshade::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + windowshade::TAB.inset,
            20. + (102. - windowshade::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    let frame = windowshade::Frame::expanded(rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(14., 35.), (24., 55.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    let mini = windowshade::Frame::tab(windowshade::TAB);
    let unit = 26. / windowshade::MINI_BOX;
    assert!((mini.ux - unit).abs() < 1e-6);
    assert!(near(mini.point(16., 16.), (16. * unit, 16. * unit)));
    let moved = mini.at(4., 6.);
    assert!(near(
        moved.point(16., 16.),
        (4. + 16. * unit, 6. + 16. * unit)
    ));
}

#[test]
fn the_activity_light_blinks_on_the_expanded_plate_only() {
    assert_eq!(windowshade::LIGHT_RATE, 4.);
    assert_eq!(windowshade::LIGHT_SIZE, 5.);
    assert!(!windowshade::light_on(0.), "the rest frame is unlit");
    assert!(windowshade::light_on(0.1), "sin(0.4) is positive");
    assert!(!windowshade::light_on(0.8), "sin(3.2) is negative");
    assert!(windowshade::light_on(1.6), "sin(6.4) is positive");
    assert_eq!(windowshade::clock(false, Density::Expanded), 0.);
    assert_eq!(windowshade::clock(true, Density::Tab), 0.);
    assert_eq!(windowshade::clock(false, Density::Tab), 0.);
    assert!(windowshade::clock(true, Density::Expanded) >= 0.);
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded =
                max_expanded.max(windowshade::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(windowshade::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        windowshade::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = windowshade::primitive_count(2, 0, Density::Expanded);
    assert!(pinned <= windowshade::MAX_PRIMITIVES);
    assert_eq!(
        pinned,
        windowshade::expanded_shapes(
            2,
            0,
            windowshade::LINE_SIZE,
            windowshade::PLATE_WIDTH,
            windowshade::PLATE_HEIGHT,
            false
        )
        .len()
    );
}

#[test]
fn windowshade_is_style_thirty_six_and_pins_the_sibling_fallbacks() {
    // Treatment 36 is WindowShade; 34 is Two Pass, 35 is Raster Rush, 39 is
    // Tracker, 40 is Pinstripe, 41 is Professional, 42 is Workplace, 44 is
    // Inspector, 46 is Ready, 47 is Border Load and 48 is Green Desk, and 37,
    // 38, 43 and 45 remain Callsign.
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::new(34).unwrap()), Style::TwoPass);
    assert_eq!(Style::of(Treatment::new(33).unwrap()), Style::Palace);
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
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
