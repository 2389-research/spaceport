// ABOUTME: Pins Photon (Atlas vintageArt i = 7, treatment 43): the 374 × 106 QNX console plate, its controls, Workplace map, bars and folded grid.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::photon;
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

/// One owner at treatment 43, with the owner's accepted slot and code.
pub(super) fn photon_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(photon::TREATMENT).unwrap())
}

/// The plate's material on the Atlas pale console field, after AX-02's
/// contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    photon::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    photon::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One shape's numbers, flattened into bit patterns for a design signature.
fn push_shape(values: &mut Vec<u32>, shape: &photon::Shape) {
    match shape {
        photon::Shape::Rect {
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
        photon::Shape::RoundRect {
            x,
            y,
            width,
            height,
            radius,
            top,
            bottom,
            stroke,
        } => {
            values.extend([
                x.to_bits(),
                y.to_bits(),
                width.to_bits(),
                height.to_bits(),
                radius.to_bits(),
                *top,
                *bottom,
                *stroke,
            ]);
        }
    }
}

/// One plate's geometry as plain bits at `density`: the expanded plate's field,
/// controls, host field, Workplace map and bars, or the folded strip and its
/// wired grid. Two fixtures that drew the same design would answer the same
/// bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, elapsed: f64) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in photon::expanded_plate_shapes(
                photon::LINE_SIZE,
                photon::PLATE_WIDTH,
                photon::PLATE_HEIGHT,
            ) {
                push_shape(&mut values, &shape);
            }
            for shape in photon::expanded_shapes(
                form,
                cut,
                photon::LINE_SIZE,
                photon::PLATE_WIDTH,
                photon::PLATE_HEIGHT,
                elapsed,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in photon::tab_shapes(photon::TAB.width, photon::TAB.height) {
                push_shape(&mut values, &shape);
            }
            for shape in photon::tab_grid_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// Every rectangle a shape covers, as `(x, y, width, height, ink)`.
fn rects(shapes: &[photon::Shape]) -> Vec<(f32, f32, f32, f32, u32)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            photon::Shape::Rect {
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

/// One rounded rectangle's fields: `(x, y, w, h, radius, top, bottom,
/// stroke)`.
type RoundSpec = (f32, f32, f32, f32, f32, u32, u32, u32);

/// Every rounded rectangle a shape list holds.
fn rounds(shapes: &[photon::Shape]) -> Vec<RoundSpec> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            photon::Shape::RoundRect {
                x,
                y,
                width,
                height,
                radius,
                top,
                bottom,
                stroke,
            } => Some((*x, *y, *width, *height, *radius, *top, *bottom, *stroke)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_photon_sheet_fixture_is_row_one_at_treatment_forty_three() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 43 prints P = 32410, so P = [3, 2, 4, 1, 0] and R = 0 reads
    // F = 3, C = 0, E = 3 with D = 983937545.
    let treatment = Treatment::new(43).unwrap();
    assert_eq!(permutation::permutation(treatment), [3, 2, 4, 1, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "32410");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 983_937_545,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    assert_eq!(photon::TREATMENT, 43);
    assert_eq!(photon::wiring_index(inputs.form, inputs.cut), 3);
    assert_eq!(photon::wiring(3), "246");
    assert!(photon::cell_active(3, 2));
    assert!(photon::cell_active(3, 4));
    assert!(photon::cell_active(3, 6));
    assert!(!photon::cell_active(3, 0));
    assert_eq!(photon::tag_color(3), 0xBB2567);
    assert_eq!(photon::HOST_INK, 0x13344D);
}

#[test]
fn the_photon_plate_pins_the_374_by_106_plate_and_its_atlas_table() {
    let expanded = photon::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (374., 106.));
    assert_eq!((expanded.narrowest, expanded.widest), (374., 374.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (5., 5., 5.)
    );
    assert_eq!(photon::CORNER_RADIUS, 5.);
    assert_eq!(expanded.gap, photon::LINE_GAP);
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, photon::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(photon::PLATE_WIDTH, 374.);
    assert_eq!(photon::PLATE_HEIGHT, 106.);
    assert_eq!(photon::V_PAD, 10.);
    // The twenty row-major workplace strings of Atlas vintageArt i = 7.
    assert_eq!(photon::WIRING.len(), 20);
    assert_eq!(
        photon::WIRING,
        [
            "012",
            "036",
            "048",
            "246",
            "13457",
            "012345678",
            "0124678",
            "0268",
            "345",
            "147",
            "01236",
            "01258",
            "03678",
            "25678",
            "01247",
            "03458",
            "02468",
            "1345",
            "34678",
            "01478",
        ]
    );
    let unique: std::collections::BTreeSet<&str> = photon::WIRING.iter().copied().collect();
    assert_eq!(unique.len(), 20, "the wiring table repeats a map");
    assert_eq!(photon::TAG_COLORS.len(), 5);
    assert_eq!(
        photon::TAG_COLORS,
        [0xDB4615, 0x444BCB, 0x05865C, 0xBB2567, 0x116DAA]
    );
    for form in 0..5u8 {
        assert_eq!(
            photon::tag_color(form),
            photon::TAG_COLORS[usize::from(form)]
        );
    }
    assert_eq!(photon::tag_color(9), photon::TAG_COLORS[0]);
    assert_eq!(photon::wiring_index(9, 9), 0);
    assert_eq!(photon::wiring(99), photon::WIRING[99 % 20]);
}

#[test]
fn the_photon_style_uses_the_atlas_console_sizes() {
    // The Atlas draws the project at 14 px and the console line at 13 px: the
    // body is the 13 px line, so the project is 14/13 body and the host 27/13.
    assert_eq!(photon::PROJECT_SIZE, 14.);
    assert_eq!(photon::LINE_SIZE, 13.);
    assert!((photon::PROJECT_SCALE - 14. / 13.).abs() < 1e-6);
    assert_eq!(photon::HOST_SIZE, 27.);
    assert!((photon::HOST_SCALE - 27. / 13.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(43).unwrap()), Style::Photon);
    assert_eq!(Style::Photon.metrics(Density::Expanded), photon::EXPANDED);
    assert_eq!(Style::Photon.metrics(Density::Tab), photon::TAB);
    assert_eq!(Style::Photon.lead(), photon::TEXT_LEAD);
    assert_eq!(Style::Photon.trail(), photon::TEXT_TRAIL);
    assert_eq!(Style::Photon.pad(), photon::V_PAD);
    assert!((Style::Photon.project_size(13.) - 14.).abs() < 1e-5);
    assert!((Style::Photon.project_size(26.) - 28.).abs() < 1e-5);
    assert_eq!(photon::host_size(13.), 27.);
    assert_eq!(Style::Photon.stub(), 0.);
}

#[test]
fn the_photon_header_and_host_field_pin_the_atlas_geometry() {
    // The project column is `txt(project, 14, 17, 14, …, 260)`: 14 + 260 +
    // 100 = 374.
    assert_eq!(photon::TEXT_LEAD, 14.);
    assert_eq!(photon::PROJECT_MAX_WIDTH, 260.);
    assert_eq!(photon::TEXT_TRAIL, 100.);
    assert_eq!(
        photon::TEXT_LEAD + photon::PROJECT_MAX_WIDTH + photon::TEXT_TRAIL,
        photon::PLATE_WIDTH
    );
    assert_eq!(photon::PROJECT_BASELINE, 17.);
    assert_eq!(photon::HEADER_BAND, 23.);
    assert_eq!(photon::HEADER_PAD, 4.);
    assert_eq!(photon::header_height(photon::LINE_SIZE), 23.);
    // The host field `bevel(8, 29, 261, 69, #ebf0f3, true)`.
    assert_eq!(photon::HOST_LEAD, 20.);
    assert_eq!(photon::ORDINAL_LEAD, 21.);
    assert_eq!(photon::MONO_INDENT, 1.);
    assert_eq!(photon::HOST_MAX_WIDTH, 240.);
    assert_eq!(
        (
            photon::HOST_BASELINE,
            photon::ORDINAL_BASELINE,
            photon::BASELINE_SPAN
        ),
        (65., 84., 19.)
    );
    assert_eq!(photon::LINE_GAP, 6.);
    assert_eq!(photon::HOST_FIELD_LEFT, 8.);
    assert_eq!(photon::HOST_FIELD_TOP, 6.);
    assert_eq!(photon::HOST_FIELD_WIDTH, 261.);
    assert_eq!(photon::HOST_FIELD_HEIGHT, 69.);
    assert_eq!(photon::HOST_FIELD_BOTTOM, 8.);
    assert_eq!(photon::host_field_height(photon::LINE_SIZE), 69.);
    assert_eq!(photon::plate_height(photon::LINE_SIZE), 106.);
    assert_eq!(photon::plate_height(TEXT_SIZE), photon::PLATE_HEIGHT);
}

#[test]
fn the_photon_workplace_panel_pins_the_atlas_geometry() {
    // The Workplace panel `bevel(276, 27, 92, 73, #d6d8de)` and its 80 × 14
    // World View header at (282, 33) with the 10 px centred label.
    assert_eq!(photon::PANEL_LEFT, 276.);
    assert_eq!(photon::PANEL_TOP, 4.);
    assert_eq!(photon::PANEL_WIDTH, 92.);
    assert_eq!(photon::PANEL_HEIGHT, 73.);
    assert_eq!(photon::WORLD_VIEW_LEFT, 6.);
    assert_eq!(photon::WORLD_VIEW_TOP, 6.);
    assert_eq!(photon::WORLD_VIEW_WIDTH, 80.);
    assert_eq!(photon::WORLD_VIEW_HEIGHT, 14.);
    assert_eq!(photon::WORLD_VIEW_SIZE, 10.);
    assert_eq!(photon::WORLD_VIEW_CENTRE_X, 322.);
    assert_eq!(photon::WORLD_VIEW_BASELINE, 44.);
    assert_eq!(photon::GRID_TOP, 23.);
    assert_eq!(photon::CELL_COUNT, 9);
    assert_eq!(photon::CELL_WIDTH, 26.);
    assert_eq!(photon::CELL_HEIGHT, 15.);
    assert_eq!(photon::CELL_PITCH_X, 27.);
    assert_eq!(photon::CELL_PITCH_Y, 15.);
}

#[test]
fn the_photon_plate_grows_at_two_hundred_percent_text() {
    let big = photon::LINE_SIZE * 2.;
    assert!(photon::header_height(big) > photon::HEADER_BAND);
    assert!(photon::host_field_height(big) > photon::HOST_FIELD_HEIGHT);
    let grown = photon::plate_height(big);
    assert!(grown > photon::PLATE_HEIGHT, "{grown}");
    assert_eq!(
        grown,
        photon::header_height(big)
            + photon::HOST_FIELD_TOP
            + photon::host_field_height(big)
            + photon::HOST_FIELD_BOTTOM
    );
}

#[test]
fn the_photon_controls_and_host_field_pin_the_atlas_formula() {
    let shapes = photon::expanded_shapes(
        3,
        0,
        photon::LINE_SIZE,
        photon::PLATE_WIDTH,
        photon::PLATE_HEIGHT,
        0.,
    );
    let controls = rounds(&shapes);
    let xs: Vec<f32> = controls.iter().map(|control| control.0).collect();
    assert_eq!(xs, vec![311., 332., 353.]);
    for control in &controls {
        assert_eq!(
            (control.1, control.2, control.3, control.4),
            (4., 16., 14., 4.)
        );
        assert_eq!(
            (control.5, control.6, control.7),
            (photon::WHITE, photon::CONTROL_BOTTOM, photon::CONTROL_EDGE)
        );
    }
    let rect_list = rects(&shapes);
    assert!(rect_list.contains(&(
        photon::PLATE_WIDTH - photon::SHADE_RIGHT,
        photon::SHADE_TOP,
        photon::SHADE_WIDTH,
        photon::SHADE_HEIGHT,
        photon::CONTROL_EDGE
    )));
    // The recessed host field `bevel(8, 29, 261, 69, #ebf0f3, true)`.
    assert!(rect_list.contains(&(
        photon::HOST_FIELD_LEFT,
        23. + photon::HOST_FIELD_TOP,
        photon::HOST_FIELD_WIDTH,
        photon::HOST_FIELD_HEIGHT,
        photon::HOST_FILL
    )));
}

#[test]
fn the_photon_workplace_map_and_metre_pin_the_atlas_formula() {
    let shapes = photon::expanded_shapes(
        3,
        0,
        photon::LINE_SIZE,
        photon::PLATE_WIDTH,
        photon::PLATE_HEIGHT,
        0.,
    );
    let rect_list = rects(&shapes);
    // The Workplace panel `bevel(276, 27, 92, 73, #d6d8de)` and its header at
    // (282, 33) with the 80 × 14 blue bar.
    assert!(rect_list.contains(&(
        photon::PANEL_LEFT,
        23. + photon::PANEL_TOP,
        photon::PANEL_WIDTH,
        photon::PANEL_HEIGHT,
        photon::FIELD
    )));
    assert!(rect_list.contains(&(
        photon::PANEL_LEFT + photon::WORLD_VIEW_LEFT,
        23. + photon::PANEL_TOP + photon::WORLD_VIEW_TOP,
        photon::WORLD_VIEW_WIDTH,
        photon::WORLD_VIEW_HEIGHT,
        photon::BLUE
    )));
    // Fixture 01 has E = 3 ("246"): cells 2, 4 and 6 are active with the pale
    // inset; cell 0 is raised.
    assert!(rect_list.contains(&(
        photon::PANEL_LEFT + photon::GRID_LEFT + 2. * photon::CELL_PITCH_X,
        23. + photon::PANEL_TOP + photon::GRID_TOP,
        photon::CELL_WIDTH,
        photon::CELL_HEIGHT,
        photon::BLUE
    )));
    assert!(rect_list.contains(&(
        photon::PANEL_LEFT
            + photon::GRID_LEFT
            + 2. * photon::CELL_PITCH_X
            + photon::CELL_INSET_LEFT,
        23. + photon::PANEL_TOP + photon::GRID_TOP + photon::CELL_INSET_TOP,
        photon::CELL_INSET_WIDTH,
        photon::CELL_INSET_HEIGHT,
        photon::WHITE
    )));
    assert!(rect_list.contains(&(
        photon::PANEL_LEFT + photon::GRID_LEFT,
        23. + photon::PANEL_TOP + photon::GRID_TOP,
        photon::CELL_WIDTH,
        photon::CELL_HEIGHT,
        photon::FIELD
    )));
    assert!(!rect_list.iter().any(|&(x, y, _, _, ink)| {
        x == photon::PANEL_LEFT + photon::GRID_LEFT
            && y == 23. + photon::PANEL_TOP + photon::GRID_TOP + photon::CELL_INSET_TOP
            && ink == photon::WHITE
    }));
    check_metre_bars(&rect_list);
}

/// The eight meter bars at x = 187 + 9j, rising from y = 81 with the Atlas
/// `10 + 23|sin(0.48j + F + 1.7t)|` height, bar F in `tagColor[F]`.
fn check_metre_bars(rect_list: &[(f32, f32, f32, f32, u32)]) {
    for bar in 0..photon::BAR_COUNT {
        let height = photon::bar_height(3, 0., bar);
        assert!((10. ..=33.).contains(&height));
        let x = photon::BAR_X + photon::BAR_PITCH * bar as f32;
        let base = 23. + photon::HOST_FIELD_TOP + photon::BAR_BASE;
        let ink = if bar == 3 {
            photon::TAG_COLORS[3]
        } else {
            photon::BLUE
        };
        assert!(
            rect_list.iter().any(|&(rx, ry, rw, rh, rink)| {
                rx == x
                    && ry == base - height
                    && rw == photon::BAR_WIDTH
                    && rh == height
                    && rink == ink
            }),
            "bar {bar} at {x} is drawn in its ink"
        );
    }
    // The bars vary independently: no two height at rest, and advancing the
    // clock changes every bar's amplitude without moving the baseline.
    let heights: Vec<f32> = (0..photon::BAR_COUNT)
        .map(|bar| photon::bar_height(3, 0., bar))
        .collect();
    let unique: std::collections::BTreeSet<u32> =
        heights.iter().map(|height| height.to_bits()).collect();
    assert_eq!(
        unique.len(),
        heights.len(),
        "bar heights repeat: {heights:?}"
    );
    for (bar, height) in heights.iter().enumerate() {
        assert_ne!(
            photon::bar_height(3, 0.6, bar).to_bits(),
            height.to_bits(),
            "bar {bar} moves with the clock"
        );
    }
    assert_eq!(
        photon::bar_height(3, 0., 0),
        10. + 23. * (0.48f32 * 0. + 3.).sin().abs()
    );
    assert_eq!(photon::bar_ink(3, 3), photon::TAG_COLORS[3]);
    assert_eq!(photon::bar_ink(3, 0), photon::BLUE);
}

#[test]
fn the_photon_forms_and_cuts_draw_twenty_distinct_plates_and_tabs() {
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            pairs.insert((form, cut));
            plates.insert(shape_at(form, cut, Density::Expanded, 0.));
            folded.insert(shape_at(form, cut, Density::Tab, 0.));
        }
    }
    assert_eq!(pairs.len(), 20);
    assert_eq!(plates.len(), 20, "the expanded plates repeat a design");
    assert_eq!(folded.len(), 20, "the folded grids repeat a design");
    // The twenty wiring rows are the twenty distinct maps.
    let maps: std::collections::BTreeSet<usize> = (0..5u8)
        .flat_map(|form| (0..4u8).map(move |cut| photon::wiring_index(form, cut)))
        .collect();
    assert_eq!(maps.len(), 20);
    assert_eq!(maps, (0..20).collect());
}

#[test]
fn the_folded_tab_pins_its_metrics_and_title_column() {
    let tab = photon::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(
        (
            tab.corners_left,
            tab.corners_right,
            tab.corners_bottom_right
        ),
        (5., 5., 5.)
    );
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (5., 20., 7.));
    assert_eq!(tab.gap, 4.);
    assert_eq!(photon::MINI_STRIP_WIDTH, 172.);
    assert_eq!(photon::MINI_STRIP_HEIGHT, 32.);
    assert_eq!(photon::MINI_BOX, 20.);
    assert_eq!(photon::MINI_CELL, 6.);
    assert_eq!(photon::MINI_PITCH, 7.);
    assert_eq!(photon::TAB_TITLE_MAX, 112.);
    assert_eq!(photon::TAB_CONTROL_RIGHT, 22.);
    assert_eq!(photon::TAB_TRAIL, 23.);
    // The title column starts at x = 32 (the Atlas mini text origin) and is
    // capped at 112 with the 28-unit trailing reservation.
    assert_eq!(photon::tab_title_box(112.), (32., 52.));
    assert_eq!(photon::tab_title_box(148.), (32., 88.));
    assert_eq!(photon::tab_title_box(172.), (32., 112.));
    assert_eq!(photon::tab_title_box(240.), (66., 112.));
    // The grid sits at (5, 6) in the shared 32 px tab, exactly the Atlas cell
    // origin.
    let rect = Rect::new(10., 20., 148., 32.);
    let grid = photon::tab_box(rect, tab);
    assert_eq!(
        (grid.left, grid.top, grid.width(), grid.height()),
        (15., 26., 20., 20.)
    );
}

#[test]
fn the_folded_tab_pins_its_grid_and_trailing_controls() {
    let shapes = photon::tab_grid_shapes(3, 0);
    let grid_rects = rects(&shapes);
    assert_eq!(grid_rects.len(), 9);
    for cell in 0..9usize {
        let column = cell % 3;
        let row = cell / 3;
        let x = 7. * column as f32;
        let y = 7. * row as f32;
        let ink = if photon::cell_active(3, cell) {
            photon::WHITE
        } else {
            photon::DARK
        };
        assert!(grid_rects.contains(&(x, y, 6., 6., ink)), "cell {cell}");
    }
    // The folded strip's trailing control at width − 22 and shade at width − 18.
    let strip = photon::tab_shapes(148., 32.);
    assert_eq!(
        rounds(&strip),
        vec![(
            126.,
            9.,
            16.,
            14.,
            4.,
            photon::WHITE,
            photon::CONTROL_BOTTOM,
            photon::CONTROL_EDGE
        )]
    );
    assert!(rects(&strip).contains(&(130., 18., 8., 2., photon::CONTROL_EDGE)));
    let wide = photon::tab_shapes(172., 32.);
    assert_eq!(rounds(&wide)[0].0, 150.);
    assert!(rects(&wide).contains(&(154., 18., 8., 2., photon::CONTROL_EDGE)));
}

#[test]
fn the_art_boxes_and_frames_pin_the_plate_and_the_grid_box() {
    let rect = Rect::new(10., 20., 374., 106.);
    assert_eq!(photon::art_box(rect), rect);
    let frame = photon::Frame::expanded(rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(14., 17.), (24., 37.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    let grid = photon::tab_box(Rect::new(10., 20., 148., 32.), photon::TAB);
    let mini = photon::Frame::tab(photon::TAB);
    assert!((mini.ux - 1.).abs() < 1e-6);
    assert!(near(mini.point(20., 20.), (20., 20.)));
    let moved = mini.at(grid.left, grid.top);
    assert!(near(moved.point(0., 0.), (grid.left, grid.top)));
    assert!(near(
        moved.point(20., 20.),
        (grid.left + 20., grid.top + 20.)
    ));
}

#[test]
fn the_activity_meter_clock_stands_at_rest_outside_the_expanded_plate() {
    assert_eq!(photon::BAR_COUNT, 8);
    assert_eq!(photon::BAR_RATE, 1.7);
    assert_eq!(photon::BAR_PHASE, 0.48);
    assert_eq!(photon::BAR_MIN, 10.);
    assert_eq!(photon::BAR_MAX, 23.);
    assert_eq!(photon::clock(false, Density::Expanded), 0.);
    assert_eq!(photon::clock(true, Density::Tab), 0.);
    assert_eq!(photon::clock(false, Density::Tab), 0.);
    assert!(photon::clock(true, Density::Expanded) >= 0.);
    // The rest frame still draws all eight bars with non-zero heights, so a
    // reduced-motion plate reads.
    for bar in 0..photon::BAR_COUNT {
        assert!(photon::bar_height(0, 0., bar) >= photon::BAR_MIN);
    }
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded = max_expanded.max(photon::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(photon::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        photon::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = photon::primitive_count(3, 0, Density::Expanded);
    assert!(pinned <= photon::MAX_PRIMITIVES);
    assert_eq!(
        pinned,
        photon::expanded_plate_shapes(photon::LINE_SIZE, photon::PLATE_WIDTH, photon::PLATE_HEIGHT)
            .len()
            + photon::expanded_shapes(
                3,
                0,
                photon::LINE_SIZE,
                photon::PLATE_WIDTH,
                photon::PLATE_HEIGHT,
                0.
            )
            .len()
    );
}

#[test]
fn photon_is_style_forty_three_and_pins_the_sibling_fallbacks() {
    // Treatment 43 is Photon; 42 is Workplace, 44 is Inspector, 46 is Ready,
    // 47 is Border Load, 48 is Green Desk and 36 remains WindowShade.
    assert_eq!(Style::of(Treatment::new(43).unwrap()), Style::Photon);
    assert_eq!(Style::of(Treatment::new(42).unwrap()), Style::Workplace);
    assert_eq!(Style::of(Treatment::new(44).unwrap()), Style::Inspector);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::new(34).unwrap()), Style::TwoPass);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
