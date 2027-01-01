// ABOUTME: Pins Confetti (PRD §44): the 366 × 105 plate, its dot rail, tilted paper label, motif, backing and far end.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the module's own.
use super::*;

use crate::identity::confetti;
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

/// One owner at treatment 19, with the owner's accepted slot and code.
pub(super) fn confetti_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(confetti::TREATMENT).unwrap())
}

/// The plate's material on the always-pale paper field (PRD §44): the 18% dyed
/// field and the paler paper label, then the reading's floors over them.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(confetti::stock(wash, mode)), field, theme)
}

/// Two points within a hair of each other, for trig-sampled polygons.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
}

/// Four points pushed into a shape signature, bit for bit.
fn push_corners(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// `C`'s backing pushed into a shape signature: the cut, its square, its three
/// lines or its dark disc at the density's own size.
fn push_backing(values: &mut Vec<u32>, cut: u8, density: Density) {
    let centre = confetti::motif_centre(density);
    let half = confetti::backing_half(density);
    values.push(u32::from(confetti::clamped_cut(cut)));
    match confetti::cut_of(cut) {
        confetti::Cut::PlainGround => {}
        confetti::Cut::ContrastingSquare => {
            push_corners(values, &confetti::backing_square(centre, half));
        }
        confetti::Cut::ThreeLines => {
            let (pitch, thickness) = match density {
                Density::Expanded => (confetti::LINE_PITCH, confetti::LINE_THICKNESS),
                Density::Tab => (confetti::TAB_LINE_PITCH, confetti::TAB_LINE_THICKNESS),
            };
            for line in confetti::backing_lines(centre, half, pitch, thickness) {
                push_corners(values, &line);
            }
        }
        confetti::Cut::DarkDisc => push_corners(values, &confetti::backing_disc(centre, half)),
    }
}

/// `F`'s motif pushed into a shape signature: its radii, points and counters at
/// the density's own radius.
fn push_motif(values: &mut Vec<u32>, form: u8, density: Density) {
    let centre = confetti::motif_centre(density);
    let radius = confetti::motif_radius(density);
    values.push(u32::from(confetti::clamped_form(form)));
    match confetti::form_of(form) {
        confetti::Form::RingedCircle => {
            let (outer, ring, inner) = confetti::ringed(radius);
            values.extend([outer.to_bits(), ring.to_bits(), inner.to_bits()]);
        }
        confetti::Form::SixPointBurst => {
            push_corners(values, &confetti::burst_points(centre, radius));
            values.push(confetti::burst_counter(radius).to_bits());
        }
        confetti::Form::NestedTiltedSquares => {
            push_corners(
                values,
                &confetti::square_points(
                    centre,
                    confetti::square_outer(radius),
                    confetti::SQUARE_TILT,
                ),
            );
            push_corners(
                values,
                &confetti::square_points(
                    centre,
                    confetti::square_counter(radius),
                    confetti::SQUARE_TILT,
                ),
            );
            push_corners(
                values,
                &confetti::square_points(
                    centre,
                    confetti::square_inner(radius),
                    -confetti::SQUARE_TILT,
                ),
            );
        }
        confetti::Form::OutlinedTriangle => {
            push_corners(values, &confetti::triangle(centre, radius));
            push_corners(
                values,
                &confetti::triangle(centre, confetti::triangle_counter(radius)),
            );
        }
        confetti::Form::PairedDots => {
            for (dot_centre, dot) in confetti::paired(centre, radius) {
                values.extend([
                    dot_centre.0.to_bits(),
                    dot_centre.1.to_bits(),
                    dot.to_bits(),
                ]);
            }
        }
    }
}

/// One plate's geometry as plain bits: the dots, the paper label, the zigzag
/// and the cropped disc on the expanded plate, then `C`'s backing and `F`'s
/// motif at the density's own size. Two fixtures that drew the same design would
/// answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    if density == Density::Expanded {
        values.push(confetti::DOTS as u32);
        values.push(confetti::DOT_RADIUS.to_bits());
        let first = confetti::dot(0);
        let last = confetti::dot(confetti::DOTS - 1);
        values.extend([
            first.0.to_bits(),
            first.1.to_bits(),
            last.0.to_bits(),
            last.1.to_bits(),
        ]);
        push_corners(
            &mut values,
            &confetti::label_quad(confetti::PLATE_HEIGHT, confetti::column_height(TEXT_SIZE)),
        );
        for point in confetti::zigzag() {
            values.extend([point.0.to_bits(), point.1.to_bits()]);
        }
        values.extend([
            confetti::CROPPED_CENTRE.0.to_bits(),
            confetti::CROPPED_CENTRE.1.to_bits(),
            confetti::CROPPED_RADIUS.to_bits(),
        ]);
    }
    push_backing(&mut values, cut, density);
    push_motif(&mut values, form, density);
    values
}

#[test]
fn the_confetti_sheet_fixture_is_row_one_at_treatment_nineteen() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 19 prints P = 14320 (PRD §11 table, §44), so P = [1, 4, 3, 2,
    // 0] and R = 0 reads F = 1, C = 0, E = 1 with D = 375863394 (PRD §44).
    let treatment = Treatment::new(19).unwrap();
    assert_eq!(permutation::permutation(treatment), [1, 4, 3, 2, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "14320");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 375_863_394,
            dye: 0,
            form: 1,
            index: 1,
        }
    );
    // F = 1 is the six-point burst and C = 0 the plain ground.
    assert_eq!(
        confetti::form_of(inputs.form),
        confetti::Form::SixPointBurst
    );
    assert_eq!(confetti::cut_of(inputs.cut), confetti::Cut::PlainGround);
    assert_eq!(confetti::bounce_at(0.), 0.);
}

#[test]
fn the_confetti_plate_pins_the_366_by_105_plate() {
    let expanded = confetti::EXPANDED;
    assert_eq!(expanded.width, 366.);
    assert_eq!(expanded.height, 105.);
    assert_eq!((expanded.narrowest, expanded.widest), (366., 366.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, confetti::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(confetti::V_PAD, 12.);
    assert_eq!(confetti::PLATE_WIDTH, 366.);
    assert_eq!(confetti::PLATE_HEIGHT, 105.);
    assert_eq!(confetti::CANVAS_WIDTH, 366.);
    assert_eq!(confetti::CANVAS_HEIGHT, 105.);
    assert_eq!(confetti::PROJECT_SCALE, 1.7);
    // The rail, the motif's rest line and its bounce are PRD §44's own.
    assert_eq!(confetti::RAIL_WIDTH, 70.);
    assert_eq!(confetti::MOTIF_Y, 39.);
    assert_eq!(confetti::BOUNCE, 7.);
    assert_eq!(confetti::TAB_MOTIF_RADIUS, 11.);
}

#[test]
fn the_confetti_lead_and_trail_pin_the_room() {
    // The text column starts after the 70-unit rail, the 26-unit backing, two
    // 6-unit gaps and the label's 8-unit pad: 142 px. It keeps the far end's 68
    // units and the label's 8-unit pad clear: 76 px. 366 − 142 − 76 = 148 px.
    assert_eq!(confetti::TEXT_LEAD, 142.);
    assert_eq!(confetti::TEXT_TRAIL, 76.);
    let room = 366. - confetti::TEXT_LEAD - confetti::TEXT_TRAIL;
    assert!((room - 148.).abs() < 1e-3, "{room}");
    // The paper label's 8-unit pad is exactly the text room's bounds.
    assert_eq!(confetti::LABEL_LEFT, confetti::TEXT_LEAD - 8.);
    assert_eq!(confetti::LABEL_RIGHT, 366. - confetti::TEXT_TRAIL + 8.);
    assert_eq!((confetti::LABEL_LEFT, confetti::LABEL_RIGHT), (134., 298.));
    // The backing ends 6 units before the label, and the label ends before the
    // far end begins.
    let backing_right = confetti::MOTIF_X + confetti::BACKING;
    assert!((confetti::LABEL_LEFT - backing_right - 6.).abs() < 1e-4);
    assert_eq!(backing_right, 128.);
    const {
        assert!(confetti::LABEL_RIGHT < confetti::ZIGZAG_X);
        assert!(confetti::LABEL_RIGHT < confetti::CROPPED_CENTRE.0 - confetti::CROPPED_RADIUS);
    }
}

#[test]
fn the_folded_tab_keeps_the_motif_box_and_radius() {
    let tab = confetti::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 0.);
    assert_eq!(tab.corners_right, 0.);
    assert_eq!(tab.corners_bottom_right, 0.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Confetti.metrics(Density::Tab), confetti::TAB);
    // The 26 × 26 canvas fills the 26 px art box, so one unit is one logical
    // pixel and the motif's 11-unit radius fits inside it.
    let frame = confetti::Frame::tab(tab);
    assert_eq!(frame.ux, 1.);
    assert_eq!(frame.uy, 1.);
    assert_eq!(confetti::TAB_BOX, 26.);
    assert_eq!(confetti::TAB_MOTIF_RADIUS, 11.);
    assert_eq!(confetti::TAB_BACKING, 13.);
    let rect = Rect::new(100., 20., 148., 32.);
    let mask = confetti::tab_box(rect, tab);
    assert_eq!(
        mask,
        Rect::new(108., 23., 26., 26.),
        "the 26 px motif box leads at the 8 px inset"
    );
}

#[test]
fn the_left_rail_pins_its_dots() {
    // A 70-unit rail filled with a 5 × 7 grid of 14-unit pitch, starting at
    // (7, 8), with 3.5-unit dots.
    assert_eq!(confetti::RAIL_WIDTH, 70.);
    assert_eq!(confetti::DOT_COLUMNS, 5);
    assert_eq!(confetti::DOT_ROWS, 7);
    assert_eq!(confetti::DOTS, 35);
    assert_eq!(confetti::DOT_RADIUS, 3.5);
    assert_eq!(confetti::DOT_PITCH_X, 14.);
    assert_eq!(confetti::DOT_PITCH_Y, 14.);
    assert_eq!(confetti::dot(0), (7., 8.));
    assert_eq!(confetti::dot(4), (63., 8.));
    assert_eq!(confetti::dot(confetti::DOTS - 1), (63., 92.));
    for index in 0..confetti::DOTS {
        let (x, y) = confetti::dot(index);
        let r = confetti::DOT_RADIUS;
        assert!(
            x - r >= 0. && x + r <= confetti::RAIL_WIDTH,
            "dot {index}: {x}"
        );
        assert!(
            y - r >= confetti::BORDER && y + r <= confetti::PLATE_HEIGHT - confetti::BORDER,
            "dot {index}: {y}"
        );
    }
    // Every dot is one step from its neighbours in its row and column.
    for column in 0..confetti::DOT_COLUMNS {
        let (x, _) = confetti::dot(column);
        assert_eq!(x, confetti::DOT_X + column as f32 * confetti::DOT_PITCH_X);
    }
    for row in 0..confetti::DOT_ROWS {
        let (_, y) = confetti::dot(row * confetti::DOT_COLUMNS);
        assert_eq!(y, confetti::DOT_Y + row as f32 * confetti::DOT_PITCH_Y);
    }
}

#[test]
fn the_paper_label_is_slightly_tilted_over_the_field() {
    // The paper label spans x = 134..298 at −0.035 radians about the plate's
    // vertical centre.
    assert_eq!((confetti::LABEL_LEFT, confetti::LABEL_RIGHT), (134., 298.));
    assert_eq!(confetti::LABEL_TILT, -0.035);
    let column = confetti::column_height(TEXT_SIZE);
    assert!((column - 52.2857).abs() < 1e-3, "{column}");
    let label = confetti::label_quad(confetti::PLATE_HEIGHT, column);
    // The top edge rises to the right by 164 · sin(0.035) ≈ 5.74.
    let rise = (label[0].1 - label[1].1).abs();
    assert!((rise - 164. * 0.035_f32.sin()).abs() < 1e-3, "{rise}");
    assert!(rise > 5. && rise < 6., "the label is tilted slightly");
    for (x, y) in label {
        assert!((confetti::BORDER..confetti::PLATE_WIDTH - confetti::BORDER).contains(&x));
        assert!((confetti::BORDER..confetti::PLATE_HEIGHT - confetti::BORDER).contains(&y));
    }
    // At 100% text the label is 74 units tall about the plate's centre.
    let half = confetti::label_half_height(confetti::PLATE_HEIGHT, column);
    assert!((half - 37.).abs() < 0.01, "{half}");
    assert!((confetti::CANVAS_HEIGHT / 2. - half - 15.5).abs() < 0.01);
    // The label sits past the backing and before the far end.
    assert!(
        label
            .iter()
            .all(|&(x, _)| x > confetti::MOTIF_X + confetti::BACKING)
    );
}

#[test]
fn the_paper_label_grows_with_the_text_and_contains_both_lines() {
    // At 100% and 200% text the rotated label contains the whole word column
    // (x 142..290, the column's top and bottom) and its own corners stay
    // inside the plate's 105-unit canvas.
    for (text_size, plate_height) in [
        (TEXT_SIZE, confetti::PLATE_HEIGHT),
        (
            TEXT_SIZE * 2.,
            confetti::column_height(TEXT_SIZE * 2.) + 2. * confetti::V_PAD,
        ),
    ] {
        let column = confetti::column_height(text_size);
        let uy = plate_height / confetti::CANVAS_HEIGHT;
        let half = confetti::label_half_height(plate_height, column);
        let label = confetti::label_quad(plate_height, column);
        for &(x, y) in &label {
            assert!(
                (0. ..=confetti::PLATE_WIDTH).contains(&x),
                "{text_size}: {x}"
            );
            assert!(
                (0. ..=confetti::CANVAS_HEIGHT).contains(&y),
                "{text_size}: {y}"
            );
        }
        let top = ((plate_height - column) / 2.) / uy;
        let bottom = ((plate_height + column) / 2.) / uy;
        for x in [
            confetti::TEXT_LEAD,
            confetti::PLATE_WIDTH - confetti::TEXT_TRAIL,
        ] {
            for y in [top, bottom] {
                assert!(
                    confetti::inside_label((x, y), plate_height, column),
                    "text_size {text_size}: ({x}, {y}) outside the label"
                );
            }
        }
        assert!(
            half > column / 2. / uy,
            "the label holds the column at {text_size}"
        );
    }
    // At 200% the label's padding is capped so the tilted corners stay inside
    // the plate, yet it still covers the column.
    let big = TEXT_SIZE * 2.;
    let plate = confetti::column_height(big) + 2. * confetti::V_PAD;
    let half = confetti::label_half_height(plate, confetti::column_height(big));
    let tilt_rise =
        (confetti::LABEL_RIGHT - confetti::LABEL_LEFT) / 2. * confetti::LABEL_TILT.abs().sin();
    assert!(
        half + tilt_rise + confetti::LABEL_EDGE / (plate / confetti::CANVAS_HEIGHT)
            <= confetti::CANVAS_HEIGHT / 2. + 1e-3
    );
}

#[test]
fn the_far_end_pins_the_zigzag() {
    // The zigzag: seven points, x = 304 + 9i, alternating y = 18 and 27.
    let zigzag = confetti::zigzag();
    assert_eq!(zigzag.len(), confetti::ZIGZAG);
    assert_eq!(confetti::ZIGZAG, 7);
    assert_eq!(zigzag[0], (304., 18.));
    assert_eq!(zigzag[1], (313., 27.));
    assert_eq!(zigzag[6], (358., 18.));
    assert_eq!(confetti::ZIGZAG_WIDTH, 3.);
    for (index, &(x, y)) in zigzag.iter().enumerate() {
        assert_eq!(x, confetti::ZIGZAG_X + index as f32 * confetti::ZIGZAG_STEP);
        let want = if index % 2 == 0 {
            confetti::ZIGZAG_TOP
        } else {
            confetti::ZIGZAG_BOTTOM
        };
        assert_eq!(y, want);
        assert!(
            (confetti::LABEL_RIGHT..=confetti::PLATE_WIDTH - confetti::BORDER).contains(&x),
            "the zigzag stays in the far end: {x}"
        );
    }
}

#[test]
fn the_far_end_pins_the_cropped_second_ink_disc() {
    // The cropped second-ink disc: centred on the right edge at (366, 68), 24
    // units in radius, so half of it is past the plate.
    assert_eq!(confetti::CROPPED_CENTRE, (366., 68.));
    assert_eq!(confetti::CROPPED_RADIUS, 24.);
    let disc = confetti::cropped_disc();
    assert_eq!(disc.len(), confetti::CIRCLE_SAMPLES);
    assert!(
        disc.iter().any(|&(x, _)| x > confetti::PLATE_WIDTH),
        "the disc reaches past the right edge and is cropped"
    );
    assert!(
        disc.iter().any(|&(x, _)| x < confetti::PLATE_WIDTH),
        "the disc still shows inside the plate"
    );
    for &(x, y) in &disc {
        let radius = ((x - 366.).powi(2) + (y - 68.).powi(2)).sqrt();
        assert!((radius - 24.).abs() < 1e-3, "{radius}");
        assert!(
            (confetti::BORDER..confetti::PLATE_HEIGHT - confetti::BORDER).contains(&y),
            "the disc stays inside the plate's height: {y}"
        );
    }
    const {
        assert!(confetti::CROPPED_CENTRE.0 + confetti::CROPPED_RADIUS > confetti::PLATE_WIDTH);
    }
}

#[test]
fn the_five_forms_are_named_in_order() {
    assert_eq!(confetti::form_of(0), confetti::Form::RingedCircle);
    assert_eq!(confetti::form_of(1), confetti::Form::SixPointBurst);
    assert_eq!(confetti::form_of(2), confetti::Form::NestedTiltedSquares);
    assert_eq!(confetti::form_of(3), confetti::Form::OutlinedTriangle);
    assert_eq!(confetti::form_of(4), confetti::Form::PairedDots);
}

#[test]
fn the_ringed_circle_pins_its_radii() {
    // The ringed circle: 15 / 9.375 / 4.2 expanded, 11 / 6.875 / 3.08 folded.
    assert_eq!(confetti::ringed(15.), (15., 9.375, 4.2));
    assert_eq!(confetti::ringed(11.), (11., 6.875, 3.08));
}

#[test]
fn the_six_point_burst_pins_its_twelve_vertices() {
    // The six-point burst: twelve vertices alternating 15 and 6.6, the first
    // point up, with a 3.3-unit centre counter.
    let burst = confetti::burst_points((0., 0.), 15.);
    assert_eq!(burst.len(), 12);
    assert!(near(burst[0], (0., -15.)), "{:?}", burst[0]);
    for (index, &(x, y)) in burst.iter().enumerate() {
        let radius = (x * x + y * y).sqrt();
        let want = if index % 2 == 0 { 15. } else { 15. * 0.44 };
        assert!((radius - want).abs() < 1e-3, "{index}: {radius}");
    }
    assert!((confetti::burst_counter(15.) - 3.3).abs() < 1e-4);
}

#[test]
fn the_nested_tilted_squares_pin_their_tilts() {
    // The nested tilted squares: a square whose corners stand on the radius,
    // its counter square and the inner square tilted the other way.
    assert!((confetti::square_outer(15.) - 15. * std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
    assert!((confetti::square_counter(15.) - 7.05).abs() < 1e-4);
    assert!((confetti::square_inner(15.) - 4.2).abs() < 1e-4);
    let outer =
        confetti::square_points((0., 0.), confetti::square_outer(15.), confetti::SQUARE_TILT);
    for &(x, y) in &outer {
        let radius = (x * x + y * y).sqrt();
        assert!(
            (radius - 15.).abs() < 1e-3,
            "the outer square corner on the radius: {radius}"
        );
    }
    const {
        assert!(confetti::SQUARE_TILT > 0.);
    }
}

#[test]
fn the_outlined_triangle_pins_its_outline() {
    // The outlined triangle: three points inscribed at radius 15, the first up,
    // around a 9.9-unit stock interior.
    let triangle = confetti::triangle((0., 0.), 15.);
    assert_eq!(triangle.len(), 3);
    assert!(near(triangle[0], (0., -15.)), "{:?}", triangle[0]);
    for &(x, y) in &triangle {
        assert!(((x * x + y * y).sqrt() - 15.).abs() < 1e-3);
    }
    assert!((confetti::triangle_counter(15.) - 9.9).abs() < 1e-3);
}

#[test]
fn the_paired_dots_pin_their_pair() {
    // The paired dots: two 7.5-unit discs at x = ±7.5, their outer edge on the
    // radius.
    let paired = confetti::paired((0., 0.), 15.);
    assert_eq!(paired.len(), 2);
    assert!(near(paired[0].0, (-7.5, 0.)), "{:?}", paired[0].0);
    assert!(near(paired[1].0, (7.5, 0.)), "{:?}", paired[1].0);
    assert_eq!(paired[0].1, 7.5);
    assert_eq!(paired[1].1, 7.5);
}

#[test]
fn every_form_fits_its_backing_and_the_tab_box() {
    // Every form's rim fits its backing and the folded tab's 11-unit radius
    // fits the 26 px box.
    for form in 0..5u8 {
        for density in [Density::Expanded, Density::Tab] {
            let centre = confetti::motif_centre(density);
            let radius = confetti::motif_radius(density);
            let backing = confetti::backing_half(density);
            for outline in confetti::rim_outline(form, centre, radius, confetti::rim_width(density))
            {
                for (x, y) in outline {
                    let distance = ((x - centre.0).powi(2) + (y - centre.1).powi(2)).sqrt();
                    assert!(
                        distance <= backing + 1e-3,
                        "form {form} {density:?} rim {distance} past the {backing} backing"
                    );
                }
            }
        }
    }
}

#[test]
fn past_the_tables_the_first_form_and_cut_are_read() {
    assert_eq!(confetti::clamped_form(5), 0);
    assert_eq!(confetti::form_of(9), confetti::Form::RingedCircle);
    assert_eq!(confetti::clamped_cut(4), 0);
    assert_eq!(confetti::cut_of(9), confetti::Cut::PlainGround);
    assert_eq!(confetti::motif_radius(Density::Expanded), 15.);
    assert_eq!(confetti::motif_radius(Density::Tab), 11.);
    assert_eq!(confetti::motif_centre(Density::Expanded), (102., 39.));
    assert_eq!(confetti::motif_centre(Density::Tab), (13., 13.));
}

#[test]
fn the_cuts_pin_the_four_backings() {
    assert_eq!(confetti::cut_of(0), confetti::Cut::PlainGround);
    assert_eq!(confetti::cut_of(1), confetti::Cut::ContrastingSquare);
    assert_eq!(confetti::cut_of(2), confetti::Cut::ThreeLines);
    assert_eq!(confetti::cut_of(3), confetti::Cut::DarkDisc);
    // The contrasting square is axis-aligned on its half-extent.
    assert_eq!(
        confetti::backing_square((0., 0.), 26.),
        [(-26., -26.), (26., -26.), (26., 26.), (-26., 26.)]
    );
    // The three lines: 52 units long, 3 thick, on a 14-unit pitch.
    let lines = confetti::backing_lines((0., 0.), 26., 14., 3.);
    assert_eq!(
        lines[0],
        [(-26., -15.5), (26., -15.5), (26., -12.5), (-26., -12.5)]
    );
    assert_eq!(
        lines[1],
        [(-26., -1.5), (26., -1.5), (26., 1.5), (-26., 1.5)]
    );
    assert_eq!(
        lines[2],
        [(-26., 12.5), (26., 12.5), (26., 15.5), (-26., 15.5)]
    );
    // The folded tab's lines: 26 units long, 2 thick, on an 8-unit pitch.
    let tab = confetti::backing_lines((13., 13.), 13., 8., 2.);
    assert_eq!(tab[0], [(0., 4.), (26., 4.), (26., 6.), (0., 6.)]);
    assert_eq!(tab[1], [(0., 12.), (26., 12.), (26., 14.), (0., 14.)]);
    assert_eq!(tab[2], [(0., 20.), (26., 20.), (26., 22.), (0., 22.)]);
    // The dark disc: 64 sampled points on the backing radius.
    let disc = confetti::backing_disc((0., 0.), 26.);
    assert_eq!(disc.len(), confetti::CIRCLE_SAMPLES);
    for (x, y) in disc {
        assert!(((x * x + y * y).sqrt() - 26.).abs() < 1e-3);
    }
    // The inks: the plain ground has none, the square and lines take the second
    // ink, the dark disc the deep ink.
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(confetti::backing_ink(0, reading), None);
    assert_eq!(
        confetti::backing_ink(1, reading),
        Some(confetti::second(reading))
    );
    assert_eq!(
        confetti::backing_ink(2, reading),
        Some(confetti::second(reading))
    );
    assert_eq!(
        confetti::backing_ink(3, reading),
        Some(confetti::deep(reading))
    );
    assert_ne!(confetti::second(reading), confetti::deep(reading));
}

#[test]
fn the_motif_bounces_by_seven_units_about_y_39_and_freezes_at_the_midpoint() {
    assert_eq!(confetti::BOUNCE, 7.);
    assert_eq!(confetti::MOTIF_Y, 39.);
    assert_eq!(confetti::BOUNCE_RATE, 1.4);
    // A plate that may not animate stands at the midpoint y = 39.
    assert_eq!(confetti::bounce(false), 0.);
    assert_eq!(confetti::bounce_at(0.), 0.);
    assert!((confetti::MOTIF_Y + confetti::bounce(false) - 39.).abs() < 1e-6);
    // The bounce reaches +7 and −7 a quarter turn apart and returns to the
    // midpoint at the full turn.
    let period = f64::from(std::f32::consts::TAU) / confetti::BOUNCE_RATE;
    assert!((confetti::bounce_at(period / 4.) - 7.).abs() < 1e-3);
    assert!((confetti::bounce_at(3. * period / 4.) + 7.).abs() < 1e-3);
    assert!(confetti::bounce_at(period).abs() < 1e-3);
    assert!((confetti::bounce_at(period / 4. + 1.) - confetti::bounce_at(1.)).abs() > 1e-3);
    assert!((confetti::bounce_at(1. + period) - confetti::bounce_at(1.)).abs() < 1e-4);
    // A huge elapsed time is reduced in f64 first, so the bounce stays bounded.
    for elapsed in [1_000_003., 86_400. * 30.] {
        let offset = confetti::bounce_at(elapsed);
        assert!(offset.abs() <= 7. + 1e-3, "{elapsed}: {offset}");
    }
    let running = confetti::bounce(true);
    assert!(running.abs() <= 7. + 1e-3, "{running}");
    // The offset actually depends on whether the plate animates: frozen at the
    // midpoint where it may not, and moving by the bounce where it may.
    assert_eq!(confetti::bounce_elapsed(false, period / 4.), 0.);
    assert!((confetti::bounce_elapsed(true, period / 4.) - 7.).abs() < 1e-3);
    assert_ne!(
        confetti::bounce_elapsed(true, period / 4.),
        confetti::bounce_elapsed(false, period / 4.)
    );
    // The folded tab never bounces; the expanded plate follows animates.
    assert_eq!(confetti::scene_bounce(Density::Tab, true), 0.);
    assert_eq!(confetti::scene_bounce(Density::Expanded, false), 0.);
    // At both extremes the motif and its rim stay inside the 26-unit backing:
    // 15-unit motif + 7-unit bounce + 2-unit rim = 24 ≤ 26.
    let extremity = confetti::MOTIF_RADIUS + confetti::BOUNCE + confetti::RIM;
    assert!((extremity - 24.).abs() < 1e-4);
    assert!(extremity <= confetti::BACKING);
    assert!(
        confetti::MOTIF_Y - extremity >= 39. - confetti::BACKING
            && confetti::MOTIF_Y + extremity <= 39. + confetti::BACKING
    );
}

#[test]
fn the_three_bar_rim_is_clipped_to_the_bars() {
    // `C` 2's rim is painted only where the three bars stand, so a polygon over
    // the middle bar answers the bar's own band, and one above the bars misses
    // the bottom bar entirely.
    let bars = confetti::backing_lines(
        (102., 39.),
        confetti::BACKING,
        confetti::LINE_PITCH,
        confetti::LINE_THICKNESS,
    );
    let square = confetti::backing_square((102., 39.), 20.);
    let clipped = confetti::clip_to_rect(&square, &bars[1]);
    assert_eq!(clipped.len(), 4);
    for &(x, y) in &clipped {
        assert!((76. - 1e-3..=128. + 1e-3).contains(&x), "{x}");
        assert!((37.5 - 1e-3..=40.5 + 1e-3).contains(&y), "{y}");
    }
    let above = confetti::rotated_rect((102., 10.), 4., 4., 0.);
    assert!(confetti::clip_to_rect(&above, &bars[2]).is_empty());
}

#[test]
fn the_burst_and_dark_disc_pair_keeps_its_outer_contour() {
    // Fixture 20 holds R = 15, the dark brown #674937, and reads F = 1 (the
    // six-point burst) with C = 3 (the dark disc). The burst's dye sits at
    // 2.16:1 on the deep disc, so a rim is drawn about the burst's silhouette.
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(15, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(DYES[15], 0x674937);
    let backing = confetti::backing_ink(3, reading).expect("the dark disc");
    assert_eq!(backing, confetti::deep(reading));
    assert!(
        confetti::merges(3, reading),
        "the burst and the dark disc merge under the graphic floor"
    );
    assert!(spaceport_settings::contrast::ratio(reading.mark, backing) < palette::GRAPHIC_CONTRAST);
    let rim = confetti::rim_ink(reading, backing);
    assert!(
        spaceport_settings::contrast::ratio(rim, reading.mark) >= palette::GRAPHIC_CONTRAST,
        "the rim stands off the burst"
    );
    assert!(
        spaceport_settings::contrast::ratio(rim, backing) >= palette::GRAPHIC_CONTRAST,
        "the rim stands off the dark disc"
    );
    // The rim follows the burst's own twelve points, grown by two units, and
    // stays inside the backing at either end of the bounce.
    let outline = confetti::rim_outline(1, (102., 39.), confetti::MOTIF_RADIUS, confetti::RIM);
    assert_eq!(outline.len(), 1);
    assert_eq!(outline[0].len(), 12);
    for &(x, y) in &outline[0] {
        let distance = ((x - 102.).powi(2) + (y - 39.).powi(2)).sqrt();
        assert!(distance <= 17. + 1e-3, "{distance}");
        assert!(distance + confetti::BOUNCE <= confetti::BACKING + 1e-3);
    }
    // A bright dye on the same disc already clears the floor, so no rim is
    // needed: the rule follows the real contrast rather than the pair.
    let bright = reading_of(12, ColorMode::Full, Tint::Theme, &theme);
    assert!(
        !confetti::merges(3, bright),
        "dye 12's deep ink stands off its mark"
    );
}

#[test]
fn confetti_is_style_nineteen_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 19 is Confetti; 13 is Truss, 14 is Rose Window, 15 is Cassette,
    // 16 is Primary, 18 is Broadside, 20 is Afterimage, 21 is Interchange, 22
    // is Flyback, 23 is Contact Sheet, 24 is Patchbay, 25 is Phase Portrait,
    // and 17 is a treatment this build does not draw yet.
    assert_eq!(Style::of(Treatment::new(19).unwrap()), Style::Confetti);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(18).unwrap()), Style::Broadside);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(21).unwrap()), Style::Interchange);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(
        Style::Confetti.metrics(Density::Expanded),
        confetti::EXPANDED
    );
    assert_eq!(Style::Confetti.stub(), 0.);
    assert_eq!(Style::Confetti.project_size(16.), 16. * 1.7);
    assert_eq!(Style::Confetti.lead(), confetti::TEXT_LEAD);
    assert_eq!(Style::Confetti.trail(), confetti::TEXT_TRAIL);
    assert_eq!(Style::Confetti.pad(), confetti::V_PAD);
}

#[test]
fn the_confetti_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = confetti_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 366.);
    assert_eq!(expanded.rect.height(), 105.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - confetti::TEXT_LEAD - confetti::TEXT_TRAIL;
    assert!((text_room - 148.).abs() < 0.01, "{text_room}");
    // The mask is the whole plate inside its 1 px border: the art canvas covers
    // the plate.
    assert_eq!(expanded.mask, confetti::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + confetti::BORDER);
    assert_eq!(expanded.mask.width(), 366. - 2. * confetti::BORDER);
    assert_eq!(expanded.mask.height(), 105. - 2. * confetti::BORDER);
    // The folded tab keeps the 26 px motif box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, confetti::tab_box(tab.rect, confetti::TAB));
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
fn the_project_is_fitted_to_the_room_the_lead_leaves() {
    let identity = confetti_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - confetti::TEXT_LEAD - confetti::TEXT_TRAIL;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the room the rail, motif and far end leave"
    );
    // A longer heading is elided in the middle, whole graphemes kept, and never
    // crosses the far-end zone.
    let heading = confetti_identity("Sidebar rewrite and review");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(
        advance(Role::Project, project, confetti::PROJECT_SCALE * TEXT_SIZE) <= text_room + 1e-3
    );
    let long = confetti_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(Role::Project, project, confetti::PROJECT_SCALE * TEXT_SIZE);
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
    let cjk = confetti_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, confetti::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    // The grown plate keeps its words: the model's two lines and padding fit
    // the grown height, and the grown height is the standard content height.
    let content = measure::body_height(confetti::PROJECT_SCALE * big)
        + measure::body_height(big)
        + confetti::EXPANDED.gap;
    assert!(
        grown.rect.height() >= content + 2. * confetti::V_PAD - 1e-3,
        "the grown plate {} is under {}",
        grown.rect.height(),
        content + 2. * confetti::V_PAD
    );
    assert!(grown.rect.height() > confetti::EXPANDED.height);
}

#[test]
fn confetti_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = confetti_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(
        roles(&expanded.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded.display, Role::Host), Some("tinyboi"));
    assert_eq!(text(&expanded.display, Role::Ordinal), Some("#1"));
    assert_eq!(text(&expanded.display, Role::Code), Some("KJ"));
    assert_eq!(expanded.display.stub, None);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.display.stub, None);
    assert_eq!(text(&tab.display, Role::Ordinal), Some("#1"));
}

#[test]
fn equal_cuts_and_forms_are_different_confettis() {
    // Equal cuts with different forms draw different motifs, and equal forms
    // with different cuts draw different backings.
    for cut in 0..4u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 5, "C = {cut} repeats a motif");
        let folded: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Tab))
            .collect();
        assert_eq!(folded.len(), 5, "folded C = {cut} repeats a motif");
    }
    for form in 0..5u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
            .map(|cut| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 4, "F = {form} repeats a backing");
        let folded: std::collections::BTreeSet<Vec<u32>> =
            (0..4u8).map(|cut| shape(form, cut, Density::Tab)).collect();
        assert_eq!(folded.len(), 4, "folded F = {form} repeats a backing");
    }
}
