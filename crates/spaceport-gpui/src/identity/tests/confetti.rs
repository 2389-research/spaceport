// ABOUTME: Pins Confetti (Atlas volumeArt ix = 3): the 366 × 105 plate, its rail, dots, tilted label, motif, backing and far end.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::confetti;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, commit};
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

/// The tint hue the plate's study stops use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    confetti::hue(tint, theme.primary())
}

/// The plate's material on the Atlas light study's paper: the `volumeInk` `k =
/// 18` stock, both field and label face, then the reading's floors over it.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    let hue = hue_of(tint, theme);
    Reading::of(Some(confetti::stock(wash, mode, hue)), field, theme)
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

/// `C`'s backing pushed into a shape signature at the density's own radius.
fn push_backing(values: &mut Vec<u32>, cut: u8, density: Density) {
    let centre = confetti::motif_centre(density);
    let radius = confetti::motif_radius(density);
    values.push(u32::from(confetti::clamped_cut(cut)));
    match confetti::cut_of(cut) {
        confetti::Cut::PlainGround => {}
        confetti::Cut::ContrastingSquare => {
            push_corners(values, &confetti::backing_square(centre, radius));
        }
        confetti::Cut::ThreeLines => {
            let pitch = radius * confetti::LINE_PITCH;
            for line in confetti::backing_lines(centre, radius, pitch, confetti::LINE_THICKNESS) {
                push_corners(values, &line);
            }
        }
        confetti::Cut::DarkDisc => push_corners(
            values,
            &confetti::backing_disc(centre, radius * confetti::DISC_RADIUS),
        ),
    }
}

/// `F`'s motif pushed into a shape signature at the density's own radius.
fn push_motif(values: &mut Vec<u32>, form: u8, density: Density) {
    let centre = confetti::motif_centre(density);
    let radius = confetti::motif_radius(density);
    values.push(u32::from(confetti::clamped_form(form)));
    match confetti::form_of(form) {
        confetti::Form::RingedCircle => {
            values.push(confetti::ring_width(radius).to_bits());
        }
        confetti::Form::SixPointBurst => {
            push_corners(values, &confetti::burst_points(centre, radius));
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
                    confetti::square_inner(radius),
                    confetti::SQUARE_TILT,
                ),
            );
        }
        confetti::Form::OutlinedTriangle => {
            push_corners(values, &confetti::triangle(centre, radius));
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

/// One plate's geometry as plain bits: the dots, the slanted lines, the tilted
/// label slabs, the zigzag and the cropped disc on the expanded plate, then
/// `C`'s backing and `F`'s motif at the density's own size. Two fixtures that
/// drew the same design would answer the same shape.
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
        for (from, to) in confetti::slanted_lines() {
            values.extend([
                from.0.to_bits(),
                from.1.to_bits(),
                to.0.to_bits(),
                to.1.to_bits(),
            ]);
        }
        for slab in confetti::label_slabs() {
            push_corners(&mut values, &slab);
        }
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
fn the_confetti_plate_pins_the_atlas_geometry() {
    let expanded = confetti::EXPANDED;
    assert_eq!(expanded.width, 366.);
    assert_eq!(expanded.height, 105.);
    assert_eq!((expanded.narrowest, expanded.widest), (366., 366.));
    // Atlas k = 18 is the CSS class t18: `.folio.t18 { border-radius: 0 }`.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, confetti::LINE_GAP);
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, confetti::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(confetti::V_PAD, 12.);
    assert_eq!(
        (
            confetti::PLATE_WIDTH,
            confetti::PLATE_HEIGHT,
            confetti::CANVAS_WIDTH,
            confetti::CANVAS_HEIGHT
        ),
        (366., 105., 366., 105.)
    );
    // The Atlas draws the project at 31 px against the detail's 16 px.
    assert_eq!(confetti::PROJECT_SIZE, 31.);
    assert_eq!(confetti::DETAIL_SIZE, 16.);
    assert!((confetti::PROJECT_SCALE - 1.9375).abs() < 1e-6);
    assert_eq!(confetti::BASELINE_SPAN, 22.);
    assert_eq!(
        confetti::LINE_GAP,
        confetti::BASELINE_SPAN - confetti::DETAIL_SIZE
    );
    // The Atlas `ix === 3` bounds and motif: (33, 39), radius 22, bounce 7 at
    // 2 radians a second, and the tab's (14, 14) at radius 11.
    assert_eq!(confetti::RAIL_WIDTH, 70.);
    assert_eq!((confetti::MOTIF_X, confetti::MOTIF_Y), (33., 39.));
    assert_eq!(confetti::TAB_CENTRE, (14., 14.));
    assert_eq!(confetti::MOTIF_RADIUS, 22.);
    assert_eq!(confetti::TAB_MOTIF_RADIUS, 11.);
    assert_eq!(confetti::BOUNCE, 7.);
    assert_eq!(confetti::BOUNCE_RATE, 2.);
}

#[test]
fn the_volume_ink_row_pins_the_study_stops() {
    // The Atlas `volumeInk` row for k = 18 is `ffb5cf 161426 16c9ba 7346db
    // ffe63b`, with the Full-colour field literals odd teal and even pink.
    assert_eq!(confetti::STUDY_PAPER, 0xFFB5CF);
    assert_eq!(confetti::STUDY_INK, 0x161426);
    assert_eq!(confetti::STUDY_A, 0x16C9BA);
    assert_eq!(confetti::STUDY_B, 0x7346DB);
    assert_eq!(confetti::STUDY_Y, 0xFFE63B);
    assert_eq!(confetti::FIELD_ODD, 0xA4E8EA);
    assert_eq!(confetti::FIELD_EVEN, 0xFFB1C8);
    assert_eq!(confetti::PAPER_DYE_SHARE, 0.18);
    assert_eq!(confetti::INK_DYE_SHARE, 0.11);
    assert_eq!(confetti::SOFT_SHARE, 0.52);
    assert_eq!(confetti::A_SHARE, 0.14);
    assert_eq!(confetti::B_SHARE, 0.22);
    assert_eq!(confetti::Y_SHARE, 0.45);
}

#[test]
fn the_confetti_lead_and_trail_pin_the_centred_text_column() {
    // One column: the Atlas project maximum 219 px centred at x = 178, leaving
    // 68.5 px lead and 78.5 px trail on the 366 px plate.
    assert_eq!(confetti::TEXT_CENTRE_X, 178.);
    assert_eq!(confetti::TEXT_COLUMN_WIDTH, 219.);
    assert_eq!(confetti::TEXT_LEAD, 68.5);
    assert_eq!(confetti::TEXT_TRAIL, 78.5);
    assert_eq!(
        confetti::TEXT_LEAD + confetti::TEXT_COLUMN_WIDTH + confetti::TEXT_TRAIL,
        confetti::PLATE_WIDTH
    );
    // The 219 px column sits 4.5 px inside the 228-unit label face each side.
    assert_eq!(confetti::LABEL_FACE_WIDTH, 228.);
    assert_eq!(
        (confetti::LABEL_FACE_WIDTH - confetti::TEXT_COLUMN_WIDTH) / 2.,
        4.5
    );
    // The word column is the 1.9375× project line, the gap and the 12 px body.
    let column = confetti::column_height(TEXT_SIZE);
    assert!((column - 41.25).abs() < 1e-4, "{column}");
    // The standard 105 px plate holds it inside the tilted face's band, with
    // 2 px spare; the plate grows only when the face no longer holds the
    // column and the tilt's rise (AX-02).
    assert_eq!(confetti::expanded_height(column), 105.);
    assert!(
        confetti::label_band(105.) >= column + 2. * confetti::LABEL_V_PAD - 1e-3,
        "{}",
        confetti::label_band(105.)
    );
    let big = TEXT_SIZE * 2.;
    let grown_column = confetti::column_height(big);
    let grown = confetti::expanded_height(grown_column);
    assert!(grown > 105., "{grown}");
    assert!(
        (confetti::label_band(grown) - grown_column).abs() < 1e-3,
        "{} against {grown_column}",
        confetti::label_band(grown)
    );
    // The tilt's rise is 219 · .035 across the column.
    assert!((confetti::LABEL_TILT_RISE - 219. * 0.035).abs() < 1e-4);
}

#[test]
fn the_folded_tab_keeps_the_atlas_mini_box_and_square_corners() {
    let tab = confetti::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // Atlas k = 18 is `t18`: the mini rule gives 0 px corners.
    assert_eq!(tab.corners_left, 0.);
    assert_eq!(tab.corners_right, 0.);
    assert_eq!(tab.corners_bottom_right, 0.);
    assert_eq!(confetti::TAB_CORNER, 0.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Confetti.metrics(Density::Tab), confetti::TAB);
    // The 28 × 28 mini canvas fills the 26 px art box at 26 / 28 per unit.
    let frame = confetti::Frame::tab(tab);
    let unit = 26. / 28.;
    assert!((frame.ux - unit).abs() < 1e-6);
    assert!((frame.uy - unit).abs() < 1e-6);
    assert_eq!(confetti::TAB_BOX, 28.);
    assert_eq!(confetti::TAB_MOTIF_RADIUS, 11.);
    let rect = Rect::new(100., 20., 148., 32.);
    let mask = confetti::tab_box(rect, tab);
    assert_eq!(
        mask,
        Rect::new(108., 23., 26., 26.),
        "the 26 px art box leads at the 8 px inset"
    );
}

#[test]
fn the_left_rail_pins_the_atlas_dots() {
    // `dots(9, 6, 56, 96, 9, 1.7, F)`: seven columns on a 9-unit pitch from
    // (9, 6), eleven rows, odd rows inset 4.5, dots of radius 1.7.
    assert_eq!(confetti::RAIL_WIDTH, 70.);
    assert_eq!(confetti::DOT_COLUMNS, 7);
    assert_eq!(confetti::DOT_ROWS, 11);
    assert_eq!(confetti::DOTS, 77);
    assert_eq!(confetti::DOT_RADIUS, 1.7);
    assert_eq!(confetti::DOT_X, 9.);
    assert_eq!(confetti::DOT_Y, 6.);
    assert_eq!(confetti::DOT_PITCH, 9.);
    assert_eq!(confetti::dot(0), (9., 6.));
    assert_eq!(confetti::dot(6), (63., 6.));
    assert_eq!(confetti::dot(7), (13.5, 15.));
    assert_eq!(confetti::dot(confetti::DOTS - 1), (63., 96.));
    for index in 0..confetti::DOTS {
        let (x, y) = confetti::dot(index);
        let r = confetti::DOT_RADIUS;
        assert!(
            x - r >= 0. && x + r <= confetti::RAIL_WIDTH,
            "dot {index}: {x}"
        );
        assert!(y + r <= confetti::PLATE_HEIGHT, "dot {index}: {y}");
    }
    for column in 0..confetti::DOT_COLUMNS {
        let (x, _) = confetti::dot(column);
        assert_eq!(x, confetti::DOT_X + column as f32 * confetti::DOT_PITCH);
    }
    for row in 0..confetti::DOT_ROWS {
        let (_, y) = confetti::dot(row * confetti::DOT_COLUMNS);
        assert_eq!(y, confetti::DOT_Y + row as f32 * confetti::DOT_PITCH);
        let inset = if row % 2 == 0 {
            0.
        } else {
            confetti::DOT_PITCH / 2.
        };
        let (x, _) = confetti::dot(row * confetti::DOT_COLUMNS);
        assert_eq!(x, confetti::DOT_X + inset);
    }
}

#[test]
fn the_slanted_lines_pin_the_atlas_geometry() {
    // `for (i = 0; i < 6; i++) ln(215 + 18i, 0, 228 + 18i, 22, F, 3)`.
    let lines = confetti::slanted_lines();
    assert_eq!(lines.len(), confetti::STROKE_LINES);
    assert_eq!(confetti::STROKE_LINES, 6);
    assert_eq!(confetti::LINE_STROKE, 3.);
    assert_eq!(lines[0], ((215., 0.), (228., 22.)));
    assert_eq!(lines[5], ((305., 0.), (318., 22.)));
    for (index, &(from, to)) in lines.iter().enumerate() {
        let x = confetti::LINE_X + index as f32 * confetti::LINE_STEP;
        assert_eq!(from, (x, 0.));
        assert_eq!(to, (x + confetti::LINE_SKEW, confetti::LINE_HEIGHT));
        assert_eq!(confetti::LINE_STEP, 18.);
        assert_eq!(confetti::LINE_SKEW, 13.);
        assert_eq!(confetti::LINE_HEIGHT, 22.);
    }
}

#[test]
fn the_paper_label_slabs_pin_the_atlas_tilt() {
    // `at(180, 50, −.035)`: the two ink slabs and the paper face in its frame.
    assert_eq!(confetti::LABEL_CENTRE, (180., 50.));
    assert!((confetti::LABEL_TILT + 0.035).abs() < 1e-6);
    assert_eq!(
        confetti::LABEL_SLABS,
        [
            (-114., -32., 237., 78.),
            (-119., -37., 234., 76.),
            (-116., -34., 228., 70.)
        ]
    );
    assert_eq!(confetti::LABEL_FACE_WIDTH, 228.);
    assert_eq!(confetti::LABEL_FACE_HEIGHT, 70.);
    assert!(near(confetti::label_point(0., 0.), (180., 50.)));
    let slabs = confetti::label_slabs();
    for slab in slabs {
        for (x, y) in slab {
            assert!(
                (0. ..=confetti::PLATE_WIDTH).contains(&x)
                    && (0. ..=confetti::PLATE_HEIGHT).contains(&y),
                "slab point ({x}, {y}) left the plate"
            );
        }
    }
    // The paper face's centre is the frame's local (−2, 1).
    let centre = confetti::label_face_centre();
    assert!(near(
        centre,
        confetti::label_point(
            confetti::LABEL_SLABS[2].0 + confetti::LABEL_FACE_WIDTH / 2.,
            confetti::LABEL_SLABS[2].1 + confetti::LABEL_FACE_HEIGHT / 2.
        )
    ));
    assert!(confetti::inside_label_face(centre));
    assert!(!confetti::inside_label_face((0., 0.)));
    // The column spans 68.5..287.5 and stays inside the tilted face at the
    // top and bottom of its 41.25 px column at 100% text.
    let column = confetti::column_height(TEXT_SIZE);
    let band = confetti::label_band(confetti::PLATE_HEIGHT);
    for x in [
        confetti::TEXT_LEAD,
        confetti::TEXT_LEAD + confetti::TEXT_COLUMN_WIDTH,
    ] {
        for y in [centre.1 - band / 2., centre.1 + band / 2.] {
            assert!(
                confetti::inside_label_face((x, y)),
                "({x}, {y}) outside the tilted face"
            );
        }
    }
    assert!(band >= column);
}

#[test]
fn the_far_end_pins_the_zigzag() {
    // The Atlas polyline: seven explicit points, stroked 5 units in Y.
    let zigzag = confetti::zigzag();
    assert_eq!(
        zigzag,
        [
            (266., 81.),
            (280., 59.),
            (294., 76.),
            (307., 55.),
            (321., 72.),
            (336., 52.),
            (351., 67.)
        ]
    );
    assert_eq!(zigzag, confetti::ZIGZAG);
    assert_eq!(confetti::ZIGZAG_WIDTH, 5.);
    for &(x, y) in &zigzag {
        assert!(x <= confetti::PLATE_WIDTH && y <= confetti::PLATE_HEIGHT);
    }
}

#[test]
fn the_far_end_pins_the_cropped_companion_disc() {
    // `disk(339, 79, 54, B)`: past the plate's right and foot edges.
    assert_eq!(confetti::CROPPED_CENTRE, (339., 79.));
    assert_eq!(confetti::CROPPED_RADIUS, 54.);
    let disc = confetti::cropped_disc();
    assert_eq!(disc.len(), confetti::CIRCLE_SAMPLES);
    assert!(confetti::CROPPED_CENTRE.0 + confetti::CROPPED_RADIUS > confetti::PLATE_WIDTH);
    assert!(confetti::CROPPED_CENTRE.1 + confetti::CROPPED_RADIUS > confetti::PLATE_HEIGHT);
    assert!(
        disc.iter()
            .any(|&(x, y)| x < confetti::PLATE_WIDTH && y < confetti::PLATE_HEIGHT),
        "the disc still shows inside the plate"
    );
    for &(x, y) in &disc {
        let radius = ((x - confetti::CROPPED_CENTRE.0).powi(2)
            + (y - confetti::CROPPED_CENTRE.1).powi(2))
        .sqrt();
        assert!((radius - confetti::CROPPED_RADIUS).abs() < 1e-3, "{radius}");
    }
}

#[test]
fn the_five_forms_are_named_in_order() {
    assert_eq!(confetti::form_of(0), confetti::Form::RingedCircle);
    assert_eq!(confetti::form_of(1), confetti::Form::SixPointBurst);
    assert_eq!(confetti::form_of(2), confetti::Form::NestedTiltedSquares);
    assert_eq!(confetti::form_of(3), confetti::Form::OutlinedTriangle);
    assert_eq!(confetti::form_of(4), confetti::Form::PairedDots);
    // The ringed circle's accent disc of radius r carries an `.16r` ink ring.
    assert_eq!(confetti::RING_STROKE, 0.16);
    assert!((confetti::ring_width(22.) - 3.52).abs() < 1e-4);
    assert!((confetti::ring_width(11.) - 1.76).abs() < 1e-4);
}

#[test]
fn the_six_point_burst_pins_its_twelve_vertices() {
    // `burst(x, y, 6, r*.52, r, F)`: first point east, outer r, valleys .52r.
    let burst = confetti::burst_points((0., 0.), 22.);
    assert_eq!(burst.len(), 12);
    assert!(near(burst[0], (22., 0.)), "{:?}", burst[0]);
    for (index, &(x, y)) in burst.iter().enumerate() {
        let radius = (x * x + y * y).sqrt();
        let want = if index % 2 == 0 { 22. } else { 22. * 0.52 };
        assert!((radius - want).abs() < 1e-3, "{index}: {radius}");
        let angle = index as f32 * std::f32::consts::PI / 6.;
        assert!(near((x, y), confetti::polar((0., 0.), want, angle)));
    }
    assert_eq!(confetti::BURST_INNER, 0.52);
}

#[test]
fn the_nested_tilted_squares_pin_their_tilts() {
    // `at(x, y, .5)`: outer 1.6r (half .8r) ink and inner 1.06r (half .53r)
    // yellow, both turned .5 radians.
    assert!((confetti::square_outer(22.) - 17.6).abs() < 1e-4);
    assert!((confetti::square_inner(22.) - 11.66).abs() < 1e-4);
    assert_eq!(confetti::SQUARE_OUTER, 0.8);
    assert_eq!(confetti::SQUARE_INNER, 0.53);
    assert_eq!(confetti::SQUARE_TILT, 0.5);
    let outer =
        confetti::square_points((0., 0.), confetti::square_outer(22.), confetti::SQUARE_TILT);
    let inner =
        confetti::square_points((0., 0.), confetti::square_inner(22.), confetti::SQUARE_TILT);
    for &(x, y) in &outer {
        assert!(
            ((x * x + y * y).sqrt() - 17.6 * std::f32::consts::SQRT_2).abs() < 1e-3,
            "outer corner on the rotated square"
        );
        assert_eq!(outer.len(), 4);
    }
    for (a, b) in outer.iter().zip(inner.iter()) {
        let outer_angle = a.1.atan2(a.0);
        let inner_angle = b.1.atan2(b.0);
        assert!(
            (outer_angle - inner_angle).abs() < 1e-4,
            "both share .5 rad"
        );
    }
}

#[test]
fn the_outlined_triangle_pins_its_outline() {
    // `poly([[x − r, y + r], [x + r, y + r], [x, y − r]], A, F, 2)`.
    let triangle = confetti::triangle((0., 0.), 22.);
    assert_eq!(triangle, [(-22., 22.), (22., 22.), (0., -22.)]);
    assert_eq!(confetti::TRIANGLE_STROKE, 2.);
}

#[test]
fn the_paired_dots_pin_their_diagonal_pair() {
    // `for (q of [−1, 1]) disk(x + q*r*.4, y + q*r*.4, r*.57, A, F, 1.6)`.
    let paired = confetti::paired((0., 0.), 22.);
    assert_eq!(paired.len(), 2);
    assert!(near(paired[0].0, (-8.8, -8.8)), "{:?}", paired[0].0);
    assert!(near(paired[1].0, (8.8, 8.8)), "{:?}", paired[1].0);
    assert!((paired[0].1 - 12.54).abs() < 1e-3);
    assert!((paired[1].1 - 12.54).abs() < 1e-3);
    assert_eq!(confetti::PAIR_OFFSET, 0.4);
    assert_eq!(confetti::PAIR_RADIUS, 0.57);
    assert_eq!(confetti::PAIR_STROKE, 1.6);
}

#[test]
fn every_form_and_backing_fits_the_plate_and_the_tab_box() {
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for density in [Density::Expanded, Density::Tab] {
                let (base_x, base_y) = confetti::motif_centre(density);
                let radius = confetti::motif_radius(density);
                let (width, height) = match density {
                    Density::Expanded => (confetti::PLATE_WIDTH, confetti::PLATE_HEIGHT),
                    Density::Tab => (confetti::TAB_BOX, confetti::TAB_BOX),
                };
                let bounces: &[f32] = match density {
                    Density::Expanded => &[-confetti::BOUNCE, 0., confetti::BOUNCE],
                    Density::Tab => &[0.],
                };
                for &bounce in bounces {
                    let centre = (base_x, base_y + bounce);
                    let mut points = Vec::new();
                    match confetti::cut_of(cut) {
                        confetti::Cut::PlainGround => {}
                        confetti::Cut::ContrastingSquare => points.extend(
                            confetti::backing_square(centre, confetti::backing_half(density)),
                        ),
                        confetti::Cut::ThreeLines => {
                            for line in confetti::backing_lines(
                                centre,
                                radius,
                                radius * confetti::LINE_PITCH,
                                confetti::LINE_THICKNESS,
                            ) {
                                points.extend(line);
                            }
                        }
                        confetti::Cut::DarkDisc => points.extend(confetti::backing_disc(
                            centre,
                            confetti::backing_disc_radius(density),
                        )),
                    }
                    points.extend(confetti::circle(centre, radius));
                    points.extend(confetti::burst_points(centre, radius));
                    points.extend(confetti::triangle(centre, radius));
                    points.extend(confetti::square_points(
                        centre,
                        confetti::square_outer(radius),
                        confetti::SQUARE_TILT,
                    ));
                    points.extend(confetti::square_points(
                        centre,
                        confetti::square_inner(radius),
                        confetti::SQUARE_TILT,
                    ));
                    for (dot_centre, dot) in confetti::paired(centre, radius) {
                        points.extend(confetti::circle(dot_centre, dot));
                    }
                    for (x, y) in points {
                        assert!(
                            (0. ..=width).contains(&x) && (0. ..=height).contains(&y),
                            "form {form} cut {cut} {density:?} bounce {bounce}: ({x}, {y}) left the {width} × {height} canvas"
                        );
                    }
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
    assert_eq!(confetti::motif_radius(Density::Expanded), 22.);
    assert_eq!(confetti::motif_radius(Density::Tab), 11.);
    assert_eq!(confetti::motif_centre(Density::Expanded), (33., 39.));
    assert_eq!(confetti::motif_centre(Density::Tab), (14., 14.));
}

#[test]
fn the_cuts_pin_the_four_backings() {
    assert_eq!(confetti::cut_of(0), confetti::Cut::PlainGround);
    assert_eq!(confetti::cut_of(1), confetti::Cut::ContrastingSquare);
    assert_eq!(confetti::cut_of(2), confetti::Cut::ThreeLines);
    assert_eq!(confetti::cut_of(3), confetti::Cut::DarkDisc);
    // C = 1: the axis-aligned 44 × 44 square.
    assert_eq!(
        confetti::backing_square((0., 0.), 22.),
        [(-22., -22.), (22., -22.), (22., 22.), (-22., 22.)]
    );
    // C = 2: three 44-unit lines, 3 thick, at y = 0, ±.66r = ±14.52.
    let pitch = 22. * confetti::LINE_PITCH;
    let lines = confetti::backing_lines((0., 0.), 22., pitch, 3.);
    assert_eq!(
        lines[0],
        [
            (-22., -pitch - 1.5),
            (22., -pitch - 1.5),
            (22., -pitch + 1.5),
            (-22., -pitch + 1.5)
        ]
    );
    assert_eq!(
        lines[1],
        [(-22., -1.5), (22., -1.5), (22., 1.5), (-22., 1.5)]
    );
    assert_eq!(
        lines[2],
        [
            (-22., pitch - 1.5),
            (22., pitch - 1.5),
            (22., pitch + 1.5),
            (-22., pitch + 1.5)
        ]
    );
    // The tab's lines: 22 long, 3 thick, at y = 14 ± 7.26.
    let tab_pitch = 11. * confetti::LINE_PITCH;
    let tab = confetti::backing_lines((14., 14.), 11., tab_pitch, 3.);
    assert_eq!(tab[1], [(3., 12.5), (25., 12.5), (25., 15.5), (3., 15.5)]);
    assert!((tab[0][0].1 - (14. - tab_pitch - 1.5)).abs() < 1e-4);
    assert_eq!(confetti::LINE_THICKNESS, 3.);
    // C = 3: a 1.2r ink disc, 26.4 expanded and 13.2 in the tab.
    assert!((confetti::backing_disc_radius(Density::Expanded) - 26.4).abs() < 1e-4);
    assert!((confetti::backing_disc_radius(Density::Tab) - 13.2).abs() < 1e-4);
    let disc = confetti::backing_disc((0., 0.), 26.4);
    assert_eq!(disc.len(), confetti::CIRCLE_SAMPLES);
    for (x, y) in disc {
        assert!(((x * x + y * y).sqrt() - 26.4).abs() < 1e-3);
    }
    // The inks: plain ground none; the square B; the lines and the ink disc F.
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = hue_of(Tint::Theme, &theme);
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(
        confetti::backing_ink(0, reading, ColorMode::Full, hue),
        None
    );
    assert_eq!(
        confetti::backing_ink(1, reading, ColorMode::Full, hue),
        Some(confetti::companion(reading, ColorMode::Full, hue))
    );
    assert_eq!(
        confetti::backing_ink(2, reading, ColorMode::Full, hue),
        Some(confetti::ink(reading, ColorMode::Full, hue))
    );
    assert_eq!(
        confetti::backing_ink(3, reading, ColorMode::Full, hue),
        Some(confetti::ink(reading, ColorMode::Full, hue))
    );
    assert_ne!(
        confetti::companion(reading, ColorMode::Full, hue),
        confetti::ink(reading, ColorMode::Full, hue)
    );
}

#[test]
fn the_motif_bounces_by_seven_units_about_y_39_at_two_radians_a_second() {
    assert_eq!(confetti::BOUNCE, 7.);
    assert_eq!(confetti::MOTIF_Y, 39.);
    assert_eq!(confetti::BOUNCE_RATE, 2.);
    // A plate that may not animate stands at the midpoint y = 39.
    assert_eq!(confetti::bounce(false), 0.);
    assert_eq!(confetti::bounce_at(0.), 0.);
    assert!((confetti::MOTIF_Y + confetti::bounce(false) - 39.).abs() < 1e-6);
    // The bounce reaches +7 and −7 a quarter turn apart and returns to the
    // midpoint at the full turn.
    let period = std::f64::consts::TAU / confetti::BOUNCE_RATE;
    assert!((confetti::bounce_at(period / 4.) - 7.).abs() < 1e-3);
    assert!((confetti::bounce_at(3. * period / 4.) + 7.).abs() < 1e-3);
    assert!(confetti::bounce_at(period).abs() < 1e-3);
    assert!((confetti::bounce_at(period / 4. + 1.) - confetti::bounce_at(1.)).abs() > 1e-3);
    assert!((confetti::bounce_at(1. + period) - confetti::bounce_at(1.)).abs() < 1e-4);
    for elapsed in [1_000_003., 86_400. * 30.] {
        let offset = confetti::bounce_at(elapsed);
        assert!(offset.abs() <= 7. + 1e-3, "{elapsed}: {offset}");
    }
    let running = confetti::bounce(true);
    assert!(running.abs() <= 7. + 1e-3, "{running}");
    assert_eq!(confetti::bounce_elapsed(false, period / 4.), 0.);
    assert!((confetti::bounce_elapsed(true, period / 4.) - 7.).abs() < 1e-3);
    assert_ne!(
        confetti::bounce_elapsed(true, period / 4.),
        confetti::bounce_elapsed(false, period / 4.)
    );
    assert_eq!(confetti::scene_bounce(Density::Tab, true), 0.);
    assert_eq!(confetti::scene_bounce(Density::Expanded, false), 0.);
    // The whole `confetti()` bounces, backing included: its furthest reach at
    // either end stays inside the 105-unit plate.
    let reach = confetti::backing_disc_radius(Density::Expanded);
    assert!(confetti::MOTIF_Y - confetti::BOUNCE - reach >= 0.);
    assert!(confetti::MOTIF_Y + confetti::BOUNCE + reach <= confetti::PLATE_HEIGHT);
}

#[test]
fn the_burst_and_nested_squares_keep_a_rim_on_the_ink_backing() {
    // Fixture 20 holds R = 15 and reads F = 1 (the burst) with C = 3 (the ink
    // disc): the burst's F and the disc's F are the same ink at 1:1, so the
    // burst keeps its outer contour with a paper rim.
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = hue_of(Tint::Theme, &theme);
    let reading = reading_of(15, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(DYES[15], 0x674937);
    let ink = confetti::ink(reading, ColorMode::Full, hue);
    let backing = confetti::backing_ink(3, reading, ColorMode::Full, hue).expect("the disc");
    assert_eq!(backing, ink);
    assert!(spaceport_settings::contrast::ratio(ink, backing) < palette::GRAPHIC_CONTRAST);
    assert!(confetti::needs_rim(1, 3, reading, ColorMode::Full, hue));
    assert!(confetti::needs_rim(2, 3, reading, ColorMode::Full, hue));
    assert!(confetti::needs_rim(1, 2, reading, ColorMode::Full, hue));
    // The forms that keep an accent fill inside their ink contour need none.
    for form in [0u8, 3, 4] {
        assert!(
            !confetti::needs_rim(form, 3, reading, ColorMode::Full, hue),
            "form {form} keeps its accent fill"
        );
    }
    let rim = confetti::rim_ink(reading, ink, backing);
    assert!(
        spaceport_settings::contrast::ratio(rim, ink) >= palette::GRAPHIC_CONTRAST,
        "the rim stands off the ink motif"
    );
    assert!(
        spaceport_settings::contrast::ratio(rim, backing) >= palette::GRAPHIC_CONTRAST,
        "the rim stands off the ink backing"
    );
    // The rim follows each silhouette grown by one unit and stays inside the
    // 1.2r ink disc at the expanded radius.
    for form in [1u8, 2] {
        let outline = confetti::rim_outline(form, (33., 39.), 22., confetti::RIM);
        assert_eq!(outline.len(), 1);
        for &(x, y) in &outline[0] {
            let distance = ((x - 33.).powi(2) + (y - 39.).powi(2)).sqrt();
            assert!(
                distance <= confetti::backing_disc_radius(Density::Expanded) + 1e-3,
                "form {form}: {distance}"
            );
        }
    }
    // A contrasting square (C = 1) takes the companion B, which the ink clears
    // for this dye, so the burst needs no rim there.
    assert!(!confetti::needs_rim(1, 1, reading, ColorMode::Full, hue));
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
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::Callsign);
    assert_eq!(
        Style::Confetti.metrics(Density::Expanded),
        confetti::EXPANDED
    );
    assert_eq!(Style::Confetti.stub(), 0.);
    assert_eq!(Style::Confetti.project_size(16.), 16. * 1.9375);
    assert_eq!(Style::Confetti.lead(), confetti::TEXT_LEAD);
    assert_eq!(Style::Confetti.trail(), confetti::TEXT_TRAIL);
    assert_eq!(Style::Confetti.pad(), confetti::V_PAD);
    assert_eq!(measure::expanded_height(Style::Confetti, TEXT_SIZE), 105.);
}

#[test]
fn the_confetti_placements_pin_the_plate_the_column_and_the_art_box() {
    let identity = confetti_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 366.);
    assert_eq!(expanded.rect.height(), 105.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - confetti::TEXT_LEAD - confetti::TEXT_TRAIL;
    assert!((text_room - 219.).abs() < 0.01, "{text_room}");
    // The mask is the whole plate inside its 1 px border.
    assert_eq!(expanded.mask, confetti::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + confetti::BORDER);
    assert_eq!(expanded.mask.width(), 366. - 2. * confetti::BORDER);
    assert_eq!(expanded.mask.height(), 105. - 2. * confetti::BORDER);
    // The folded tab keeps the 26 px art box at the 8 px leading inset, on the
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
fn the_project_is_fitted_to_the_room_the_centred_column_leaves() {
    let identity = confetti_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = 219.;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the Atlas column"
    );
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
    // At 200% text the heading stays inside the centred column even in the
    // widest face (AX-02).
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
    assert_eq!(
        measure::expanded_height(Style::Confetti, big),
        confetti::plate_height(big)
    );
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
