// ABOUTME: Pins Border Load (Atlas vintageArt i = 11, treatment 47): the 366 × 104 ZX Spectrum plate, its loading border, rainbow corner, PET glyph and folded strip.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::borderload;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::Reading;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every body word of Border Load is shaped at in these tests: the
/// Atlas's 14 px basic line (2 × 2 pixel cells, seven rows tall).
pub(super) const TEXT_SIZE: f32 = 14.;

/// The fixture project, host and ordinal the plate proofs draw the pixel words
/// from: row 01's `Sidebar rewrite`, `tinyboi` and `#1`.
pub(super) const PROJECT: &str = "Sidebar rewrite";
pub(super) const HOST: &str = "tinyboi";
pub(super) const ORDINAL: &str = "#1";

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

/// One owner at treatment 47, with the owner's accepted slot and code.
pub(super) fn borderload_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(borderload::TREATMENT).unwrap())
}

/// The plate's material on the black loading border, after AX-02's contrast
/// pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    borderload::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    borderload::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One tone's bit pattern for a design signature.
fn tone_bits(tone: borderload::Tone) -> u32 {
    match tone {
        borderload::Tone::Raw(raw) => raw,
        borderload::Tone::Project => 0xFFFF_FFFE,
        borderload::Tone::Word => 0xFFFF_FFFD,
    }
}

/// One shape's numbers, flattened into bit patterns for a design signature.
fn push_shape(values: &mut Vec<u32>, shape: &borderload::Shape) {
    match shape {
        borderload::Shape::Rect {
            x,
            y,
            width,
            height,
            ink,
        } => values.extend([
            x.to_bits(),
            y.to_bits(),
            width.to_bits(),
            height.to_bits(),
            tone_bits(*ink),
        ]),
        borderload::Shape::Quad { points, ink } => {
            for (x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.push(tone_bits(*ink));
        }
    }
}

/// One plate's geometry as plain bits at `density`: the expanded ground, paper,
/// header, corner, pet, border and pixel words at the fixture strings, or the
/// folded strip, reversed pet and corner. Two fixtures that drew the same
/// design would answer the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, elapsed: f64) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in borderload::expanded_shapes(
                form,
                cut,
                (PROJECT, HOST, ORDINAL),
                TEXT_SIZE,
                borderload::PLATE_WIDTH,
                borderload::PLATE_HEIGHT,
                elapsed,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in borderload::tab_shapes(borderload::TAB.width, borderload::TAB.height) {
                push_shape(&mut values, &shape);
            }
            for shape in borderload::tab_icon_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
            for shape in borderload::tab_rainbow_shapes() {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The bounding box of one shape, `(left, top, right, bottom)`.
pub(super) fn shape_bounds(shape: &borderload::Shape) -> (f32, f32, f32, f32) {
    match shape {
        borderload::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        borderload::Shape::Quad { points, .. } => {
            let left = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let right = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
            let top = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
            let bottom = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
            (left, top, right, bottom)
        }
    }
}

/// The rects of one shape list as `(x, y, width, height, tone)`.
fn rect_list(shapes: &[borderload::Shape]) -> Vec<(f32, f32, f32, f32, borderload::Tone)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            borderload::Shape::Rect {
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

/// The quads of one shape list as `(points, tone)`.
fn quad_list(shapes: &[borderload::Shape]) -> Vec<([(f32, f32); 4], borderload::Tone)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            borderload::Shape::Quad { points, ink } => Some((*points, *ink)),
            _ => None,
        })
        .collect()
}

/// Whether `rects` holds a rectangle within a hair of each number.
fn has_rect(
    rects: &[(f32, f32, f32, f32, borderload::Tone)],
    want: (f32, f32, f32, f32, borderload::Tone),
) -> bool {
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
fn fixture_shapes() -> Vec<borderload::Shape> {
    borderload::expanded_shapes(
        2,
        0,
        (PROJECT, HOST, ORDINAL),
        TEXT_SIZE,
        borderload::PLATE_WIDTH,
        borderload::PLATE_HEIGHT,
        0.,
    )
}

#[test]
fn the_borderload_sheet_fixture_is_row_one_at_treatment_forty_seven() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 47 prints P = 24130 (PRD §72), so P = [2, 4, 1, 3, 0] and R = 0
    // reads F = 2, C = 0, E = 2 with D = 3559053471.
    let treatment = Treatment::new(47).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 4, 1, 3, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "24130");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 3_559_053_471,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    assert_eq!(borderload::TREATMENT, 47);
    // Fixture 01's pet is the first original mask: `figures[(F + 3) % 5]` with
    // F = 2 reads row 0.
    assert_eq!(borderload::pet_row(2), 0);
    assert_eq!(
        borderload::pet_mask_row(2, 0),
        &[24, 60, 126, 255, 255, 126, 60, 24]
    );
    assert_eq!(borderload::pet_mask_row(2, 0), &borderload::FIGURES[0]);
}

#[test]
fn the_borderload_plate_pins_the_366_by_104_plate() {
    let expanded = borderload::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (366., 104.));
    assert_eq!((expanded.narrowest, expanded.widest), (366., 366.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 4.);
    assert_eq!(expanded.inset, borderload::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(borderload::PLATE_WIDTH, 366.);
    assert_eq!(borderload::PLATE_HEIGHT, 104.);
    assert_eq!(borderload::CANVAS_WIDTH, 366.);
    assert_eq!(borderload::CANVAS_HEIGHT, 104.);
    assert_eq!(borderload::BORDER, 1.);
}

#[test]
fn the_borderload_style_uses_the_atlas_zx_sizes() {
    // The Atlas draws the project and the `TAB ` line at 2 × 2 pixel cells
    // (14 px) and the host at 4 × 3 cells (28 px): the body is the 14 px line,
    // the project is 14/14 and the host 28/14.
    assert_eq!(borderload::PROJECT_SIZE, 14.);
    assert_eq!(borderload::LINE_SIZE, 14.);
    assert!((borderload::PROJECT_SCALE - 1.).abs() < 1e-6);
    assert_eq!(borderload::HOST_SIZE, 28.);
    assert!((borderload::HOST_SCALE - 2.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(
        Style::BorderLoad.metrics(Density::Expanded),
        borderload::EXPANDED
    );
    assert_eq!(Style::BorderLoad.metrics(Density::Tab), borderload::TAB);
    assert_eq!(Style::BorderLoad.lead(), borderload::TEXT_LEAD);
    assert_eq!(Style::BorderLoad.trail(), borderload::TEXT_TRAIL);
    assert_eq!(Style::BorderLoad.pad(), borderload::V_PAD);
    assert_eq!(Style::BorderLoad.project_size(14.), 14.);
    assert_eq!(Style::BorderLoad.project_size(28.), 28.);
    assert_eq!(Style::BorderLoad.stub(), 0.);
}

#[test]
fn the_borderload_paper_and_header_pin_the_atlas_insets() {
    // The display paper is the 348-unit column the measure step fits the
    // project to; the header is 23 units tall at the top of that paper.
    assert_eq!(borderload::TEXT_LEAD, 9.);
    assert_eq!(borderload::TEXT_TRAIL, 9.);
    assert_eq!(borderload::PAPER_SIDE, 9.);
    assert_eq!(borderload::PAPER_TOP, 10.);
    assert_eq!(borderload::PAPER_BOTTOM, 10.);
    assert_eq!(borderload::V_PAD, 10.);
    assert_eq!(borderload::LOAD_SIDE, 9.);
    assert_eq!(borderload::LOAD_BAND, 10.);
    assert_eq!(borderload::HEADER_HEIGHT, 23.);
    assert_eq!(borderload::HEADER_PAD_TOP, 4.);
    assert_eq!(borderload::HEADER_PAD_BOTTOM, 5.);
    assert_eq!(borderload::paper_rect(366., 104.), (9., 10., 348., 84.));
    assert_eq!(
        borderload::header_rect(366., TEXT_SIZE),
        (9., 10., 348., 23.)
    );
}

#[test]
fn the_borderload_project_pins_its_lead_room_and_bitmap_fit() {
    // The project sits at (19, 14) with the 267 units clear of the rainbow
    // corner's left edge at x = 286.
    assert_eq!(borderload::PROJECT_LEAD, 19.);
    assert_eq!(borderload::PROJECT_TOP, 14.);
    assert_eq!(borderload::RAINBOW_LEFT, 286.);
    assert_eq!(borderload::PROJECT_MAX_WIDTH, 267.);
    assert!(borderload::project_bitmap_supports(PROJECT));
    assert!(!borderload::project_bitmap_supports(
        "端末のアイデンティティ"
    ));
    assert!(!borderload::project_bitmap_supports("café"));
    // The branch hands `pix` the project in its own case: the 15-character
    // fixture run is 178 px of ink at the 12 px title advance.
    assert_eq!(
        borderload::project_bitmap_advance(PROJECT, TEXT_SIZE),
        Some(180.)
    );
    assert_eq!(
        borderload::project_box(PROJECT, TEXT_SIZE),
        (19., 14., 178., 14.)
    );
    assert_eq!(borderload::project_bitmap_advance("café", TEXT_SIZE), None);
    assert_eq!(
        borderload::project_fallback_box(TEXT_SIZE),
        (19., 14., 267., 14.)
    );
    let identity = borderload_identity(PROJECT);
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(
        placed.display.project.as_deref(),
        Some(PROJECT),
        "the fixture title fits the 267-unit project room"
    );
}

#[test]
fn the_borderload_bands_pin_the_atlas_coordinates() {
    // The pet, host, `TAB ` line, paper and header at the Atlas's own
    // coordinates on the 366 × 104 plate.
    assert_eq!(
        (
            borderload::PET_LEFT,
            borderload::PET_TOP,
            borderload::PET_SCALE
        ),
        (22., 47., 4.)
    );
    assert_eq!((borderload::HOST_LEAD, borderload::HOST_TOP_PAD), (67., 1.));
    assert_eq!(borderload::HOST_MAX_WIDTH, 174.);
    assert_eq!((borderload::TAB_LEAD, borderload::TAB_TOP_PAD), (241., 8.));
    assert_eq!(borderload::TAB_TRAIL_PAD, 4.);
    assert_eq!(borderload::TAB_MAX_WIDTH, 112.);
    assert_eq!(borderload::BAND_GAP, 14.);
    assert_eq!(borderload::PAPER_BOTTOM_PAD, 15.);
    assert_eq!(
        (borderload::RAINBOW_TOP, borderload::RAINBOW_UNIT),
        (11., 10.)
    );
    assert_eq!(borderload::RAINBOW_RIGHT, 80.);
    assert_eq!(borderload::RAINBOW_BANDS, 4);
    assert_eq!(borderload::rainbow_box(), (286., 11., 60., 20.));
}

#[test]
fn the_borderload_bands_pin_their_pixel_faces_and_growth() {
    // The pixel faces match the Atlas's three calls: 2/2/0 project, 2/2/1 `TAB `
    // line and 4/3/1 host.
    assert_eq!(
        borderload::title_face(TEXT_SIZE),
        borderload::PixFace {
            h: 2.,
            w: 2.,
            heavy: 0.
        }
    );
    assert_eq!(
        borderload::body_face(TEXT_SIZE),
        borderload::PixFace {
            h: 2.,
            w: 2.,
            heavy: 1.
        }
    );
    assert_eq!(
        borderload::host_face(TEXT_SIZE),
        borderload::PixFace {
            h: 4.,
            w: 3.,
            heavy: 1.
        }
    );
    // At the body every band is the Atlas's own, so the plate does not grow.
    assert_eq!(borderload::bitmap_unit(TEXT_SIZE), 2.);
    assert_eq!(borderload::row_height(TEXT_SIZE), 14.);
    assert_eq!(borderload::header_height(TEXT_SIZE), 23.);
    assert_eq!(borderload::band_top(TEXT_SIZE), 47.);
    assert_eq!(borderload::host_top(TEXT_SIZE), 48.);
    assert_eq!(borderload::tab_top(TEXT_SIZE), 55.);
    assert_eq!(borderload::band_height(TEXT_SIZE), 32.);
    assert_eq!(borderload::paper_bottom(TEXT_SIZE), 94.);
    assert_eq!(borderload::paper_height(TEXT_SIZE), 84.);
    assert_eq!(borderload::plate_height(TEXT_SIZE), 104.);
    // The host and `TAB ` boxes at the body.
    assert_eq!(borderload::host_box(HOST, TEXT_SIZE), (67., 48., 130., 28.));
    assert_eq!(borderload::host_bitmap_advance(HOST, TEXT_SIZE), Some(133.));
    assert_eq!(borderload::host_bitmap_advance("café", TEXT_SIZE), None);
    assert_eq!(
        borderload::tab_line_box(ORDINAL, TEXT_SIZE),
        (241., 55., 76., 14.)
    );
    assert!(borderload::tab_line_bitmap_fits(ORDINAL, TEXT_SIZE));
    assert!(!borderload::tab_line_bitmap_fits(ORDINAL, TEXT_SIZE * 2.));
}

#[test]
fn the_borderload_plate_grows_at_two_hundred_percent_text() {
    // At 200% text the whole plate grows: the header, paper and loading border
    // grow in height while every x lead stays the Atlas's own.
    let big = TEXT_SIZE * 2.;
    assert_eq!(borderload::bitmap_unit(big), 4.);
    assert_eq!(borderload::row_height(big), 28.);
    assert_eq!(borderload::header_height(big), 37.);
    assert_eq!(borderload::band_top(big), 61.);
    assert_eq!(borderload::host_top(big), 62.);
    assert_eq!(borderload::tab_top(big), 69.);
    assert_eq!(borderload::band_height(big), 57.);
    assert_eq!(borderload::paper_bottom(big), 133.);
    assert_eq!(borderload::plate_height(big), 143.);
    assert!(borderload::plate_height(big) > borderload::PLATE_HEIGHT);
    assert_eq!(borderload::plate_height(14.), borderload::PLATE_HEIGHT);
}

#[test]
fn the_pet_masks_follow_f_plus_three_in_every_bank() {
    // The mask row is `(F + 3) % 5` in every bank; C still selects the family.
    assert_eq!(borderload::pet_row(0), 3);
    assert_eq!(borderload::pet_row(1), 4);
    assert_eq!(borderload::pet_row(2), 0);
    assert_eq!(borderload::pet_row(3), 1);
    assert_eq!(borderload::pet_row(4), 2);
    // Past the finite forms the first is clamped before the offset, as Ready
    // clamps its own table.
    assert_eq!(borderload::pet_row(9), borderload::pet_row(0));
    assert_eq!(borderload::pet_mask_row(0, 0), &borderload::FIGURES[3]);
    assert_eq!(borderload::pet_mask_row(2, 0), &borderload::FIGURES[0]);
    assert_eq!(borderload::pet_mask_row(0, 1), &borderload::ROM[3]);
    assert_eq!(borderload::pet_mask_row(2, 2), &borderload::ROM[5]);
    assert_eq!(borderload::pet_mask_row(4, 3), &borderload::ROM[12]);
    // The twenty masks are twenty distinct 8 × 8 bitmaps, read through the
    // shared tables.
    let mut masks = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            masks.insert(*borderload::pet_mask_row(form, cut));
        }
    }
    assert_eq!(masks.len(), 20, "the pet masks repeat a design");
}

#[test]
fn the_plate_pet_renders_figures_zero_at_the_atlas_cells() {
    // The fixture-01 glyph at 4 × 4 from (22, 47) is `figures[0]`: its first
    // row's two bits at x = 34 and x = 38, the full rows at y = 59 and y = 63
    // and the last row back at y = 75.
    let mut glyph = Vec::new();
    borderload::pet_rects(
        2,
        0,
        22.,
        47.,
        4.,
        borderload::Tone::Raw(borderload::INK),
        &mut glyph,
    );
    let rects = rect_list(&glyph);
    assert_eq!(rects.len(), 40);
    for x in [34., 38.] {
        assert!(has_rect(
            &rects,
            (x, 47., 4., 4., borderload::Tone::Raw(borderload::INK))
        ));
    }
    for y in [59., 63.] {
        for x in (22..=50).step_by(4) {
            assert!(has_rect(
                &rects,
                (x as f32, y, 4., 4., borderload::Tone::Raw(borderload::INK))
            ));
        }
    }
    for x in [34., 38.] {
        assert!(has_rect(
            &rects,
            (x, 75., 4., 4., borderload::Tone::Raw(borderload::INK))
        ));
    }
    assert!(
        rects
            .iter()
            .all(|&(x, y, _, _, _)| (22. ..=50.).contains(&x) && (47. ..=75.).contains(&y))
    );
    // The folded glyph is the same bytes at 2 × 2 from the art box's (5, 5) in
    // the reversed light ink.
    let mut mini = Vec::new();
    borderload::pet_rects(
        2,
        0,
        borderload::TAB_PET.0,
        borderload::TAB_PET.1,
        borderload::MINI_PET_SCALE,
        borderload::Tone::Raw(borderload::PAPER),
        &mut mini,
    );
    let mini = rect_list(&mini);
    assert_eq!(mini.len(), 40);
    for y in [5., 19.] {
        for x in [11., 13.] {
            assert!(has_rect(
                &mini,
                (x, y, 2., 2., borderload::Tone::Raw(borderload::PAPER))
            ));
        }
    }
}

#[test]
fn the_borderload_rainbow_pins_its_four_bands() {
    // `rainbow(W − 80, 11, 10)`: four slanted bands from the first four
    // stripes, each `v` wide and `2v` tall, slanting two units right per unit
    // up.
    let bands = borderload::rainbow_bands(286., 11., 10.);
    assert_eq!(bands.len(), 4);
    assert_eq!(bands[0].1, 0x00E1_0016);
    assert_eq!(bands[1].1, 0x00F1_E900);
    assert_eq!(bands[2].1, 0x0000_C74F);
    assert_eq!(bands[3].1, 0x0000_C4E0);
    assert_eq!(
        bands[0].0,
        [(286., 31.), (306., 11.), (316., 11.), (296., 31.)]
    );
    assert_eq!(
        bands[3].0,
        [(316., 31.), (336., 11.), (346., 11.), (326., 31.)]
    );
    // Every band stays inside the 60 × 20 corner and in the header's 10..33.
    for (points, _) in bands {
        for (x, y) in points {
            assert!((286. ..=346.).contains(&x), "{x}");
            assert!((11. ..=31.).contains(&y), "{y}");
        }
    }
    // The fifth stripe is declared by the branch and painted by no band.
    assert_eq!(borderload::STRIPES.len(), 5);
    assert_eq!(borderload::STRIPES[4], 0x0016_4FBC);
    assert!(
        bands
            .iter()
            .all(|&(_, stripe)| stripe != borderload::STRIPES[4]),
        "the rainbow corner paints `stripes.slice(0, 4)`"
    );
}

#[test]
fn the_loading_border_pins_its_scanlines_and_only_it_moves() {
    // Every row steps 2 units, `u = j + floor(15t) + F·7`, cyan while
    // `u % 13 < 4`, else red while `u % 9 < 4`, else blue.
    assert_eq!(borderload::SCAN_STEP, 2.);
    assert_eq!(borderload::SCAN_RATE, 15.);
    assert_eq!(borderload::SCAN_PHASE, 7);
    assert_eq!(
        (
            borderload::SCAN_CYCLE_CYAN,
            borderload::SCAN_LIMIT_CYAN,
            borderload::SCAN_CYCLE_RED,
            borderload::SCAN_LIMIT_RED
        ),
        (13, 4, 9, 4)
    );
    // At the rest frame with F = 0, u = j: rows 0 and 2 are cyan, 4, 6 and 8
    // are blue, 10 and 12 are red and 14 wraps back to cyan.
    assert_eq!(borderload::scan_colour(0., 0, 0.), borderload::SCAN_CYAN);
    assert_eq!(borderload::scan_colour(2., 0, 0.), borderload::SCAN_CYAN);
    assert_eq!(borderload::scan_colour(4., 0, 0.), borderload::SCAN_BLUE);
    assert_eq!(borderload::scan_colour(6., 0, 0.), borderload::SCAN_BLUE);
    assert_eq!(borderload::scan_colour(8., 0, 0.), borderload::SCAN_BLUE);
    assert_eq!(borderload::scan_colour(10., 0, 0.), borderload::SCAN_RED);
    assert_eq!(borderload::scan_colour(12., 0, 0.), borderload::SCAN_RED);
    assert_eq!(borderload::scan_colour(14., 0, 0.), borderload::SCAN_CYAN);
    // The cyan window is checked first: u = 13 is 13 % 13 = 0 → cyan, where the
    // red cycle alone would have called it blue.
    assert_eq!(borderload::scan_colour(13., 0, 0.), borderload::SCAN_CYAN);
    // The form phases the border by 7 bands: F = 1 puts j = 0 at u = 7, which
    // is 7 % 13 = 7 and 7 % 9 = 7 → blue.
    assert_eq!(borderload::scan_colour(0., 1, 0.), borderload::SCAN_BLUE);
    // One band a second shifts the whole border: at t = 1 the phase is 15.
    assert_eq!(
        borderload::scan_colour(0., 0, 1.),
        borderload::scan_colour(15., 0, 0.)
    );
    // The rest frame is the static border, and the folded tab never reads it.
    assert_eq!(borderload::clock(false, Density::Expanded), 0.);
    assert_eq!(borderload::clock(true, Density::Tab), 0.);
    assert_eq!(borderload::clock(false, Density::Tab), 0.);
    assert!(borderload::clock(true, Density::Expanded) >= 0.);
    assert_eq!(
        shape_at(2, 0, Density::Tab, 0.),
        shape_at(2, 0, Density::Tab, 1.2)
    );
    // Only the border rows differ between two instants: the ground, paper,
    // header, corner, pet and words are the same shapes.
    let rest = fixture_shapes();
    let moved = borderload::expanded_shapes(
        2,
        0,
        (PROJECT, HOST, ORDINAL),
        TEXT_SIZE,
        borderload::PLATE_WIDTH,
        borderload::PLATE_HEIGHT,
        0.4,
    );
    assert_eq!(rest.len(), moved.len());
    assert_ne!(rest, moved, "the loading border reads a clock");
    let border = |shapes: &[borderload::Shape]| -> Vec<borderload::Shape> {
        shapes
            .iter()
            .filter(|shape| match shape {
                borderload::Shape::Rect { height, .. } => *height == borderload::SCAN_STEP,
                borderload::Shape::Quad { .. } => false,
            })
            .cloned()
            .collect()
    };
    let fixed = |shapes: &[borderload::Shape]| -> Vec<borderload::Shape> {
        shapes
            .iter()
            .filter(|shape| match shape {
                borderload::Shape::Rect { height, .. } => *height != borderload::SCAN_STEP,
                borderload::Shape::Quad { .. } => true,
            })
            .cloned()
            .collect()
    };
    assert_ne!(border(&rest), border(&moved), "the border moved");
    assert_eq!(
        fixed(&rest),
        fixed(&moved),
        "the ground, paper, header, corner, pet and words stay put"
    );
}

#[test]
fn the_borderload_plate_pins_the_ground_paper_header_corner_and_pet() {
    let shapes = fixture_shapes();
    let rects = rect_list(&shapes);
    // The black ground, the white display paper and the 23-unit black header.
    assert!(has_rect(
        &rects,
        (
            0.,
            0.,
            366.,
            104.,
            borderload::Tone::Raw(borderload::GROUND)
        )
    ));
    assert!(has_rect(
        &rects,
        (9., 10., 348., 84., borderload::Tone::Raw(borderload::PAPER))
    ));
    assert!(has_rect(
        &rects,
        (9., 10., 348., 23., borderload::Tone::Raw(borderload::INK))
    ));
    // The four rainbow bands sit over the header's right end.
    let quads = quad_list(&shapes);
    assert_eq!(quads.len(), 4);
    assert_eq!(quads[0].1, borderload::Tone::Raw(borderload::STRIPES[0]));
    assert_eq!(quads[3].1, borderload::Tone::Raw(borderload::STRIPES[3]));
    // The pet glyph at (22, 47) and the pixel words.
    assert!(has_rect(
        &rects,
        (34., 47., 4., 4., borderload::Tone::Raw(borderload::INK))
    ));
    assert!(has_rect(
        &rects,
        (21., 14., 2., 2., borderload::Tone::Project)
    ));
    assert!(has_rect(&rects, (67., 48., 4., 4., borderload::Tone::Word)));
    assert!(has_rect(
        &rects,
        (241., 55., 3., 2., borderload::Tone::Word)
    ));
    // Every shape stays inside the 366 × 104 plate.
    for shape in &shapes {
        let (left, top, right, bottom) = shape_bounds(shape);
        assert!(
            left >= -0.01
                && top >= -0.01
                && right <= borderload::PLATE_WIDTH + 0.01
                && bottom <= borderload::PLATE_HEIGHT + 0.01,
            "a shape leaves the plate: {left}..{right}, {top}..{bottom}"
        );
    }
}

#[test]
fn the_loading_border_pins_the_outer_ring_and_never_crosses_the_paper() {
    let shapes = fixture_shapes();
    let rects = rect_list(&shapes);
    // The loading border is the outer ring: the 10 px top and bottom bands
    // span the whole width and the 9 px side strips sit beside the paper.
    assert!(has_rect(
        &rects,
        (
            0.,
            0.,
            366.,
            2.,
            borderload::Tone::Raw(borderload::SCAN_CYAN)
        )
    ));
    for x in [0., 357.] {
        assert!(has_rect(
            &rects,
            (
                x,
                10.,
                9.,
                2.,
                borderload::Tone::Raw(borderload::scan_colour(10., 2, 0.))
            )
        ));
    }
    assert!(has_rect(
        &rects,
        (
            0.,
            102.,
            366.,
            2.,
            borderload::Tone::Raw(borderload::scan_colour(102., 2, 0.))
        )
    ));
    // The paper is never crossed by a scanline.
    let scans = [
        borderload::SCAN_CYAN,
        borderload::SCAN_RED,
        borderload::SCAN_BLUE,
    ];
    for shape in &shapes {
        if let borderload::Shape::Rect {
            x,
            y,
            width,
            height,
            ink: borderload::Tone::Raw(raw),
        } = shape
            && scans.contains(raw)
        {
            let crosses = x + width > 9. && *x < 357. && y + height > 10. && *y < 94.;
            let in_band = *y + height <= 10. || *y >= 94.;
            assert!(
                !crosses || in_band,
                "a scanline crosses the paper: {x}..{}, {y}..{}",
                x + width,
                y + height
            );
        }
    }
}

#[test]
fn the_folded_tab_pins_its_metrics() {
    let tab = borderload::TAB;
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
}

#[test]
fn the_folded_tab_pins_the_mini_strip_and_its_corner_reservation() {
    // The Atlas's 172 × 32 mini strip and its four parts.
    assert_eq!(borderload::MINI_STRIP_WIDTH, 172.);
    assert_eq!(borderload::MINI_STRIP_HEIGHT, 32.);
    assert_eq!(borderload::MINI_KEY_LEAD, 7.);
    assert_eq!(borderload::MINI_KEY_TOP, 9.);
    assert_eq!(
        (borderload::MINI_KEY_HEIGHT, borderload::MINI_KEY_WIDTH),
        (2., 1.)
    );
    assert_eq!(borderload::MINI_KEY_HEAVY, 1.);
    assert_eq!(borderload::MINI_RAINBOW_LEAD, 103.);
    assert_eq!(borderload::MINI_RAINBOW_TOP, 9.);
    assert_eq!(borderload::MINI_RAINBOW_UNIT, 6.);
    assert_eq!(borderload::MINI_PET, (148., 8.));
    assert_eq!(borderload::MINI_PET_SCALE, 2.);
}

#[test]
fn the_folded_tab_pins_its_corner_reservation_and_trim() {
    // The app's folded tab is the shared 148 × 32 geometry: the 26 px pet box
    // at the 8 px inset holds the reversed pet at (5, 5), the rainbow corner
    // takes the title column's leading 36 px and its 4 px gap, and the line
    // runs from x = 78 to the 8 px trailing inset.
    assert_eq!(borderload::TAB_PET, (5., 5.));
    assert_eq!(borderload::TAB_TITLE_LEAD, 38.);
    assert_eq!(borderload::TAB_RAINBOW_LEAD, 38.);
    assert_eq!(borderload::TAB_RAINBOW_TOP, 9.);
    assert_eq!(borderload::TAB_RAINBOW_UNIT, 6.);
    assert_eq!(borderload::TAB_RAINBOW_WIDTH, 36.);
    assert_eq!(borderload::TAB_RAINBOW_GAP, 4.);
    assert_eq!(borderload::TAB_TRAIL, 40.);
    assert_eq!(borderload::tab_rainbow_box(), (38., 9., 36., 12.));
    assert!(borderload::tab_keeps_corner(148.));
    assert!(borderload::tab_keeps_corner(240.));
    assert!(!borderload::tab_keeps_corner(147.));
    assert_eq!(borderload::tab_column_box(148.), (78., 62.));
    assert_eq!(borderload::tab_column_box(172.), (78., 86.));
    assert_eq!(borderload::tab_column_box(240.), (78., 154.));
    // A pane that squeezes the tab narrower trims the corner first: the line
    // takes the whole title column from the art box's own gap.
    assert_eq!(borderload::tab_column_box(140.), (38., 94.));
    assert_eq!(borderload::tab_column_box(112.), (38., 66.));
}

#[test]
fn the_folded_strip_pins_its_ground_reversed_pet_and_corner() {
    // The strip is the black ground the reversed pet stands on.
    let shapes = borderload::tab_shapes(148., 32.);
    let rects = rect_list(&shapes);
    assert!(has_rect(
        &rects,
        (0., 0., 148., 32., borderload::Tone::Raw(borderload::GROUND))
    ));
    // The mini pet's forty 2 × 2 squares sit inside the 26 px art box at its
    // local (5, 5), in the light ink the Atlas reverses them to.
    let icon = borderload::tab_icon_shapes(2, 0);
    let icon_rects = rect_list(&icon);
    assert_eq!(icon_rects.len(), 40);
    assert!(has_rect(
        &icon_rects,
        (11., 5., 2., 2., borderload::Tone::Raw(borderload::PAPER))
    ));
    for shape in &icon {
        let (left, top, right, bottom) = shape_bounds(shape);
        assert!(
            left >= 0. && top >= 0. && right <= 26. && bottom <= 26.,
            "a pet cell leaves the 26 px art box: {left}..{right}, {top}..{bottom}"
        );
    }
    // The rainbow corner inside its reserved 36 × 12 box.
    let corner = borderload::tab_rainbow_shapes();
    let quads = quad_list(&corner);
    assert_eq!(quads.len(), 4);
    assert_eq!(quads[0].0, [(0., 12.), (12., 0.), (18., 0.), (6., 12.)]);
    for shape in &corner {
        let (left, top, right, bottom) = shape_bounds(shape);
        assert!(
            left >= 0. && top >= 0. && right <= 36. && bottom <= 12.,
            "a band leaves the 36 × 12 corner box: {left}..{right}, {top}..{bottom}"
        );
    }
    // The folded tab never reads the clock.
    assert_eq!(shapes, borderload::tab_shapes(148., 32.));
    assert_eq!(
        shape_at(2, 0, Density::Tab, 0.),
        shape_at(2, 0, Density::Tab, 1.5)
    );
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 366., 104.);
    let expanded = borderload::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 364., 102.)
    );
    let tab = borderload::tab_box(rect, borderload::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + borderload::TAB.inset,
            20. + (104. - borderload::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    let frame = borderload::Frame::expanded(rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(22., 47.), (32., 67.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    let tab_frame = borderload::Frame::tab(borderload::TAB);
    assert_eq!((tab_frame.ux, tab_frame.uy), (1., 1.));
    let moved = tab_frame.at(8., 3.);
    assert!(near(moved.point(5., 5.), (13., 8.)));
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded =
                max_expanded.max(borderload::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(borderload::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        borderload::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = borderload::primitive_count(2, 0, Density::Expanded);
    assert!(pinned <= borderload::MAX_PRIMITIVES);
    assert!(fixture_shapes().len() <= borderload::MAX_PRIMITIVES);
}

#[test]
fn borderload_is_style_forty_seven_and_pins_the_sibling_fallbacks() {
    // Treatment 47 is Border Load; 46 is Ready, 45 is still Callsign until its
    // study lands, 48 is Green Desk, 49 is Filer, 50 is One Bit, and 36 is
    // WindowShade.
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(45).unwrap()), Style::Callsign);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
