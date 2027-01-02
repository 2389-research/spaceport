// ABOUTME: Pins Ready (Atlas vintageArt i = 10, treatment 46): the 355 × 110 Commodore 64 BASIC plate, its PET glyphs, pixel lettering and folded strip.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::ready;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::Reading;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every body word of Ready is shaped at in these tests: the Atlas's
/// 14 px basic line (2 × 2 pixel cells, seven rows tall).
pub(super) const TEXT_SIZE: f32 = 14.;

/// The fixture project, host and ordinal the plate proofs draw the pixel words
/// from: row 01's `Sidebar rewrite`, `tinyboi` and `#1` (the Atlas `code` `01`
/// maps to the model's literal ordinal).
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

/// One owner at treatment 46, with the owner's accepted slot and code.
pub(super) fn ready_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(ready::TREATMENT).unwrap())
}

/// The plate's material on the Atlas dark screen, after AX-02's contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    ready::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    ready::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One tone's bit pattern for a design signature.
fn tone_bits(tone: ready::Tone) -> u32 {
    match tone {
        ready::Tone::Raw(raw) => raw,
        ready::Tone::Text => 0xFFFF_FFFE,
        ready::Tone::Muted => 0xFFFF_FFFD,
    }
}

/// One shape's numbers, flattened into bit patterns for a design signature.
fn push_shape(values: &mut Vec<u32>, shape: &ready::Shape) {
    match shape {
        ready::Shape::Rect {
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
                tone_bits(*ink),
            ]);
        }
    }
}

/// One plate's geometry as plain bits at `density`: the expanded screen, pet,
/// cursor and pixel words at the fixture strings, or the folded strip and its
/// mini pet. Two fixtures that drew the same design would answer the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, elapsed: f64) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in ready::expanded_shapes(
                form,
                cut,
                (PROJECT, HOST, ORDINAL),
                TEXT_SIZE,
                ready::PLATE_WIDTH,
                ready::PLATE_HEIGHT,
                elapsed,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in ready::tab_shapes(ready::TAB.width, ready::TAB.height) {
                push_shape(&mut values, &shape);
            }
            for shape in ready::tab_icon_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The bounding box of one shape, `(left, top, right, bottom)`.
pub(super) fn shape_bounds(shape: &ready::Shape) -> (f32, f32, f32, f32) {
    match shape {
        ready::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
    }
}

/// The rects of one shape list as `(x, y, width, height, tone)`.
fn rect_list(shapes: &[ready::Shape]) -> Vec<(f32, f32, f32, f32, ready::Tone)> {
    shapes
        .iter()
        .map(|shape| match shape {
            ready::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => (*x, *y, *width, *height, *ink),
        })
        .collect()
}

/// Whether `rects` holds a rectangle within a hair of each number.
fn has_rect(
    rects: &[(f32, f32, f32, f32, ready::Tone)],
    want: (f32, f32, f32, f32, ready::Tone),
) -> bool {
    rects.iter().any(|&(x, y, width, height, ink)| {
        (x - want.0).abs() < 0.01
            && (y - want.1).abs() < 0.01
            && (width - want.2).abs() < 0.01
            && (height - want.3).abs() < 0.01
            && ink == want.4
    })
}

/// The expanded plate's pinned fixture-01 shape list: F = 1, C = 0, the rest
/// frame.
fn fixture_shapes() -> Vec<ready::Shape> {
    ready::expanded_shapes(
        1,
        0,
        (PROJECT, HOST, ORDINAL),
        TEXT_SIZE,
        ready::PLATE_WIDTH,
        ready::PLATE_HEIGHT,
        0.,
    )
}

#[test]
fn the_ready_sheet_fixture_is_row_one_at_treatment_forty_six() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 46 prints P = 14320 (PRD §71), so P = [1, 4, 3, 2, 0] and R = 0
    // reads F = 1, C = 0, E = 1 with D = 3750142791.
    let treatment = Treatment::new(46).unwrap();
    assert_eq!(permutation::permutation(treatment), [1, 4, 3, 2, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "14320");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 3_750_142_791,
            dye: 0,
            form: 1,
            index: 1,
        }
    );
    assert_eq!(ready::TREATMENT, 46);
    // Fixture 01's pet is the second original mask (`figures[1]`).
    assert_eq!(ready::pet_mask(1, 0), &[102, 255, 255, 255, 126, 60, 24, 0]);
}

#[test]
fn the_ready_plate_pins_the_355_by_110_plate() {
    let expanded = ready::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (355., 110.));
    assert_eq!((expanded.narrowest, expanded.widest), (355., 355.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 4.);
    assert_eq!(expanded.inset, ready::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(ready::PLATE_WIDTH, 355.);
    assert_eq!(ready::PLATE_HEIGHT, 110.);
    assert_eq!(ready::CANVAS_WIDTH, 355.);
    assert_eq!(ready::CANVAS_HEIGHT, 110.);
    assert_eq!(ready::BORDER, 1.);
}

#[test]
fn the_ready_style_uses_the_atlas_commodore_sizes() {
    // The Atlas draws the title, TAB line and READY at 2 × 2 pixel cells
    // (14 px) and the host at 4 × 4 cells (28 px): the body is the 14 px line,
    // the project is 14/14 and the host 28/14.
    assert_eq!(ready::PROJECT_SIZE, 14.);
    assert_eq!(ready::LINE_SIZE, 14.);
    assert!((ready::PROJECT_SCALE - 1.).abs() < 1e-6);
    assert_eq!(ready::HOST_SIZE, 28.);
    assert!((ready::HOST_SCALE - 2.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::Ready.metrics(Density::Expanded), ready::EXPANDED);
    assert_eq!(Style::Ready.metrics(Density::Tab), ready::TAB);
    assert_eq!(Style::Ready.lead(), ready::TEXT_LEAD);
    assert_eq!(Style::Ready.trail(), ready::TEXT_TRAIL);
    assert_eq!(Style::Ready.pad(), ready::V_PAD);
    assert_eq!(Style::Ready.project_size(14.), 14.);
    assert_eq!(Style::Ready.project_size(28.), 28.);
    assert_eq!(Style::Ready.stub(), 0.);
}

#[test]
fn the_ready_title_pins_its_column_decorations_and_fit() {
    // The title column is the 331-unit dark screen, centred at 177.5, with the
    // 12 px inset on each side; the Atlas title sits at y = 17.
    assert_eq!(ready::TEXT_LEAD, 12.);
    assert_eq!(ready::TEXT_TRAIL, 12.);
    assert_eq!(ready::TITLE_COLUMN, 331.);
    assert_eq!(ready::TITLE_TOP, 17.);
    assert_eq!(ready::TITLE_LEAD_DECOR, "****  ");
    assert_eq!(ready::TITLE_TRAIL_DECOR, "  ****");
    assert_eq!(ready::title_string(PROJECT), "****  SIDEBAR REWRITE  ****");
    assert_eq!(ready::title_string(PROJECT).chars().count(), 27);
    // The 27-cell title at the 2 px pixel advance is 322 px of ink, centred at
    // 177.5: it starts at x = 16.5, 4.5 px inside the screen's edge.
    assert_eq!(
        ready::title_box(PROJECT, TEXT_SIZE, ready::PLATE_WIDTH),
        (16.5, 17., 322., 14.)
    );
    assert!(ready::title_bitmap_supports(PROJECT));
    assert!(!ready::title_bitmap_supports("端末のアイデンティティ"));
    assert!(!ready::title_bitmap_supports("café"));
    // The project room reserves the two six-character asterisk runs at the
    // pixel advance: 144 of the 331-unit column, leaving 187.
    assert_eq!(ready::title_decor_advance(PROJECT, TEXT_SIZE), Some(144.));
    assert_eq!(ready::title_project_advance(PROJECT, TEXT_SIZE), Some(180.));
    assert_eq!(ready::title_decor_advance("café", TEXT_SIZE), None);
    assert_eq!(ready::title_project_advance("café", TEXT_SIZE), None);
    let identity = ready_identity(PROJECT);
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(
        placed.display.project.as_deref(),
        Some(PROJECT),
        "the fixture title fits the 187-unit project room"
    );
}

#[test]
fn the_ready_bands_pin_the_atlas_coordinates() {
    // The pet, host, TAB line, READY prompt and cursor at the Atlas's own
    // coordinates on the 355 × 110 plate.
    assert_eq!(
        (ready::PET_LEFT, ready::PET_TOP, ready::PET_SCALE),
        (22., 41., 4.)
    );
    assert_eq!((ready::HOST_LEAD, ready::HOST_TOP_PAD), (65., 2.));
    assert_eq!(ready::HOST_MAX_WIDTH, 174.);
    assert_eq!((ready::TAB_LEAD, ready::TAB_TOP_PAD), (239., 10.));
    assert_eq!(ready::TAB_MAX_WIDTH, 100.);
    assert_eq!((ready::READY_LEAD, ready::READY_TOP), (28., 80.));
    assert_eq!(ready::READY_GAP, 7.);
    assert_eq!(ready::READY_BOTTOM_PAD, 6.);
    assert_eq!(ready::CURSOR_VISIBLE, 0.58);
    assert_eq!(ready::CURSOR_PERIOD, 1.);
    assert_eq!(
        (
            ready::CURSOR_LEFT,
            ready::CURSOR_TOP,
            ready::CURSOR_WIDTH,
            ready::CURSOR_HEIGHT
        ),
        (108., 79., 12., 16.)
    );
    // The screen's 12 × 9 inset and the 9 px surround.
    assert_eq!(ready::SCREEN_LEFT, 12.);
    assert_eq!(ready::SCREEN_TOP, 9.);
    assert_eq!(ready::SCREEN_SIDE, 12.);
    assert_eq!(ready::SCREEN_BOTTOM, 9.);
    assert_eq!(ready::V_PAD, 9.);
}

#[test]
fn the_ready_bands_pin_their_pixel_faces_and_growth() {
    // The pixel faces match the Atlas's three calls: 2/2/0 title and prompt,
    // 2/2/1 TAB line and 4/3/1 host.
    assert_eq!(
        ready::title_face(TEXT_SIZE),
        ready::PixFace {
            h: 2.,
            w: 2.,
            heavy: 0.
        }
    );
    assert_eq!(ready::prompt_face(TEXT_SIZE), ready::title_face(TEXT_SIZE));
    assert_eq!(
        ready::body_face(TEXT_SIZE),
        ready::PixFace {
            h: 2.,
            w: 2.,
            heavy: 1.
        }
    );
    assert_eq!(
        ready::host_face(TEXT_SIZE),
        ready::PixFace {
            h: 4.,
            w: 3.,
            heavy: 1.
        }
    );
    // At the body every band is the Atlas's own, so the plate does not grow.
    assert_eq!(ready::bitmap_unit(TEXT_SIZE), 2.);
    assert_eq!(ready::row_height(TEXT_SIZE), 14.);
    assert_eq!(ready::band_top(TEXT_SIZE), 41.);
    assert_eq!(ready::host_top(TEXT_SIZE), 43.);
    assert_eq!(ready::band_height(TEXT_SIZE), 32.);
    assert_eq!(ready::tab_top(TEXT_SIZE), 51.);
    assert_eq!(ready::ready_top(TEXT_SIZE), 80.);
    assert_eq!(ready::cursor_rect(TEXT_SIZE), (108., 79., 12., 16.));
    assert_eq!(ready::screen_height(TEXT_SIZE), 92.);
    assert_eq!(ready::plate_height(TEXT_SIZE), 110.);
    assert_eq!(ready::screen_rect(355., 110.), (12., 9., 331., 92.));
}

#[test]
fn the_ready_plate_grows_at_two_hundred_percent_text() {
    // At 200% text the whole plate grows: the screen, title, host band and
    // READY band move down while every x lead stays the Atlas's own.
    let big = TEXT_SIZE * 2.;
    assert_eq!(ready::bitmap_unit(big), 4.);
    assert_eq!(ready::band_top(big), 55.);
    assert_eq!(ready::host_top(big), 57.);
    assert_eq!(ready::band_height(big), 58.);
    assert_eq!(ready::tab_top(big), 65.);
    assert_eq!(ready::ready_top(big), 120.);
    assert_eq!(ready::cursor_rect(big), (188., 118., 24., 32.));
    assert_eq!(ready::screen_height(big), 147.);
    assert_eq!(ready::plate_height(big), 165.);
    assert!(ready::plate_height(big) > ready::PLATE_HEIGHT);
    assert_eq!(ready::plate_height(14.), ready::PLATE_HEIGHT);
}

#[test]
fn the_pet_masks_follow_c_and_f_and_never_a_name() {
    assert_eq!(ready::FIGURES.len(), 5);
    assert_eq!(ready::ROM.len(), 15);
    // The twenty masks are twenty distinct 8 × 8 bitmaps: five original
    // figures and fifteen ROM glyphs.
    let mut masks = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            masks.insert(*ready::pet_mask(form, cut));
        }
    }
    assert_eq!(masks.len(), 20, "the pet masks repeat a design");
    assert_eq!(ready::pet_mask(0, 0), &ready::FIGURES[0]);
    assert_eq!(ready::pet_mask(4, 0), &ready::FIGURES[4]);
    assert_eq!(ready::pet_mask(0, 1), &ready::ROM[0]);
    assert_eq!(ready::pet_mask(1, 2), &ready::ROM[6]);
    assert_eq!(ready::pet_mask(4, 3), &ready::ROM[14]);
    // Past the finite tables the first mask is read, as the other studies do.
    assert_eq!(ready::clamped_form(9), 0);
    assert_eq!(ready::clamped_cut(9), 0);
    assert_eq!(ready::pet_mask(9, 9), &ready::FIGURES[0]);
    // The fixture-01 glyph at 4 × 4 from (22, 41): forty 4 × 4 squares, the
    // first row's bits at x = 26, 30, 42, 46, the full row at y = 57 and no
    // bit in the blank eighth row.
    let mut glyph = Vec::new();
    ready::pet_rects(
        1,
        0,
        22.,
        41.,
        4.,
        ready::Tone::Raw(ready::PHOSPHOR),
        &mut glyph,
    );
    let rects = rect_list(&glyph);
    assert_eq!(rects.len(), 40);
    for x in [26., 30., 42., 46.] {
        assert!(has_rect(
            &rects,
            (x, 41., 4., 4., ready::Tone::Raw(ready::PHOSPHOR))
        ));
    }
    for x in (26..=46).step_by(4) {
        assert!(has_rect(
            &rects,
            (x as f32, 57., 4., 4., ready::Tone::Raw(ready::PHOSPHOR))
        ));
    }
    assert!(rects.iter().all(|&(_, y, _, _, _)| y != 69.));
    // The folded glyph is the same bytes at 2 × 2 from (9, 8).
    let mut mini = Vec::new();
    ready::pet_rects(
        1,
        0,
        ready::MINI_PET.0,
        ready::MINI_PET.1,
        ready::MINI_PET_SCALE,
        ready::Tone::Raw(ready::PHOSPHOR),
        &mut mini,
    );
    let mini = rect_list(&mini);
    assert_eq!(mini.len(), 40);
    for x in [11., 13., 19., 21.] {
        assert!(has_rect(
            &mini,
            (x, 8., 2., 2., ready::Tone::Raw(ready::PHOSPHOR))
        ));
    }
}

#[test]
fn the_pixel_font_table_is_the_atlas_inkfont() {
    assert_eq!(ready::GLYPHS.len(), 75);
    let mut characters: Vec<char> = ready::GLYPHS.iter().map(|(c, _)| *c).collect();
    characters.sort_unstable();
    characters.dedup();
    assert_eq!(characters.len(), 75, "the glyph table repeats a character");
    assert_eq!(
        ready::glyph('R'),
        Some(&[0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11][..])
    );
    assert_eq!(
        ready::glyph('*'),
        Some(&[0x00, 0x04, 0x15, 0x0E, 0x15, 0x04, 0x00][..])
    );
    assert_eq!(
        ready::glyph('#'),
        Some(&[0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A][..])
    );
    assert_eq!(
        ready::glyph('.'),
        Some(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C][..])
    );
    assert_eq!(ready::glyph(' '), Some(&[0x00; 7][..]));
    for descender in ['g', 'j', 'p', 'q', 'y'] {
        assert_eq!(
            ready::glyph(descender).map(<[u8]>::len),
            Some(8),
            "{descender} carries its descender row"
        );
    }
    assert_eq!(ready::glyph('a').map(<[u8]>::len), Some(7));
    assert!(ready::pix_supported("READY. #1 ****"));
    assert!(!ready::pix_supported(""));
    assert!(!ready::pix_supported("端末"));
    // The advance and ink width at the Atlas faces.
    let title = ready::title_face(TEXT_SIZE);
    assert_eq!(ready::pix_step(title), 12.);
    assert_eq!(ready::pix_advance("READY.", title), 72.);
    assert_eq!(ready::pix_ink_width("READY.", title), 70.);
    let host = ready::host_face(TEXT_SIZE);
    assert_eq!(ready::pix_step(host), 19.);
    assert_eq!(ready::host_bitmap_advance("tinyboi", TEXT_SIZE), Some(133.));
    assert_eq!(ready::host_box("tinyboi", TEXT_SIZE), (65., 43., 130., 28.));
    assert_eq!(ready::host_bitmap_advance("café", TEXT_SIZE), None);
    let body = ready::body_face(TEXT_SIZE);
    assert_eq!(ready::pix_step(body), 13.);
    // The TAB line's fitted room at the body and the scaled 200% fallback.
    assert!(ready::tab_line_bitmap_fits(ORDINAL, TEXT_SIZE));
    assert_eq!(
        ready::tab_line_box(ORDINAL, TEXT_SIZE),
        (239., 51., 76., 14.)
    );
    assert!(!ready::tab_line_bitmap_fits(ORDINAL, TEXT_SIZE * 2.));
}

#[test]
fn the_pix_emitter_lays_the_fixture_words_at_the_atlas_cells() {
    // The Atlas `pix` emitter lays fixture 01's four runs at their own cells:
    // the centred title's first set bit (21, 19), the host's 4 × 4 row
    // (65..77, 43), the TAB line's 3 × 2 row (239..247, 51) and READY.'s
    // 2 × 2 row (28..34, 80).
    let shapes = fixture_shapes();
    let rects = rect_list(&shapes);
    assert!(has_rect(&rects, (21., 19., 2., 2., ready::Tone::Text)));
    for x in [65., 68., 71., 74., 77.] {
        assert!(has_rect(&rects, (x, 43., 4., 4., ready::Tone::Muted)));
    }
    for x in [239., 241., 243., 245., 247.] {
        assert!(has_rect(&rects, (x, 51., 3., 2., ready::Tone::Muted)));
    }
    for x in [28., 30., 32., 34.] {
        assert!(has_rect(&rects, (x, 80., 2., 2., ready::Tone::Text)));
    }
}

#[test]
fn the_ready_plate_pins_the_surround_screen_pet_cursor_and_words() {
    let shapes = fixture_shapes();
    let rects = rect_list(&shapes);
    // The light surround and the dark 12 × 9 BASIC screen.
    assert!(has_rect(
        &rects,
        (0., 0., 355., 110., ready::Tone::Raw(ready::PHOSPHOR))
    ));
    assert!(has_rect(
        &rects,
        (12., 9., 331., 92., ready::Tone::Raw(ready::SCREEN))
    ));
    // The pet glyph, the block cursor and the four pixel runs.
    assert!(has_rect(
        &rects,
        (26., 41., 4., 4., ready::Tone::Raw(ready::PHOSPHOR))
    ));
    assert!(has_rect(
        &rects,
        (108., 79., 12., 16., ready::Tone::Raw(ready::PHOSPHOR))
    ));
    assert!(has_rect(&rects, (28., 80., 2., 2., ready::Tone::Text)));
    // The title, host and TAB line stay inside the screen's 331 × 92 face.
    for shape in &shapes {
        let (left, top, right, bottom) = shape_bounds(shape);
        let inside_screen = left >= 12. && right <= 343. && top >= 9. && bottom <= 101.;
        let is_surround = left == 0. && top == 0. && right == 355. && bottom == 110.;
        assert!(
            inside_screen || is_surround,
            "a shape leaves the screen: {left}..{right}, {top}..{bottom}"
        );
    }
    // At 0.58 s the cursor is hidden; every other shape stands.
    let hidden = ready::expanded_shapes(
        1,
        0,
        (PROJECT, HOST, ORDINAL),
        TEXT_SIZE,
        ready::PLATE_WIDTH,
        ready::PLATE_HEIGHT,
        0.58,
    );
    assert_eq!(shapes.len(), hidden.len() + 1);
    assert!(has_rect(
        &rect_list(&hidden),
        (26., 41., 4., 4., ready::Tone::Raw(ready::PHOSPHOR))
    ));
}

#[test]
fn the_folded_tab_pins_its_metrics_and_mini_strip() {
    let tab = ready::TAB;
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
    assert_eq!(ready::MINI_STRIP_WIDTH, 172.);
    assert_eq!(ready::MINI_STRIP_HEIGHT, 32.);
    assert_eq!(ready::TAB_SCREEN_INSET, 4.);
    assert_eq!(ready::MINI_PET, (9., 8.));
    assert_eq!(ready::MINI_PET_SCALE, 2.);
    assert_eq!(ready::TAB_PET, (1., 5.));
    assert_eq!(ready::MINI_KEY_LEAD, 32.);
    assert_eq!(ready::MINI_KEY_TOP, 9.);
    assert_eq!((ready::MINI_KEY_HEIGHT, ready::MINI_KEY_WIDTH), (2., 1.45));
    assert_eq!(ready::MINI_KEY_HEAVY, 1.);
    assert_eq!(ready::TAB_TITLE_LEAD, 38.);
    assert_eq!(ready::tab_title_box(112.), (38., 66.));
    assert_eq!(ready::tab_title_box(148.), (38., 102.));
    assert_eq!(ready::tab_title_box(172.), (38., 126.));
    assert_eq!(ready::tab_title_box(240.), (38., 194.));
}

#[test]
fn the_folded_strip_pins_its_screen_and_mini_pet() {
    // The strip is the light surround and the 4 px dark inset screen.
    let shapes = ready::tab_shapes(148., 32.);
    let rects = rect_list(&shapes);
    assert!(has_rect(
        &rects,
        (0., 0., 148., 32., ready::Tone::Raw(ready::PHOSPHOR))
    ));
    assert!(has_rect(
        &rects,
        (4., 4., 140., 24., ready::Tone::Raw(ready::SCREEN))
    ));
    // The mini pet's forty 2 × 2 squares sit inside the 26 px art box at its
    // local (1, 5), which is the strip's (9, 8).
    let icon = ready::tab_icon_shapes(1, 0);
    let icon_rects = rect_list(&icon);
    assert_eq!(icon_rects.len(), 40);
    assert!(has_rect(
        &icon_rects,
        (3., 5., 2., 2., ready::Tone::Raw(ready::PHOSPHOR))
    ));
    for shape in &icon {
        let (left, top, right, bottom) = shape_bounds(shape);
        assert!(
            left >= 0. && top >= 0. && right <= 26. && bottom <= 26.,
            "a pet cell leaves the 26 px art box: {left}..{right}, {top}..{bottom}"
        );
    }
    // The folded tab never reads the clock.
    assert_eq!(shapes, ready::tab_shapes(148., 32.));
    assert_eq!(
        shape_at(1, 0, Density::Tab, 0.),
        shape_at(1, 0, Density::Tab, 1.5)
    );
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 355., 110.);
    let expanded = ready::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 353., 108.)
    );
    let tab = ready::tab_box(rect, ready::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + ready::TAB.inset,
            20. + (110. - ready::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    let frame = ready::Frame::expanded(rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(22., 41.), (32., 61.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    let tab_frame = ready::Frame::tab(ready::TAB);
    assert_eq!((tab_frame.ux, tab_frame.uy), (1., 1.));
    let moved = tab_frame.at(8., 3.);
    assert!(near(moved.point(1., 5.), (9., 8.)));
}

#[test]
fn the_cursor_blinks_on_the_expanded_plate_only() {
    // Visible for 58% of each second, starting at the rest frame t = 0.
    assert!(ready::cursor_visible(0.));
    assert!(ready::cursor_visible(0.57));
    assert!(!ready::cursor_visible(0.58));
    assert!(!ready::cursor_visible(0.99));
    assert!(ready::cursor_visible(1.0));
    assert!(ready::cursor_visible(1.57));
    assert!(!ready::cursor_visible(1.58));
    // Only the cursor rect moves with the clock: the rest of the plate and the
    // folded tab are fixed.
    let rest = fixture_shapes();
    let later = ready::expanded_shapes(
        1,
        0,
        (PROJECT, HOST, ORDINAL),
        TEXT_SIZE,
        ready::PLATE_WIDTH,
        ready::PLATE_HEIGHT,
        0.6,
    );
    assert_eq!(rest.len(), later.len() + 1);
    let cursor = (108., 79., 12., 16., ready::Tone::Raw(ready::PHOSPHOR));
    let later_rects = rect_list(&later);
    assert!(!has_rect(&later_rects, cursor));
    for piece in &later {
        assert!(
            rest.contains(piece),
            "a non-cursor shape moved with the clock: {piece:?}"
        );
    }
    assert!(has_rect(&rect_list(&rest), cursor));
    assert_eq!(ready::clock(false, Density::Expanded), 0.);
    assert_eq!(ready::clock(true, Density::Tab), 0.);
    assert_eq!(ready::clock(false, Density::Tab), 0.);
    assert!(ready::clock(true, Density::Expanded) >= 0.);
    assert_eq!(
        shape_at(1, 0, Density::Tab, 0.),
        shape_at(1, 0, Density::Tab, 1.2)
    );
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded = max_expanded.max(ready::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(ready::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        ready::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = ready::primitive_count(1, 0, Density::Expanded);
    assert!(pinned <= ready::MAX_PRIMITIVES);
    assert!(fixture_shapes().len() <= ready::MAX_PRIMITIVES);
}

#[test]
fn ready_is_style_forty_six_and_pins_the_sibling_fallbacks() {
    // Treatment 46 is Ready; 44 is Inspector, 45 is still Callsign until its
    // study lands, 47 is Border Load, 48 is Green Desk, 49 is Filer, 50 is One
    // Bit, and 36 is WindowShade.
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(44).unwrap()), Style::Inspector);
    assert_eq!(Style::of(Treatment::new(45).unwrap()), Style::Callsign);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
