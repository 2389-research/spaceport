// ABOUTME: Pins Contact Sheet (PRD §48): the 387 x 109 film plate, aperture, sun, terrain, trees, grain and tab.
// ABOUTME: Headless: helpers shared by the case, colour and painting tests; the geometry is the sheet's own.
use super::*;

use crate::identity::contactsheet;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::{Field, Reading, Wash};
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

/// One owner at treatment 23, with the owner's accepted slot and code.
pub(super) fn contactsheet_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(contactsheet::TREATMENT).unwrap())
}

/// The plate's material on the always-dark film field (Atlas `volumeInk`
/// `k = 22`: the stock `#211e20` is dark in both themes).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(contactsheet::stock(wash, mode)), field, theme)
}

/// Points pushed into a shape signature, bit for bit.
fn push_corners(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// A sheet rectangle pushed into a shape signature.
fn push_rect(values: &mut Vec<u32>, rect: (f32, f32, f32, f32)) {
    values.extend([
        rect.0.to_bits(),
        rect.1.to_bits(),
        rect.2.to_bits(),
        rect.3.to_bits(),
    ]);
}

/// One plate's geometry as plain bits: the sun, the terrain bands, the trees
/// and the tab's mountain, sun and knockout bands. Two fixtures that drew the
/// same landscape would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    match density {
        Density::Expanded => {
            let (x, y) = contactsheet::sun_centre(form, cut);
            values.extend([
                x.to_bits(),
                y.to_bits(),
                contactsheet::sun_radius(form, cut).to_bits(),
            ]);
            values.push(contactsheet::tree_count(form) as u32);
            for index in 0..contactsheet::tree_count(form) {
                push_corners(&mut values, &contactsheet::tree_points(index));
            }
            for band in 0..contactsheet::TERRAIN_BANDS {
                push_corners(&mut values, &contactsheet::terrain_points(form, band));
                values.push(contactsheet::terrain_share(band).to_bits());
            }
        }
        Density::Tab => {
            let (x, y, radius) = contactsheet::tab_sun(form, cut);
            values.extend([x.to_bits(), y.to_bits(), radius.to_bits()]);
            push_corners(&mut values, &contactsheet::tab_mountain(form));
            for index in 0..usize::from(contactsheet::clamped_cut(cut)) {
                push_rect(&mut values, contactsheet::tab_band(index));
            }
        }
    }
    values
}

#[test]
fn the_contactsheet_sheet_fixture_is_row_one_at_treatment_twenty_three() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 23 prints P = 21430 (PRD §48), so P = [2, 1, 4, 3, 0] and
    // R = 0 reads F = 2, C = 0, E = 2 with D = 2390451419.
    let treatment = Treatment::new(23).unwrap();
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
            detail: 2_390_451_419,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    // F = 2 is the sun at x = 72 with radius 9, C = 0 leaves y = 33 and draws
    // three trees.
    assert_eq!(contactsheet::sun_centre(2, 0), (72., 33.));
    assert_eq!(contactsheet::sun_radius(2, 0), 9.);
    assert_eq!(contactsheet::tree_count(2), 3);
}

#[test]
fn the_contactsheet_plate_pins_the_387_by_109_film_stock() {
    let expanded = contactsheet::EXPANDED;
    assert_eq!(expanded.width, 387.);
    assert_eq!(expanded.height, 109.);
    assert_eq!((expanded.narrowest, expanded.widest), (387., 387.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, contactsheet::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(contactsheet::V_PAD, 12.);
    assert_eq!(contactsheet::CANVAS_WIDTH, 387.);
    assert_eq!(contactsheet::CANVAS_HEIGHT, 109.);
    assert_eq!(contactsheet::PLATE_WIDTH, 387.);
    assert_eq!(contactsheet::PLATE_HEIGHT, 109.);
    // The Atlas draws the project at 30 px against the host at 16 px, 1.875
    // times the body.
    assert_eq!(contactsheet::PROJECT_SCALE, 1.875);
    assert!((contactsheet::PROJECT_SCALE - 30. / 16.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::ContactSheet.lead(), contactsheet::TEXT_LEAD);
    assert_eq!(Style::ContactSheet.trail(), contactsheet::TEXT_TRAIL);
    assert_eq!(Style::ContactSheet.pad(), contactsheet::V_PAD);
    assert_eq!(Style::ContactSheet.project_size(16.), 30.);
    assert_eq!(Style::ContactSheet.stub(), 0.);
    assert_eq!(
        Style::ContactSheet.metrics(Density::Expanded),
        contactsheet::EXPANDED
    );
    assert_eq!(Style::ContactSheet.metrics(Density::Tab), contactsheet::TAB);
}

#[test]
fn the_contactsheet_lead_and_trail_pin_the_room() {
    // The text column starts at 148, 13 px past the aperture's 135 right edge,
    // and keeps 12 px at its trailing edge: 387 − 148 − 12 = 227 px of room.
    assert_eq!(contactsheet::TEXT_LEAD, 148.);
    assert_eq!(contactsheet::TEXT_TRAIL, 12.);
    let aperture_right = contactsheet::APERTURE.0 + contactsheet::APERTURE.2;
    assert_eq!(aperture_right, 135.);
    assert!(aperture_right < contactsheet::TEXT_LEAD);
    assert_eq!(
        387. - contactsheet::TEXT_LEAD - contactsheet::TEXT_TRAIL,
        227.
    );
}

#[test]
fn the_folded_tab_keeps_the_landscape_box_and_scale() {
    let tab = contactsheet::TAB;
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
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::ContactSheet.metrics(Density::Tab), tab);
    // The Atlas's 28 × 28 mini canvas fills the 26 px art box at 26/28 units.
    assert_eq!(contactsheet::MINI_BOX, 28.);
    let u = tab.mark / contactsheet::MINI_BOX;
    assert!((u - 26. / 28.).abs() < 1e-6);
    assert_eq!(contactsheet::TAB_BACKDROP, (1., 3., 26., 22.));
    assert_eq!(contactsheet::TAB_SUN_ALTITUDES, [10., 15., 8., 11.]);
    assert_eq!(contactsheet::TAB_SUN_RADII, [3.5, 4., 6., 5.]);
    assert_eq!(contactsheet::TAB_BAND_TOP, 21.);
    assert_eq!(contactsheet::TAB_BAND_STEP, 4.);
    assert_eq!(contactsheet::TAB_BAND_HEIGHT, 2.3);
}

#[test]
fn the_tables_pin_the_sun_trees_and_terrain() {
    assert_eq!(contactsheet::SUN_RADII, [10., 14., 9., 7., 16.]);
    for form in 0..5u8 {
        assert_eq!(
            contactsheet::sun_centre(form, 0).0,
            30. + f32::from(form) * 21.
        );
        assert_eq!(contactsheet::sun_centre(form, 0).1, 33.);
        assert_eq!(contactsheet::tree_count(form), 1 + usize::from(form));
        // The terrain's frequency grows .84 per form with a .45 band step.
        let frequency = |band: usize| {
            1. + f32::from(form) * contactsheet::TERRAIN_FREQUENCY_STEP
                + band as f32 * contactsheet::TERRAIN_FREQUENCY_BAND_STEP
        };
        assert!((frequency(1) - 1.45 - f32::from(form) * 0.84).abs() < 1e-5);
        for band in 0..contactsheet::TERRAIN_BANDS {
            assert!(
                (contactsheet::terrain_share(band)
                    - (contactsheet::TERRAIN_COLOUR_BASE
                        + band as f32 * contactsheet::TERRAIN_COLOUR_STEP))
                    .abs()
                    < 1e-6
            );
        }
    }
    for cut in 0..4u8 {
        assert_eq!(
            contactsheet::sun_centre(0, cut).1,
            33. + f32::from(cut) * 4.
        );
        assert_eq!(
            contactsheet::sun_radius(0, cut),
            contactsheet::SUN_RADII[0] + f32::from(cut) * 2.
        );
    }
    assert_eq!(
        contactsheet::tree_points(0),
        [(14., 87.), (22., 54.), (30., 87.)]
    );
    assert_eq!(
        contactsheet::tree_points(1),
        [(39., 87.), (47., 63.), (55., 87.)]
    );
    // Every tree triangle stays inside the aperture.
    for form in 0..5u8 {
        for index in 0..contactsheet::tree_count(form) {
            for (x, y) in contactsheet::tree_points(index) {
                assert!((14. ..=135.).contains(&x), "form {form} tree {index}: {x}");
                assert!((18. ..=88.).contains(&y), "form {form} tree {index}: {y}");
            }
        }
    }
    // Every terrain point stays inside the aperture.
    for form in 0..5u8 {
        for band in 0..contactsheet::TERRAIN_BANDS {
            for (x, y) in contactsheet::terrain_points(form, band) {
                assert!((14. ..=135.).contains(&x), "form {form} band {band}: {x}");
                assert!((18. ..=88.).contains(&y), "form {form} band {band}: {y}");
            }
        }
    }
}

#[test]
fn adjacent_sun_locations_differ_across_the_five_forms() {
    // PRD §48: "Compare adjacent sun locations at 1×." The five centres step by
    // 21 units across the aperture and all their radii stay in the aperture.
    let x: Vec<f32> = (0..5u8)
        .map(|form| contactsheet::sun_centre(form, 0).0)
        .collect();
    assert_eq!(x, [30., 51., 72., 93., 114.]);
    for pair in x.windows(2) {
        assert!((pair[1] - pair[0]).abs() >= 21. - 1e-6);
    }
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let (cx, cy) = contactsheet::sun_centre(form, cut);
            let radius = contactsheet::sun_radius(form, cut);
            assert!(cx - radius >= 14. || cx + radius <= 135. + 1.);
            assert!(cy - radius >= 18. - 1.);
            assert!(cy + radius <= 88. + 1.);
        }
    }
}

#[test]
fn the_sprockets_grain_and_glint_pin_the_aperture() {
    assert_eq!(contactsheet::APERTURE, (14., 18., 121., 70.));
    assert_eq!(contactsheet::SPROCKET_COLUMNS, 21);
    assert_eq!(contactsheet::SPROCKET_ROWS, [5., 94.]);
    assert_eq!(contactsheet::sprocket_rect(0, 0), (6., 5., 11., 8.));
    assert_eq!(contactsheet::sprocket_rect(0, 20), (386., 5., 11., 8.));
    assert_eq!(contactsheet::sprocket_rect(1, 1), (25., 94., 11., 8.));
    // Every hole row is inside the plate's height; the last hole extends past
    // the plate's right edge and is clipped by the plate, as the Atlas clips it.
    for column in 0..contactsheet::SPROCKET_COLUMNS {
        let (x, y, _, h) = contactsheet::sprocket_rect(0, column);
        assert!((6. ..387.).contains(&x));
        assert!(y + h <= 109.);
        assert_eq!(contactsheet::sprocket_rect(1, column).1, 94.);
    }
    assert_eq!(contactsheet::GRAIN, 680);
    assert_eq!(contactsheet::GRAIN_LIGHT_ALPHA, 0x48);
    assert_eq!(contactsheet::GRAIN_DEEP_ALPHA, 0x44);
    assert_eq!(contactsheet::GLINT_WIDTH, 26.);
    assert_eq!(contactsheet::GLINT_HEIGHT, 71.);
    assert_eq!(contactsheet::glint_x(0.), -26.);
    assert_eq!(contactsheet::glint_x(1.), 15.);
    let period = contactsheet::GLINT_PERIOD / contactsheet::GLINT_RATE;
    assert!((contactsheet::glint_x(period) + 26.).abs() < 1e-4);
    assert!(contactsheet::glint(false, Density::Expanded).is_none());
    assert!(contactsheet::glint(true, Density::Tab).is_none());
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 387., 109.);
    let expanded = contactsheet::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 385., 107.)
    );
    let tab = contactsheet::tab_box(rect, contactsheet::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + contactsheet::TAB.inset,
            20. + (109. - contactsheet::TAB.mark) / 2.,
            26.,
            26.
        )
    );
}

#[test]
fn the_primitive_bound_covers_every_form_and_cut() {
    let mut most = 0;
    for form in 0..5 {
        for cut in 0..4 {
            let expanded = contactsheet::primitive_count(form, cut, Density::Expanded);
            let tab = contactsheet::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= contactsheet::MAX_PRIMITIVES, "form {form}");
            assert!(tab < expanded, "the tab paints less than the plate");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, contactsheet::MAX_PRIMITIVES);
    assert_eq!(contactsheet::MAX_PRIMITIVES, 735);
    assert_eq!(
        contactsheet::primitive_count(4, 3, Density::Expanded),
        contactsheet::MAX_PRIMITIVES
    );
    // Fixture 01: F = 2 draws three trees, so 730 + 3 bounded operations.
    assert_eq!(contactsheet::primitive_count(2, 0, Density::Expanded), 733);
    assert_eq!(contactsheet::primitive_count(2, 0, Density::Tab), 3);
    assert_eq!(contactsheet::primitive_count(2, 3, Density::Tab), 6);
}

#[test]
fn the_grain_is_fixed_by_the_detail_seed_and_bounded() {
    let detail = 2_390_451_419;
    let first = contactsheet::grain(detail);
    assert_eq!(first.len(), contactsheet::GRAIN);
    assert_eq!(first, contactsheet::grain(detail), "the grain is fixed");
    assert_ne!(
        first,
        contactsheet::grain(detail.wrapping_add(1)),
        "another detail seed moves the grain"
    );
    for (index, particle) in first.iter().enumerate() {
        assert!(
            (14. ..135.).contains(&particle.x),
            "particle {index}: x {}",
            particle.x
        );
        assert!(
            (18. ..88.).contains(&particle.y),
            "particle {index}: y {}",
            particle.y
        );
    }
    // The first particles pin the Atlas's x, y, coin call order.
    assert!((first[0].x - 81.21572).abs() < 0.001, "{}", first[0].x);
    assert!((first[0].y - 40.326717).abs() < 0.001, "{}", first[0].y);
    assert!(first[0].light);
    assert!((first[1].x - 96.39453).abs() < 0.001, "{}", first[1].x);
    assert!((first[1].y - 64.804085).abs() < 0.001, "{}", first[1].y);
    assert!(first[1].light);
    assert!(!first[2].light);
    assert_eq!(
        first.iter().filter(|particle| particle.light).count(),
        340,
        "the fixture's coin split"
    );
    assert_eq!(first.iter().filter(|particle| !particle.light).count(), 340);
    // Malformed seeds stay finite and inside the aperture.
    for detail in [0, 1, u32::MAX, 2_147_483_647] {
        let particles = contactsheet::grain(detail);
        assert_eq!(particles.len(), contactsheet::GRAIN);
        for particle in particles {
            assert!(particle.x.is_finite() && particle.y.is_finite());
            assert!((14. ..135.).contains(&particle.x));
            assert!((18. ..88.).contains(&particle.y));
        }
    }
}

#[test]
fn clamped_forms_and_cuts_keep_every_index_in_range() {
    assert_eq!(contactsheet::clamped_form(0), 0);
    assert_eq!(contactsheet::clamped_form(4), 4);
    assert_eq!(contactsheet::clamped_form(5), 0);
    assert_eq!(contactsheet::clamped_form(u8::MAX), 0);
    assert_eq!(contactsheet::clamped_cut(0), 0);
    assert_eq!(contactsheet::clamped_cut(3), 3);
    assert_eq!(contactsheet::clamped_cut(4), 0);
    // Out-of-range forms and cuts answer the first form's tables.
    assert_eq!(
        contactsheet::sun_centre(9, 9),
        contactsheet::sun_centre(0, 0)
    );
    assert_eq!(
        contactsheet::sun_radius(9, 9),
        contactsheet::sun_radius(0, 0)
    );
    assert_eq!(contactsheet::tree_count(9), contactsheet::tree_count(0));
    assert_eq!(contactsheet::tab_sun(9, 9), contactsheet::tab_sun(0, 0));
    assert_eq!(contactsheet::tab_mountain(9), contactsheet::tab_mountain(0));
    // Terrain bands and sprocket rows clamp to the last one.
    assert_eq!(
        contactsheet::terrain_points(0, 9),
        contactsheet::terrain_points(0, contactsheet::TERRAIN_BANDS - 1)
    );
    assert_eq!(
        contactsheet::sprocket_rect(9, 0),
        contactsheet::sprocket_rect(1, 0)
    );
}
