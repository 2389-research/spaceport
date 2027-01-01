// ABOUTME: Pins Patchbay (PRD §49): the 382 x 111 plate, the six sockets, the route table, the cables and the lamps.
// ABOUTME: Headless: the routes, the socket grid and the inks are the Atlas volume art's own.
use super::*;

use crate::identity::patchbay;
use display::{Density, Style};
use palette::{self, Reading, Wash};
use patchbay::{
    cable, cable_curve, circle_points, companion_ink, dye_ink, guide_x, ink, lamp, lit_lamp,
    lit_now, paper, route, sockets, stock,
};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The plate is the Atlas's 382 × 111 study with 6 px corners and the text
/// column at x = 142 (PRD §49).
#[test]
fn the_plate_is_the_socket_plate_and_keeps_the_text_column() {
    let expanded = patchbay::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (382., 111.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (6., 6., 6.)
    );
    assert_eq!(patchbay::TEXT_LEAD, 142.);
    assert_eq!(patchbay::TEXT_TRAIL, 33.);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(Style::Patchbay.lead(), patchbay::TEXT_LEAD);
    assert_eq!(Style::Patchbay.trail(), patchbay::TEXT_TRAIL);
    assert_eq!(Style::Patchbay.pad(), patchbay::V_PAD);
    assert_eq!(Style::Patchbay.project_size(16.), 16. * 2.125);
    assert_eq!(Style::Patchbay.stub(), 0.);
    assert_eq!(
        Style::Patchbay.metrics(Density::Expanded),
        patchbay::EXPANDED
    );
    assert_eq!(Style::Patchbay.metrics(Density::Tab), patchbay::TAB);
    assert_eq!(patchbay::TAB.corners_left, 5.);
}

/// The socket grid: three columns at 26, 69 and 112, two rows at 23 and 85.
#[test]
fn the_six_sockets_sit_on_the_atlas_grid() {
    let all = sockets();
    assert_eq!(all.len(), 6);
    assert_eq!(
        all,
        vec![
            (26., 23.),
            (26., 85.),
            (69., 23.),
            (69., 85.),
            (112., 23.),
            (112., 85.),
        ]
    );
    for (x, y) in all {
        assert!(x + patchbay::SOCKET_OUTER <= patchbay::PLATE_WIDTH);
        assert!(y + patchbay::SOCKET_OUTER <= patchbay::PLATE_HEIGHT);
        assert!(x - patchbay::SOCKET_OUTER >= 0.);
        assert!(y - patchbay::SOCKET_OUTER >= 0.);
    }
}

/// The seven guide hairlines stand at 14 + 12·(i + 1) for i = 0..6.
#[test]
fn the_seven_guides_stand_a_twelve_unit_step_apart() {
    let xs: Vec<f32> = (0..patchbay::GUIDES).map(guide_x).collect();
    assert_eq!(xs, vec![26., 38., 50., 62., 74., 86., 98.]);
    assert!(xs.iter().all(|x| *x <= patchbay::PLATE_WIDTH));
}

/// The route table has one row per `F` and `C` and every row names socket
/// columns 0, 1 or 2.
#[test]
fn the_route_table_pins_every_form_and_cut() {
    assert_eq!(patchbay::ROUTES.len(), 20);
    for (index, row) in patchbay::ROUTES.iter().enumerate() {
        assert!(row.iter().all(|digit| *digit < 3), "row {index}: {row:?}");
    }
    // Fixture 01: R = 0, F = 2, C = 0, E = 2, D = 3166812934 (PRD §49).
    let fixture = &fixtures::FIXTURES[fixtures::FIRST];
    assert_eq!(fixture.dye, 0);
    let treatment = Treatment::new(24).expect("a published treatment");
    assert_eq!(permutation::permutation(treatment), [2, 1, 3, 4, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "21340");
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
            detail: 3_166_812_934,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    // F = 2, C = 0 → edition 2 → row [1, 2, 0, 1].
    assert_eq!(route(inputs.form, inputs.cut), [1, 2, 0, 1]);
    assert_eq!(cable(inputs.form, inputs.cut, 0), (69., 112.));
    assert_eq!(cable(inputs.form, inputs.cut, 1), (26., 69.));
}

/// Twenty fixtures, twenty distinct route rows: every `(F, C)` pair picks its
/// own row.
#[test]
fn twenty_fixtures_pick_twenty_distinct_routes() {
    let treatment = Treatment::new(24).expect("a published treatment");
    let mut routes = std::collections::BTreeSet::new();
    let mut editions = std::collections::BTreeSet::new();
    for (index, fixture) in fixtures::FIXTURES.iter().enumerate() {
        let inputs =
            permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(index));
        editions.insert(inputs.index);
        routes.insert(route(inputs.form, inputs.cut));
    }
    assert_eq!(editions.len(), 20, "twenty editions");
    assert_eq!(routes.len(), 20, "twenty distinct routes");
}

/// A cable's cubic runs from its upper socket at y = 23 to its lower socket at
/// y = 85, staying within the plate.
#[test]
fn the_cables_run_between_their_sockets() {
    let curve = cable_curve(26., 112.);
    assert_eq!(curve.len(), patchbay::CURVE_SAMPLES + 1);
    let first = curve[0];
    let last = curve[curve.len() - 1];
    assert!((first.0 - 26.).abs() < 0.01 && (first.1 - 23.).abs() < 0.01);
    assert!((last.0 - 112.).abs() < 0.01 && (last.1 - 85.).abs() < 0.01);
    for (x, y) in &curve {
        assert!(*x >= 0. && *x <= patchbay::PLATE_WIDTH, "x {x}");
        assert!(*y >= 0. && *y <= patchbay::PLATE_HEIGHT, "y {y}");
    }
}

/// The lamp strip: eight lamps sixteen units apart from x = 146, one lit at
/// `floor(5t) mod 8`, none where the plate may not animate.
#[test]
fn the_lamp_strip_chases_one_lamp_at_a_time() {
    assert_eq!(lamp(0), (146., 19.));
    assert_eq!(lamp(7), (146. + 7. * 16., 19.));
    // At t = 0 the first lamp is lit; every fifth of a second it steps on.
    assert_eq!(lit_lamp(0.), 0);
    assert_eq!(lit_lamp(0.19), 0);
    assert_eq!(lit_lamp(0.21), 1);
    assert_eq!(lit_lamp(1.6), 8 % 8);
    assert_eq!(lit_lamp(1.8), 9 % 8);
    // Wrapped by the modulus, so a long-running window stays inside the eight.
    assert_eq!(
        lit_lamp(1000.3),
        ((1000.3_f64 * 5.).floor() as i64).rem_euclid(8) as usize
    );
    // Never on the folded tab, and never where the plate may not animate.
    assert_eq!(lit_now(false, Density::Expanded), None);
    assert_eq!(lit_now(true, Density::Tab), None);
}

/// The study's inks: stock `#e4e0d5` with 18% of the dye, ink `#15171a` with
/// 11%, the dye cable 14% of the dye into `#e33223`, the companion 22% of the
/// soft ink into `#2148c0` — and no dark-theme nudge (the study is not in the
/// Atlas's nudge list).
#[test]
fn the_inks_follow_the_volume_ink_model() {
    let dye = 0x00ED_4816;
    assert_eq!(paper(dye), palette::blend(patchbay::STUDY_PAPER, dye, 0.18));
    assert_eq!(ink(dye), palette::blend(patchbay::STUDY_INK, dye, 0.11));
    let theme = Theme::builtin("Default").expect("the default theme");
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
        dye_ink(reading),
        palette::blend(reading.mark, patchbay::STUDY_DYE, 0.14)
    );
    assert_eq!(
        companion_ink(reading),
        palette::blend(
            palette::blend(reading.mark, 0xffffff, 0.52),
            patchbay::STUDY_COMPANION,
            0.22
        )
    );
}

/// The stock field and the colour modes: the pale study plate in Full colour
/// and the mapped dye's pale ramp in Mono and Tinted.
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
    let full = stock(wash, ColorMode::Full, palette::Field::Pale);
    assert_eq!(full.ground, paper(wash.mark));
    let mono = stock(wash, ColorMode::Monochrome, palette::Field::Pale);
    assert_eq!(mono.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    let deep = stock(wash, ColorMode::Full, palette::Field::Deep);
    assert_eq!(deep.ground, wash.ground);
}

/// The art boxes: the whole plate inside its 1 px border expanded, and the
/// 26 px study box at the tab's leading inset.
#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = measure::Rect::new(10., 20., 382., 111.);
    let expanded = patchbay::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 380., 109.)
    );
    let tab = patchbay::tab_box(rect, patchbay::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + patchbay::TAB.inset,
            20. + (111. - patchbay::TAB.mark) / 2.,
            26.,
            26.
        )
    );
}

/// The bounded primitive proxy is the plate's own count: the stock, seven
/// guides, eighteen socket parts, eight lamp discs, eight lamp rims and the
/// tab's runs.
#[test]
fn the_primitive_bound_covers_the_plate() {
    assert_eq!(patchbay::MAX_PRIMITIVES, 1 + 7 + 18 + 8 + 8 + 1);
    // A circle's points are bounded and closed on themselves.
    let ring = circle_points(0., 0., 10.);
    assert_eq!(ring.len(), patchbay::CIRCLE_SAMPLES);
}
