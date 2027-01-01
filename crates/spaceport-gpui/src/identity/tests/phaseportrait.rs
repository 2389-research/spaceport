// ABOUTME: Pins Phase Portrait (PRD §50): the 386 x 108 plate, the scope, graticule, curve, moving point, tab and inks.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas volume study's own.
use super::*;

use crate::identity::phaseportrait;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::{DYES, Field, Reading, Wash};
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

/// One owner at treatment 25, with the owner's accepted slot and code.
pub(super) fn phaseportrait_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(phaseportrait::TREATMENT).unwrap())
}

/// The plate's material on the always-dark stock (Atlas `volumeInk` `k = 24`:
/// `lum(#071b18) < .32`, so the stock is dark in both themes, and a dark theme
/// mixes it 6.2% toward white).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    let stocked = phaseportrait::stock(wash, mode, field, crate::caption::dark(theme));
    Reading::of(Some(stocked), field, theme)
}

/// One plate's geometry as plain bits: the curve at one density (the 401 full
/// points or the folded tab's 121). Two fixtures that drew the same design
/// would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let points = match density {
        Density::Expanded => phaseportrait::curve(form, cut),
        Density::Tab => phaseportrait::tab_curve(form, cut),
    };
    let mut values = vec![u32::from(form), u32::from(cut)];
    for (x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
    values
}

#[test]
fn the_phaseportrait_sheet_fixture_is_row_one_at_treatment_twenty_five() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 25 prints P = 31240 (PRD §50), so P = [3, 1, 2, 4, 0] and
    // R = 0 reads F = 3, C = 0, E = 3 with D = 2323569432.
    let treatment = Treatment::new(25).unwrap();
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
            detail: 2_323_569_432,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    // F = 3 is the (5, 4) frequency pair; C = 0 is the (52, 38, .25) amplitude
    // pair and phase, so the curve starts at (68 + 52 sin .25, 92).
    assert_eq!(phaseportrait::frequencies(inputs.form), (5., 4.));
    assert_eq!(phaseportrait::amplitudes(inputs.cut), (52., 38., 0.25));
    assert_eq!(phaseportrait::tab_amplitudes(inputs.cut), (12., 11.));
    let start = phaseportrait::point(inputs.form, inputs.cut, 0.);
    assert!((start.0 - (68. + 52. * 0.25_f32.sin())).abs() < 1e-4);
    assert!((start.1 - 92.).abs() < 1e-4);
    let tab_start = phaseportrait::tab_point(inputs.form, inputs.cut, 0);
    assert!((tab_start.0 - (14. + 12. * 0.25_f32.sin())).abs() < 1e-4);
    assert!((tab_start.1 - 25.).abs() < 1e-4);
}

#[test]
fn the_phaseportrait_plate_pins_the_386_by_108_plate() {
    let expanded = phaseportrait::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (386., 108.));
    assert_eq!((expanded.narrowest, expanded.widest), (386., 386.));
    // The Atlas `.folio.t24{border-radius:14px 5px 5px 14px}`: 14 px on the
    // leading corners, 5 px on the trailing ones.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (14., 5., 5.)
    );
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, phaseportrait::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(phaseportrait::V_PAD, 12.);
    assert_eq!(phaseportrait::PLATE_WIDTH, 386.);
    assert_eq!(phaseportrait::PLATE_HEIGHT, 108.);
    assert_eq!(phaseportrait::CANVAS_WIDTH, 386.);
    assert_eq!(phaseportrait::CANVAS_HEIGHT, 108.);
    // The Atlas draws the project name at 30 px against the 17 px host,
    // 1.7647 times the body.
    assert_eq!(phaseportrait::PROJECT_SCALE, 1.7647);
    assert!((phaseportrait::PROJECT_SCALE - 30. / 17.).abs() < 1e-4);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(
        Style::PhasePortrait.metrics(Density::Expanded),
        phaseportrait::EXPANDED
    );
    assert_eq!(
        Style::PhasePortrait.metrics(Density::Tab),
        phaseportrait::TAB
    );
    assert_eq!(Style::PhasePortrait.lead(), phaseportrait::TEXT_LEAD);
    assert_eq!(Style::PhasePortrait.trail(), phaseportrait::TEXT_TRAIL);
    assert_eq!(Style::PhasePortrait.pad(), phaseportrait::V_PAD);
    assert_eq!(Style::PhasePortrait.project_size(16.), 16. * 1.7647);
    assert_eq!(Style::PhasePortrait.stub(), 0.);
}

#[test]
fn the_phaseportrait_lead_and_trail_pin_the_text_field() {
    // The text column starts at x = 144, the project gets the Atlas's 208-unit
    // column, and the plate keeps the rest clear at its trailing edge.
    assert_eq!(phaseportrait::TEXT_LEAD, 144.);
    assert_eq!(phaseportrait::NAME_MAX, 208.);
    assert_eq!(phaseportrait::TEXT_TRAIL, 34.);
    assert_eq!(phaseportrait::HOST_LEAD, 1.);
    assert_eq!(
        phaseportrait::TEXT_LEAD + phaseportrait::NAME_MAX + phaseportrait::TEXT_TRAIL,
        phaseportrait::PLATE_WIDTH
    );
    let room = phaseportrait::PLATE_WIDTH - phaseportrait::TEXT_LEAD - phaseportrait::TEXT_TRAIL;
    assert_eq!(room, 208.);
    // The scope ends left of the text column.
    assert!(phaseportrait::SCOPE.0 + phaseportrait::SCOPE.2 <= phaseportrait::TEXT_LEAD);
    // The scope sits inside the plate.
    assert!(phaseportrait::SCOPE.0 >= 0.);
    assert!(phaseportrait::SCOPE.1 >= 0.);
    assert!(phaseportrait::SCOPE.1 + phaseportrait::SCOPE.3 <= phaseportrait::PLATE_HEIGHT);
}

#[test]
fn the_folded_tab_keeps_the_scope_box_and_scale() {
    let tab = phaseportrait::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // The Atlas mini badge's 5 px corners.
    assert_eq!(tab.corners_left, 5.);
    assert_eq!(tab.corners_right, 5.);
    assert_eq!(tab.corners_bottom_right, 5.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(phaseportrait::MINI_BOX, 28.);
    let frame = phaseportrait::Frame::tab(tab);
    assert!((frame.u - 26. / 28.).abs() < 1e-6);
    assert_eq!(frame.point(14., 14.), (13., 13.));
    // The mini curve's amplitudes stay inside the 28-unit mini canvas.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let points = phaseportrait::tab_curve(form, cut);
            assert_eq!(points.len(), phaseportrait::TAB_POINTS);
            for (x, y) in points {
                assert!((0. ..=28.).contains(&x), "form {form} cut {cut}: x {x}");
                assert!((0. ..=28.).contains(&y), "form {form} cut {cut}: y {y}");
            }
        }
    }
}

#[test]
fn the_graticule_pins_ten_by_eight_lines() {
    // The scope box: box(8, 7, 119, 94, F+'0b').
    assert_eq!(phaseportrait::SCOPE, (8., 7., 119., 94.));
    assert_eq!(phaseportrait::SCOPE_ALPHA, 0x0b);
    // Eleven vertical lines at x = 8 + 11.9 i from y 7 to 101, nine horizontal
    // lines at y = 7 + 11.75 i from x 8 to 127, all F+'38' at 0.6.
    assert_eq!(phaseportrait::GRATICULE_COLUMNS, 11);
    assert_eq!(phaseportrait::GRATICULE_ROWS, 9);
    assert_eq!(phaseportrait::GRID_STROKE, 0.6);
    assert_eq!(phaseportrait::GRID_ALPHA, 0x38);
    let first = phaseportrait::grid_column(0);
    assert_eq!(first, [(8., 7.), (8., 101.)]);
    let last = phaseportrait::grid_column(phaseportrait::GRATICULE_COLUMNS - 1);
    assert!((last[0].0 - 127.).abs() < 1e-4, "{}", last[0].0);
    assert_eq!(last[0].1, 7.);
    assert_eq!(last[1].1, 101.);
    let first_row = phaseportrait::grid_row(0);
    assert_eq!(first_row, [(8., 7.), (127., 7.)]);
    let last_row = phaseportrait::grid_row(phaseportrait::GRATICULE_ROWS - 1);
    assert_eq!(last_row[0].1, 101.);
    assert_eq!(last_row[1].1, 101.);
    for index in 0..phaseportrait::GRATICULE_COLUMNS {
        let column = phaseportrait::grid_column(index);
        assert_eq!(column[0].0, column[1].0, "column {index} is vertical");
        assert_eq!((column[0].1, column[1].1), (7., 101.));
    }
    for index in 0..phaseportrait::GRATICULE_ROWS {
        let row = phaseportrait::grid_row(index);
        assert_eq!(row[0].1, row[1].1, "row {index} is horizontal");
        assert_eq!((row[0].0, row[1].0), (8., 127.));
    }
}

#[test]
fn the_axes_cross_the_scope_at_its_centre() {
    // The emphasized axes at 68 and 54 in F+'44', one unit wide.
    assert_eq!(phaseportrait::AXIS_X, 68.);
    assert_eq!(phaseportrait::AXIS_Y, 54.);
    assert_eq!(phaseportrait::AXIS_STROKE, 1.);
    assert_eq!(phaseportrait::AXIS_ALPHA, 0x44);
    assert_eq!(phaseportrait::axis_vertical(), [(68., 7.), (68., 101.)]);
    assert_eq!(phaseportrait::axis_horizontal(), [(8., 54.), (127., 54.)]);
}

#[test]
fn the_curve_follows_the_frequency_ratios_and_amplitudes() {
    // F picks the pair [(1,1),(2,1),(3,2),(5,4),(2,3)] and C sets (a,b,p) to
    // (52,38,.25), (28,38,-.62), (52,19,1.2) or (45,38,.54).
    assert_eq!(phaseportrait::FREQ_X, [1., 2., 3., 5., 2.]);
    assert_eq!(phaseportrait::FREQ_Y, [1., 1., 2., 4., 3.]);
    assert_eq!(phaseportrait::AMPLITUDE_X, [52., 28., 52., 45.]);
    assert_eq!(phaseportrait::AMPLITUDE_Y, [38., 38., 19., 38.]);
    assert_eq!(phaseportrait::PHASE, [0.25, -0.62, 1.2, 0.54]);
    assert_eq!(phaseportrait::clamped_form(5), 0);
    assert_eq!(phaseportrait::clamped_cut(4), 0);
    assert_eq!(phaseportrait::CENTRE, (68., 54.));
    assert_eq!(phaseportrait::CURVE_POINTS, 401);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let points = phaseportrait::curve(form, cut);
            assert_eq!(points.len(), phaseportrait::CURVE_POINTS);
            let (a, b, _) = phaseportrait::amplitudes(cut);
            for (index, &(x, y)) in points.iter().enumerate() {
                // Every point stays inside the amplitude's box about (68, 54):
                // the Cartesian product of two different frequencies is a
                // Lissajous figure, not an ellipse.
                assert!(
                    (x - 68.).abs() <= a + 1e-3,
                    "form {form} cut {cut} point {index} left the x amplitude"
                );
                assert!(
                    (y - 54.).abs() <= b + 1e-3,
                    "form {form} cut {cut} point {index} left the y amplitude"
                );
                // The curve stays inside the scope.
                assert!(
                    (phaseportrait::SCOPE.0..=phaseportrait::SCOPE.0 + phaseportrait::SCOPE.2)
                        .contains(&x),
                    "form {form} cut {cut} point {index}: x {x}"
                );
                assert!(
                    (phaseportrait::SCOPE.1..=phaseportrait::SCOPE.1 + phaseportrait::SCOPE.3)
                        .contains(&y),
                    "form {form} cut {cut} point {index}: y {y}"
                );
            }
            // The curve closes over one turn because every frequency is whole
            // (within f32's own rounding of TAU).
            let (close_x, close_y) = points[phaseportrait::CURVE_POINTS - 1];
            assert!((points[0].0 - close_x).abs() < 1e-3);
            assert!((points[0].1 - close_y).abs() < 1e-3);
            // The second sample matches the formula directly.
            let u = std::f32::consts::TAU / phaseportrait::CURVE_TURN;
            let (fx, fy) = phaseportrait::frequencies(form);
            let (_, _, p) = phaseportrait::amplitudes(cut);
            let (x, y) = points[1];
            assert!((x - (68. + a * (fx * u + p).sin())).abs() < 1e-4);
            assert!((y - (54. + b * (fy * u).cos())).abs() < 1e-4);
        }
    }
}

#[test]
fn the_moving_point_and_tail_follow_the_curve() {
    // Sixteen discs, the head at u = 0.91 t (radius 3.1 in the ink) and its
    // fifteen-disc tail stepping back 0.006 radians each (radius 1.6 in A).
    assert_eq!(phaseportrait::TRAIL, 16);
    assert_eq!(phaseportrait::HEAD_RADIUS, 3.1);
    assert_eq!(phaseportrait::TAIL_RADIUS, 1.6);
    assert_eq!(phaseportrait::RATE, 0.91);
    assert_eq!(phaseportrait::TAIL_STEP, 0.006);
    // The trace never changes frequency: the head and every tail disc lie on
    // the same curve for every form and cut.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let head = phaseportrait::trail_point(form, cut, 0.5, 0);
            assert_eq!(head, phaseportrait::point(form, cut, 0.5));
            let mut last = head;
            for index in 1..phaseportrait::TRAIL {
                let (x, y) = phaseportrait::trail_point(form, cut, 0.5, index);
                let distance = ((x - head.0).powi(2) + (y - head.1).powi(2)).sqrt();
                assert!(
                    distance <= 2. * (52_f32.powi(2) + 38_f32.powi(2)).sqrt(),
                    "form {form} cut {cut} tail {index}"
                );
                last = (x, y);
            }
            assert_ne!(last, head, "the tail trails behind the head");
            // Head and tail stay inside the scope.
            for index in 0..phaseportrait::TRAIL {
                let (x, y) = phaseportrait::trail_point(form, cut, 0.5, index);
                assert!(
                    x >= phaseportrait::SCOPE.0
                        && x <= phaseportrait::SCOPE.0 + phaseportrait::SCOPE.2
                );
                assert!(
                    y >= phaseportrait::SCOPE.1
                        && y <= phaseportrait::SCOPE.1 + phaseportrait::SCOPE.3
                );
            }
        }
    }
    // One turn at 0.91 rad/s, reduced in f64: 2 s advances 1.82 radians.
    assert_eq!(phaseportrait::phase_at(0.), 0.);
    assert!((phaseportrait::phase_at(2.) - 1.82).abs() < 1e-5);
    // Where the plate may not animate, or on the folded tab, the head stands
    // at phase zero.
    assert_eq!(phaseportrait::phase(false, Density::Expanded), 0.);
    assert_eq!(phaseportrait::phase(true, Density::Tab), 0.);
    assert_eq!(phaseportrait::phase(false, Density::Tab), 0.);
    let turning = phaseportrait::phase(true, Density::Expanded);
    assert!(
        (0. ..std::f32::consts::TAU).contains(&turning),
        "the running phase stays within one turn: {turning}"
    );
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 386., 108.);
    let expanded = phaseportrait::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 384., 106.)
    );
    let tab = phaseportrait::tab_box(rect, phaseportrait::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + phaseportrait::TAB.inset,
            20. + (108. - phaseportrait::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    // The expanded frame is the plate's own 386 x 108 canvas at one unit per
    // pixel, so the scope and the curve sit at the Atlas's own coordinates.
    let frame = phaseportrait::Frame::expanded(rect);
    assert_eq!(frame.u, 1.);
    assert_eq!(frame.point(68., 54.), (78., 74.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    // A grown plate keeps the sheet's own scale and centres it (AX-02).
    let grown = phaseportrait::Frame::expanded(Rect::new(0., 0., 386., 148.));
    assert_eq!(grown.u, 1.);
    assert_eq!(grown.point(68., 54.), (68., 20. + 54.));
}

#[test]
fn the_inks_follow_the_volume_ink_model() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let dye = 0x00ED_4816;
    let hue = phaseportrait::hue(Tint::Theme, &theme);
    assert_eq!(
        phaseportrait::paper(dye, false),
        palette::blend(0x0007_1B18, dye, 0.28)
    );
    assert_eq!(phaseportrait::PAPER_DYE_SHARE, 0.28);
    assert_eq!(phaseportrait::INK_DYE_SHARE, 0.11);
    // k = 24 is in the Atlas's theme-nudge list: a dark theme mixes the stock
    // 6.2% toward white.
    assert_eq!(
        phaseportrait::paper(dye, true),
        palette::blend(phaseportrait::paper(dye, false), 0xffffff, 0.062)
    );
    assert_eq!(phaseportrait::THEME_NUDGE, 0.062);
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(reading.mark, dye);
    assert_eq!(
        phaseportrait::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        phaseportrait::ink(reading, ColorMode::Full, hue),
        palette::blend(0x00D1_FFE5, dye, 0.11)
    );
    assert_eq!(
        phaseportrait::dye_ink(reading, ColorMode::Full, hue),
        palette::blend(phaseportrait::soft(reading), 0x006F_FF9A, 0.14)
    );
    assert_eq!(
        phaseportrait::companion_ink(reading, ColorMode::Full, hue),
        palette::blend(reading.mark, 0x0058_DEFF, 0.22)
    );
    assert_eq!(
        phaseportrait::accent_ink(reading, ColorMode::Full, hue),
        palette::blend(reading.contour, 0x00FF_F873, 0.45)
    );
    assert_eq!(phaseportrait::deep(reading), reading.ground);
    assert_eq!(
        phaseportrait::light(reading, ColorMode::Full, hue),
        phaseportrait::ink(reading, ColorMode::Full, hue)
    );
    // The study's stops are the Atlas volume table's row for Phase Portrait.
    assert_eq!(phaseportrait::STUDY_PAPER, 0x0007_1B18);
    assert_eq!(phaseportrait::STUDY_INK, 0x00D1_FFE5);
    assert_eq!(phaseportrait::STUDY_A, 0x006F_FF9A);
    assert_eq!(phaseportrait::STUDY_B, 0x0058_DEFF);
    assert_eq!(phaseportrait::STUDY_Y, 0x00FF_F873);
}

#[test]
fn the_stock_follows_the_field_the_colour_mode_and_the_theme() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let wash = Wash::of(
        0,
        ColorMode::Full,
        Field::Deep,
        Tint::Theme,
        theme.primary(),
    )
    .expect("a wash for dye 0");
    let full = phaseportrait::stock(wash, ColorMode::Full, Field::Deep, true);
    assert_eq!(full.ground, phaseportrait::paper(wash.mark, true));
    assert_eq!(full.stock, full.ground);
    let light_theme_full = phaseportrait::stock(wash, ColorMode::Full, Field::Deep, false);
    assert_eq!(
        light_theme_full.ground,
        phaseportrait::paper(wash.mark, false)
    );
    assert_ne!(
        full.ground, light_theme_full.ground,
        "the theme nudge applies"
    );
    // Mono and Tinted keep the shared model's mapped deep ground.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        for dark in [false, true] {
            let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, theme.primary()).expect("a dye");
            let stocked = phaseportrait::stock(wash, mode, Field::Deep, dark);
            assert_eq!(stocked.ground, wash.ground);
        }
    }
    // The stock is dark in both themes, and the dark theme's stock is the
    // lighter of the two by the nudge.
    let light_theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark = reading_of(4, ColorMode::Full, Tint::Theme, &theme);
    let light = reading_of(4, ColorMode::Full, Tint::Theme, &light_theme);
    assert!(
        spaceport_settings::contrast::luminance(dark.ground) < 0.1,
        "{:06x}",
        dark.ground
    );
    assert!(
        spaceport_settings::contrast::luminance(light.ground) < 0.1,
        "{:06x}",
        light.ground
    );
    assert_eq!(dark.mark, light.mark);
    assert_ne!(dark.text, light.text);
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let expanded = phaseportrait::primitive_count(Density::Expanded);
    let tab = phaseportrait::primitive_count(Density::Tab);
    assert_eq!(
        expanded,
        phaseportrait::MAX_PRIMITIVES,
        "the pinned frame's count"
    );
    assert_eq!(expanded, 1 + 11 + 9 + 2 + 1 + 1 + 16);
    assert_eq!(tab, 1, "the folded tab paints its one curve");
    assert!(tab < expanded, "the tab paints less than the plate");
}
