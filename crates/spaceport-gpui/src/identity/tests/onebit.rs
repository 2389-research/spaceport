// ABOUTME: Pins One Bit (Atlas vintageArt i = 14, treatment 50): the 327 × 96 Macintosh System 1 plate, its dotted shadow, hatch, pixel project, bank-0 object, watch and folded tab.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::onebit;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::Reading;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every body word of One Bit is shaped at in these tests: the Atlas's
/// 14 px basic line, which is the project's seven-row pixel line and the size
/// at which the plate's art is the Atlas's own.
pub(super) const TEXT_SIZE: f32 = onebit::LINE_SIZE;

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

/// One owner at treatment 50, with the owner's accepted slot and code.
pub(super) fn onebit_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, HOST, Some(1), Some("KJ"))
        .at_treatment(Treatment::new(onebit::TREATMENT).unwrap())
}

/// The plate's material on the dyed white plate, after AX-02's contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    onebit::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    onebit::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One tone's bit pattern for a design signature.
pub(super) fn tone_bits(tone: onebit::Tone) -> (u32, u32) {
    match tone {
        onebit::Tone::Raw(raw) => (0, raw),
        onebit::Tone::Held(raw) => (1, raw),
    }
}

/// One shape's numbers, flattened into bit patterns for a design signature.
pub(super) fn push_shape(values: &mut Vec<u32>, shape: &onebit::Shape) {
    match shape {
        onebit::Shape::Rect {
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
        onebit::Shape::Line {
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
        onebit::Shape::Polyline { points, ink, width } => {
            for (x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.push(width.to_bits());
            let (kind, raw) = tone_bits(*ink);
            values.extend([kind, raw]);
        }
        onebit::Shape::Polygon { points, ink } => {
            for (x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            let (kind, raw) = tone_bits(*ink);
            values.extend([kind, raw]);
        }
        onebit::Shape::Disc {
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

/// One plate's geometry as plain bits at `density`: the expanded plate and
/// watch hand at the fixture strings, or the folded strip, title well and
/// object. Two fixtures that drew the same design would answer the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, elapsed: f64) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in onebit::plate_shapes(
                form,
                cut,
                TEXT_SIZE,
                onebit::PLATE_WIDTH,
                onebit::PLATE_HEIGHT,
                elapsed,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in onebit::tab_shapes(onebit::TAB.width, onebit::TAB.height) {
                push_shape(&mut values, &shape);
            }
            for shape in onebit::tab_icon_shapes(form, cut, onebit::TAB.height) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The bounding box of one shape, `(left, top, right, bottom)`.
pub(super) fn shape_bounds(shape: &onebit::Shape) -> (f32, f32, f32, f32) {
    let points = |points: &[(f32, f32)]| -> (f32, f32, f32, f32) {
        (
            points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min),
            points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min),
            points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max),
            points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max),
        )
    };
    match shape {
        onebit::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        onebit::Shape::Line { from, to, .. } => (
            from.0.min(to.0),
            from.1.min(to.1),
            from.0.max(to.0),
            from.1.max(to.1),
        ),
        onebit::Shape::Polyline { points: path, .. }
        | onebit::Shape::Polygon { points: path, .. } => points(path),
        onebit::Shape::Disc { centre, radius, .. } => (
            centre.0 - radius,
            centre.1 - radius,
            centre.0 + radius,
            centre.1 + radius,
        ),
    }
}

/// The rects of one shape list as `(x, y, width, height, tone)`.
pub(super) fn rect_list(shapes: &[onebit::Shape]) -> Vec<(f32, f32, f32, f32, onebit::Tone)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            onebit::Shape::Rect {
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
    rects: &[(f32, f32, f32, f32, onebit::Tone)],
    want: (f32, f32, f32, f32, onebit::Tone),
) -> bool {
    rects.iter().any(|&(x, y, width, height, ink)| {
        (x - want.0).abs() < 0.01
            && (y - want.1).abs() < 0.01
            && (width - want.2).abs() < 0.01
            && (height - want.3).abs() < 0.01
            && ink == want.4
    })
}

/// The expanded plate's pinned fixture-01 shape list: F = 2, C = 0.
pub(super) fn fixture_shapes() -> Vec<onebit::Shape> {
    onebit::plate_shapes(
        2,
        0,
        TEXT_SIZE,
        onebit::PLATE_WIDTH,
        onebit::PLATE_HEIGHT,
        0.,
    )
}

#[test]
fn the_onebit_sheet_fixture_is_row_one_at_treatment_fifty() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 50 prints P = 21430 (PRD §75), so P = [2, 1, 4, 3, 0] and R = 0
    // reads F = 2, C = 0, E = 2 with D = 4050767123.
    let treatment = Treatment::new(50).unwrap();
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
            detail: 4_050_767_123,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    assert_eq!(onebit::TREATMENT, 50);
}

#[test]
fn the_onebit_plate_pins_the_327_by_96_plate() {
    let expanded = onebit::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (327., 96.));
    assert_eq!((expanded.narrowest, expanded.widest), (327., 327.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 4.);
    assert_eq!(expanded.inset, onebit::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(onebit::PLATE_WIDTH, 327.);
    assert_eq!(onebit::PLATE_HEIGHT, 96.);
    assert_eq!(onebit::CANVAS_WIDTH, 327.);
    assert_eq!(onebit::CANVAS_HEIGHT, 96.);
    assert_eq!(onebit::BORDER, 1.);
    // The dotted shadow band, the white plate and its 2 px black edge.
    assert_eq!(onebit::SHADOW, 3.);
    assert_eq!(onebit::WINDOW_WIDTH, 324.);
    assert_eq!(onebit::WINDOW_HEIGHT, 93.);
    assert_eq!(onebit::WINDOW_EDGE, 2.);
    assert_eq!(onebit::V_PAD, 3.);
    // The branch's fixed inks.
    assert_eq!(onebit::INK, 0x0010_1010);
    assert_eq!(onebit::BLACK, 0x0000_0000);
    assert_eq!(onebit::PAPER, 0x00FF_FFFF);
    assert_eq!(onebit::WHITE, 0x00FF_FFFF);
    assert_eq!((onebit::STRONG_SHARE, onebit::WEAK_SHARE), (0.84, 0.42));
    assert_eq!(onebit::STRONG_THRESHOLD, 38);
    assert_eq!(onebit::WHITE_DYE_SHARE, 0.83);
}

#[test]
fn the_onebit_style_uses_the_atlas_macintosh_sizes() {
    // The Atlas draws the project at 2 × 2 pixel cells (14 px), the host at
    // 30 px and the tag at 20 px: the body is the 14 px basic line.
    assert_eq!(onebit::LINE_SIZE, 14.);
    assert_eq!(onebit::PROJECT_SIZE, 14.);
    assert!((onebit::PROJECT_SCALE - 1.).abs() < 1e-6);
    assert_eq!(onebit::HOST_SIZE, 30.);
    assert!((onebit::HOST_SCALE - 30. / 14.).abs() < 1e-6);
    assert_eq!(onebit::ORDINAL_SIZE, 20.);
    assert!((onebit::ORDINAL_SCALE - 20. / 14.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::OneBit.metrics(Density::Expanded), onebit::EXPANDED);
    assert_eq!(Style::OneBit.metrics(Density::Tab), onebit::TAB);
    assert_eq!(Style::OneBit.lead(), onebit::TEXT_LEAD);
    assert_eq!(Style::OneBit.trail(), onebit::TEXT_TRAIL);
    assert_eq!(Style::OneBit.pad(), onebit::V_PAD);
    assert_eq!(Style::OneBit.stub(), 0.);
    assert_eq!(Style::OneBit.project_size(14.), 14.);
    assert_eq!(Style::OneBit.project_size(28.), 28.);
}

/// The head's hatch, clearing and rule, and the 14 × 16 title box.
fn check_head_insets() {
    assert_eq!(onebit::HATCH_LEAD, 4.);
    assert_eq!(onebit::HATCH_TOP, 5.);
    assert_eq!(onebit::HATCH_STEP, 3.);
    assert_eq!(onebit::HATCH_HEIGHT, 14.);
    assert_eq!(onebit::CLEAR_HALF, 73.);
    assert_eq!(onebit::CLEAR_TOP, 3.);
    assert_eq!(onebit::CLEAR_WIDTH, 146.);
    assert_eq!(onebit::CLEAR_HEIGHT, 18.);
    assert_eq!(onebit::TITLE_TOP, 5.);
    assert_eq!(onebit::TITLE_PAD_BELOW, 3.);
    assert_eq!(onebit::TITLE_CENTRE, 162.);
    assert_eq!(onebit::TEXT_LEAD, 89.);
    assert_eq!(onebit::TEXT_TRAIL, 92.);
    assert_eq!(
        onebit::TEXT_LEAD + onebit::CLEAR_WIDTH + onebit::TEXT_TRAIL,
        onebit::PLATE_WIDTH
    );
    assert_eq!(onebit::RULE_TOP, 22.);
    assert_eq!(onebit::RULE_HEIGHT, 2.);
    assert_eq!(
        onebit::clear_rect(TEXT_SIZE),
        (89., 3., 146., 18.),
        "the clearing runs from y = 3 to one unit short of the rule"
    );
    assert_eq!(onebit::BOX_LEFT, 8.);
    assert_eq!(onebit::BOX_TOP, 4.);
    assert_eq!(onebit::BOX_WIDTH, 14.);
    assert_eq!(onebit::BOX_HEIGHT, 16.);
    assert_eq!(onebit::BOX_EDGE_INSET, 1.);
    assert_eq!(onebit::BOX_EDGE_SIZE, 12.);
}

#[test]
fn the_onebit_head_pins_the_hatch_clearing_rule_and_title_box() {
    check_head_insets();
    assert_eq!(onebit::rule_top(TEXT_SIZE), 22.);
    assert_eq!(onebit::shift(TEXT_SIZE), 0.);
    assert_eq!(onebit::clear_height(TEXT_SIZE), 18.);
    assert_eq!(onebit::hatch_height(TEXT_SIZE), 14.);
}

/// The words' Atlas leads, boxes and tag scale at the basic line.
fn check_word_boxes() {
    // Both words stand on the Atlas baseline at y = 67; the host is 30 px tall
    // and the tag 20 px.
    assert_eq!(onebit::WORDS_BASELINE, 67.);
    assert_eq!(onebit::HOST_LEAD, 85.);
    assert_eq!(onebit::HOST_TOP_PAD, 13.);
    assert_eq!(onebit::TAG_LEAD, 224.);
    assert_eq!(onebit::HOST_MAX_WIDTH, 139.);
    assert_eq!(onebit::WATCH_X, 277.);
    assert_eq!(onebit::WATCH_RADIUS, 11.);
    assert_eq!(onebit::TAG_MAX_WIDTH, 42.);
    assert_eq!(onebit::host_size(TEXT_SIZE), 30.);
    assert_eq!(onebit::ordinal_size(TEXT_SIZE), 20.);
    assert_eq!(onebit::words_foot(TEXT_SIZE), 67.);
    assert_eq!(onebit::host_box(TEXT_SIZE), (85., 37., 139., 30.));
    assert_eq!(onebit::tag_box(TEXT_SIZE), (224., 47., 42., 20.));
    // The tag's scale: a whole ordinal keeps 1.0, a wide one shrinks into the
    // 42 units.
    assert_eq!(onebit::tag_fit(0.), 0.);
    assert_eq!(onebit::tag_fit(42.), 1.);
    assert_eq!(onebit::tag_fit(21.), 1.);
    assert!((onebit::tag_fit(84.) - 0.5).abs() < 1e-6);
}

/// At 200% text the head and the words grow down through a taller plate.
fn check_word_growth() {
    let big = TEXT_SIZE * 2.;
    assert_eq!(onebit::project_face(big).h, 4.);
    assert_eq!(onebit::project_face(big).w, 4.);
    assert_eq!(onebit::project_face(big).heavy, 2.);
    assert_eq!(onebit::title_row_height(big), 28.);
    assert_eq!(onebit::rule_top(big), 36.);
    assert_eq!(onebit::shift(big), 14.);
    assert_eq!(onebit::clear_height(big), 32.);
    assert_eq!(onebit::hatch_height(big), 28.);
    assert_eq!(onebit::host_size(big), 60.);
    assert_eq!(onebit::ordinal_size(big), 40.);
    assert_eq!(onebit::words_foot(big), 111.);
    assert_eq!(onebit::host_box(big), (85., 51., 139., 60.));
    assert_eq!(onebit::tag_box(big), (224., 71., 42., 40.));
    assert_eq!(onebit::object_centre_y(big), 71.56);
    assert_eq!(onebit::window_height(big), 118.);
    assert_eq!(onebit::plate_height(big), 121.);
    assert!(onebit::plate_height(big) > onebit::PLATE_HEIGHT);
    assert_eq!(onebit::plate_height(TEXT_SIZE), onebit::PLATE_HEIGHT);
    assert_eq!(onebit::divider_height(TEXT_SIZE), 68.);
    assert_eq!(onebit::divider_height(big), 93.);
    assert_eq!(onebit::divider_height(14.), 68.);
}

#[test]
fn the_onebit_words_pin_their_boxes_the_baseline_and_their_growth() {
    check_word_boxes();
    check_word_growth();
}

/// The right-hand column's divider, arrows, edge box and watch anchors.
fn check_watch_column() {
    assert_eq!(onebit::DIVIDER_RIGHT_PAD, 19.);
    assert_eq!(onebit::DIVIDER_TOP, 24.);
    assert_eq!(onebit::DIVIDER_WIDTH, 1.);
    assert_eq!(onebit::DIVIDER_HEIGHT, 68.);
    assert_eq!(onebit::ARROW_RIGHT_PAD, 10.);
    assert_eq!(onebit::ARROW_UP_Y, 29.);
    assert_eq!(onebit::ARROW_DOWN_Y, 83.);
    assert_eq!(onebit::ARROW_SPAN, 4);
    assert_eq!(
        onebit::arrow_apexes(onebit::WINDOW_WIDTH),
        [(314., 29., true), (314., 83., false)]
    );
    assert_eq!(onebit::EDGE_BOX_RIGHT_PAD, 18.);
    assert_eq!(onebit::EDGE_BOX_TOP, 40.);
    assert_eq!(onebit::EDGE_BOX_WIDTH, 18.);
    assert_eq!(onebit::EDGE_BOX_HEIGHT, 30.);
    assert_eq!(onebit::BAND_LEFT, 272.);
    assert_eq!(onebit::BAND_TOP, 40.);
    assert_eq!(onebit::BAND_WIDTH, 10.);
    assert_eq!(onebit::BAND_HEIGHT, 32.);
    assert_eq!((onebit::WATCH_X, onebit::WATCH_Y), (277., 56.));
    assert_eq!(onebit::WATCH_RADIUS, 11.);
    assert_eq!(onebit::WATCH_STROKE, 2.);
}

/// The hand's twelve positions, its rest frame and its dial bounds.
fn check_watch_hand() {
    assert_eq!(onebit::HAND_POSITIONS, 12);
    assert_eq!(onebit::HAND_RATE, 4.);
    assert_eq!(onebit::hand_angle(0.), 0.);
    assert!((onebit::hand_angle(0.25) - std::f32::consts::TAU / 12.).abs() < 1e-6);
    assert!(
        (onebit::hand_angle(0.3) - std::f32::consts::TAU / 12.).abs() < 1e-6,
        "the hand steps in whole twelfths, not smoothly"
    );
    assert!(
        (onebit::hand_angle(3.)).abs() < 1e-6,
        "twelve steps returns to zero"
    );
    let rest = onebit::watch_hand(0.);
    assert_eq!(rest.len(), 2);
    let (left, top, right, bottom) = shape_bounds(&rest[0]);
    assert!(near((left, top), (276., 48.)));
    assert!(near((right, bottom), (278., 57.)));
    let (left, top, right, bottom) = shape_bounds(&rest[1]);
    assert!(near((left, top), (276., 56.)));
    assert!(near((right, bottom), (283., 58.)));
    // Every position stays inside the dial's 11-unit circle.
    for step in 0..12u32 {
        let elapsed = f64::from(step) / onebit::HAND_RATE + 0.01;
        for shape in onebit::watch_hand(elapsed) {
            let (left, top, right, bottom) = shape_bounds(&shape);
            assert!(left >= 265. && right <= 289., "{left}..{right}");
            assert!(top >= 44. && bottom <= 68., "{top}..{bottom}");
        }
    }
    assert_eq!(onebit::clock(false, Density::Expanded), 0.);
    assert_eq!(onebit::clock(true, Density::Tab), 0.);
}

#[test]
fn the_onebit_watch_column_pins_its_arrows_strap_dial_and_hand() {
    check_watch_column();
    check_watch_hand();
}

/// The folded tab's metrics, mini strip and 23 × 20 title well.
fn check_tab_metrics() {
    let tab = onebit::TAB;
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
    assert_eq!(onebit::TAB_TITLE_LEAD, 31.);
    assert_eq!(onebit::TAB_TRAIL, 3.);
    assert_eq!(onebit::TAB_MARK_TOP, 3.);
    assert_eq!(onebit::TAB_MARK_HEIGHT, 20.);
    assert_eq!(onebit::MINI_SCALE, 0.84);
    assert!((onebit::MINI_Z - 0.84 * 1.07).abs() < 1e-6);
    // The mini's own 172 × 32 strip and its key.
    assert_eq!(onebit::MINI_STRIP_WIDTH, 172.);
    assert_eq!(onebit::MINI_STRIP_HEIGHT, 32.);
    assert_eq!(onebit::MINI_KEY, (86., 7.));
    assert_eq!(onebit::MINI_KEY_FACE.h, 2.);
    assert_eq!(onebit::MINI_KEY_FACE.w, 1.);
    assert_eq!(onebit::MINI_KEY_FACE.heavy, 1.);
    // The 23 × 20 title well at the leading 4 px inset and its object centre.
    assert_eq!(onebit::tab_well_height(32.), 20.);
    assert_eq!(onebit::tab_mark_box(32.), (4., 3., 23., 20.));
    assert_eq!(onebit::tab_object_centre(32.), (11.5, 10.));
    // The well's centre on the tab is (14.5, 13), the Atlas mini's own
    // computer centre (14.08, 13.08) half a unit left at the shared 4 px inset.
    assert!((3. + onebit::tab_object_centre(32.).0 - onebit::MINI_OBJECT.0).abs() < 0.5);
    assert!((3. + onebit::tab_object_centre(32.).1 - onebit::MINI_OBJECT.1).abs() < 0.1);
    // The title column runs from the 4 px gap after the well to the 4 px inset
    // and the 3 px dotted shadow.
    assert_eq!(onebit::tab_column_box(148.), (31., 110.));
    assert_eq!(onebit::tab_column_box(112.), (31., 74.));
}

/// The folded tab's grown height of 48 px at 200% text.
fn check_tab_growth() {
    assert_eq!(onebit::tab_well_height(48.), 36.);
    assert_eq!(onebit::tab_mark_box(48.), (4., 3., 23., 36.));
    assert_eq!(onebit::tab_object_centre(48.), (11.5, 18.));
    assert_eq!(onebit::tab_hatch_height(48.), 36.);
    assert_eq!(onebit::tab_inner_height(48.), 39.);
    let body_line = |size: f32| size * 20. / 14.;
    assert_eq!(
        onebit::TAB
            .height
            .max(body_line(14.) + 2. * onebit::TAB.inset),
        32.
    );
    assert_eq!(
        onebit::TAB
            .height
            .max(body_line(28.) + 2. * onebit::TAB.inset),
        48.
    );
}

#[test]
fn the_onebit_folded_tab_pins_its_metrics_and_title_well() {
    check_tab_metrics();
    check_tab_growth();
}

#[test]
fn the_onebit_art_boxes_pin_the_plate_and_the_title_well() {
    let rect = Rect::new(100., 50., 327., 96.);
    assert_eq!(onebit::art_box(rect), Rect::new(101., 51., 325., 94.));
    // The folded tab's art box is the 23 px title well at the 4 px leading
    // inset, keeping its 3 px top margin and growing with the measured height,
    // on the physical left (D3.36).
    let strip = Rect::new(100., 50., 148., 32.);
    assert_eq!(
        onebit::tab_box(strip, onebit::TAB),
        Rect::new(104., 53., 23., 20.)
    );
    let body = Rect::new(100., 50., 148., 48.);
    assert_eq!(
        onebit::tab_box(body, onebit::TAB),
        Rect::new(104., 53., 23., 36.)
    );
}

#[test]
fn the_onebit_project_pixel_title_fits_its_146_unit_clearing() {
    // The pixel title is in the table for the fixture's letters; the Atlas
    // centres it on x = 162 with the center flag.
    assert!(onebit::project_bitmap_supports("Ports"));
    assert_eq!(onebit::project_face(TEXT_SIZE).h, 2.);
    assert_eq!(onebit::project_face(TEXT_SIZE).w, 2.);
    assert_eq!(onebit::project_face(TEXT_SIZE).heavy, 1.);
    assert_eq!(onebit::pix_step(onebit::project_face(TEXT_SIZE)), 13.);
    assert_eq!(
        onebit::project_bitmap_advance("Ports", TEXT_SIZE),
        Some(65.)
    );
    // A five-character title: 5 × 13 = 65 advance, left = 162 − floor(63 / 2) =
    // 162 − 31 = 131, ink 4 × 13 + 11 = 63 wide, 14 tall.
    assert_eq!(
        onebit::project_box("Ports", TEXT_SIZE),
        (131., 5., 63., 14.)
    );
    // A run the pixel table lacks shapes natively and reserves the clearing's
    // 146 units.
    assert_eq!(onebit::project_bitmap_advance("端末", TEXT_SIZE), None);
    assert_eq!(
        onebit::project_fallback_box(TEXT_SIZE),
        (89., 5., 146., 14.)
    );
    // The fixture's own long project elides inside the 146 units and the
    // short one fits whole.
    let short = onebit_identity("Ports");
    let layout = placed(&short, Density::Expanded);
    assert_eq!(layout.display.project.as_deref(), Some("Ports"));
    assert_eq!(text(&layout.display, Role::Ordinal), Some(ORDINAL));
    assert_eq!(
        roles(&layout.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    let long = "a-very-long-project-headline-that-will-not-fit";
    let wide = onebit_identity(long);
    let layout = placed(&wide, Density::Expanded);
    let project = layout
        .display
        .project
        .as_deref()
        .expect("the project stays stated");
    assert!(project.chars().count() < long.chars().count());
    assert!(project.contains('…'));
}

#[test]
fn the_onebit_host_fits_its_139_unit_room() {
    // The Atlas sets the host at x = 85 with no maximum; the app elides it to
    // the 139 units clear of the tag's lead at x = 224.
    let identity = onebit_identity(PROJECT);
    let layout = placed(&identity, Density::Expanded);
    assert_eq!(text(&layout.display, Role::Host), Some(HOST));
    let long = "a-very-long-workstation-hostname-reach";
    let mut wide = identity.clone();
    wide.label.host = long.to_owned();
    let layout = placed(&wide, Density::Expanded);
    let host = text(&layout.display, Role::Host).expect("the host stays stated");
    assert!(host.chars().count() < long.chars().count());
    let width = advance(Role::Host, host, onebit::host_size(TEXT_SIZE));
    assert!(
        width <= onebit::HOST_MAX_WIDTH + 0.01,
        "the host overruns its 139-unit room: {width}"
    );
    // A long ordinal is still stated whole; the painter scales it into the 42
    // units rather than clipping it.
    let many = commit(FIRST, PROJECT, HOST, Some(123_456), Some("KJ"))
        .at_treatment(Treatment::new(onebit::TREATMENT).unwrap());
    let layout = placed(&many, Density::Expanded);
    assert_eq!(text(&layout.display, Role::Ordinal), Some("#123456"));
}
