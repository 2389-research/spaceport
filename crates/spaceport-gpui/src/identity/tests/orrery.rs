// ABOUTME: Pins Orrery (PRD §28): the plate, the globe, the rings, the moons and the satellite.
// ABOUTME: Headless: the placements are the measure step's and the raster is the sheet's formula.
use super::*;

use crate::identity::orrery;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use palette::{DYES, Field, Reading, Wash};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};
use std::sync::Arc;

/// The size every part of a display list is shaped at in these tests.
const TEXT_SIZE: f32 = 12.;

/// What the sheet's folded tab prints: a 32 px box, the ring stride and the
/// globe's radius in `C`'s order.
const STRIDE_COUNTS: [usize; 5] = [2, 6, 3, 12, 4];

/// Seven-tenths of a character's size a character, ignoring bidi isolates,
/// which carry no width in the model's advance.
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

/// One owner at treatment 03, with the owner's accepted slot and code.
fn orrery_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ")).at_treatment(Treatment::new(3).unwrap())
}

/// The plate's material for one dye on the deep field Orrery always draws on.
fn deep(dye: u8, mode: ColorMode, theme: &Theme) -> Reading {
    let wash = Wash::of(dye, mode, Field::Deep, Tint::Theme, theme.primary()).expect("a dye");
    Reading::of(Some(wash), Field::Deep, theme)
}

#[test]
fn the_orrery_sheet_fixture_is_row_one_at_treatment_three() {
    let fixture = &fixtures::FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 03 prints P = [3, 2, 4, 1, 0], so R = 0 reads F = 3, C = 0,
    // E = 3 and D = 1441777707 (PRD §28).
    let treatment = Treatment::new(3).unwrap();
    assert_eq!(permutation::permutation(treatment), [3, 2, 4, 1, 0]);
    let inputs = permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_441_777_707,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
}

#[test]
fn the_orrery_plate_pins_the_381_by_118_dark_sky() {
    let expanded = orrery::EXPANDED;
    assert_eq!(expanded.width, 381.);
    assert_eq!(expanded.height, 118.);
    assert_eq!(expanded.narrowest, 381.);
    assert_eq!(expanded.widest, 381.);
    // A 67 px nose and 10 px trailing corners, a 7 px gap, and no mark beside
    // the text: the art zone is the plate's lead.
    assert_eq!((expanded.corners_left, expanded.corners_right), (67., 10.));
    assert_eq!(expanded.corners_bottom_right, 10.);
    assert_eq!(expanded.gap, 7.);
    assert_eq!(expanded.inset, orrery::TEXT_LEAD);
    assert_eq!(orrery::TEXT_LEAD, 143.);
    assert_eq!(orrery::TEXT_TRAIL, 12.);
    assert_eq!(orrery::V_PAD, 12.);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    // Treatment 03 is Orrery, and no other treatment this test names is.
    assert_eq!(Style::of(Treatment::new(3).unwrap()), Style::Orrery);
    assert_eq!(Style::Orrery.metrics(Density::Expanded), orrery::EXPANDED);
    assert_eq!(Style::Orrery.stub(), 0.);
    assert_eq!(Style::Orrery.project_size(16.), 32.);
}

#[test]
fn the_folded_tab_keeps_the_28_px_orb_and_the_nose_corners() {
    // The folded tab keeps Callsign's tab with the 28 px orb in the mark's
    // place and the art zone's own corner radii.
    let tab = orrery::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.inset, 6.);
    assert_eq!((tab.mark, tab.mark_gap), (28., 6.));
    assert_eq!((tab.corners_left, tab.corners_right), (20., 5.));
    assert_eq!(tab.corners_bottom_right, 5.);
    assert_eq!(Style::Orrery.metrics(Density::Tab), orrery::TAB);
    assert_eq!(Style::Orrery.lead(), orrery::TEXT_LEAD);
    assert_eq!(Style::Orrery.trail(), orrery::TEXT_TRAIL);
    assert_eq!(Style::Orrery.pad(), orrery::V_PAD);
}

#[test]
fn the_sheet_tables_pin_the_orb_the_moons_and_the_satellite() {
    assert_eq!(orrery::ORB_X, 0.18);
    assert_eq!(orrery::EXPANDED.height / 2., 59.);
    assert_eq!(orrery::RADII, [36., 26., 40., 23.]);
    assert_eq!(orrery::TILTS, [-0.16, 1.23, -0.88, -1.49, 0.62]);
    assert_eq!(orrery::STRIDES, [6, 2, 4, 1, 3]);
    assert_eq!(orrery::MOONS, [-1.25, 2.14, -2.22]);
    assert_eq!((orrery::MOON_ORBIT, orrery::MOON_RADIUS), (50., 9.));
    assert_eq!(orrery::RING_COUNT, 12);
    assert_eq!(
        (
            orrery::SATELLITE_RX,
            orrery::SATELLITE_START,
            orrery::SATELLITE_RATE
        ),
        (64., 0.85, 0.74)
    );
    assert_eq!((orrery::STARS, orrery::STAR_LEAD), (114, 138.));
    // A star in the rounded nose or a trailing corner is outside the plate the
    // way the plate's own rounding clips it; the body of the plate is inside.
    assert!(!orrery::inside_plate(4., 4., 381., 118.));
    assert!(!orrery::inside_plate(380., 117., 381., 118.));
    assert!(orrery::inside_plate(143., 59., 381., 118.));
    assert!(orrery::inside_plate(40., 40., 381., 118.));
}

#[test]
fn the_rings_follow_the_tilt_the_stride_and_the_stroke_the_sheet_states() {
    for form in 0..5u8 {
        let expanded = orrery::rings(form, Density::Expanded);
        let tab = orrery::rings(form, Density::Tab);
        assert_eq!(expanded.len(), STRIDE_COUNTS[usize::from(form)], "F={form}");
        assert_eq!(
            tab.len(),
            expanded.len(),
            "F={form}: the tab keeps the stride"
        );
        let stride = usize::from(orrery::stride(form));
        let flat = 0.19 + 0.018 * f32::from(form);
        let kept: Vec<usize> = (0..orrery::RING_COUNT)
            .filter(|j| j % stride == 0)
            .collect();
        for (ring, j) in expanded.iter().zip(kept) {
            assert!((ring.rx - (45. + j as f32 * 1.48)).abs() < 1e-4, "F={form}");
            assert!((ring.ry - ring.rx * flat).abs() < 1e-4, "F={form}");
            assert_eq!(ring.slot, (j % 4) as u8, "F={form}");
            let stroke = if j == 8 { 1.45 } else { 1.05 };
            assert_eq!(ring.width, stroke, "F={form} j={j}");
        }
        // The folded tab thickens every ring, however few the stride keeps.
        for ring in &tab {
            assert_eq!(ring.width, orrery::RING_STROKE_TAB, "F={form}");
        }
    }
    // The fixture's own form: the steepest tilt keeps every one of the twelve
    // ellipses, and the ninth is the heavier one.
    let drawn = orrery::rings(3, Density::Expanded);
    assert_eq!(drawn.len(), 12);
    assert_eq!(drawn[8].width, 1.45);
    assert_eq!(orrery::tilt(3), -1.49);
}

#[test]
fn the_globe_radius_and_the_moons_follow_the_cut_and_stay_on_the_plate() {
    let area = Rect::new(0., 0., 381., 118.);
    let frame = orrery::Frame::expanded(area);
    assert!((frame.x - 381. * 0.18).abs() < 1e-4);
    assert_eq!(frame.y, 59.);
    assert_eq!(frame.unit, 1.);
    for cut in 0..4u8 {
        assert_eq!(orrery::globe_radius(cut), orrery::RADII[usize::from(cut)]);
        let box_ = orrery::orb_box(area, cut);
        let radius = orrery::RADII[usize::from(cut)];
        assert_eq!(box_.width(), radius * 2., "cut {cut}");
        assert_eq!(box_.height(), radius * 2., "cut {cut}");
        assert!((box_.left - (frame.x - radius)).abs() < 1e-4, "cut {cut}");
        assert!((box_.top - (59. - radius)).abs() < 1e-4, "cut {cut}");
    }
    // A plate grown for larger text keeps the orb centred vertically on it, and
    // its box follows.
    let tall = Rect::new(0., 0., 381., 133.86);
    assert!((orrery::Frame::expanded(tall).y - tall.height() / 2.).abs() < 1e-3);
    assert!((orrery::orb_box(tall, 1).top - (tall.height() / 2. - 26.)).abs() < 1e-3);
    // The moons sit on the 50 px ring at the sheet's own angles, turned by the
    // tilt with the rings and kept inside the plate.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let drawn = orrery::moons(frame, form, cut);
            assert_eq!(drawn.len(), usize::from(cut), "F={form} C={cut}");
            for (index, (x, y)) in drawn.iter().enumerate() {
                let angle = orrery::MOONS[index];
                let (sin, cos) = orrery::tilt(form).sin_cos();
                let (lx, ly) = (50. * angle.cos(), 50. * angle.sin());
                let want = (
                    (frame.x + lx * cos - ly * sin).clamp(9., 381. - 9.),
                    (frame.y + lx * sin + ly * cos).clamp(9., 118. - 9.),
                );
                assert!((x - want.0).abs() < 1e-3, "F={form} C={cut} moon {index}");
                assert!((y - want.1).abs() < 1e-3, "F={form} C={cut} moon {index}");
                assert!(
                    (9. ..=372.).contains(x) && (9. ..=109.).contains(y),
                    "F={form} C={cut}: the moon lands at ({x}, {y})"
                );
            }
        }
    }
    // The sheet names three moon angles, so no cut draws a fourth.
    assert_eq!(orrery::moons(frame, 0, 4).len(), 3);
    assert_eq!(orrery::MOONS.len(), 3, "C gives at most three moons");
}

#[test]
fn the_orrery_placements_pin_the_sky_the_lead_and_the_orb_box() {
    let identity = orrery_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 381.);
    assert_eq!(expanded.rect.height(), 118.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The words have 226 px beside the 143 px art zone and the 12 px trail.
    assert_eq!(
        expanded.rect.width() - orrery::TEXT_LEAD - orrery::TEXT_TRAIL,
        226.
    );
    // The mask is the globe's own disc, centred at 18% of the plate's width and
    // 59 px down, clear of the text.
    let cut = identity.art.inputs.map_or(0, |inputs| inputs.cut).min(3);
    let radius = orrery::RADII[usize::from(cut)];
    assert_eq!(expanded.mask.width(), radius * 2.);
    assert_eq!(expanded.mask.height(), radius * 2.);
    assert!((expanded.mask.left - (expanded.rect.left + 381. * 0.18 - radius)).abs() < 1e-3);
    assert!((expanded.mask.top - (expanded.rect.top + 59. - radius)).abs() < 1e-3);
    assert!(
        expanded.mask.right <= expanded.rect.left + orrery::TEXT_LEAD,
        "the orb stays in the art zone"
    );
    // The folded tab keeps the 28 px orb at the leading inset, inside the plate.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.width(), 28.);
    assert_eq!(tab.mask.height(), 28.);
    assert_eq!(tab.mask.left, tab.rect.left + 6.);
    assert!((tab.mask.top - (tab.rect.top + (tab.rect.height() - 28.) / 2.)).abs() < 1e-3);
    assert!(tab.mask.right <= tab.rect.right);
    assert_eq!(tab.rect.height(), 32.);
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
}

#[test]
fn orrery_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = orrery_identity("Sidebar rewrite");
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert_eq!(expanded.project.as_deref(), Some("Sidebar rewrite"));
    assert!(expanded.stub.is_none(), "Orrery has no stub");
    assert_eq!(
        roles(&expanded),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded, Role::Ordinal), Some("#1"));
    let tab = Display::of(&identity, Density::Tab, false);
    assert!(tab.stub.is_none());
    assert_eq!(
        roles(&tab),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&tab, Role::Ordinal), Some("#1"));
    // The same owner at Callsign composes exactly this list.
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(
        roles(&Display::of(&callsign, Density::Expanded, false)),
        roles(&expanded)
    );
}

#[test]
fn orrery_elides_the_project_to_the_226_px_its_art_zone_leaves() {
    // 15 characters at 24 px's 0.6 advance are 216 px: inside the room. 16 are
    // 230.4 px: past it, so the line is cut rather than drawn into the art.
    let whole = "abcdefghijklmno";
    assert_eq!(whole.chars().count(), 15);
    let identity = orrery_identity(whole);
    let kept = placed(&identity, Density::Expanded);
    assert_eq!(kept.display.project.as_deref(), Some(whole));
    let longer = orrery_identity("abcdefghijklmnop");
    let cut = placed(&longer, Density::Expanded);
    let project = cut.display.project.as_deref().unwrap_or_default();
    assert!(project.chars().count() < 16, "{project:?}");
    assert!(project.contains('\u{2026}'), "{project:?}");
    assert_eq!(cut.rect.width(), 381.);
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_orreries() {
    let treatment = Treatment::new(3).unwrap();
    let mut shapes = std::collections::BTreeSet::new();
    let mut details = std::collections::BTreeSet::new();
    let mut drawings = std::collections::BTreeSet::new();
    let mut ramps = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in fixtures::FIXTURES.iter().enumerate() {
        let inputs =
            permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(index));
        shapes.insert((inputs.form, inputs.cut));
        details.insert(inputs.detail);
        // The whole drawing without its noise: the tilt, the stride, the
        // globe's radius and the moons all follow (F, C).
        drawings.insert((
            orrery::tilt(inputs.form).to_bits(),
            orrery::stride(inputs.form),
            orrery::globe_radius(inputs.cut).to_bits(),
            usize::from(inputs.cut),
        ));
        let reading = deep(fixture.dye, ColorMode::Full, &theme);
        ramps.insert(orrery::bands(reading));
        // The star field and the sphere's surface are seeded by D alone: two
        // fixtures never share the first star or the first noise value.
        let stars = orrery::stars(inputs.detail, 381., 118.);
        assert_eq!(stars.len(), orrery::STARS);
        assert!(stars.iter().all(|star| star.x < 381. && star.y < 118.));
        let mut seed = orrery::Seed::of(inputs.detail);
        let first = seed.next();
        assert!((0. ..=1.).contains(&first));
    }
    assert_eq!(shapes.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(details.len(), 20, "the fixtures repeat a D");
    assert_eq!(drawings.len(), 20, "the fixtures repeat a drawing");
    assert_eq!(ramps.len(), 20, "the fixtures repeat a band ramp");
    // The star field is the same seed read differently: two fixtures dim
    // different stars.
    let left = orrery::stars(
        permutation::Inputs::of(
            fixtures::SCOPE,
            fixtures::FIXTURES[0].id,
            treatment,
            expected(0),
        )
        .detail,
        381.,
        118.,
    );
    let right = orrery::stars(
        permutation::Inputs::of(
            fixtures::SCOPE,
            fixtures::FIXTURES[1].id,
            treatment,
            expected(1),
        )
        .detail,
        381.,
        118.,
    );
    assert_ne!(left, right);
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_orrery() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    let treatment = Treatment::new(3).unwrap();
    let orrery = callsign.at_treatment(treatment);
    assert_eq!(orrery.owner, callsign.owner);
    assert_eq!(orrery.slot, callsign.slot);
    assert_eq!(orrery.suffix, callsign.suffix);
    assert_eq!(orrery.label, callsign.label);
    assert_eq!(orrery.art.treatment, treatment);
    assert_eq!(orrery.art.hash, callsign.art.hash);
    let inputs = orrery.art.inputs.expect("the fixture holds a slot");
    assert_eq!((inputs.form, inputs.cut, inputs.index), (3, 0, 3));
    assert_eq!(inputs.detail, 1_441_777_707);
    // The Waybill art is a different reading of the same slot.
    let waybill = callsign.at_treatment(Treatment::new(2).unwrap());
    assert_ne!(waybill.art.inputs, orrery.art.inputs);
    // Going back to Callsign restores the commit exactly, and nothing moved.
    assert_eq!(orrery.at_treatment(Treatment::CALLSIGN), callsign);
}

#[test]
fn orrery_colours_hold_their_contrast_in_every_mode_on_both_themes() {
    // The plate is dark whichever theme the window is in (PRD §28), so both a
    // dark and a light theme read the deep field's material.
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
    // One dark theme and one light one: Orrery reads the same deep field in
    // both, so neither field changes the material it asks for.
    let fields: Vec<Field> = themes
        .iter()
        .map(|theme| Field::of(luminance(theme.foreground) > luminance(theme.background)))
        .collect();
    assert_ne!(fields[0], fields[1], "one dark theme and one light one");
    for theme in themes {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for dye in 0..20u8 {
                let reading = deep(dye, mode, &theme);
                let label = format!("{mode:?} dye {dye}");
                assert!(
                    ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
                    "{label}: text on the sky"
                );
                assert!(
                    ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
                    "{label}: muted text on the sky"
                );
                assert!(
                    ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{label}: the dye on the sky"
                );
                assert!(
                    ratio(reading.mark, reading.stock) >= palette::GRAPHIC_CONTRAST,
                    "{label}: the dye on the shadow"
                );
                // The plate's edge is the boundary between the dark sky and
                // the surface behind it. A dark plate on a pale page cannot
                // answer 3:1 on both sides, so the edge answers the page it
                // is drawn against; on a dark page it answers the sky too.
                assert!(
                    ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
                        || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
                    "{label}: the soft ink lines neither the sky nor the page"
                );
                if luminance(theme.background) < luminance(theme.foreground) {
                    assert!(
                        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the soft ink on the sky"
                    );
                }
                assert!(
                    ratio(reading.contour, reading.stock) >= palette::GRAPHIC_CONTRAST,
                    "{label}: the second ink on the shadow"
                );
                // The seven stops are the sheet's own ramp read off that
                // material: the shadow, the sky's dark, the dye and the lit
                // limb stay in that order.
                let bands = orrery::bands(reading);
                assert_eq!(bands[1], reading.stock);
                assert_eq!(bands[3], reading.mark);
                assert_eq!(bands[4], reading.edge);
                assert_eq!(bands[6], 0xffffff);
                assert!(palette::tone(bands[0]) <= palette::tone(bands[1]));
                assert!(palette::tone(bands[4]) <= palette::tone(bands[5]));
                assert!(palette::tone(bands[5]) <= palette::tone(bands[6]));
                assert!(
                    palette::tone(bands[1]) < palette::tone(bands[6]),
                    "{label}: the ramp rises from the shadow to the lit limb"
                );
                if mode == ColorMode::Monochrome {
                    // A step of spread is the contrast pass's OKLab round trip,
                    // which `tests/waybill.rs` pins the same way.
                    for colour in [reading.ground, reading.stock, reading.mark] {
                        let (red, green, blue) =
                            (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
                        let spread = red.max(green).max(blue) - red.min(green).min(blue);
                        assert!(spread <= 1, "{label}: {colour:06x} carries a hue");
                    }
                }
            }
        }
    }
}

#[test]
fn an_empty_workspace_keeps_orrery_plate_and_words_with_no_art() {
    let treatment = Treatment::new(3).unwrap();
    let mut identity = orrery_identity("Sidebar rewrite");
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    assert!(identity.art.inputs.is_none());
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert!(expanded.stub.is_none());
    assert_eq!(
        roles(&expanded),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded, Role::Ordinal), Some("#1"));
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 381.);
    assert_eq!(placed.rect.height(), 118.);
    // With no cut to read, the orb box is the first globe's.
    assert_eq!(placed.mask.width(), orrery::RADII[0] * 2.);
    let words = visible_text(&placed);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(3).unwrap();
    let owner = Owner::new(fixtures::SCOPE, "twenty-first-owner");
    let identity = state::Commit {
        art: state::Art::of(&owner, None, treatment),
        label: label::Label {
            compact: "TF".to_owned(),
            headline: "Twenty first".to_owned(),
            host: "tinyboi".to_owned(),
            tab: Some(7),
            unnamed: false,
        },
        owner,
        slot: None,
        suffix: Some("ZZ".to_owned()),
    };
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert_eq!(text(&expanded, Role::Ordinal), Some("#7"));
    assert_eq!(text(&expanded, Role::Code), Some("ZZ"));
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 381.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn orrery_grows_its_plate_at_two_hundred_percent_text() {
    let identity = orrery_identity("Sidebar rewrite");
    let big = TEXT_SIZE * 2.;
    let inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let placement = place(&identity, &inputs).expect("the grown plate still fits");
    let expected = measure::body_height(big * orrery::PROJECT_SCALE)
        + measure::body_height(big)
        + orrery::EXPANDED.gap
        + 2. * orrery::V_PAD;
    assert!(expected > orrery::EXPANDED.height);
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), orrery::EXPANDED.width);
    // The orb box and the words still sit inside the grown plate.
    assert_eq!(placement.mask.width(), orrery::RADII[0] * 2.);
    assert!(placement.mask.top >= placement.rect.top);
    assert!(placement.mask.bottom <= placement.rect.bottom);
    // The tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > orrery::TAB.height);
}

#[test]
fn the_corner_band_grows_with_the_text_and_covers_the_whole_sky() {
    let style = Style::Orrery;
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > orrery::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut plate = style.metrics(Density::Expanded);
    plate.height = tall;
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), orrery::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), tall + measure::INSET);
    // A caret past the fixed band's 130 px meets the grown plate's band.
    let obstacle = Rect::new(1120., 130., 8., 20.);
    assert!(measure::overlaps(&band, &obstacle));
    plate.height = orrery::EXPANDED.height;
    let fixed = measure::corner_band(1200., 0., plate);
    assert!(!measure::overlaps(&fixed, &obstacle));
}

#[test]
fn the_orrery_art_stays_on_the_physical_left_under_rtl() {
    let identity = orrery_identity("Sidebar rewrite");
    let room = |rtl: bool| Inputs {
        advance: &advance,
        obstacles: &[],
        rtl,
        start: Density::Expanded,
        text_size: TEXT_SIZE,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let ltr = place(&identity, &room(false)).expect("the sky fits");
    let rtl = place(&identity, &room(true)).expect("the sky fits");
    // The plate stays at the physical upper right, and the sheet's art zone
    // stays on its physical left in every locale.
    assert_eq!(ltr.rect, rtl.rect);
    assert_eq!(ltr.mask, rtl.mask);
    assert!(ltr.mask.right <= ltr.rect.left + orrery::TEXT_LEAD);
    let tab = |rtl: bool| Inputs {
        start: Density::Tab,
        ..room(rtl)
    };
    let ltr_tab = place(&identity, &tab(false)).expect("the tab fits");
    let rtl_tab = place(&identity, &tab(true)).expect("the tab fits");
    assert_eq!(ltr_tab.mask, rtl_tab.mask);
    assert_eq!(ltr_tab.mask.left, ltr_tab.rect.left + orrery::TAB.inset);
}

#[test]
fn the_satellite_turns_at_074_rad_a_second_and_rests_where_it_is_frozen() {
    assert_eq!(orrery::satellite_angle(0.), orrery::SATELLITE_START);
    assert!((orrery::satellite_angle(1.) - 1.59).abs() < 1e-5);
    assert!((orrery::satellite_angle(2.) - 2.33).abs() < 1e-5);
    // A plate that may not animate stands at the sheet's resting angle.
    assert_eq!(orrery::phase(false), 0.85);
    assert_eq!(orrery::phase(false), orrery::SATELLITE_START);
    // A plate that may animate is on the orbit from the process's own epoch on,
    // wrapped into one turn so no clock ever leaves the orbit's own range.
    let running = orrery::phase(true);
    assert!(running >= orrery::SATELLITE_START, "{running}");
    assert!(
        running < orrery::SATELLITE_START + std::f32::consts::TAU,
        "{running}"
    );
    // The head is drawn at 2.6 px and the trail dots at 1 px, in the sheet's
    // units.
    assert_eq!(orrery::TRAIL_DOTS, 26);
    assert_eq!(orrery::TRAIL_STEP, 0.028);
    assert_eq!(orrery::SATELLITE_HEAD, 2.6);
}

#[test]
fn the_globe_raster_is_deterministic_and_depends_on_the_seed_and_the_bands() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = deep(0, ColorMode::Full, &theme);
    let bands = orrery::bands(reading);
    let one = orrery::shaded_sphere(24, 1_441_777_707, bands, 3);
    let two = orrery::shaded_sphere(24, 1_441_777_707, bands, 3);
    assert_eq!(one, two, "the sphere is one raster for its own key");
    let other_seed = orrery::shaded_sphere(24, 1_441_777_708, bands, 3);
    assert_ne!(one, other_seed, "D seeds the surface noise");
    let other_bands = orrery::bands(deep(5, ColorMode::Full, &theme));
    assert_ne!(
        one,
        orrery::shaded_sphere(24, 1_441_777_707, other_bands, 3),
        "the dye shades the terminator and the bands"
    );
    // F turns the whole drawing, the lit globe included, so the shading turns
    // with the ring plane: upright at tilt 0 and turned at the fixture's F = 3.
    assert_ne!(
        orrery::shaded_sphere(24, 1_441_777_707, bands, 0),
        one,
        "F tilts the shading"
    );
    let quadrants = |raster: &image::RgbaImage| -> [f32; 4] {
        let side = raster.width();
        let mut sums = [0f32; 4];
        let mut counts = [0f32; 4];
        for j in 0..side {
            for i in 0..side {
                let pixel = raster.get_pixel(i, j).0;
                if pixel[3] == 0 {
                    continue;
                }
                let quadrant = ((j >= side / 2) as usize) * 2 + (i >= side / 2) as usize;
                let rgb =
                    u32::from(pixel[0]) << 16 | u32::from(pixel[1]) << 8 | u32::from(pixel[2]);
                sums[quadrant] += luminance(rgb);
                counts[quadrant] += 1.;
            }
        }
        std::array::from_fn(|quadrant| sums[quadrant] / counts[quadrant])
    };
    let brightest = |lums: [f32; 4]| {
        let mut best = 0;
        for quadrant in 1..4 {
            if lums[quadrant] > lums[best] {
                best = quadrant;
            }
        }
        best
    };
    // Quadrants are 0 upper-left, 1 upper-right, 2 lower-left, 3 lower-right.
    // At tilt 0 the sheet's light comes from the upper left; at F = 3's
    // -1.49 rad it has turned to the lower left, as the rotated blit draws it.
    let upright = orrery::shaded_sphere(48, 1_441_777_707, bands, 0);
    assert_eq!(
        brightest(quadrants(&upright)),
        0,
        "tilt 0 lights upper left"
    );
    let tilted = orrery::shaded_sphere(48, 1_441_777_707, bands, 3);
    assert_eq!(brightest(quadrants(&tilted)), 2, "F = 3 lights lower left");
    // The raster is transparent off the disc and opaque on it.
    assert_eq!(one.get_pixel(0, 0).0[3], 0, "the corner is off the sphere");
    assert_eq!(one.get_pixel(12, 12).0[3], 255, "the centre is on it");
    // The raster's side is 2× the globe, capped at 160 px.
    assert_eq!(orrery::side(36.), 144);
    assert_eq!(orrery::side(26.), 104);
    assert_eq!(orrery::side(40.), 160);
    assert_eq!(orrery::side(23.), 92);
    assert_eq!(orrery::side(400.), orrery::MAX_SIDE);
    assert_eq!(orrery::side(0.), 1);
    // The folded tab's orb box is 28 px of the sheet's 32 units, so the globe
    // keeps its relative size in a smaller raster.
    let area = Rect::new(0., 0., 148., 32.);
    let frame = orrery::Frame::tab(area, orrery::TAB);
    assert!((frame.unit - (28. / 32. * 0.238)).abs() < 1e-6);
    assert_eq!(orrery::side(36. * frame.unit), 30);
}

#[test]
fn the_sphere_store_is_bounded_and_clears() {
    // Every key is a different dye's ramp, so nothing is a repeat: the store
    // holds what the ceilings allow and sheds the rest instead of growing.
    let theme = Theme::builtin("Default").expect("the default theme");
    let window = 7;
    let mut first = None;
    for dye in 0..200u32 {
        let key = orrery::Sphere {
            bands: [dye; 7],
            detail: dye,
            form: 0,
            side: 8,
        };
        let sphere = orrery::raster(window, key);
        if first.is_none() {
            first = Some(sphere);
        }
    }
    // `ENTRIES` is a window's ceiling, so what is counted here is window 7's:
    // the store is the process's and other tests hold spheres beside this one.
    let held = orrery::held_for(window);
    assert!(held > 0, "a sphere is held");
    assert!(
        held <= crate::identity::cache::ENTRIES,
        "the store grew past its entry ceiling: {held}"
    );
    // A key used twice is charged once and rebuilds nothing: the store is the
    // process's, so another test's spheres may be held beside this one and the
    // checks here are the allocation and the ceilings, not an exact count.
    let key = orrery::Sphere {
        bands: orrery::bands(deep(0, ColorMode::Full, &theme)),
        detail: 1_441_777_707,
        form: 3,
        side: 8,
    };
    let once = orrery::raster(window, key);
    let twice = orrery::raster(window, key);
    assert!(Arc::ptr_eq(&once, &twice), "the second use is the held one");
    assert!(orrery::held_for(window) <= crate::identity::cache::ENTRIES);
    // Clearing empties the store: the same key builds again rather than
    // answering the raster that was held before it.
    orrery::clear_window(window);
    let again = orrery::raster(window, key);
    assert!(
        !Arc::ptr_eq(&once, &again),
        "the store starts again from nothing"
    );
}

/// The production path picks the deep field for Orrery on both themes, and the
/// sphere cache keys on every pixel-affecting input (PRD §28).
#[test]
fn the_production_reading_takes_orrery_to_the_deep_field_on_both_themes() {
    let config = crate::config::Config::default();
    let placement = placed(&orrery_identity("Sidebar rewrite"), Density::Expanded);
    let dye = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye")
        .dye;
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).expect(name);
        let ink = paint::Ink {
            color_mode: ColorMode::Full,
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme: &theme,
            opaque: false,
            tint: Tint::Theme,
            animates: false,
        };
        let reading = paint::reading(&placement, &ink);
        assert_eq!(
            reading,
            deep(dye, ColorMode::Full, &theme),
            "{name}: the production reading is the deep field's"
        );
        assert!(
            luminance(reading.ground) < 0.2,
            "{name}: the Orrery sky is dark whichever theme the window is in"
        );
        assert!(
            ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
            "{name}: the words read on the dark sky"
        );
        // With no accepted slot (or MT-02's opaque step) the plate keeps the
        // same rule: the reading still holds its contrast on the dark field.
        let mut empty = placement.clone();
        empty.display.commit.slot = None;
        let bare = paint::reading(&empty, &ink);
        assert!(
            ratio(bare.text, bare.ground) >= palette::TEXT_CONTRAST,
            "{name}: the empty plate's words still read"
        );
        assert!(
            luminance(bare.ground) < 0.5,
            "{name}: the empty Orrery plate answers the deep field too"
        );
    }
}

/// The seed zero is the multiplicative generator's fixed point; the sheet's D
/// is a 32-bit hash that can land on it, so it starts at one instead.
#[test]
fn a_zero_detail_seed_still_draws_a_star_field_and_a_surface() {
    let mut seed = orrery::Seed::of(0);
    let values: Vec<f32> = (0..8).map(|_| seed.next()).collect();
    assert!(
        values.iter().all(|value| (0. ..=1.).contains(value)),
        "a zero seed stays in [0, 1): {values:?}"
    );
    assert!(
        values.windows(2).any(|pair| pair[0] != pair[1]),
        "a zero seed is not one repeated value: {values:?}"
    );
    let drawn = orrery::stars(0, 381., 118.);
    assert_eq!(drawn.len(), orrery::STARS);
    assert!(
        drawn.iter().all(|star| (0. ..=381.).contains(&star.x)
            && (0. ..=118.).contains(&star.y)
            && star.side > 0.
            && (0. ..=1.).contains(&star.alpha)),
        "every star of a zero seed lands on the plate"
    );
}

#[test]
fn orrery_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(3).unwrap();
    let art = |window: &mut Harness| {
        window.focus(&owner);
        window.present(&owner);
        let commit = window
            .commit_for(&owner)
            .expect("a listed owner has an identity")
            .at_treatment(treatment);
        (commit.art, commit.slot, commit.suffix, commit.owner.clone())
    };
    let before = art(&mut window);
    assert!(before.0.inputs.is_some(), "the owner holds a dye");
    // Save, reverse the list and restore: the map comes back as it was written.
    let saved = window.save();
    let reversed: Vec<allocator::SavedRecord> = saved.iter().rev().cloned().collect();
    window
        .restore(&reversed)
        .expect("a saved map restores in any order");
    assert_eq!(window.save(), saved, "the records come back canonical");
    // Reconnect on another boot and let the agent go idle: the art stands.
    window.connect("boot-2");
    window.agent = Some(AgentStatus::Idle);
    assert_eq!(art(&mut window), before);
    // A rename and a renumbered tab move the words and nothing else.
    window.rename(left, "agent-tubes nightlies");
    window.renumber("t0", 2);
    assert_eq!(art(&mut window), before);
    // Removing the neighbour leaves the survivor's sky untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
}

#[test]
fn a_missing_globe_is_claimed_once_and_held_once_built() {
    // What the window's background build and the orb's canvas agree on: the
    // canvas only asks `cached` (never builds), the window claims the miss,
    // builds off the thread, and the next look finds what it built.
    let window = 9;
    let key = orrery::Sphere {
        bands: [7; 7],
        detail: 1,
        form: 0,
        side: 8,
    };
    orrery::clear_window(window);
    assert!(
        orrery::claim(window, key),
        "the first miss claims the build"
    );
    assert!(
        !orrery::claim(window, key),
        "another frame while it builds claims nothing"
    );
    assert!(
        orrery::cached(window, key).is_none(),
        "the canvas has nothing to paint yet"
    );
    let built = orrery::build(window, key);
    assert!(
        !orrery::claim(window, key),
        "a held globe is claimed no more"
    );
    let got = orrery::cached(window, key).expect("the globe is held now");
    assert!(Arc::ptr_eq(&built, &got));
    orrery::release(window, key);
    orrery::clear_window(window);
    assert!(
        orrery::claim(window, key),
        "a cleared store lets the globe be built again"
    );
    orrery::release(window, key);
}

#[test]
fn a_finished_build_ends_the_claim_itself() {
    // The build hands the claim back itself, whether or not the window's
    // foreground task is still there to do it: a key whose build finished is
    // never left in `building`, so a window can claim its orb again instead of
    // drawing the flat disc for good.
    let window = 11;
    let key = orrery::Sphere {
        bands: [7; 7],
        detail: 1,
        form: 0,
        side: 8,
    };
    orrery::clear_window(window);
    assert!(
        orrery::claim(window, key),
        "the first miss claims the build"
    );
    assert!(orrery::building(window, key), "the key is building");
    let built = orrery::build(window, key);
    assert!(
        !orrery::building(window, key),
        "a finished build ends the claim it was for"
    );
    let got = orrery::cached(window, key).expect("the globe is held now");
    assert!(Arc::ptr_eq(&built, &got));
    orrery::release(window, key);
    orrery::clear_window(window);
}
