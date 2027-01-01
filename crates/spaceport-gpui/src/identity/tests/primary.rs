// ABOUTME: Pins Primary (PRD §41): the 362 x 104 plate, the framed study, the five forms, cuts, feet, tab and inks.
// ABOUTME: Headless: every form is the sheet's own and the inks are the Atlas volume-ink model.
use super::*;

use crate::identity::primary;
use display::{Density, Style};
use palette::{self, Reading, Wash};
use primary::{
    Cut, Shape, accent_ink, companion_ink, companion_quadrant, cut_of, dye_ink, feet, figure_x,
    foot, ink, paper, shape, tab_bite,
};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The plate is the Atlas's 362 × 104 study with square corners and the text
/// column 119 px in (PRD §41).
#[test]
fn the_plate_is_the_study_plate_and_keeps_the_text_column() {
    let expanded = primary::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (362., 104.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(primary::TEXT_LEAD, 119.);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::Primary.lead(), primary::TEXT_LEAD);
    assert_eq!(Style::Primary.trail(), primary::TEXT_TRAIL);
    assert_eq!(Style::Primary.pad(), primary::V_PAD);
    assert_eq!(Style::Primary.project_size(17.), 17. * 2.0588);
    assert_eq!(Style::Primary.stub(), 0.);
    assert_eq!(Style::Primary.metrics(Density::Expanded), primary::EXPANDED);
    assert_eq!(Style::Primary.metrics(Density::Tab), primary::TAB);
}

/// `F` selects the form and the centre it sits at: circle, triangle,
/// perforated square, semicircle or diamond, at x = 78 for an odd form and 35
/// for an even one.
#[test]
fn the_five_forms_and_their_two_centres() {
    assert_eq!(shape(0), Shape::Circle);
    assert_eq!(shape(1), Shape::Triangle);
    assert_eq!(shape(2), Shape::PerforatedSquare);
    assert_eq!(shape(3), Shape::Semicircle);
    assert_eq!(shape(4), Shape::Diamond);
    assert_eq!(figure_x(0), 35.);
    assert_eq!(figure_x(1), 78.);
    assert_eq!(figure_x(2), 35.);
    assert_eq!(figure_x(3), 78.);
    assert_eq!(figure_x(4), 35.);
    // Past the sheet's five forms the first is read.
    assert_eq!(shape(5), Shape::Circle);
    assert_eq!(figure_x(5), 35.);
}

/// `C` selects the cut and the number of foot marks under the study.
#[test]
fn the_four_cuts_and_their_foot_marks() {
    assert_eq!(cut_of(0), Cut::Solid);
    assert_eq!(cut_of(1), Cut::Horizontal);
    assert_eq!(cut_of(2), Cut::Vertical);
    assert_eq!(cut_of(3), Cut::Eye);
    assert_eq!(cut_of(9), Cut::Solid);
    assert_eq!(feet(0), 0);
    assert_eq!(feet(1), 1);
    assert_eq!(feet(2), 2);
    assert_eq!(feet(3), 3);
    assert_eq!(foot(0), (10., 96., 12., 6.));
    assert_eq!(foot(1), (30., 96., 12., 6.));
    assert_eq!(foot(2), (50., 96., 12., 6.));
    // Every foot mark stays inside the 362-wide plate.
    for q in 0..feet(3) {
        let (x, _, w, _) = foot(q);
        assert!(x >= 0. && x + w <= primary::PLATE_WIDTH, "foot {q}");
    }
}

/// The companion quadrant's corner flips with `F`'s parity.
#[test]
fn the_companion_quadrant_sits_left_for_an_odd_form() {
    assert_eq!(companion_quadrant(1), (10., 10.));
    assert_eq!(companion_quadrant(3), (10., 10.));
    assert_eq!(companion_quadrant(0), (56., 10.));
    assert_eq!(companion_quadrant(2), (56., 10.));
    // The two quadrants are the same 46 x 42 box at the same rows.
    assert_eq!(primary::QUADRANT, (46., 42.));
    assert_eq!(primary::QUADRANT_LOW, 52.);
}

/// The folded tab's square bites step right across the baseline.
#[test]
fn the_tab_bites_step_across_the_baseline() {
    assert_eq!(tab_bite(0), (3., 20., 5., 6.));
    assert_eq!(tab_bite(1), (12., 20., 5., 6.));
    assert_eq!(tab_bite(2), (21., 20., 5., 6.));
    for q in 0..3 {
        let (x, _, w, _) = tab_bite(q);
        assert!(x + w <= primary::MINI_BOX, "bite {q}");
    }
}

/// Fixture 01: R = 0, F = 3 (the semicircle at x = 78), C = 0 (solid, no foot
/// marks), D = 1183054366, dye #ED4816 (PRD §41).
#[test]
fn fixture_01_is_the_semicircle_at_the_right_hand_centre() {
    let fixture = &fixtures::FIXTURES[fixtures::FIRST];
    assert_eq!(fixture.dye, 0);
    let treatment = Treatment::new(16).expect("a published treatment");
    assert_eq!(permutation::permutation(treatment), [3, 2, 4, 1, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "32410");
    let inputs = permutation::Inputs::of(
        fixtures::SCOPE,
        fixture.id,
        treatment,
        expected(fixtures::FIRST),
    );
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_183_054_366,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    assert_eq!(shape(inputs.form), Shape::Semicircle);
    assert_eq!(figure_x(inputs.form), 78.);
    assert_eq!(cut_of(inputs.cut), Cut::Solid);
    assert_eq!(feet(inputs.cut), 0);
}

/// Twenty fixtures, twenty distinct forms: every `(F, C)` pair and every drawn
/// shape the twenty dyes produce is its own.
#[test]
fn twenty_fixtures_draw_twenty_distinct_primary_forms() {
    let treatment = Treatment::new(16).expect("a published treatment");
    let mut pairs = std::collections::BTreeSet::new();
    let mut forms = std::collections::BTreeSet::new();
    let mut cuts = std::collections::BTreeSet::new();
    let mut shapes = std::collections::BTreeSet::new();
    for (index, fixture) in fixtures::FIXTURES.iter().enumerate() {
        let inputs =
            permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(index));
        assert!(
            pairs.insert((inputs.form, inputs.cut)),
            "fixture {}",
            index + 1
        );
        forms.insert(inputs.form);
        cuts.insert(inputs.cut);
        shapes.insert((
            format!("{:?}", shape(inputs.form)),
            format!("{:?}", cut_of(inputs.cut)),
            figure_x(inputs.form).to_bits(),
            feet(inputs.cut),
        ));
    }
    assert_eq!(pairs.len(), 20, "twenty fixtures, twenty (F, C) pairs");
    assert_eq!(forms.len(), 5, "five forms drawn");
    assert_eq!(cuts.len(), 4, "four cuts drawn");
    assert_eq!(shapes.len(), 20, "twenty distinct drawn forms");
}

/// The study's inks: paper mixes 18% of the dye into #f5ecd7 (nudged 6.2%
/// toward black on a dark theme), ink 11% of the dye into #141419, the dye
/// quadrant 14% of the dye into #e33826, the companion 22% of the soft ink
/// into #163e97, and the accent 45% of the third ink into #ffb900.
#[test]
fn the_inks_follow_the_volume_ink_model() {
    let dye = 0x00ED_4816;
    assert_eq!(
        paper(dye, false),
        palette::blend(primary::STUDY_PAPER, dye, 0.18)
    );
    assert_eq!(
        paper(dye, true),
        palette::blend(
            palette::blend(primary::STUDY_PAPER, dye, 0.18),
            0x000000,
            0.062
        )
    );
    assert_ne!(paper(dye, false), paper(dye, true));
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = primary::hue(Tint::Theme, &theme);
    let wash = Wash::of(
        0,
        ColorMode::Full,
        palette::Field::Pale,
        Tint::Theme,
        theme.primary(),
    )
    .expect("a wash for dye 0");
    let reading = Reading::of(Some(wash), palette::Field::Pale, &theme);
    assert_eq!(
        ink(reading, ColorMode::Full, hue),
        palette::blend(primary::STUDY_INK, dye, 0.11)
    );
    assert_eq!(
        dye_ink(reading, ColorMode::Full, hue),
        palette::blend(reading.mark, primary::STUDY_DYE, 0.14)
    );
    assert_eq!(
        companion_ink(reading, ColorMode::Full, hue),
        palette::blend(
            palette::blend(reading.mark, 0xffffff, 0.52),
            primary::STUDY_COMPANION,
            0.22
        )
    );
    assert_eq!(
        accent_ink(reading, ColorMode::Full, hue),
        palette::blend(reading.contour, primary::STUDY_ACCENT, 0.45)
    );
}

/// The study's four stops map into each colour mode: unchanged in Full, a
/// neutral value in Mono (PRD VS-06) and the tint's ramp in Tinted.
#[test]
fn the_study_stops_map_into_each_colour_mode() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = primary::hue(Tint::Theme, &theme);
    let spread = |colour: u32| {
        let (r, g, b) = ((colour >> 16) & 255, (colour >> 8) & 255, colour & 255);
        r.max(g).max(b) - r.min(g).min(b)
    };
    for colour in [
        primary::STUDY_INK,
        primary::STUDY_DYE,
        primary::STUDY_COMPANION,
        primary::STUDY_ACCENT,
    ] {
        let mono = primary::mode_stop(colour, ColorMode::Monochrome, hue);
        assert!(spread(mono) <= 1, "{colour:06x} in Mono is {mono:06x}");
        assert_eq!(mono, palette::neutral(colour));
        assert_eq!(
            primary::mode_stop(colour, ColorMode::Tinted, hue),
            palette::tinted(colour, hue)
        );
    }
    assert_eq!(primary::mode_stop(0x123456, ColorMode::Full, hue), 0x123456);
    // Every ink the plate derives in Mono is a neutral value.
    let wash = Wash::of(
        0,
        ColorMode::Monochrome,
        palette::Field::Pale,
        Tint::Theme,
        theme.primary(),
    )
    .expect("a wash for dye 0");
    let reading = Reading::of(Some(wash), palette::Field::Pale, &theme);
    for colour in [
        ink(reading, ColorMode::Monochrome, hue),
        dye_ink(reading, ColorMode::Monochrome, hue),
        companion_ink(reading, ColorMode::Monochrome, hue),
        accent_ink(reading, ColorMode::Monochrome, hue),
    ] {
        assert!(spread(colour) <= 1, "a Mono ink kept a hue: {colour:06x}");
    }
}

/// The stock field: the pale study plate in Full colour and the mapped dye's
/// pale ramp in Mono and Tinted, so Mono stays neutral and Tinted one ramp.
#[test]
fn the_stock_follows_the_field_and_the_colour_mode() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let wash = Wash::of(
        0,
        ColorMode::Full,
        palette::Field::Pale,
        Tint::Theme,
        theme.primary(),
    )
    .expect("a wash for dye 0");
    let full = primary::stock(wash, ColorMode::Full, palette::Field::Pale, false);
    assert_eq!(full.ground, paper(wash.mark, false));
    let mono = primary::stock(wash, ColorMode::Monochrome, palette::Field::Pale, false);
    assert_eq!(mono.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    let deep = primary::stock(wash, ColorMode::Full, palette::Field::Deep, false);
    assert_eq!(deep.ground, wash.ground);
    // A dark theme nudges the stock 6.2% toward black, as the plate does.
    let dark = primary::stock(wash, ColorMode::Full, palette::Field::Pale, true);
    assert_eq!(dark.ground, paper(wash.mark, true));
    assert_ne!(dark.ground, full.ground);
}

/// The rule turns `0.84` radians a second on the expanded plate only, and the
/// folded tab and a still plate stand at phase zero.
#[test]
fn the_rule_turns_only_on_the_expanded_plate() {
    assert_eq!(primary::rule_angle(false, Density::Expanded), 0.);
    assert_eq!(primary::rule_angle(true, Density::Tab), 0.);
    let first = primary::rule_angle(true, Density::Expanded);
    assert!((0. ..std::f32::consts::TAU).contains(&first), "{first}");
}

/// The art boxes: the whole plate inside its 1 px border when expanded, and
/// the 26 px study box at the tab's leading inset on the physical left.
#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = measure::Rect::new(10., 20., 362., 104.);
    let expanded = primary::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 360., 102.)
    );
    let tab = primary::tab_box(rect, primary::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + primary::TAB.inset,
            20. + (104. - primary::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    // The value the PRD prints for fixture 01: D = 1183054366.
    assert_eq!(
        permutation::Inputs::of(
            fixtures::SCOPE,
            fixtures::FIXTURES[fixtures::FIRST].id,
            Treatment::new(16).expect("a published treatment"),
            expected(fixtures::FIRST)
        )
        .detail,
        1_183_054_366
    );
}

/// The bounded primitive proxy is the most any form and cut paints on the
/// expanded plate, and the folded tab paints strictly fewer.
#[test]
fn the_primitive_bound_covers_every_form_and_cut() {
    let mut most = 0;
    for form in 0..5 {
        for cut in 0..4 {
            let expanded = primary::primitive_count(form, cut, Density::Expanded);
            let tab = primary::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= primary::MAX_PRIMITIVES, "form {form} cut {cut}");
            assert!(tab < expanded, "the tab paints less than the plate");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, primary::MAX_PRIMITIVES);
    // The largest is the 13-tooth… no: the semicircle (2) with the eye (2)
    // and three foot marks.
    assert_eq!(
        primary::primitive_count(3, 3, Density::Expanded),
        primary::MAX_PRIMITIVES
    );
}
