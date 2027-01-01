// ABOUTME: Pins Relief (PRD §33): the dark plate, the contour map, the cut scales, the fade and the ring.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::relief;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, commit};
use measure::{Inputs, Rect, place, visible_text};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::contrast::ratio;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
const TEXT_SIZE: f32 = 12.;

/// Seven-tenths of a character's size a character, ignoring bidi isolates.
fn advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * at
        * 0.6
}

/// The room of a pane that leaves `usable` with the preference starting at
/// `density`.
fn room(usable: Rect, density: Density) -> Inputs<'static> {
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
fn placed(identity: &state::Commit, density: Density) -> measure::Placement {
    place(identity, &room(Rect::new(0., 0., 1200., 720.), density))
        .unwrap_or_else(|| panic!("{density:?} fits a 1200 × 720 pane"))
}

/// The roles of `display.line`, in painting order.
fn roles(display: &Display) -> Vec<Role> {
    display.line.iter().map(|part| part.role).collect()
}

/// The text that states `role` in `display`.
fn text(display: &Display, role: Role) -> Option<&str> {
    display
        .line
        .iter()
        .find(|part| part.role == role)
        .map(|part| part.text.as_str())
}

/// One owner at treatment 08, with the owner's accepted slot and code.
fn relief_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ")).at_treatment(Treatment::new(8).unwrap())
}

/// The plate's material on the deep field Relief keeps (PRD §33).
fn reading_of(dye: u8, mode: ColorMode, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, Tint::Theme, theme.primary()).expect("a dye");
    Reading::of(Some(wash), field, theme)
}

/// The bounding box `(left, top, right, bottom)` of a shape.
fn bounds(points: &[(f32, f32)]) -> (f32, f32, f32, f32) {
    let left = points.iter().map(|p| p.0).fold(f32::MAX, f32::min);
    let right = points.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let top = points.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let bottom = points.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    (left, top, right, bottom)
}

#[test]
fn the_relief_sheet_fixture_is_row_one_at_treatment_eight() {
    let fixture = &fixtures::FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 08 prints P = 42130 (PRD §11 table, §33): [4, 2, 1, 3, 0],
    // and R = 0 reads F = 4, C = 0, E = 4 with D = 1668742996.
    let treatment = Treatment::new(8).unwrap();
    assert_eq!(permutation::permutation(treatment), [4, 2, 1, 3, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "42130");
    let inputs = permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_668_742_996,
            dye: 0,
            form: 4,
            index: 4,
        }
    );
}

#[test]
fn the_relief_plate_pins_the_400_by_116_dark_plate() {
    let expanded = relief::EXPANDED;
    assert_eq!(expanded.width, 400.);
    assert_eq!(expanded.height, 116.);
    assert_eq!(expanded.narrowest, 400.);
    assert_eq!(expanded.widest, 400.);
    assert_eq!(expanded.corners_left, 3.);
    assert_eq!(expanded.corners_right, 3.);
    assert_eq!(expanded.corners_bottom_right, 3.);
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, relief::TEXT_LEAD);
    assert_eq!(relief::TEXT_LEAD, 20.);
    assert_eq!(relief::TEXT_TRAIL, 12.);
    assert_eq!(relief::V_PAD, 12.);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(relief::CANVAS_WIDTH, 380.);
    assert_eq!(relief::CANVAS_HEIGHT, 108.);
    assert_eq!(relief::PLATE_WIDTH, 400.);
    assert_eq!(relief::PLATE_HEIGHT, 116.);
    assert_eq!(relief::PROJECT_SCALE, 2.16);
}

#[test]
fn relief_is_style_eight_and_keeps_its_own_lead_trail_and_pad() {
    assert_eq!(Style::of(Treatment::new(8).unwrap()), Style::Relief);
    assert_eq!(Style::of(Treatment::new(7).unwrap()), Style::Punchcard);
    assert_eq!(Style::of(Treatment::new(9).unwrap()), Style::Departures);
    assert_eq!(Style::of(Treatment::new(10).unwrap()), Style::Waterfall);
    assert_eq!(Style::of(Treatment::new(11).unwrap()), Style::ExLibris);
    assert_eq!(Style::of(Treatment::new(12).unwrap()), Style::Gridline);
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(21).unwrap()), Style::Interchange);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(Style::Relief.metrics(Density::Expanded), relief::EXPANDED);
    assert_eq!(Style::Relief.stub(), 0.);
    assert_eq!(Style::Relief.project_size(16.), 16. * 2.16);
    assert_eq!(Style::Relief.lead(), relief::TEXT_LEAD);
    assert_eq!(Style::Relief.trail(), relief::TEXT_TRAIL);
    assert_eq!(Style::Relief.pad(), relief::V_PAD);
}

#[test]
fn the_folded_tab_keeps_the_sheet_corners_and_the_twenty_three_px_map_box() {
    let tab = relief::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 23., 7.));
    assert_eq!(Style::Relief.metrics(Density::Tab), relief::TAB);
    let frame = relief::Frame::tab(tab);
    assert_eq!(frame.ux, 0.22);
    assert_eq!(frame.uy, 0.22);
    let (x, y) = frame.point(relief::SUMMIT.0, relief::SUMMIT.1);
    assert!((x - 13.64).abs() < 0.01, "{x}");
    assert!((y - 12.76).abs() < 0.01, "{y}");
}

#[test]
fn the_map_lands_on_the_plate_frame_where_the_sheet_stretches_it() {
    let frame = relief::Frame::expanded(Rect::new(0., 0., 400., 116.));
    assert!((frame.ux - 400. / 380.).abs() < 1e-6);
    assert!((frame.uy - 116. / 108.).abs() < 1e-6);
    let (x, y) = frame.point(relief::CANVAS_WIDTH, relief::CANVAS_HEIGHT);
    assert!((x - 400.).abs() < 1e-3, "{x}");
    assert!((y - 116.).abs() < 1e-3, "{y}");
    // A plate grown for larger text keeps the sheet's vertical scale.
    let tall = relief::Frame::expanded(Rect::new(0., 0., 400., 160.));
    assert!((tall.uy - 116. / 108.).abs() < 1e-6);
}

#[test]
fn the_map_draws_twenty_one_nested_contours_of_a_hundred_and_sixteen_points() {
    let map = relief::contours(0, 0);
    assert_eq!(map.len(), relief::CONTOURS);
    assert_eq!(relief::CONTOURS, 21);
    for contour in &map {
        assert_eq!(contour.len(), relief::CONTOUR_SAMPLES);
        assert_eq!(relief::CONTOUR_SAMPLES, 116);
    }
    // At angle zero the first contour sits at 6 + 0.6 × (0 + cos(0) + 0) = 6.6.
    assert!((relief::radius(0, 0, 0.) - 6.6).abs() < 1e-4);
    assert!((relief::radius(1, 0, 0.) - (6. + 0.6 * 1.0_f32.cos())).abs() < 1e-4);
    // F sets 2 + F lobes.
    assert_eq!(relief::lobes(0), 2.);
    assert_eq!(relief::lobes(4), 6.);
    // The y axis is squashed to 78%.
    let first = &map[0];
    let (left, top, right, bottom) = bounds(first);
    let half_width = (right - left) / 2.;
    let half_height = (bottom - top) / 2.;
    assert!(
        (half_height / half_width - 0.78).abs() < 0.06,
        "{} over {}",
        half_height,
        half_width
    );
}

#[test]
fn the_cut_scales_the_map_about_the_summit_and_fills_it_only_for_three() {
    assert_eq!(relief::scale(0), (1., 1.));
    assert_eq!(relief::scale(1), (0.56, 1.));
    assert_eq!(relief::scale(2), (1., 0.56));
    assert_eq!(relief::scale(3), (0.82, 0.82));
    let wide = relief::contour(0, 0, 3);
    let narrow = relief::contour(0, 1, 3);
    let (wa, _, wb, _) = bounds(&wide);
    let (na, _, nb, _) = bounds(&narrow);
    let (wide_half, narrow_half) = ((wb - wa) / 2., (nb - na) / 2.);
    assert!(
        (narrow_half / wide_half - 0.56).abs() < 0.02,
        "{narrow_half} over {wide_half}"
    );
    // The summit itself never moves.
    assert!(
        narrow
            .iter()
            .all(|&(x, _)| (x - relief::SUMMIT.0).abs() <= 100.)
    );
    assert!(!relief::filled(0));
    assert!(relief::filled(3));
    assert!(relief::summit_fill(0).is_none());
    // The summit fill sits under the cut's own scale: 31 × 0.82 = 25.42.
    let fill = relief::summit_fill(3).expect("C = 3 fills the summit");
    let (left, _, right, _) = bounds(&fill);
    let half = (right - left) / 2.;
    assert!((half - relief::SUMMIT_FILL * 0.82).abs() < 0.2, "{half}");
    // Past the sheet's four cuts and five forms the first is read.
    assert_eq!(relief::clamped_cut(4), 0);
    assert_eq!(relief::clamped_form(5), 0);
}

#[test]
fn every_fifth_contour_is_the_second_ink_and_the_rest_a_blend() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, &theme);
    assert_eq!(relief::contour_ink(0, reading), (reading.contour, u8::MAX));
    assert_eq!(relief::contour_ink(5, reading), (reading.contour, u8::MAX));
    assert_eq!(
        relief::contour_ink(1, reading),
        (
            palette::blend(reading.mark, reading.contour, 0.4),
            relief::CONTOUR_ALPHA
        )
    );
    assert_eq!(relief::CONTOUR_ALPHA, 0xcc);
    assert_ne!(relief::contour_ink(1, reading).0, reading.contour);
    // The dark plate: the ground is the dye mixed into black, and the plate
    // keeps the reading's own text on it.
    assert!(ratio(reading.ground, 0x000000) < 3.);
    assert!(ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST);
}

#[test]
fn the_fade_runs_from_fifty_four_to_sixty_six_percent_in_bands() {
    assert_eq!(relief::fade(0.), 0.);
    assert_eq!(relief::fade(relief::MAP_LEFT), 0.);
    assert!(relief::fade(relief::CANVAS_WIDTH * relief::FADE_TO) == 1.);
    assert_eq!(relief::fade(relief::CANVAS_WIDTH), 1.);
    let middle = relief::fade((relief::MAP_LEFT + relief::CANVAS_WIDTH * relief::FADE_TO) / 2.);
    assert!((middle - 0.5).abs() < 0.08, "{middle}");
    // Eight bands: every value is a multiple of 1/8 between 0 and 1.
    for step in 0..=32 {
        let x = relief::CANVAS_WIDTH * step as f32 / 32.;
        let value = relief::fade(x) * 8.;
        assert!((value - value.round()).abs() < 1e-4, "{x}: {value}");
    }
    // The fade is monotone.
    let mut last = 0.;
    for step in 0..=64 {
        let x = relief::CANVAS_WIDTH * step as f32 / 64.;
        let value = relief::fade(x);
        assert!(value >= last, "{x}");
        last = value;
    }
}

#[test]
fn the_ring_pulses_around_the_summit_and_stands_still_without_motion() {
    let at_rest = relief::ring(0.);
    let (left, top, right, bottom) = bounds(&at_rest);
    let radius = ((right - left) / 2. + (bottom - top) / 2.) / 2.;
    assert!((radius - relief::RING_BASE).abs() < 0.2, "{radius}");
    let peak = relief::ring(std::f32::consts::FRAC_PI_2);
    let (left, _, right, _) = bounds(&peak);
    assert!(((right - left) / 2. - (relief::RING_BASE + relief::RING_SWING)).abs() < 0.2);
    // The bore is a fixed 3-unit disk at the summit.
    let bore = relief::bore();
    let (left, _, right, _) = bounds(&bore);
    assert!(((right - left) / 2. - relief::BORE).abs() < 0.2);
    // Phase advances at 1.6 rad/s, wraps into one turn, and freezes at zero.
    assert_eq!(relief::phase_at(0.), 0.);
    assert!((relief::phase_at(1.) - 1.6).abs() < 1e-5);
    assert!((0. ..std::f32::consts::TAU).contains(&relief::phase_at(1000.)));
    assert_eq!(relief::phase(false), 0.);
}

#[test]
fn the_ridge_ticks_are_eighteen_on_a_nine_unit_pitch() {
    let ticks = relief::ticks();
    assert_eq!(ticks.len(), 18);
    for (index, (x, width, height)) in ticks.iter().enumerate() {
        assert!((*x - (relief::TICK_START + index as f32 * relief::TICK_PITCH)).abs() < 1e-4);
        assert_eq!(*width, 1.);
        assert_eq!(*height, if index.is_multiple_of(4) { 6. } else { 3. });
    }
}

#[test]
fn the_folded_tab_draws_three_contours_of_radii_14_30_and_46() {
    let mini = relief::mini_contours(0, 0);
    assert_eq!(mini.len(), 3);
    for (index, contour) in mini.iter().enumerate() {
        assert_eq!(contour.len(), relief::MINI_SAMPLES);
        let (left, top, right, bottom) = bounds(contour);
        let reach = [14., 30., 46.][index] * (1. + 0.24);
        let half = ((right - left) / 2.).max((bottom - top) / 2.);
        assert!(half <= reach + 1., "{index}: {half} over {reach}");
        assert!(half > 0.6 * reach, "{index}: {half} under {reach}");
    }
    // The tab keeps the cut scale and the summit fill, and the Atlas's mini
    // loop draws its rings round: no 0.78 squash.
    assert_eq!(relief::mini_contours(0, 3).len(), 3);
    // For F = 0 the radius is ring × (1 + 0.24 cos(2θ)): at θ = 0 that is
    // 1.24 × ring across, and at θ = π/2 it is 0.76 × ring down. A 0.78 y
    // squash would put the height at 0.59 × ring.
    let (left, top, right, bottom) = bounds(&mini[1]);
    let (half_w, half_h) = ((right - left) / 2., (bottom - top) / 2.);
    assert!((half_w - 30. * 1.24).abs() < 1., "{half_w}");
    assert!((half_h - 30. * 0.76).abs() < 1., "{half_h}");
}

#[test]
fn the_relief_placements_pin_the_plate_the_lead_and_the_map_box() {
    let identity = relief_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 400.);
    assert_eq!(expanded.rect.height(), 116.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The words have 368 px beside the 20 px lead and the 12 px trail.
    assert_eq!(
        expanded.rect.width() - relief::TEXT_LEAD - relief::TEXT_TRAIL,
        368.
    );
    assert_eq!(expanded.mask, relief::map_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + 1.);
    assert_eq!(expanded.mask.top, expanded.rect.top + 1.);
    assert_eq!(
        (expanded.mask.width(), expanded.mask.height()),
        (398., 114.)
    );
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32.);
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, relief::tab_map_box(tab.rect, relief::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!((tab.mask.width() - 23.).abs() < 1e-4);
    assert!((tab.mask.height() - 22.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn relief_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = relief_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(
        roles(&expanded.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded.display, Role::Host), Some("tinyboi"));
    assert_eq!(text(&expanded.display, Role::Code), Some("KJ"));
    assert_eq!(expanded.display.stub, None);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.display.stub, None);
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_reliefs() {
    let treatment = Treatment::new(8).unwrap();
    let mut shapes = std::collections::BTreeSet::new();
    let mut maps = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in fixtures::FIXTURES.iter().enumerate() {
        let inputs =
            permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(index));
        shapes.insert((inputs.form, inputs.cut));
        let drawn = relief::contours(inputs.form, inputs.cut);
        let signature: Vec<u32> = drawn
            .iter()
            .flat_map(|contour| {
                let first = contour[0];
                let tenth = contour[10];
                [
                    first.0.to_bits(),
                    first.1.to_bits(),
                    tenth.0.to_bits(),
                    tenth.1.to_bits(),
                ]
            })
            .collect();
        maps.insert(signature);
        let reading = reading_of(fixture.dye, ColorMode::Full, &theme);
        inks.insert((
            relief::contour_ink(0, reading).0,
            relief::contour_ink(1, reading).0,
        ));
    }
    assert_eq!(shapes.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(maps.len(), 20, "the fixtures repeat a map");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
}

#[test]
fn the_relief_map_stays_on_the_physical_right_under_rtl() {
    let identity = relief_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The map is the plate's own canvas in both directions: its left edge is
    // the plate's left edge (PRD §33).
    assert_eq!(ltr.mask.left, ltr.rect.left + 1.);
    assert_eq!(rtl.mask.left, rtl.rect.left + 1.);
}

#[test]
fn relief_grows_its_plate_at_two_hundred_percent_text() {
    let identity = relief_identity("Sidebar rewrite");
    let inputs = Inputs {
        text_size: TEXT_SIZE * 2.,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let big = place(&identity, &inputs).expect("the plate fits at 200% text");
    assert_eq!(big.rect.width(), 400.);
    assert!(big.rect.height() >= 116.);
    assert_eq!(big.mask, relief::map_box(big.rect));
}

#[test]
fn an_empty_workspace_keeps_the_relief_plate_and_words_with_no_map() {
    let treatment = Treatment::new(8).unwrap();
    let mut identity = relief_identity("Sidebar rewrite");
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    assert!(identity.art.inputs.is_none());
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert!(expanded.stub.is_none());
    assert_eq!(
        roles(&expanded),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 400.);
    assert_eq!(placed.rect.height(), 116.);
    assert_eq!(placed.mask, relief::map_box(placed.rect));
    let words = visible_text(&placed);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
}
