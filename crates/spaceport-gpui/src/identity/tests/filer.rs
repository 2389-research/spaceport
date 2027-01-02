// ABOUTME: Pins Filer (Atlas vintageArt i = 13, treatment 49): the 377 × 103 RISC OS 3 stone window, its stipple, warm bar, path header and white directory.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use std::rc::Rc;

use crate::identity::filer;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::Reading;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every body word of Filer is shaped at in these tests: the Atlas's
/// 15 px basic line, which is the path header's own size and the size at which
/// the plate's art is the Atlas's own.
pub(super) const TEXT_SIZE: f32 = filer::LINE_SIZE;

/// The fixture project, host and ordinal the plate proofs draw the words from:
/// row 01's `Sidebar rewrite`, `tinyboi` and `#1`.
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

/// One owner at treatment 49, with the owner's accepted slot and code.
pub(super) fn filer_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, HOST, Some(1), Some("KJ"))
        .at_treatment(Treatment::new(filer::TREATMENT).unwrap())
}

/// The plate's material on the white directory, after AX-02's contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    filer::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    filer::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One tone's bit pattern for a design signature.
pub(super) fn tone_bits(tone: filer::Tone) -> (u32, u32) {
    match tone {
        filer::Tone::Raw(raw) => (0, raw),
        filer::Tone::Held(raw) => (1, raw),
    }
}

/// One shape's numbers, flattened into bit patterns for a design signature.
pub(super) fn push_shape(values: &mut Vec<u32>, shape: &filer::Shape) {
    match shape {
        filer::Shape::Rect {
            x,
            y,
            width,
            height,
            ink,
        } => {
            values.extend([x.to_bits(), y.to_bits(), width.to_bits(), height.to_bits()]);
            let (kind, raw) = tone_bits(*ink);
            values.extend([kind, raw]);
        }
        filer::Shape::Line {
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
            ]);
            values.push(width.to_bits());
            let (kind, raw) = tone_bits(*ink);
            values.extend([kind, raw]);
        }
        filer::Shape::Polyline { points, ink, width } => {
            for (x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.push(width.to_bits());
            let (kind, raw) = tone_bits(*ink);
            values.extend([kind, raw]);
        }
        filer::Shape::Polygon { points, ink } => {
            for (x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            let (kind, raw) = tone_bits(*ink);
            values.extend([kind, raw]);
        }
        filer::Shape::Disc {
            centre,
            radius,
            fill,
            stroke,
        } => {
            values.extend([centre.0.to_bits(), centre.1.to_bits(), radius.to_bits()]);
            match fill {
                Some(ink) => {
                    values.push(1);
                    let (kind, raw) = tone_bits(*ink);
                    values.extend([kind, raw]);
                }
                None => values.push(0),
            }
            match stroke {
                Some((ink, width)) => {
                    values.push(1);
                    let (kind, raw) = tone_bits(*ink);
                    values.extend([kind, raw]);
                    values.push(width.to_bits());
                }
                None => values.push(0),
            }
        }
    }
}

/// One plate's geometry as plain bits at `density`: the expanded window, bar,
/// buttons, directory, object and scroll column at the fixture strings, or the
/// folded strip, object bevel and depth bevel. Two fixtures that drew the same
/// design would answer the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, elapsed: f64) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in filer::plate_shapes(
                form,
                cut,
                filer::SAMPLE_DETAIL,
                TEXT_SIZE,
                filer::PLATE_WIDTH,
                filer::PLATE_HEIGHT,
                elapsed,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in
                filer::tab_shapes(filer::TAB.width, filer::TAB.height, filer::SAMPLE_DETAIL)
            {
                push_shape(&mut values, &shape);
            }
            for shape in filer::tab_icon_shapes(form, cut, filer::TAB.height) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The bounding box of one shape, `(left, top, right, bottom)`.
pub(super) fn shape_bounds(shape: &filer::Shape) -> (f32, f32, f32, f32) {
    let points = |points: &[(f32, f32)]| -> (f32, f32, f32, f32) {
        (
            points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min),
            points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min),
            points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max),
            points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max),
        )
    };
    match shape {
        filer::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        filer::Shape::Line { from, to, .. } => (
            from.0.min(to.0),
            from.1.min(to.1),
            from.0.max(to.0),
            from.1.max(to.1),
        ),
        filer::Shape::Polyline { points: path, .. }
        | filer::Shape::Polygon { points: path, .. } => points(path),
        filer::Shape::Disc { centre, radius, .. } => (
            centre.0 - radius,
            centre.1 - radius,
            centre.0 + radius,
            centre.1 + radius,
        ),
    }
}

/// The rects of one shape list as `(x, y, width, height, tone)`.
pub(super) fn rect_list(shapes: &[filer::Shape]) -> Vec<(f32, f32, f32, f32, filer::Tone)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            filer::Shape::Rect {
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
pub(super) fn has_rect(
    rects: &[(f32, f32, f32, f32, filer::Tone)],
    want: (f32, f32, f32, f32, filer::Tone),
) -> bool {
    rects.iter().any(|&(x, y, width, height, ink)| {
        (x - want.0).abs() < 0.01
            && (y - want.1).abs() < 0.01
            && (width - want.2).abs() < 0.01
            && (height - want.3).abs() < 0.01
            && ink == want.4
    })
}

/// The expanded plate's pinned fixture-01 shape list: F = 2, C = 0,
/// D = 2355164898.
pub(super) fn fixture_shapes() -> Vec<filer::Shape> {
    filer::plate_shapes(
        2,
        0,
        filer::SAMPLE_DETAIL,
        TEXT_SIZE,
        filer::PLATE_WIDTH,
        filer::PLATE_HEIGHT,
        0.,
    )
}

#[test]
fn the_filer_sheet_fixture_is_row_one_at_treatment_forty_nine() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 49 prints P = 21430 (PRD §74), so P = [2, 1, 4, 3, 0] and R = 0
    // reads F = 2, C = 0, E = 2 with D = 2355164898.
    let treatment = Treatment::new(49).unwrap();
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
            detail: 2_355_164_898,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    assert_eq!(filer::TREATMENT, 49);
}

#[test]
fn the_filer_plate_pins_the_377_by_103_plate() {
    let expanded = filer::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (377., 103.));
    assert_eq!((expanded.narrowest, expanded.widest), (377., 377.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 4.);
    assert_eq!(expanded.inset, filer::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(filer::PLATE_WIDTH, 377.);
    assert_eq!(filer::PLATE_HEIGHT, 103.);
    assert_eq!(filer::CANVAS_WIDTH, 377.);
    assert_eq!(filer::CANVAS_HEIGHT, 103.);
    assert_eq!(filer::BORDER, 1.);
    // The stone field's inks and the three bevel rails.
    assert_eq!(filer::STONE, 0x00C0_C0C0);
    assert_eq!(filer::STIP_DARK, 0x0088_8888);
    assert_eq!(filer::STIP_PALE, 0x00E3_E3E3);
    assert_eq!(filer::TITLE, 0x00EE_CE97);
    assert_eq!(filer::INK, 0x0010_1010);
    assert_eq!(filer::PAPER, 0x00FF_FFFF);
    assert_eq!(filer::BLACK, 0x0000_0000);
    assert_eq!(filer::BEVEL_LIGHT, 0x00DF_DFDF);
    assert_eq!(filer::GREY, 0x0080_8080);
}

#[test]
fn the_filer_style_uses_the_atlas_risc_os_sizes() {
    // The Atlas draws the path header at 15 px, the tag at 20 px and the
    // project at 26 px: the body is the 15 px basic line, the project is 26/15
    // and the tag 20/15.
    assert_eq!(filer::LINE_SIZE, 15.);
    assert_eq!(filer::PROJECT_SIZE, 26.);
    assert!((filer::PROJECT_SCALE - 26. / 15.).abs() < 1e-6);
    assert_eq!(filer::ORDINAL_SIZE, 20.);
    assert!((filer::ORDINAL_SCALE - 20. / 15.).abs() < 1e-6);
    assert_eq!(filer::HOST_SIZE, 15.);
    assert!((filer::HOST_SCALE - 1.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::Filer.metrics(Density::Expanded), filer::EXPANDED);
    assert_eq!(Style::Filer.metrics(Density::Tab), filer::TAB);
    assert_eq!(Style::Filer.lead(), filer::TEXT_LEAD);
    assert_eq!(Style::Filer.trail(), filer::TEXT_TRAIL);
    assert_eq!(Style::Filer.pad(), filer::V_PAD);
    assert_eq!(Style::Filer.stub(), 0.);
    assert_eq!(Style::Filer.project_size(15.), 26.);
    assert_eq!(Style::Filer.project_size(30.), 52.);
}

/// The warm title bar and the four bevel buttons' own coordinates.
fn check_bar_insets() {
    assert_eq!(filer::BAR_LEFT, 2.);
    assert_eq!(filer::BAR_TOP, 2.);
    assert_eq!(filer::BAR_HEIGHT, 24.);
    assert_eq!(filer::BAR_PAD, 9.);
    assert_eq!(filer::title_height(TEXT_SIZE), 24.);
    assert_eq!(
        filer::bar_rect(filer::PLATE_WIDTH, TEXT_SIZE),
        (2., 2., 373., 24.)
    );
    assert_eq!(filer::BUTTON_LEAD, 2.);
    assert_eq!(filer::BUTTON_CLOSE, 25.);
    assert_eq!(filer::BUTTON_TRAILING_INSET, 26.);
    assert_eq!(filer::BUTTON_WIDTH, 23.);
    assert_eq!(filer::BUTTON_HEIGHT, 24.);
    assert_eq!(filer::button_lefts(377.), [2., 25., 327., 351.]);
    assert_eq!(filer::GLYPH_INSET, 5.);
    assert_eq!((filer::GLYPH_WIDTH, filer::GLYPH_HEIGHT), (12., 11.));
    assert_eq!(
        (
            filer::GLYPH_BAR_DROP,
            filer::GLYPH_BAR_WIDTH,
            filer::GLYPH_BAR_HEIGHT
        ),
        (1., 8., 2.)
    );
    assert_eq!(filer::GLYPH_TOP, 8.);
    assert_eq!(filer::button_glyph_top(filer::BAR_HEIGHT), 8.);
    // The close button's `xmark(32, 10)`: 7 in from x = 25 and 8 rows.
    assert_eq!(filer::XMARK_INSET, 7.);
    assert_eq!(filer::XMARK_TOP, 10.);
    assert_eq!(filer::xmark_top(filer::BAR_HEIGHT), 10.);
    assert_eq!(filer::XMARK_ROWS, 8);
    assert_eq!(filer::XMARK_ARM, 2.);
}

/// The path header's prefix, suffix, centre and 236-unit maximum.
fn check_header_insets() {
    assert_eq!(filer::PATH_PREFIX, "ADFS::");
    assert_eq!(filer::PATH_SUFFIX, ".$");
    assert_eq!(filer::path_string("tinyboi"), "ADFS::tinyboi.$");
    assert_eq!(filer::HEADER_CENTRE, 188.5);
    assert_eq!(filer::HEADER_MAX_WIDTH, 236.);
    assert_eq!(filer::HEADER_BASELINE, 19.);
    assert_eq!(filer::header_box(377., TEXT_SIZE), (2., 2., 373., 24.));
}

#[test]
fn the_filer_bar_pins_the_atlas_insets() {
    // The warm title bar `bevel(2, 2, W − 4, 24, '#eece97')`, the four bevel
    // buttons at [2, 25, W − 50, W − 26], and the path header's own constants.
    check_bar_insets();
    check_header_insets();
}

#[test]
fn the_filer_directory_pins_its_box_and_the_words_leads() {
    // The white directory `rect(3, 27, W − 28, H − 30, L)` with its 1 px edge.
    assert_eq!(filer::PANEL_LEFT, 3.);
    assert_eq!(filer::PANEL_RIGHT_PAD, 28.);
    assert_eq!(filer::PANEL_TOP, 27.);
    assert_eq!(filer::PANEL_HEIGHT, 73.);
    assert_eq!(filer::PANEL_DROP, 1.);
    assert_eq!(filer::PANEL_PAD, 32.);
    assert_eq!(filer::PLATE_FOOT_PAD, 3.);
    assert_eq!(filer::V_PAD, 3.);
    assert_eq!(
        filer::panel_rect(filer::PLATE_WIDTH, TEXT_SIZE),
        (3., 27., 349., 73.)
    );
    // The project at x = 91 and the tag at x = 284, both on the Atlas baseline
    // at 68.
    assert_eq!(filer::WORDS_FOOT, 68.);
    assert_eq!(filer::TEXT_LEAD, 91.);
    assert_eq!(filer::PROJECT_MAX_WIDTH, 193.);
    assert_eq!(filer::TAG_LEAD, 284.);
    assert_eq!(filer::SCROLL_LEFT, 354.);
    assert_eq!(filer::SCROLL_RIGHT_PAD, 23.);
    assert_eq!(filer::SCROLL_WIDTH, 21.);
    assert_eq!(filer::TEXT_TRAIL, 23.);
    assert_eq!(filer::TAG_MAX_WIDTH, 70.);
    // The object `program(46, 64, 2.6)`: its centre 37 units below the
    // directory's top, and its 10z radius at 26 px.
    assert_eq!((filer::OBJECT_X, filer::OBJECT_Y), (46., 64.));
    assert_eq!(filer::OBJECT_SCALE, 2.6);
    assert_eq!(filer::OBJECT_TOP_PAD, 37.);
    assert_eq!(filer::OBJECT_HALF, 26.);
    assert_eq!(filer::object_centre_y(TEXT_SIZE), 64.);
}

/// The Atlas's own bands at the basic line: the bar, the directory and the
/// words' foot.
fn check_standard_bands() {
    assert_eq!(filer::project_size(TEXT_SIZE), 26.);
    assert_eq!(filer::ordinal_size(TEXT_SIZE), 20.);
    assert_eq!(filer::host_size(TEXT_SIZE), 15.);
    assert_eq!(filer::title_height(TEXT_SIZE), 24.);
    assert_eq!(filer::panel_top(TEXT_SIZE), 27.);
    assert_eq!(filer::words_height(TEXT_SIZE), 26.);
    assert_eq!(filer::words_foot(TEXT_SIZE), 68.);
    assert_eq!(filer::panel_height(TEXT_SIZE), 73.);
    assert_eq!(filer::plate_height(TEXT_SIZE), 103.);
    assert_eq!(filer::plate_height(14.), filer::PLATE_HEIGHT);
    assert_eq!(
        filer::project_box(TEXT_SIZE),
        (91., 42., 193., 26.),
        "the project's foot stands on the Atlas baseline"
    );
    assert_eq!(filer::tag_box(TEXT_SIZE), (284., 48., 70., 20.));
}

/// The grown bands at 200% text: the bar grows, the directory follows it down
/// and both land inside a taller plate (AX-02).
fn check_grown_bands() {
    let big = TEXT_SIZE * 2.;
    assert_eq!(filer::host_size(big), 30.);
    assert_eq!(filer::project_size(big), 52.);
    assert_eq!(filer::ordinal_size(big), 40.);
    assert_eq!(filer::title_height(big), 39.);
    assert_eq!(filer::panel_top(big), 42.);
    assert_eq!(filer::words_height(big), 52.);
    assert_eq!(filer::words_foot(big), 94.);
    assert_eq!(filer::panel_height(big), 84.);
    assert_eq!(filer::plate_height(big), 129.);
    assert!(filer::plate_height(big) > filer::PLATE_HEIGHT);
    // The object keeps its Atlas 2.6× cells and follows the directory down.
    assert_eq!(filer::object_centre_y(big), 79.);
    // The grown project and tag boxes stand on the moved foot.
    assert_eq!(filer::project_box(big), (91., 42., 193., 52.));
    assert_eq!(filer::tag_box(big), (284., 54., 70., 40.));
    // The button glyphs and the xmark ride down by half the bar's growth.
    assert_eq!(filer::button_glyph_top(filer::title_height(big)), 15.);
    assert_eq!(filer::xmark_top(filer::title_height(big)), 17.);
}

#[test]
fn the_filer_bands_pin_the_word_boxes_and_their_growth() {
    check_standard_bands();
    check_grown_bands();
}

#[test]
fn the_filer_scroll_column_pins_its_bevels_the_arrows_and_the_thumb() {
    // The up bevel `bevel(354, 30, 21, 20, G)` with `arrow(364, 36, true)`, the
    // down bevel `bevel(354, 78, 21, 21, G)` with `arrow(364, 91, false)`.
    assert_eq!(filer::UP_TOP, 30.);
    assert_eq!(filer::UP_HEIGHT, 20.);
    assert_eq!(filer::UP_ARROW_TOP, 36.);
    assert_eq!(filer::DOWN_TOP, 78.);
    assert_eq!(filer::DOWN_HEIGHT, 21.);
    assert_eq!(filer::DOWN_ARROW_TOP, 91.);
    assert_eq!(filer::ARROW_CENTRE, 364.);
    assert_eq!(filer::ARROW_SPAN, 4);
    assert_eq!(
        filer::arrow_bevels(filer::PLATE_WIDTH),
        [(354., 30., 21., 20.), (354., 78., 21., 21.)]
    );
    // The thumb `bevel(354, 54 + round(3·sin(1.65·t)), 21, 18, G)` rests at 54
    // and rides ±3 units at 1.65 rad/s.
    assert_eq!(filer::THUMB_TOP, 54.);
    assert_eq!(filer::THUMB_HEIGHT, 18.);
    assert_eq!(filer::THUMB_SWING, 3.);
    assert_eq!(filer::THUMB_RATE, 1.65);
    assert_eq!(filer::thumb_top(0.), 54.);
    // The quarter turn of the 1.65 rad/s swing peaks at +3, the three-quarter
    // one at −3, and the thumb never leaves the 21 × 18 box.
    let quarter = std::f64::consts::FRAC_PI_2 / filer::THUMB_RATE;
    assert_eq!(filer::thumb_top(quarter), 57.);
    assert_eq!(filer::thumb_top(3. * quarter), 51.);
    assert_eq!(filer::thumb_top(2. * quarter), 54.);
    assert_eq!(
        filer::thumb_rect(filer::PLATE_WIDTH, 0.),
        (354., 54., 21., 18.)
    );
    // The thumb's track is the 28 units between the two bevels: 50..78 at the
    // standard plate.
    assert!(filer::thumb_top(quarter) + filer::THUMB_HEIGHT <= filer::DOWN_TOP);
    assert!(filer::thumb_top(3. * quarter) >= filer::UP_TOP + filer::UP_HEIGHT);
    assert_eq!(filer::clock(false, Density::Expanded), 0.);
    assert_eq!(filer::clock(true, Density::Tab), 0.);
}

#[test]
fn the_filer_stipple_is_one_sample_per_three_pixels_cached_by_size_and_d() {
    // `for (j = 0; j < W·H / 3; j++)`: 12944 dots on the 377 × 103 plate and
    // 1835 on the 172 × 32 Atlas mini.
    assert_eq!(filer::STIPPLE_DIVISOR, 3.);
    assert_eq!(filer::stipple_count(377., 103.), 12_944);
    assert_eq!(filer::stipple_count(172., 32.), 1_835);
    assert_eq!(filer::stipple_count(4., 3.), 4_usize);
    let dots = filer::stipple(filer::PLATE_WIDTH, filer::PLATE_HEIGHT, 2_355_164_898);
    assert_eq!(dots.len(), 12_944);
    for dot in dots.iter() {
        assert!((0. ..filer::PLATE_WIDTH).contains(&dot.x), "{}", dot.x);
        assert!((0. ..filer::PLATE_HEIGHT).contains(&dot.y), "{}", dot.y);
        assert_eq!(dot.x.fract(), 0.);
        assert_eq!(dot.y.fract(), 0.);
    }
    // One fixed sample per three surface pixels from `D`, cached by size and
    // `D`: a second ask for the same plate answers the same sample (PRD §74:
    // "Reject any speckle changes on idle repaint").
    let again = filer::stipple(filer::PLATE_WIDTH, filer::PLATE_HEIGHT, 2_355_164_898);
    assert_eq!(dots, again, "the cached stipple changed on a repaint");
    assert!(
        Rc::ptr_eq(&dots, &again),
        "a second ask for the same size and D did not answer from the cache"
    );
    // A different `D` draws a different scatter; a different size a different
    // count.
    let other = filer::stipple(filer::PLATE_WIDTH, filer::PLATE_HEIGHT, 7);
    assert_eq!(other.len(), dots.len());
    assert_ne!(dots, other, "two seeds drew the same stipple");
    let tab = filer::stipple(filer::TAB.width, filer::TAB.height, 2_355_164_898);
    assert_eq!(
        tab.len(),
        filer::stipple_count(filer::TAB.width, filer::TAB.height)
    );
    // The branch's pick: `rnd() > .48` takes the dark `#888888`, so roughly
    // half the dots are dark.
    let dark = dots.iter().filter(|dot| dot.dark).count();
    assert!(
        dark > 4_000 && dark < 9_000,
        "the dark share is near 52%: {dark} of {}",
        dots.len()
    );
}

#[test]
fn the_filer_stipple_cache_stays_bounded_and_keeps_its_samples() {
    // More distinct `(width, height, D)` keys than the ceiling keeps the cache at
    // `STIPPLE_ENTRIES` or below, and every answer — evicted or not — is still
    // the sample the stream draws for that size and `D`.
    let keys: Vec<(f32, f32, u32)> = (0..filer::STIPPLE_ENTRIES as u8 + 4)
        .map(|index| {
            (
                40. + f32::from(index),
                20. + f32::from(index),
                700 + u32::from(index),
            )
        })
        .collect();
    assert!(keys.len() > filer::STIPPLE_ENTRIES);
    for &(width, height, detail) in &keys {
        let drawn = filer::stipple(width, height, detail);
        assert!(
            filer::stipple_cache_len() <= filer::STIPPLE_ENTRIES,
            "the stipple cache grew past its ceiling"
        );
        assert_eq!(drawn.len(), filer::stipple_count(width, height));
        assert_eq!(
            *drawn,
            filer::sample_stipple(width, height, detail),
            "the cached sample for {width} × {height} at {detail} changed"
        );
        for dot in drawn.iter() {
            assert!((0. ..width).contains(&dot.x), "{}", dot.x);
            assert!((0. ..height).contains(&dot.y), "{}", dot.y);
            assert_eq!(dot.x.fract(), 0.);
            assert_eq!(dot.y.fract(), 0.);
        }
    }
}

#[test]
fn the_filer_folded_tab_pins_its_metrics() {
    let tab = filer::TAB;
    assert_eq!((tab.width, tab.height), (148., 32.));
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (4., 23., 4.));
    assert_eq!(tab.gap, 4.);
    assert_eq!(
        (
            tab.corners_left,
            tab.corners_right,
            tab.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(filer::TAB_TITLE_LEAD, 31.);
    assert_eq!(filer::TAB_TRAIL, 23.);
    assert_eq!(filer::MINI_STRIP_WIDTH, 172.);
    assert_eq!(filer::MINI_STRIP_HEIGHT, 32.);
    assert_eq!(filer::MINI_KEY_MAX_WIDTH, 117.);
    assert_eq!(filer::MINI_KEY_BASELINE, 21.);
    assert_eq!(filer::MINI_KEY_SIZE, 13.);
    assert_eq!((filer::MINI_OBJECT.0, filer::MINI_OBJECT.1), (13., 16.));
    assert_eq!(filer::MINI_OBJECT_SCALE, 0.91);
    assert_eq!(filer::TAB_BEVEL_INSET, 4.);
    assert_eq!(filer::TAB_BEVEL_TOP, 2.);
    assert_eq!(filer::TAB_BEVEL_WIDTH, 23.);
    assert_eq!(filer::TAB_BEVEL_HEIGHT, 28.);
    assert_eq!(filer::TAB_GLYPH_TOP, 11.);
    // The Atlas mini's 32 px strip is its own height, so the bevels and the
    // object box land on the branch's terms.
    assert_eq!(filer::tab_bevel_height(filer::TAB.height), 28.);
    assert_eq!(
        filer::tab_mark_box(filer::TAB.height),
        (4., 2., 23., 28.),
        "the 23 × 28 leading bevel at the tab's 4 px inset"
    );
    assert_eq!(
        filer::tab_depth_box(filer::TAB.width, filer::TAB.height),
        (121., 2., 23., 28.)
    );
    assert_eq!(filer::tab_glyph_top(filer::TAB.height), 11.);
}

#[test]
fn the_filer_folded_tab_object_sits_on_its_bevel_centre() {
    // The object sits on its leading bevel's centre: `(11.5, 14)` in the 23 × 28
    // bevel whose top is `TAB_BEVEL_TOP` below the tab's, which is window
    // y = 2 + 14 = 16 — the Atlas mini's `program(13, 16, .91)`, not 2 px below
    // it at 18.
    assert_eq!(filer::tab_bevel_height(filer::TAB.height), 28.);
    assert_eq!(filer::tab_object_centre(filer::TAB.height), (11.5, 14.));
    assert_eq!(
        filer::tab_mark_box(filer::TAB.height).1,
        filer::TAB_BEVEL_TOP
    );
    assert_eq!(
        filer::tab_mark_box(filer::TAB.height).1 + filer::tab_object_centre(filer::TAB.height).1,
        filer::MINI_OBJECT.1
    );
    assert_eq!(filer::MINI_OBJECT.1, 16.);
    // The same holds on a grown tab: the object is centred in the bevel, never
    // offset by the bevel's top.
    for height in [32., 40., 44., 56.] {
        let (_, centre) = filer::tab_object_centre(height);
        assert_eq!(centre, filer::tab_bevel_height(height) / 2.);
        assert_eq!(filer::tab_mark_box(height).1 + centre, height / 2.);
    }
}

#[test]
fn the_filer_folded_tab_pins_its_depth_reservation_and_trim() {
    // The preferred 148 px tab reserves the trailing depth bevel, and the
    // shared line fits in the column it leaves.
    assert!(filer::tab_keeps_depth(148.));
    assert!(filer::tab_keeps_depth(200.));
    assert!(!filer::tab_keeps_depth(147.));
    assert_eq!(filer::tab_column_box(148.), (31., 90.));
    assert_eq!(
        filer::tab_column_box(148.).0 + filer::tab_column_box(148.).1,
        121.
    );
    // A squeezed tab drops the depth control first and gives the line the
    // whole column.
    assert_eq!(filer::tab_column_box(130.), (31., 95.));
    // A wider tab keeps the control at its trailing inset.
    assert_eq!(
        filer::tab_depth_box(200., filer::TAB.height),
        (173., 2., 23., 28.)
    );
}

#[test]
fn the_filer_tab_boxes_follow_the_grown_tab_height() {
    // The shared measure grows the folded tab taller than its 32 px Atlas strip
    // when the body line does: 32 px at the 14 px body and 44 px at 200% text
    // (AX-02). The bevels stretch to the warm bar's height and the object and
    // the depth glyph centre on the actual height.
    assert_eq!(filer::tab_bevel_height(32.), 28.);
    assert_eq!(filer::tab_bevel_height(44.), 40.);
    assert_eq!(filer::tab_mark_box(44.), (4., 2., 23., 40.));
    assert_eq!(filer::tab_depth_box(148., 44.), (121., 2., 23., 40.));
    assert_eq!(filer::tab_glyph_top(44.), 17.);
    // The bevel-local centre of a 36 px bevel at a 40 px tab and of the 40 px
    // one at 44: the object lands on the bevel's centre, never `TAB_BEVEL_TOP`
    // below it.
    assert_eq!(filer::tab_object_centre(40.), (11.5, 18.));
    assert_eq!(filer::tab_object_centre(44.), (11.5, 20.));
    assert_eq!(
        filer::TAB_BEVEL_TOP + filer::tab_object_centre(44.).1,
        22.,
        "the object sits on the grown bevel's centre at y = 22"
    );
    // The shared measure's own growth of the 148 px tab at both sizes.
    let body_line = |size: f32| size * 20. / 14.;
    assert_eq!(
        filer::TAB
            .height
            .max(body_line(14.) + 2. * filer::TAB.inset),
        32.
    );
    assert_eq!(
        filer::TAB
            .height
            .max(body_line(28.) + 2. * filer::TAB.inset),
        48.
    );
}

#[test]
fn the_filer_art_boxes_pin_the_plate_and_the_tab_bevel() {
    let rect = Rect::new(100., 50., 377., 103.);
    assert_eq!(filer::art_box(rect), Rect::new(101., 51., 375., 101.));
    // The folded tab's object box is the 23 px bevel at the 2 px leading inset,
    // stretched to the measured height, on the physical left (D3.36).
    let strip = Rect::new(100., 50., 148., 32.);
    assert_eq!(
        filer::tab_box(strip, filer::TAB),
        Rect::new(104., 52., 23., 28.)
    );
    let body = Rect::new(100., 50., 148., 44.);
    assert_eq!(
        filer::tab_box(body, filer::TAB),
        Rect::new(104., 52., 23., 40.)
    );
}

#[test]
fn the_filer_path_header_fits_its_236_unit_room() {
    // The Atlas centres the path with a 236-unit maximum; the app elides the
    // host to that maximum less the `ADFS::` prefix and `.$` suffix.
    let decoration = advance(Role::Host, filer::PATH_PREFIX, TEXT_SIZE)
        + advance(Role::Host, filer::PATH_SUFFIX, TEXT_SIZE);
    assert!((advance(Role::Host, "ADFS::", 15.) - 54.).abs() < 1e-4);
    assert!((advance(Role::Host, ".$", 15.) - 18.).abs() < 1e-4);
    assert!((filer::host_room(decoration) - 164.).abs() < 1e-4);
    assert_eq!(filer::host_room(300.), 0.);
    assert_eq!(filer::host_room(236.), 0.);
    // The fixture host fits whole in that room.
    let identity = filer_identity(PROJECT);
    let layout = placed(&identity, Density::Expanded);
    assert_eq!(text(&layout.display, Role::Host), Some(HOST));
    // A host longer than the room elides in the middle, keeping the path's
    // decoration off the buttons.
    let long = "a-very-long-workstation-hostname-reach";
    let identity = filer_identity(PROJECT);
    let mut wide = identity.clone();
    wide.label.host = long.to_owned();
    let layout = placed(&wide, Density::Expanded);
    let host = text(&layout.display, Role::Host).expect("the host stays stated");
    assert!(host.chars().count() < long.chars().count());
    let total = advance(Role::Host, &filer::path_string(host), TEXT_SIZE);
    assert!(
        total <= filer::HEADER_MAX_WIDTH + 0.01,
        "the path overruns its 236-unit maximum: {total}"
    );
}

#[test]
fn the_filer_project_and_tag_pin_their_rooms_and_the_tag_scale() {
    // The project is elided to the 193 units clear of the tag at x = 284, and
    // the tag scales down rather than clipping past its 70-unit box.
    // A short project fits the 193-unit column whole; the fixture's longer one
    // elides inside it.
    let short = filer_identity("Ports");
    let layout = placed(&short, Density::Expanded);
    assert_eq!(layout.display.project.as_deref(), Some("Ports"));
    assert_eq!(text(&layout.display, Role::Ordinal), Some(ORDINAL));
    assert_eq!(
        roles(&layout.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    let identity = filer_identity(PROJECT);
    let elided = placed(&identity, Density::Expanded);
    let project = elided
        .display
        .project
        .as_deref()
        .expect("the project stays stated");
    assert!(project.chars().count() < PROJECT.chars().count());
    assert!(project.contains('…'));
    let long = "a-very-long-project-headline-that-will-not-fit";
    let wide = filer_identity(long);
    let layout = placed(&wide, Density::Expanded);
    let project = layout
        .display
        .project
        .as_deref()
        .expect("the project stays stated");
    assert!(project.chars().count() < long.chars().count());
    let width = advance(Role::Project, project, Style::Filer.project_size(TEXT_SIZE));
    assert!(
        width <= filer::PROJECT_MAX_WIDTH + 0.01,
        "the project overruns its 193-unit room: {width}"
    );
    // The tag's scale: a whole ordinal keeps 1.0, a wide one shrinks into the
    // 70 units.
    assert_eq!(filer::tag_fit(0.), 0.);
    assert_eq!(filer::tag_fit(filer::TAG_MAX_WIDTH), 1.);
    assert_eq!(filer::tag_fit(70.), 1.);
    assert_eq!(filer::tag_fit(35.), 1.);
    assert!((filer::tag_fit(140.) - 0.5).abs() < 1e-6);
    let wide_tag = advance(Role::Ordinal, "#1234567890", filer::ordinal_size(TEXT_SIZE));
    assert!(wide_tag > filer::TAG_MAX_WIDTH);
    assert!(filer::tag_fit(wide_tag) < 1.);
    // The ordinal is never elided: a long one is still stated whole.
    let many = commit(FIRST, PROJECT, HOST, Some(123_456), Some("KJ"))
        .at_treatment(Treatment::new(filer::TREATMENT).unwrap());
    let layout = placed(&many, Density::Expanded);
    assert_eq!(text(&layout.display, Role::Ordinal), Some("#123456"));
}
