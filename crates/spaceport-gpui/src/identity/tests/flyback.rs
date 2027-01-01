// ABOUTME: Pins Flyback (PRD §47): the 370 x 116 plate, the bezel, ticks, subdials, hands, tab and inks.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas volume study's own.
use super::*;

use crate::identity::flyback;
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

/// One owner at treatment 22, with the owner's accepted slot and code.
pub(super) fn flyback_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(flyback::TREATMENT).unwrap())
}

/// The plate's material on the always-dark stock (Atlas `volumeInk` `k = 21`:
/// `lum(#101d29) < .32`, so the stock is dark in both themes).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    let stocked = flyback::stock(wash, mode, field);
    Reading::of(Some(stocked), field, theme)
}

/// Four points pushed into a shape signature, bit for bit.
fn push_corners(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits: the subdials' centres and stubs, every
/// tick, the fixed hand and the sweep hand's rest frame in the expanded plate,
/// or the folded tab's dots and fixed hand. Two fixtures that drew the same
/// design would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = vec![
        flyback::subdials(form) as u32,
        match density {
            Density::Expanded => 0,
            Density::Tab => 1,
        },
    ];
    match density {
        Density::Expanded => {
            for index in 0..flyback::subdials(form) {
                let centre = flyback::subdial_centre(form, index);
                values.extend([centre.0.to_bits(), centre.1.to_bits()]);
                push_corners(&mut values, &flyback::subdial_stub(form, index));
            }
            for index in 0..flyback::TICKS {
                let tick = flyback::tick(index);
                values.push(u32::from(tick.major));
                push_corners(&mut values, &tick.corners);
            }
            push_corners(&mut values, &flyback::fixed_hand(cut));
            values.push(flyback::fixed_hand_angle(cut).to_bits());
            push_corners(
                &mut values,
                &flyback::sweep_hand(flyback::phase(false, form)),
            );
        }
        Density::Tab => {
            for index in 0..flyback::subdials(form) {
                let centre = flyback::tab_dot_centre(form, index);
                values.extend([centre.0.to_bits(), centre.1.to_bits()]);
            }
            push_corners(&mut values, &flyback::tab_hand(cut));
        }
    }
    values
}

#[test]
fn the_flyback_sheet_fixture_is_row_one_at_treatment_twenty_two() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 22 prints P = 42130 (PRD §47), so P = [4, 2, 1, 3, 0] and
    // R = 0 reads F = 4, C = 0, E = 4 with D = 629992895.
    let treatment = Treatment::new(22).unwrap();
    assert_eq!(permutation::permutation(treatment), [4, 2, 1, 3, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "42130");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 629_992_895,
            dye: 0,
            form: 4,
            index: 4,
        }
    );
    // F = 4 is five subdials with the sweep hand resting at -1.05 + 4·1.3;
    // C = 0 is the fixed hand at 0.67 radians.
    assert_eq!(flyback::subdials(inputs.form), 5);
    assert_eq!(flyback::fixed_hand_angle(inputs.cut), 0.67);
    assert!((flyback::phase(false, inputs.form) - 4.15).abs() < 1e-5);
    assert!((flyback::sweep_angle(inputs.form, 0.) - 4.15).abs() < 1e-5);
    assert!(
        (flyback::sweep_angle(inputs.form, 1.) - (4.15 + 0.77)).abs() < 1e-5,
        "the sweep hand turns 0.77 radians a second"
    );
}

#[test]
fn the_flyback_plate_pins_the_370_by_116_plate() {
    let expanded = flyback::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (370., 116.));
    assert_eq!((expanded.narrowest, expanded.widest), (370., 370.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, flyback::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(flyback::V_PAD, 12.);
    assert_eq!(flyback::PLATE_WIDTH, 370.);
    assert_eq!(flyback::PLATE_HEIGHT, 116.);
    assert_eq!(flyback::CANVAS_WIDTH, 370.);
    assert_eq!(flyback::CANVAS_HEIGHT, 116.);
    // The Atlas draws the project name at 32 px against the 17 px host,
    // 1.8824 times the body.
    assert_eq!(flyback::PROJECT_SCALE, 1.8824);
    assert!((flyback::PROJECT_SCALE - 32. / 17.).abs() < 1e-4);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::Flyback.metrics(Density::Expanded), flyback::EXPANDED);
    assert_eq!(Style::Flyback.metrics(Density::Tab), flyback::TAB);
    assert_eq!(Style::Flyback.lead(), flyback::TEXT_LEAD);
    assert_eq!(Style::Flyback.trail(), flyback::TEXT_TRAIL);
    assert_eq!(Style::Flyback.pad(), flyback::V_PAD);
    assert_eq!(Style::Flyback.project_size(16.), 16. * 1.8824);
    assert_eq!(Style::Flyback.stub(), 0.);
}

#[test]
fn the_flyback_lead_and_trail_pin_the_text_field() {
    // The text column starts at x = 128, the rule runs 129..338, and the plate
    // keeps 32 px clear at its trailing edge.
    assert_eq!(flyback::TEXT_LEAD, 128.);
    assert_eq!(flyback::TEXT_TRAIL, 32.);
    assert_eq!(flyback::RULE_LEAD, 1.);
    assert_eq!(flyback::RULE_WIDTH, 209.);
    assert_eq!(flyback::RULE_STROKE, 0.7);
    assert_eq!(flyback::TEXT_LEAD + flyback::RULE_LEAD, 129.);
    assert_eq!(
        flyback::TEXT_LEAD + flyback::RULE_LEAD + flyback::RULE_WIDTH,
        338.
    );
    assert_eq!(
        flyback::TEXT_LEAD + flyback::RULE_LEAD + flyback::RULE_WIDTH + flyback::TEXT_TRAIL,
        flyback::PLATE_WIDTH
    );
    let room = flyback::PLATE_WIDTH - flyback::TEXT_LEAD - flyback::TEXT_TRAIL;
    assert_eq!(room, 210.);
    // The watch ends left of the text column.
    assert!(flyback::CENTRE.0 + flyback::BEZEL_RADIUS <= flyback::TEXT_LEAD);
    // The rule sits 2 px under the project box: the Atlas's 9-unit drop from
    // the 32-unit baseline at the sheet's own size.
    assert_eq!(flyback::RULE_GAP, 2.);
}

#[test]
fn the_folded_tab_keeps_the_watch_box_and_scale() {
    let tab = flyback::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 0.);
    assert_eq!(tab.corners_right, 0.);
    assert_eq!(tab.corners_bottom_right, 0.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(flyback::MINI_BOX, 28.);
    let frame = flyback::Frame::tab(tab);
    assert!((frame.u - 26. / 28.).abs() < 1e-6);
    assert_eq!(frame.point(14., 14.), (13., 13.));
}

#[test]
fn the_bezel_and_ticks_pin_the_face() {
    // The watch centre, the bezel, the face and the 0.9-unit inner ring.
    assert_eq!(flyback::CENTRE, (60., 58.));
    assert_eq!(flyback::BEZEL_RADIUS, 55.);
    assert_eq!(flyback::FACE_RADIUS, 52.);
    assert_eq!(flyback::INNER_RING_RADIUS, 48.);
    assert_eq!(flyback::INNER_RING_STROKE, 0.9);
    assert_eq!(flyback::TICKS, 60);
    assert_eq!(flyback::TICK_MAJOR_EVERY, 5);
    // The ticks reach inward from radius 46: the five-minute indices are 3 x 9
    // in the ink, the rest 0.8 x 4 in the accent.
    assert_eq!(flyback::TICK_REACH, 46.);
    assert_eq!(flyback::TICK_MAJOR, (3., 9.));
    assert_eq!(flyback::TICK_MINOR, (0.8, 4.));
    let major = flyback::tick(0);
    assert!(major.major);
    assert_eq!(
        major.corners,
        [(58.5, 12.), (61.5, 12.), (61.5, 21.), (58.5, 21.)]
    );
    assert!(!flyback::tick(1).major);
    assert!(flyback::tick(5).major);
    for index in 0..flyback::TICKS {
        let tick = flyback::tick(index);
        assert_eq!(
            tick.major,
            index.is_multiple_of(flyback::TICK_MAJOR_EVERY),
            "tick {index}"
        );
        for &(x, y) in &tick.corners {
            let radius = ((x - 60.).powi(2) + (y - 58.).powi(2)).sqrt();
            assert!(
                (37. ..=46.5).contains(&radius),
                "tick {index} at radius {radius}"
            );
        }
    }
}

#[test]
fn the_subdials_sit_on_radius_25_from_noon() {
    // The subdials: 1 + F, spaced equally on radius 25 from noon, the first at
    // twelve o'clock.
    assert_eq!(flyback::SUBDIAL_RADIUS, 25.);
    assert_eq!(flyback::SUBDIAL_DISC, 10.);
    assert_eq!(flyback::SUBDIAL_DYE, 7.);
    assert_eq!(flyback::subdials(0), 1);
    assert_eq!(flyback::subdials(4), 5);
    assert_eq!(
        flyback::subdials(5),
        1,
        "past the sheet's five forms the first is read"
    );
    assert_eq!(flyback::clamped_form(9), 0);
    assert_eq!(flyback::clamped_cut(4), 0);
    assert_eq!(flyback::subdial_centre(0, 0), (60., 33.));
    for form in 0..5u8 {
        let count = flyback::subdials(form);
        for index in 0..count {
            let centre = flyback::subdial_centre(form, index);
            let radius = ((centre.0 - 60.).powi(2) + (centre.1 - 58.).powi(2)).sqrt();
            assert!((radius - 25.).abs() < 1e-4, "form {form} subdial {index}");
            let turn = flyback::subdial_turn(form, index);
            assert!((turn - std::f32::consts::TAU * index as f32 / count as f32).abs() < 1e-6);
            let stub = flyback::subdial_stub(form, index);
            assert_eq!(stub[0], centre);
            let length = ((stub[1].0 - centre.0).powi(2) + (stub[1].1 - centre.1).powi(2)).sqrt();
            assert!(
                (length - 32_f32.sqrt()).abs() < 1e-3,
                "form {form} subdial {index}"
            );
        }
    }
}

#[test]
fn the_fixed_and_sweep_hands_pin_their_turns() {
    // The fixed hand: 0.67 + C*PI/2, 42 units long, 4 units wide.
    assert_eq!(flyback::FIXED_HAND_LENGTH, 42.);
    assert_eq!(flyback::FIXED_HAND_STROKE, 4.);
    assert_eq!(flyback::fixed_hand_angle(0), 0.67);
    assert_eq!(
        flyback::fixed_hand_angle(1),
        0.67 + std::f32::consts::FRAC_PI_2
    );
    assert_eq!(
        flyback::fixed_hand_angle(3),
        0.67 + 3. * std::f32::consts::FRAC_PI_2
    );
    assert_eq!(flyback::fixed_hand(4), flyback::fixed_hand(0));
    for cut in 0..4u8 {
        let hand = flyback::fixed_hand(cut);
        assert_eq!(hand[0], flyback::CENTRE);
        let length = ((hand[1].0 - 60.).powi(2) + (hand[1].1 - 58.).powi(2)).sqrt();
        assert!((length - 42.).abs() < 1e-3, "cut {cut}");
    }
    // The sweep hand: 0.77 rad/s, 41 units ahead and 11 behind, and 1.5 units
    // wide against the fixed hand's 4, so the fixed hand stays visible where
    // they cross.
    assert_eq!(flyback::SWEEP_RATE, 0.77);
    assert_eq!(flyback::SWEEP_STROKE, 1.5);
    assert_eq!(flyback::SWEEP_HUB, 4.);
    assert_eq!(flyback::SWEEP_PIN, 2.);
    let sweep = flyback::sweep_hand(0.);
    assert!((sweep[0].0 - 60.).abs() < 1e-4 && (sweep[0].1 - 69.).abs() < 1e-4);
    assert!((sweep[1].0 - 60.).abs() < 1e-4 && (sweep[1].1 - 17.).abs() < 1e-4);
    for form in 0..5u8 {
        let hand = flyback::sweep_hand(flyback::phase(false, form));
        let tip = ((hand[1].0 - 60.).powi(2) + (hand[1].1 - 58.).powi(2)).sqrt();
        let tail = ((hand[0].0 - 60.).powi(2) + (hand[0].1 - 58.).powi(2)).sqrt();
        assert!((tip - 41.).abs() < 1e-3, "form {form}");
        assert!((tail - 11.).abs() < 1e-3, "form {form}");
    }
}

#[test]
fn the_fixed_hand_stays_visible_when_the_hands_cross() {
    // For every form the sweep hand passes the fixed hand's ray: at that
    // instant both hands lie on one ray from the centre, and the fixed hand's
    // 4-unit stroke is wider than the sweep's 1.5, so the fixed hand remains
    // visible where they cross (PRD §47).
    let cut = 0;
    // The fixed hand turns from +x and the sweep hand from noon, so the sweep
    // lies on the fixed hand's ray at angle + PI/2 in its own frame.
    let ray = flyback::fixed_hand_angle(cut) + std::f32::consts::FRAC_PI_2;
    for form in 0..5u8 {
        let base = flyback::sweep_angle(form, 0.);
        let delta = f64::from((ray - base).rem_euclid(std::f32::consts::TAU));
        let elapsed = delta / flyback::SWEEP_RATE;
        let crossing = flyback::sweep_angle(form, elapsed);
        let fixed = flyback::fixed_hand(cut);
        let sweep = flyback::sweep_hand(crossing);
        let fixed_dir = (fixed[1].0 - 60., fixed[1].1 - 58.);
        let sweep_dir = (sweep[1].0 - 60., sweep[1].1 - 58.);
        let cross = fixed_dir.0 * sweep_dir.1 - fixed_dir.1 * sweep_dir.0;
        let dot = fixed_dir.0 * sweep_dir.0 + fixed_dir.1 * sweep_dir.1;
        assert!(cross.abs() < 1e-2, "form {form}: {cross}");
        assert!(dot > 0., "form {form}: opposite rays");
    }
    // The sweep's 1.5-unit stroke against the fixed hand's 4 leaves the fixed
    // hand visible on either side of the crossing.
    assert_eq!(
        (flyback::SWEEP_STROKE, flyback::FIXED_HAND_STROKE),
        (1.5, 4.)
    );
}

#[test]
fn the_folded_rim_pins_its_dots_and_fixed_hand() {
    // The folded tab: a 12-unit rim at 2 units, 1 + F dots of radius 3.3 on
    // radius 7 from noon, one 12-unit fixed hand at 2.7 units.
    assert_eq!(flyback::TAB_CENTRE, (14., 14.));
    assert_eq!(flyback::TAB_RIM_RADIUS, 12.);
    assert_eq!(flyback::TAB_RIM_STROKE, 2.);
    assert_eq!(flyback::TAB_DOT_RADIUS, 3.3);
    assert_eq!(flyback::TAB_DOT_ORBIT, 7.);
    assert_eq!(flyback::TAB_HAND_LENGTH, 12.);
    assert_eq!(flyback::TAB_HAND_STROKE, 2.7);
    assert_eq!(flyback::tab_dot_centre(0, 0), (14., 7.));
    for form in 0..5u8 {
        for index in 0..flyback::subdials(form) {
            let dot = flyback::tab_dot_centre(form, index);
            let radius = ((dot.0 - 14.).powi(2) + (dot.1 - 14.).powi(2)).sqrt();
            assert!((radius - 7.).abs() < 1e-4, "form {form} dot {index}");
        }
    }
    let tab_hand = flyback::tab_hand(0);
    assert_eq!(tab_hand[0], (14., 14.));
    assert!((tab_hand[1].0 - (14. + 12. * 0.67_f32.cos())).abs() < 1e-4);
    assert!((tab_hand[1].1 - (14. + 12. * 0.67_f32.sin())).abs() < 1e-4);
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 370., 116.);
    let expanded = flyback::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 368., 114.)
    );
    let tab = flyback::tab_box(rect, flyback::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + flyback::TAB.inset,
            20. + (116. - flyback::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    // The expanded frame is the plate's own 370 x 116 canvas at one unit per
    // pixel, so the watch centre is the Atlas's (60, 58).
    let frame = flyback::Frame::expanded(rect);
    assert_eq!(frame.u, 1.);
    assert_eq!(frame.point(60., 58.), (70., 78.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    // A grown plate keeps the sheet's own scale and centres it (AX-02).
    let grown = flyback::Frame::expanded(Rect::new(0., 0., 370., 156.));
    assert_eq!(grown.u, 1.);
    assert_eq!(grown.point(60., 58.), (60., 20. + 58.));
}

#[test]
fn the_bezel_gradient_runs_light_gold_deep_gold_light() {
    let (light, accent, deep) = (0x00FF_F4D8, 0x00D6_AF72, 0x0010_1D29);
    assert_eq!(flyback::GRADIENT_TOP, 1.);
    assert_eq!(flyback::GRADIENT_BOTTOM, 116.);
    assert_eq!(flyback::BEZEL_SEGMENTS, 64);
    assert_eq!(flyback::bezel_colour(1., light, accent, deep), light);
    assert_eq!(flyback::bezel_colour(116., light, accent, deep), light);
    assert_eq!(
        flyback::bezel_colour(1. + 115. * 0.25, light, accent, deep),
        accent
    );
    assert_eq!(
        flyback::bezel_colour(1. + 115. * 0.5, light, accent, deep),
        deep
    );
    assert_eq!(
        flyback::bezel_colour(1. + 115. * 0.75, light, accent, deep),
        accent
    );
    assert_eq!(
        flyback::bezel_colour(1. + 115. * 0.125, light, accent, deep),
        palette::blend(light, accent, 0.5)
    );
    assert_eq!(
        flyback::bezel_colour(1. + 115. * 0.625, light, accent, deep),
        palette::blend(accent, deep, 0.5)
    );
    // Every strip joins the outer radius 55 to the inner radius 52.
    for index in 0..flyback::BEZEL_SEGMENTS {
        let segment = flyback::bezel_segment(index);
        for &(x, y) in segment.iter().take(2) {
            let radius = ((x - 60.).powi(2) + (y - 58.).powi(2)).sqrt();
            assert!((radius - 55.).abs() < 1e-3, "strip {index}");
        }
        for &(x, y) in segment.iter().skip(2) {
            let radius = ((x - 60.).powi(2) + (y - 58.).powi(2)).sqrt();
            assert!((radius - 52.).abs() < 1e-3, "strip {index}");
        }
        let y = flyback::bezel_mid_y(index);
        assert!((4.5..=111.5).contains(&y), "strip {index} samples {y}");
    }
}

#[test]
fn the_inks_follow_the_volume_ink_model() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let dye = 0x00ED_4816;
    let hue = flyback::hue(Tint::Theme, &theme);
    assert_eq!(flyback::paper(dye), palette::blend(0x0010_1D29, dye, 0.28));
    assert_eq!(flyback::PAPER_DYE_SHARE, 0.28);
    assert_eq!(flyback::INK_DYE_SHARE, 0.11);
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(reading.mark, dye);
    assert_eq!(reading.ground, flyback::paper(dye));
    assert_eq!(
        flyback::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        flyback::ink(reading, ColorMode::Full, hue),
        palette::blend(0x00FF_F4D8, dye, 0.11)
    );
    assert_eq!(
        flyback::dye_ink(reading, ColorMode::Full, hue),
        palette::blend(flyback::soft(reading), 0x00FF_B462, 0.14)
    );
    assert_eq!(
        flyback::companion_ink(reading, ColorMode::Full, hue),
        palette::blend(reading.mark, 0x0080_E0EE, 0.22)
    );
    assert_eq!(
        flyback::accent_ink(reading, ColorMode::Full, hue),
        palette::blend(reading.contour, 0x00D6_AF72, 0.45)
    );
    assert_eq!(flyback::deep(reading), reading.ground);
    assert_eq!(
        flyback::light(reading, ColorMode::Full, hue),
        flyback::ink(reading, ColorMode::Full, hue)
    );
    // The sweep hand takes the dyed accent unless it is too dark, when it takes
    // the study's ink (Atlas `lum(A) < .24 ? F : A`).
    assert_eq!(flyback::SWEEP_DARK, 0.24);
    assert!(
        spaceport_settings::contrast::luminance(flyback::dye_ink(reading, ColorMode::Full, hue))
            >= 0.24
    );
    assert_eq!(
        flyback::sweep_ink(reading, ColorMode::Full, hue),
        flyback::dye_ink(reading, ColorMode::Full, hue)
    );
    // The study's stops are the Atlas volume table's row for Flyback.
    assert_eq!(flyback::STUDY_PAPER, 0x0010_1D29);
    assert_eq!(flyback::STUDY_INK, 0x00FF_F4D8);
    assert_eq!(flyback::STUDY_A, 0x00FF_B462);
    assert_eq!(flyback::STUDY_B, 0x0080_E0EE);
    assert_eq!(flyback::STUDY_Y, 0x00D6_AF72);
}

#[test]
fn the_stock_follows_the_field_and_the_colour_mode() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let wash = Wash::of(
        0,
        ColorMode::Full,
        Field::Deep,
        Tint::Theme,
        theme.primary(),
    )
    .expect("a wash for dye 0");
    let full = flyback::stock(wash, ColorMode::Full, Field::Deep);
    assert_eq!(full.ground, flyback::paper(wash.mark));
    assert_eq!(full.stock, full.ground);
    // Mono and Tinted keep the shared model's mapped deep ground.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, theme.primary()).expect("a dye");
        let stocked = flyback::stock(wash, mode, Field::Deep);
        assert_eq!(stocked.ground, wash.ground);
    }
    // The study's stock takes no theme nudge (`k = 21` is not in the Atlas's
    // nudge list), so one dye's stock is the same in both themes.
    let light_theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark = reading_of(4, ColorMode::Full, Tint::Theme, &theme);
    let light = reading_of(4, ColorMode::Full, Tint::Theme, &light_theme);
    assert_eq!(dark.ground, light.ground);
    assert_eq!(dark.mark, light.mark);
    assert_ne!(dark.text, light.text);
}

#[test]
fn the_sweep_hand_turns_only_on_the_expanded_plate() {
    for form in 0..5u8 {
        let rest = flyback::phase(false, form);
        assert_eq!(rest, flyback::sweep_angle(form, 0.));
        let turning = flyback::phase(true, form);
        let turn = (turning - rest).rem_euclid(std::f32::consts::TAU);
        assert!(
            (0. ..std::f32::consts::TAU).contains(&turn),
            "form {form}: {turning}"
        );
        let after = flyback::sweep_angle(form, 2.);
        let moved = (after - rest).rem_euclid(std::f32::consts::TAU);
        assert!((moved - 1.54).abs() < 1e-3, "form {form}: {moved}");
    }
}

#[test]
fn the_primitive_bound_covers_every_form_and_cut() {
    let mut most = 0;
    for form in 0..5u8 {
        let expanded = flyback::primitive_count(form, Density::Expanded);
        let tab = flyback::primitive_count(form, Density::Tab);
        assert!(expanded <= flyback::MAX_PRIMITIVES, "form {form}");
        assert!(tab < expanded, "the tab paints less than the plate");
        most = most.max(expanded);
    }
    assert_eq!(most, flyback::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 4 (five subdials), C = 0.
    assert_eq!(
        flyback::primitive_count(4, Density::Expanded),
        flyback::BEZEL_SEGMENTS + 1 + 1 + 60 + 5 * 4 + 1 + 1 + 1 + 1 + 1 + 1
    );
    assert_eq!(flyback::primitive_count(4, Density::Tab), 1 + 5 + 1);
}
