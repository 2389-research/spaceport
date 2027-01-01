// ABOUTME: Pins Breakwater (Atlas volumeArt ix = 11, PRD §52): the 392 × 116 woodblock plate, its sun, crests, sea and folded tab.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::breakwater;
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

/// One owner at treatment 27, with the owner's accepted slot and code.
pub(super) fn breakwater_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(breakwater::TREATMENT).unwrap())
}

/// The plate's material on the Atlas light study's paper (Atlas `volumeInk`
/// `k = 26`: `luminance(#f4e9cd) > .32`, so `dark` is false in both themes).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(breakwater::stock(wash, mode, field)), field, theme)
}

/// The tint hue the wash and ink use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    breakwater::hue(tint, theme)
}

/// Four points pushed into a shape signature, bit for bit.
fn push_points(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits at `phase`: the sun, the six crests and
/// their arcs, the two foreground rows, and in the folded tab the sun and its
/// sine lines. Two fixtures that drew the same design would answer the same
/// shape; at another phase only the foreground sea changes.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, phase: f32) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            let (sx, sy) = breakwater::sun_centre(form);
            values.extend([
                sx.to_bits(),
                sy.to_bits(),
                breakwater::sun_radius(form).to_bits(),
            ]);
            for (x, y) in breakwater::crests(cut) {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            for radius in [
                breakwater::CREST_RADIUS,
                breakwater::SEA_RADIUS,
                breakwater::sun_radius(form),
            ] {
                for arc in breakwater::arc_radii(radius) {
                    values.push(arc.to_bits());
                }
            }
            for row in 0..breakwater::SEA_ROWS as u8 {
                push_points(&mut values, &breakwater::sea_row(row, phase));
            }
        }
        Density::Tab => {
            let (sx, sy) = breakwater::tab_sun_centre(form);
            values.extend([
                sx.to_bits(),
                sy.to_bits(),
                breakwater::tab_sun_radius(form).to_bits(),
            ]);
            for line in breakwater::tab_lines(form, cut) {
                push_points(&mut values, &line);
            }
        }
    }
    values
}

#[test]
fn the_breakwater_fixture_is_row_one_at_treatment_twenty_seven() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 27 prints P = 42310 (PRD §52), so P = [4, 2, 3, 1, 0] and
    // R = 0 reads F = 4, C = 0, E = 4 with D = 3929868148.
    let treatment = Treatment::new(27).unwrap();
    assert_eq!(permutation::permutation(treatment), [4, 2, 3, 1, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "42310");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 3_929_868_148,
            dye: 0,
            form: 4,
            index: 4,
        }
    );
    // F = 4 puts the 28-unit sun at (351, 50), the last of the six crests at
    // (382, 102) and the folded sun at (21, 8) with radius 9.
    assert_eq!(breakwater::sun_centre(inputs.form), (351., 50.));
    assert_eq!(breakwater::sun_radius(inputs.form), 28.);
    assert_eq!(breakwater::crest_centre(0, inputs.cut), (252., 102.));
    assert_eq!(breakwater::crests(inputs.cut).len(), breakwater::CRESTS);
    assert_eq!(breakwater::tab_sun_centre(inputs.form), (21., 8.));
    assert_eq!(breakwater::tab_sun_radius(inputs.form), 9.);
    assert_eq!(breakwater::tab_lines(inputs.form, inputs.cut).len(), 1);
    assert_eq!(breakwater::phase_at(0.), 0.);
    assert_eq!(breakwater::TREATMENT, 27);
}

#[test]
fn the_breakwater_plate_pins_the_392_by_116_plate_and_corners() {
    let expanded = breakwater::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (392., 116.));
    assert_eq!((expanded.narrowest, expanded.widest), (392., 392.));
    // Atlas `.folio.t26 { border-radius: 0 }`: square expanded corners.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, breakwater::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(breakwater::V_PAD, 12.);
    assert_eq!(breakwater::CANVAS_WIDTH, 392.);
    assert_eq!(breakwater::CANVAS_HEIGHT, 116.);
    assert_eq!(breakwater::PLATE_WIDTH, 392.);
    assert_eq!(breakwater::PLATE_HEIGHT, 116.);
    // The Atlas draws the project at 31 px and the host line at 16 px:
    // 31 / 16 = 1.9375 times the body.
    assert_eq!(breakwater::PROJECT_SCALE, 1.9375);
    assert!((breakwater::PROJECT_SCALE - 31. / 16.).abs() < 1e-6);
}

#[test]
fn the_breakwater_text_field_pins_the_atlas_origins_and_214_column() {
    assert_eq!(breakwater::TEXT_LEAD, 17.);
    assert_eq!(breakwater::HOST_LEAD, 2.);
    assert_eq!(breakwater::NAME_MAX, 214.);
    assert_eq!(breakwater::TEXT_TRAIL, 161.);
    assert_eq!(
        breakwater::TEXT_LEAD + breakwater::NAME_MAX + breakwater::TEXT_TRAIL,
        breakwater::PLATE_WIDTH
    );
    assert_eq!(
        breakwater::PLATE_WIDTH - breakwater::TEXT_LEAD - breakwater::TEXT_TRAIL,
        breakwater::NAME_MAX
    );
    assert_eq!(breakwater::BORDER, 1.);
}

#[test]
fn the_sun_and_six_crests_pin_the_atlas_geometry() {
    let radii = [15., 31., 20., 12., 28.];
    for form in 0..5u8 {
        let (x, y) = breakwater::sun_centre(form);
        let f = f32::from(form);
        assert_eq!((x, y), (263. + 22. * f, 34. + 4. * f));
        assert_eq!(breakwater::sun_radius(form), radii[usize::from(form)]);
    }
    for cut in 0..4u8 {
        let crests = breakwater::crests(cut);
        assert_eq!(crests.len(), 6);
        for (index, &(x, y)) in crests.iter().enumerate() {
            let i = index as f32;
            let c = f32::from(cut);
            assert_eq!(x, 252. + 26. * i);
            let want = 102. - 26. * (0.72 * i + 0.83 * c).sin();
            assert!((y - want).abs() < 1e-4, "cut {cut} crest {index}: {y}");
        }
        // The six crests share one radius and four upper-half paper arcs each.
        assert_eq!(breakwater::CREST_RADIUS, 26.);
        assert_eq!(
            breakwater::arc_radii(breakwater::CREST_RADIUS),
            [24., 20.8, 17.6, 14.4]
        );
        assert_eq!(breakwater::ARC_COUNT, 4);
        assert_eq!(breakwater::ARC_STROKE, 1.25);
    }
    // The arcs are upper half-circles from π to 2π: they never dip below the
    // wave's centre.
    let arcs = breakwater::arc_points((10., 20.), 5.);
    assert_eq!(arcs.first().copied(), Some((5., 20.)));
    assert_eq!(arcs.last().copied(), Some((15., 20.)));
    assert!(arcs.iter().all(|&(_, y)| y <= 20. + 1e-4));
    let top = arcs.iter().map(|&(_, y)| y).fold(f32::MAX, f32::min);
    assert!((top - 15.).abs() < 1e-4, "{top}");
    assert_eq!(breakwater::circle_points((0., 0.), 1.).len(), 64);
}

#[test]
fn the_foreground_sea_has_two_rows_of_twelve_sliding_waves() {
    assert_eq!(breakwater::SEA_ROWS, 2);
    assert_eq!(breakwater::SEA_COUNT, 12);
    assert_eq!(breakwater::SEA_RADIUS, 27.);
    // i runs from −1 to 10 at 42-unit pitch, with the row offsets 20 across
    // and 13 down and the 8-unit and 5-unit drifts from the phase.
    let first = breakwater::sea_wave(0, 0, 0.);
    assert!((first.0 - (-42.)).abs() < 1e-4, "{first:?}");
    assert!(
        (first.1 - (113. + 5. * (-0.7_f32).sin())).abs() < 1e-4,
        "{first:?}"
    );
    let lower = breakwater::sea_wave(1, 0, 0.);
    assert!(
        (lower.0 - (-42. + 8. * 1_f32.sin() + 20.)).abs() < 1e-4,
        "{lower:?}"
    );
    assert!(
        (lower.1 - (126. + 5. * (-0.7_f32).sin())).abs() < 1e-4,
        "{lower:?}"
    );
    // Advancing the phase moves the sea but never changes the wave count.
    let moved = breakwater::sea_row(0, 1.7);
    assert_eq!(moved.len(), 12);
    assert_ne!(moved[0], breakwater::sea_row(0, 0.)[0]);
}

#[test]
fn the_folded_tab_keeps_the_26_px_art_box_and_five_px_corners() {
    let tab = breakwater::TAB;
    assert_eq!((tab.width, tab.height), (148., 32.));
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // Atlas `.folio.mini { border-radius: 5px }`, which `.folio.t26` does not
    // override.
    assert_eq!(
        (
            tab.corners_left,
            tab.corners_right,
            tab.corners_bottom_right
        ),
        (5., 5., 5.)
    );
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Breakwater.metrics(Density::Tab), tab);
    assert_eq!(breakwater::MINI_BOX, 28.);
    let frame = breakwater::Frame::tab(tab);
    assert!((frame.u - 26. / 28.).abs() < 1e-6);
    assert!((frame.u - frame.u).abs() < 1e-6);
}

#[test]
fn the_folded_tab_sun_and_lines_keep_their_spacing_through_the_crop() {
    let radii = [5., 8., 6., 4., 9.];
    for form in 0..5u8 {
        let (x, y) = breakwater::tab_sun_centre(form);
        assert_eq!((x, y), (5. + 4. * f32::from(form), 8.));
        assert_eq!(breakwater::tab_sun_radius(form), radii[usize::from(form)]);
    }
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let lines = breakwater::tab_lines(form, cut);
            assert_eq!(lines.len(), 1 + usize::from(cut));
            for (index, line) in lines.iter().enumerate() {
                assert_eq!(line.len(), breakwater::TAB_LINE_POINTS);
                for (x, line_point) in line.iter().enumerate() {
                    let want =
                        13. + 4. * index as f32 + 2. * (0.24 * x as f32 + f32::from(form)).sin();
                    assert!((line_point.1 - want).abs() < 1e-4);
                    assert_eq!(line_point.0, x as f32);
                    // Every centre stays inside the 28-unit box.
                    assert!((0. ..=28.).contains(&line_point.1));
                }
            }
            // Consecutive lines keep their four-unit separation at every x.
            for pair in lines.windows(2) {
                for (upper, lower) in pair[0].iter().zip(&pair[1]) {
                    assert!((lower.1 - upper.1 - breakwater::TAB_LINE_STEP).abs() < 1e-4);
                }
            }
        }
    }
    // The PRD's fourth line (C = 3) survives the crop: some stretch of it
    // lies fully inside the 28-unit box even with the 2.7-unit stroke.
    let fourth = breakwater::tab_lines(4, 3).pop().expect("fourth line");
    let inside = fourth
        .iter()
        .filter(|&&(_, y)| y + breakwater::TAB_LINE_STROKE / 2. <= breakwater::MINI_BOX)
        .count();
    assert!(
        inside > 10,
        "the fourth line is clipped away: {inside} points"
    );
    assert!(
        fourth
            .iter()
            .all(|&(_, y)| (0. ..=breakwater::MINI_BOX).contains(&y))
    );
}

#[test]
fn the_breakwater_placements_pin_the_plate_and_art_boxes() {
    let identity = breakwater_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 392.);
    assert_eq!(expanded.rect.height(), 116.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    assert_eq!(expanded.mask, breakwater::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + 1.);
    assert_eq!(expanded.mask.width(), 390.);
    let room = expanded.rect.width() - breakwater::TEXT_LEAD - breakwater::TEXT_TRAIL;
    assert_eq!(room, breakwater::NAME_MAX);
    // The folded tab keeps the 26 px art box at the leading inset.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, breakwater::tab_box(tab.rect, breakwater::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!((tab.mask.width() - 26.).abs() < 1e-4);
    assert!((tab.mask.height() - 26.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
    let frame = breakwater::Frame::expanded(expanded.rect);
    assert_eq!(frame.x, expanded.rect.left);
    assert_eq!(frame.y, expanded.rect.top);
    assert_eq!(frame.u, 1.);
    let grown = breakwater::Frame::expanded(Rect::new(0., 0., 392., 140.));
    assert_eq!(grown.y, 12.);
}

#[test]
fn the_project_is_fitted_to_the_atlas_214_column() {
    let identity = breakwater_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.display.project.as_deref(), Some("agent-tubes"));
    let heading = breakwater_identity("Sidebar rewrite and verification sweep");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(!project.is_empty(), "{project:?}");
    // The host line is fitted inside the same 214-unit room, never dropping
    // the ordinal or the code.
    assert_eq!(text(&elided.display, Role::Ordinal), Some("#1"));
    assert_eq!(text(&elided.display, Role::Code), Some("KJ"));
}

#[test]
fn breakwater_is_style_twenty_seven_and_pins_the_sibling_fallbacks() {
    // Treatment 27 is Breakwater, 26 is Herbarium, 25 stays Phase Portrait,
    // 36 is WindowShade, 37 and 38 keep Callsign and 39 is Tracker. (The issue's `26 → Breakwater` and its
    // `ix = 12` are the same template off-by-one; the Atlas table and
    // `Style::of` are the source of truth.)
    assert_eq!(Style::of(Treatment::new(27).unwrap()), Style::Breakwater);
    assert_eq!(Style::of(Treatment::new(26).unwrap()), Style::Herbarium);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
    assert_eq!(
        Style::Breakwater.metrics(Density::Expanded),
        breakwater::EXPANDED
    );
    assert_eq!(Style::Breakwater.metrics(Density::Tab), breakwater::TAB);
    assert_eq!(Style::Breakwater.stub(), 0.);
    assert_eq!(Style::Breakwater.project_size(16.), 16. * 1.9375);
    assert_eq!(Style::Breakwater.lead(), breakwater::TEXT_LEAD);
    assert_eq!(Style::Breakwater.trail(), breakwater::TEXT_TRAIL);
    assert_eq!(Style::Breakwater.pad(), breakwater::V_PAD);
}

#[test]
fn out_of_range_forms_and_cuts_clamp_to_the_first_design() {
    assert_eq!(breakwater::clamped_form(5), 0);
    assert_eq!(breakwater::clamped_form(u8::MAX), 0);
    assert_eq!(breakwater::clamped_cut(4), 0);
    assert_eq!(breakwater::clamped_cut(u8::MAX), 0);
    assert_eq!(breakwater::sun_centre(u8::MAX), breakwater::sun_centre(0));
    assert_eq!(breakwater::sun_radius(u8::MAX), 15.);
    assert_eq!(breakwater::tab_sun_radius(u8::MAX), 5.);
    assert_eq!(breakwater::tab_lines(u8::MAX, u8::MAX).len(), 1);
    assert_eq!(
        breakwater::sea_wave(u8::MAX, 99, 0.),
        breakwater::sea_wave(1, 11, 0.)
    );
    assert_eq!(
        breakwater::crest_centre(0, u8::MAX),
        breakwater::crest_centre(0, 0)
    );
}
