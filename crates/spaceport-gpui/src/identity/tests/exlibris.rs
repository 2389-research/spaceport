// ABOUTME: Pins Ex Libris (PRD §36): the 344 × 100 bookplate, its frame, seal, ellipses, rosette and folded tab.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::exlibris;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
pub(super) const TEXT_SIZE: f32 = 12.;

/// Seven-tenths of a character's size a character, ignoring bidi isolates,
/// which carry no width in the model's advance.
pub(super) fn advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * at
        * 0.6
}

/// A one-em advance: the widest a glyph can be, whatever the face, so a wide
/// capital or a CJK ideograph fills its size (AX-02).
pub(super) fn wide_advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * at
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

/// One owner at treatment 11, with the owner's accepted slot and code.
pub(super) fn exlibris_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(exlibris::TREATMENT).unwrap())
}

/// Which field Ex Libris stands on in `theme`: book paper in a light theme,
/// the deep ground in a dark one (Atlas `newInk`).
pub(super) fn field(theme: &Theme) -> Field {
    Field::of(crate::caption::dark(theme))
}

/// The plate's material in `theme`'s field, as the painter's `wash` and
/// `Reading::of` derive it.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = field(theme);
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(exlibris::stock(wash, mode, field)), field, theme)
}

/// One seal's geometry as plain bits: every ellipse, every rosette vertex, the
/// hub and the surround. Two fixtures that drew the same seal would answer the
/// same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    for ellipse in exlibris::ellipses(form) {
        values.extend([
            ellipse.angle.to_bits(),
            ellipse.rx.to_bits(),
            ellipse.ry.to_bits(),
        ]);
    }
    for (x, y) in exlibris::rosette(form, density) {
        values.extend([x.to_bits(), y.to_bits()]);
    }
    values.push(exlibris::hub(form, density).to_bits());
    values.push(match exlibris::surround(cut) {
        exlibris::Surround::Open => 0,
        exlibris::Surround::Circle => 1,
        exlibris::Surround::Square => 2,
        exlibris::Surround::EightPoint => 3,
    });
    values
}

/// The distance from the seal's centre to the edge between its first two
/// rosette vertices: the narrowest radius of the light star opening.
pub(super) fn apothem(form: u8, density: Density) -> f32 {
    let points = exlibris::rosette(form, density);
    let (x1, y1) = points[0];
    let (x2, y2) = points[1];
    let (cx, cy) = exlibris::SEAL_CENTRE;
    let (dx, dy) = (x2 - x1, y2 - y1);
    let cross = ((cx - x1) * dy - (cy - y1) * dx).abs();
    cross / (dx * dx + dy * dy).sqrt()
}

#[test]
fn the_exlibris_sheet_fixture_is_row_one_at_treatment_eleven() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 11 prints P = 21340 (PRD §11 table, §36), so P = [2, 1, 3, 4,
    // 0] and R = 0 reads F = 2, C = 0, E = 2 with D = 1759724156 (PRD §36).
    let treatment = Treatment::new(11).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 1, 3, 4, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "21340");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_759_724_156,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
    // F = 2 is four rays, inner radius 5, a 3-unit hub and rotation 0.79,
    // with C = 0's open guilloché.
    assert_eq!(exlibris::rays(inputs.form), 4);
    assert_eq!(exlibris::inner_radius(inputs.form), 5.);
    assert_eq!(exlibris::hub_radius(inputs.form), 3.);
    assert_eq!(exlibris::rotation(inputs.form), 0.79);
    assert_eq!(exlibris::surround(inputs.cut), exlibris::Surround::Open);
    // The pinned frame's 32 ellipses: 32 units across, 40 and 37 down on
    // alternating steps, rotated j · TAU / 32.
    let ellipses = exlibris::ellipses(inputs.form);
    assert_eq!(ellipses.len(), 32);
    assert_eq!(
        (ellipses[0].angle, ellipses[0].rx, ellipses[0].ry),
        (0., 32., 40.)
    );
    assert_eq!(ellipses[1].ry, 37.);
    assert_eq!(ellipses[31].ry, 37.);
    assert!(ellipses.iter().all(|ellipse| ellipse.rx == 32.));
    assert!(
        (ellipses[1].angle - std::f32::consts::TAU / 32.).abs() < 1e-6,
        "{}",
        ellipses[1].angle
    );
    // The pinned frame's rosette: 4 rays on reach 22 and inner radius 5 about
    // the seal's (55, 54), rotated 0.79.
    let rosette = exlibris::rosette(inputs.form, Density::Expanded);
    assert_eq!(rosette.len(), 8);
    for (index, &(x, y)) in rosette.iter().enumerate() {
        let reach = if index % 2 == 0 { 22. } else { 5. };
        let angle = 0.79 + index as f32 * std::f32::consts::PI / 4.;
        assert!((x - (55. + reach * angle.cos())).abs() < 1e-4, "{x}");
        assert!((y - (54. + reach * angle.sin())).abs() < 1e-4, "{y}");
    }
}

#[test]
fn the_exlibris_plate_pins_the_344_by_100_plate() {
    let expanded = exlibris::EXPANDED;
    assert_eq!(expanded.width, 344.);
    assert_eq!(expanded.height, 100.);
    assert_eq!((expanded.narrowest, expanded.widest), (344., 344.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (2., 2., 2.)
    );
    assert_eq!(expanded.gap, 8.);
    assert_eq!(expanded.inset, exlibris::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(exlibris::V_PAD, 12.);
    assert_eq!(exlibris::CANVAS_WIDTH, 380.);
    assert_eq!(exlibris::CANVAS_HEIGHT, 108.);
    assert_eq!(exlibris::PLATE_WIDTH, 344.);
    assert_eq!(exlibris::PLATE_HEIGHT, 100.);
    // The Atlas draws the project 9cqw on the 344 px plate (30.96 px) against
    // the host's clamp(13px, 4.3cqw, 16px) (14.792 px), 2.093 times the body.
    assert_eq!(exlibris::PROJECT_SCALE, 2.093);
    assert!((exlibris::PROJECT_SCALE - 9. / 4.3).abs() < 1e-3);
    let host: f32 = 344. * 0.043;
    let project: f32 = 344. * 0.09;
    assert!((host - 14.792).abs() < 1e-3, "{host}");
    assert!((project - 30.96).abs() < 1e-3, "{project}");
    assert!((exlibris::PROJECT_SCALE - project / host).abs() < 1e-3);
}

#[test]
fn the_exlibris_lead_trail_and_frame_pin_the_sheet() {
    // The text column starts at 30% of the plate and stops inside the inner
    // hairline frame, 8 sheet units in from the canvas's right edge.
    assert!((exlibris::TEXT_LEAD - 103.2).abs() < 1e-4);
    assert!((exlibris::TEXT_LEAD - 344. * 0.30).abs() < 1e-4);
    assert_eq!(exlibris::FRAME_OUTER_INSET, 5.);
    assert_eq!(exlibris::FRAME_INNER_INSET, 8.);
    assert!((exlibris::TEXT_TRAIL - 7.2421).abs() < 1e-3);
    assert!((exlibris::TEXT_TRAIL - 8. * 344. / 380.).abs() < 1e-4);
    assert!(
        (344. - exlibris::TEXT_LEAD - exlibris::TEXT_TRAIL - 233.5579).abs() < 1e-3,
        "the room the words keep"
    );
    // The double hairline frame's two strokes, and their rectangles on the
    // standard plate matching the sheet's stretched strokeRect calls.
    assert_eq!(exlibris::FRAME_OUTER_STROKE, 1.2);
    assert_eq!(exlibris::FRAME_INNER_STROKE, 0.45);
    let plate = Rect::new(0., 0., 344., 100.);
    let ux = 344. / 380.;
    let uy = 100. / 108.;
    let outer = exlibris::frame_rect(plate, exlibris::FRAME_OUTER_INSET);
    assert!((outer.left - 5. * ux).abs() < 1e-4, "{}", outer.left);
    assert!((outer.top - 5. * uy).abs() < 1e-4, "{}", outer.top);
    assert!(
        (outer.width() - 370. * ux).abs() < 1e-4,
        "{}",
        outer.width()
    );
    assert!(
        (outer.height() - 98. * uy).abs() < 1e-4,
        "{}",
        outer.height()
    );
    let inner = exlibris::frame_rect(plate, exlibris::FRAME_INNER_INSET);
    assert!((inner.left - 8. * ux).abs() < 1e-4);
    assert!((inner.top - 8. * uy).abs() < 1e-4);
    assert!((inner.width() - 364. * ux).abs() < 1e-4);
    assert!((inner.height() - 92. * uy).abs() < 1e-4);
    // The frame is inside the plate on every side, and the outer frame encloses
    // the inner one.
    assert!(outer.left > plate.left && outer.right < plate.right);
    assert!(inner.left > outer.left && inner.right < outer.right);
    assert!(inner.top > outer.top && inner.bottom < outer.bottom);
}

#[test]
fn exlibris_is_style_eleven_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 11 is Ex Libris, and the treatments this test names beside it
    // are their own: 10 is Waterfall, 12 is Gridline, 13 is Truss, 14 is Rose
    // Window, 15 is Cassette, 16 is Primary, 20 is Afterimage, 22 is Flyback,
    // 23 is Contact Sheet, 24 is Patchbay, and 17–19 and 21 are not drawn yet.
    assert_eq!(Style::of(Treatment::new(11).unwrap()), Style::ExLibris);
    assert_eq!(Style::of(Treatment::new(10).unwrap()), Style::Waterfall);
    assert_eq!(Style::of(Treatment::new(9).unwrap()), Style::Departures);
    assert_eq!(Style::of(Treatment::new(12).unwrap()), Style::Gridline);
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(
        Style::ExLibris.metrics(Density::Expanded),
        exlibris::EXPANDED
    );
    assert_eq!(Style::ExLibris.stub(), 0.);
    assert_eq!(Style::ExLibris.project_size(16.), 16. * 2.093);
    assert_eq!(Style::ExLibris.lead(), exlibris::TEXT_LEAD);
    assert_eq!(Style::ExLibris.trail(), exlibris::TEXT_TRAIL);
    assert_eq!(Style::ExLibris.pad(), exlibris::V_PAD);
}

/// The distance of `(x, y)` from the seal's (55, 54).
fn radius_of(x: f32, y: f32) -> f32 {
    ((x - 55.).powi(2) + (y - 54.).powi(2)).sqrt()
}

/// Asserts every point of `points`, drawn through `frame`, lies inside the
/// folded tab's 26 px art box.
fn assert_inside_tab(frame: &exlibris::Frame, points: &[(f32, f32)], label: &str) {
    for &(x, y) in points {
        let (tx, ty) = frame.point(x, y);
        assert!((0. ..=26.).contains(&tx), "{label} x {tx}");
        assert!((0. ..=26.).contains(&ty), "{label} y {ty}");
    }
}

#[test]
fn the_seal_pins_the_thirty_two_ellipses() {
    assert_eq!(exlibris::SEAL_CENTRE, (55., 54.));
    assert_eq!(exlibris::ELLIPSES, 32);
    // Every form spans 30 + F across; down alternates 40 and 37; the 32 angles
    // are one full turn.
    for form in 0..5u8 {
        assert_eq!(exlibris::clamped_form(form), form);
        let rings = exlibris::ellipses(form);
        assert_eq!(rings.len(), 32);
        for (step, ring) in rings.iter().enumerate() {
            assert_eq!(ring.rx, 30. + f32::from(form));
            assert_eq!(ring.ry, if step % 2 == 0 { 40. } else { 37. });
            let expect = step as f32 * std::f32::consts::TAU / 32.;
            assert!((ring.angle - expect).abs() < 1e-6, "{step}");
        }
        // The first ellipse's sampled path reaches its unrotated extents.
        let points = exlibris::ellipse_points(&rings[0], exlibris::SEAL_CENTRE);
        assert_eq!(points.len(), exlibris::ELLIPSE_SAMPLES);
        let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
        let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
        let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        let rx = 30. + f32::from(form);
        assert!((max_x - (55. + rx)).abs() < 1e-4, "{max_x}");
        assert!((min_x - (55. - rx)).abs() < 1e-4, "{min_x}");
        assert!((max_y - 94.).abs() < 1e-4, "{max_y}");
        assert!((min_y - 14.).abs() < 1e-4, "{min_y}");
    }
    assert_eq!(exlibris::clamped_form(5), 0);
    assert_eq!(exlibris::rays(5), 3);
}

#[test]
fn the_four_surrounds_pin_the_circle_square_and_eight_point() {
    // The four surrounds and their clamping.
    assert_eq!(exlibris::surround(0), exlibris::Surround::Open);
    assert_eq!(exlibris::surround(1), exlibris::Surround::Circle);
    assert_eq!(exlibris::surround(2), exlibris::Surround::Square);
    assert_eq!(exlibris::surround(3), exlibris::Surround::EightPoint);
    assert_eq!(exlibris::surround(4), exlibris::Surround::Open);
    assert_eq!(exlibris::clamped_cut(4), 0);
    // C = 1 is a circle of radius 41 about the seal.
    assert_eq!(exlibris::SURROUND_RADIUS, 41.);
    let disc = exlibris::circle(exlibris::SEAL_CENTRE, exlibris::SURROUND_RADIUS);
    assert_eq!(disc.len(), exlibris::CIRCLE_SAMPLES);
    for &(x, y) in &disc {
        let radius = radius_of(x, y);
        assert!((radius - 41.).abs() < 1e-3, "{radius}");
    }
    // C = 2 is the 82-unit square from (14, 13).
    assert_eq!(exlibris::SURROUND_SQUARE, (14., 13., 82., 82.));
    let (x, y, width, height) = exlibris::SURROUND_SQUARE;
    assert_eq!((x + width / 2., y + height / 2.), exlibris::SEAL_CENTRE);
    // C = 3 is an eight-point star alternating radii 26 and 45.
    assert_eq!(exlibris::EIGHT_POINT_RAYS, 8);
    assert_eq!(exlibris::EIGHT_POINT_LOW, 26.);
    assert_eq!(exlibris::EIGHT_POINT_HIGH, 45.);
    let star = exlibris::eight_point();
    assert_eq!(star.len(), 16);
    for (index, &(sx, sy)) in star.iter().enumerate() {
        let radius = radius_of(sx, sy);
        let want = if index % 2 == 0 { 45. } else { 26. };
        assert!((radius - want).abs() < 1e-3, "vertex {index}: {radius}");
    }
}

#[test]
fn the_rosette_tables_pin_the_five_forms() {
    // F's rosette tables, verbatim from the sheet.
    assert_eq!(exlibris::RAYS, [3, 5, 4, 7, 6]);
    assert_eq!(exlibris::INNER_RADII, [12., 7., 5., 16., 10.]);
    assert_eq!(exlibris::HUB_RADII, [6., 3., 3., 10., 5.]);
    assert_eq!(exlibris::ROSETTE_ROTATIONS, [0., -1.57, 0.79, -1.2, -1.57]);
    assert_eq!(exlibris::ROSETTE_REACH, 22.);
    assert_eq!(exlibris::TAB_ROSETTE_REACH, 29.);
    // The rosette's star: two vertices per ray, alternating reach and inner
    // radius, starting at the form's rotation.
    for form in 0..5u8 {
        let points = exlibris::rosette(form, Density::Expanded);
        assert_eq!(points.len(), exlibris::rays(form) * 2);
        for (index, &(px, py)) in points.iter().enumerate() {
            let radius = if index % 2 == 0 {
                exlibris::ROSETTE_REACH
            } else {
                exlibris::inner_radius(form)
            };
            let angle = exlibris::rotation(form)
                + index as f32 * std::f32::consts::PI / exlibris::rays(form) as f32;
            assert!((px - (55. + radius * angle.cos())).abs() < 1e-4);
            assert!((py - (54. + radius * angle.sin())).abs() < 1e-4);
        }
        // Equal surrounds with different ray counts are different seals.
        assert_ne!(
            shape(form, 0, Density::Expanded),
            shape((form + 1) % 5, 0, Density::Expanded),
            "F {form} and {} share a seal",
            (form + 1) % 5
        );
    }
}

#[test]
fn the_folded_tab_keeps_the_seal_box_and_scale() {
    let tab = exlibris::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::ExLibris.metrics(Density::Tab), exlibris::TAB);
    // The Atlas scales the 26 × 26 mini canvas by 0.3 and shifts it (−10, −11)
    // into the 26 px tab art box: one unit is 0.3 px, and the seal's centre
    // lands at (13.5, 12.9).
    assert_eq!(exlibris::TAB_BOX, 26.);
    assert_eq!(exlibris::TAB_SCALE, 0.3);
    assert_eq!(exlibris::TAB_SHIFT, (10., 11.));
    let frame = exlibris::Frame::tab(tab);
    assert!((frame.ux - 0.3).abs() < 1e-6);
    assert!((frame.uy - 0.3).abs() < 1e-6);
    let (cx, cy) = frame.point(exlibris::SEAL_CENTRE.0, exlibris::SEAL_CENTRE.1);
    assert!((cx - 13.5).abs() < 1e-4, "{cx}");
    assert!((cy - 12.9).abs() < 1e-4, "{cy}");
    let (origin_x, origin_y) = frame.point(0., 0.);
    assert!((origin_x + 3.).abs() < 1e-5, "{origin_x}");
    assert!((origin_y + 3.3).abs() < 1e-4, "{origin_y}");
}

#[test]
fn the_folded_tab_crops_the_seal_inside_its_box() {
    let frame = exlibris::Frame::tab(exlibris::TAB);
    // The seal's ellipses and the circle and square surrounds stay inside the
    // 26 px box (the eight-point star's outermost tip is clipped, as in the
    // Atlas canvas).
    for form in 0..5u8 {
        for (index, ellipse) in exlibris::ellipses(form).into_iter().enumerate() {
            let points = exlibris::ellipse_points(&ellipse, exlibris::SEAL_CENTRE);
            assert_inside_tab(&frame, &points, &format!("form {form} ellipse {index}"));
        }
        let rosette = exlibris::rosette(form, Density::Tab);
        assert_inside_tab(&frame, &rosette, &format!("form {form} rosette"));
    }
    let circle = exlibris::circle(exlibris::SEAL_CENTRE, exlibris::SURROUND_RADIUS);
    assert_inside_tab(&frame, &circle, "circle");
    let (sx, sy, width, height) = exlibris::SURROUND_SQUARE;
    let (left, top) = frame.point(sx, sy);
    assert!(left >= 0. && top >= 0.);
    assert!(left + width * frame.ux <= 26.);
    assert!(top + height * frame.uy <= 26.);
}

#[test]
fn the_folded_tab_keeps_the_light_opening_and_thickens_its_cuts() {
    let frame = exlibris::Frame::tab(exlibris::TAB);
    // The folded tab keeps a light centre opening sized by F: the star's
    // interior clears the central hub, with the three-ray (F = 0) and
    // seven-ray (F = 3) openings at least 1.5 px wide in the 26 px box.
    assert_eq!(exlibris::TAB_HUB_SHRINK, 0.5);
    for form in 0..5u8 {
        let hub = exlibris::hub(form, Density::Tab);
        assert_eq!(hub, exlibris::hub_radius(form) * 0.5);
        let gap = (apothem(form, Density::Tab) - hub) * frame.ux;
        let valley = (exlibris::inner_radius(form) - hub) * frame.ux;
        let narrow = form == 0 || form == 3;
        assert!(gap > 0.5, "form {form}: opening {gap} px");
        assert!(valley > 0.5, "form {form}: valley {valley} px");
        if narrow {
            assert!(gap >= 1.5, "form {form}: opening {gap} px");
            assert!(valley >= 1.5, "form {form}: valley {valley} px");
        }
    }
    // The fine cuts are thickened in the tab: the sheet's 0.48- and 0.6-unit
    // strokes would be 0.144 and 0.18 px at the Atlas's 0.3× scale.
    assert_eq!(exlibris::TAB_ELLIPSE_STROKE, 0.45);
    assert_eq!(exlibris::TAB_RING_STROKE, 0.55);
    const {
        assert!(exlibris::TAB_ELLIPSE_STROKE > exlibris::ELLIPSE_STROKE * exlibris::TAB_SCALE);
        assert!(exlibris::TAB_RING_STROKE > exlibris::RING_STROKE * exlibris::TAB_SCALE);
    }
}

#[test]
fn the_exlibris_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = exlibris_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 344.);
    assert_eq!(expanded.rect.height(), 100.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The words have 233.56 px beside the 30% lead and the hairline-frame
    // margin.
    let text_room = expanded.rect.width() - exlibris::TEXT_LEAD - exlibris::TEXT_TRAIL;
    assert!((text_room - 233.5579).abs() < 0.01, "{text_room}");
    // The mask is the plate inside its 1 px border.
    assert_eq!(expanded.mask, exlibris::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + 1.);
    assert_eq!((expanded.mask.width(), expanded.mask.height()), (342., 98.));
    // The folded tab keeps the 26 px seal box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, exlibris::tab_box(tab.rect, exlibris::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!(
        (tab.mask.top - (tab.rect.top + (tab.rect.height() - 26.) / 2.)).abs() < 1e-3,
        "{}",
        tab.mask.top
    );
    assert!((tab.mask.width() - 26.).abs() < 1e-4);
    assert!((tab.mask.height() - 26.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn the_project_is_fitted_to_the_room_the_lead_and_the_frame_leave() {
    let identity = exlibris_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - exlibris::TEXT_LEAD - exlibris::TEXT_TRAIL;
    // Fifteen characters fit the 233.56 px room at the project face's 0.6 em.
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("Sidebar rewrite"),
        "the whole heading fits the room the frame leaves"
    );
    // A longer title is elided in the middle, whole graphemes kept, and never
    // crosses the hairline frame's margin.
    let long = exlibris_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(Role::Project, project, exlibris::PROJECT_SCALE * TEXT_SIZE);
    assert!(drawn <= text_room + 1e-3, "{drawn} px past {text_room} px");
    // At 200% text the heading stays inside the grown plate's room too, even in
    // the widest face: a one-em CJK run is elided to the same room.
    let big = TEXT_SIZE * 2.;
    let wide_inputs = Inputs {
        advance: &wide_advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let cjk = exlibris_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, exlibris::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    // The grown plate keeps its words inside the inner hairline frame.
    let uy = exlibris::unit_y(grown.rect.width());
    let inner = exlibris::frame_rect(grown.rect, exlibris::FRAME_INNER_INSET);
    let content = measure::body_height(exlibris::PROJECT_SCALE * big)
        + measure::body_height(big)
        + exlibris::EXPANDED.gap;
    assert!(
        content <= inner.height() + 1e-3,
        "the words {content} do not fit the inner frame {}",
        inner.height()
    );
    assert!(
        grown.rect.height() >= content + 2. * exlibris::V_PAD - 1e-3,
        "the grown plate keeps {} px above and below its words",
        exlibris::V_PAD
    );
    assert!(uy > 0.);
}

#[test]
fn exlibris_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = exlibris_identity("Sidebar rewrite");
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
