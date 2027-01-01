// ABOUTME: Pins Interchange (PRD §46): the 399 × 101 wayfinding plate, its station sign, arrow, housings and six-stop route.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::interchange;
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

/// One owner at treatment 21, with the owner's accepted slot and code.
pub(super) fn interchange_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(interchange::TREATMENT).unwrap())
}

/// The plate's material on the field the interface's own polarity picks, as
/// `paint::field` does: a dark theme takes the deep field and a light one the
/// pale (PRD §46).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::of(crate::caption::dark(theme));
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(wash), field, theme)
}

/// Points pushed into a shape signature, bit for bit.
fn push_points(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits: the sign's place, radius, housing,
/// inner ring and arrow strokes, and on the expanded plate the route, its six
/// stops and the marker's rest place. Two fixtures that drew the same design
/// would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    let (centre, radius, reach) = match density {
        Density::Expanded => (
            interchange::SIGN_CENTRE,
            interchange::SIGN_RADIUS,
            interchange::ARROW_REACH,
        ),
        Density::Tab => (
            interchange::TAB_CENTRE,
            interchange::TAB_SIGN_RADIUS,
            interchange::TAB_ARROW_REACH,
        ),
    };
    values.extend([
        centre.0.to_bits(),
        centre.1.to_bits(),
        radius.to_bits(),
        u32::from(interchange::ring(cut)),
    ]);
    match interchange::housing(cut, centre, radius) {
        interchange::Housing::Disc { .. } => values.push(0),
        interchange::Housing::Square { centre, radius } => {
            values.push(1);
            push_points(&mut values, &interchange::square(centre, radius));
        }
        interchange::Housing::Diamond { centre, radius } => {
            values.push(2);
            push_points(&mut values, &interchange::diamond(centre, radius));
        }
    }
    for stroke in interchange::placed_strokes(interchange::direction(form), centre, reach) {
        push_points(&mut values, &stroke);
    }
    if density == Density::Expanded {
        push_points(&mut values, &interchange::route(form));
        push_points(&mut values, &interchange::stops(form));
        let rest = interchange::marker_at(form, 0.);
        values.extend([rest.0.to_bits(), rest.1.to_bits()]);
    }
    values
}

#[test]
fn the_interchange_sheet_fixture_is_row_one_at_treatment_twenty_one() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 21 prints P = 42130 (PRD §11 table, §46), so P = [4, 2, 1, 3,
    // 0] and R = 0 reads F = 4, C = 0, E = 4 with D = 2896630838 (PRD §46).
    let treatment = Treatment::new(21).unwrap();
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
            detail: 2_896_630_838,
            dye: 0,
            form: 4,
            index: 4,
        }
    );
    // F = 4 is the northeast arrow at the 74-unit detour, and C = 0 the
    // circular housing with no inner ring.
    assert_eq!(
        interchange::direction(inputs.form),
        interchange::Direction::NorthEast
    );
    assert_eq!(interchange::detour(inputs.form), 74.);
    assert_eq!(
        interchange::housing(
            inputs.cut,
            interchange::SIGN_CENTRE,
            interchange::SIGN_RADIUS
        ),
        interchange::Housing::Disc {
            centre: interchange::SIGN_CENTRE,
            radius: interchange::SIGN_RADIUS,
        }
    );
    assert!(!interchange::ring(inputs.cut));
}

#[test]
fn the_interchange_plate_pins_the_399_by_101_plate() {
    let expanded = interchange::EXPANDED;
    assert_eq!(expanded.width, 399.);
    assert_eq!(expanded.height, 101.);
    assert_eq!((expanded.narrowest, expanded.widest), (399., 399.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (10., 10., 10.)
    );
    assert_eq!(expanded.gap, 8.);
    assert_eq!(expanded.inset, interchange::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(interchange::V_PAD, 12.);
    assert_eq!(interchange::CANVAS_WIDTH, 380.);
    assert_eq!(interchange::CANVAS_HEIGHT, 108.);
    assert_eq!(interchange::PLATE_WIDTH, 399.);
    assert_eq!(interchange::PLATE_HEIGHT, 101.);
    // The sheet draws the project `7.7cqw` on the 399 px plate (30.723 px)
    // against the host `4.4cqw` (17.556 px), 1.75 times the body.
    assert_eq!(interchange::PROJECT_SCALE, 1.75);
    assert!((interchange::PROJECT_SCALE - 7.7 / 4.4).abs() < 1e-4);
    let host: f32 = 399. * 0.044;
    let project: f32 = 399. * 0.077;
    assert!((host - 17.556).abs() < 1e-3, "{host}");
    assert!((project - 30.723).abs() < 1e-3, "{project}");
    assert!((interchange::PROJECT_SCALE - project / host).abs() < 1e-4);
}

#[test]
fn the_interchange_lead_and_trail_pin_the_room() {
    // The text column starts past the 28-unit station sign and its 8-unit gap:
    // 40 of the sheet's 380 units, 42 px on the 399 px plate.
    assert_eq!(interchange::SIGN_RADIUS, 14.);
    assert_eq!(interchange::SIGN_INSET, 4.);
    assert_eq!(interchange::SIGN_CENTRE, (18., 54.));
    assert_eq!(interchange::SIGN_GAP, 8.);
    assert!((interchange::TEXT_LEAD - 42.).abs() < 1e-4);
    assert!((interchange::TEXT_LEAD - 40. * 399. / 380.).abs() < 1e-4);
    assert_eq!(interchange::TEXT_TRAIL, 12.);
    let room = 399. - interchange::TEXT_LEAD - interchange::TEXT_TRAIL;
    assert!((room - 345.).abs() < 1e-3, "{room}");
    // The lead is where the sign's box ends and its gap stops.
    let box_right = (interchange::SIGN_CENTRE.0 + interchange::SIGN_RADIUS) * 399. / 380.;
    let gap = interchange::SIGN_GAP * 399. / 380.;
    assert!((box_right + gap - interchange::TEXT_LEAD).abs() < 1e-3);
    // The sign's box clears the plate's 10 px corners, above and below.
    let uy = interchange::PLATE_HEIGHT / interchange::CANVAS_HEIGHT;
    let top =
        interchange::PLATE_HEIGHT - (interchange::SIGN_CENTRE.1 + interchange::SIGN_RADIUS) * uy;
    let foot =
        interchange::PLATE_HEIGHT - (interchange::SIGN_CENTRE.1 - interchange::SIGN_RADIUS) * uy;
    assert!(top > 10., "{top}");
    assert!(foot < interchange::PLATE_HEIGHT - 10., "{foot}");
}

#[test]
fn the_folded_tab_keeps_the_sign_box_and_radius_thirteen() {
    let tab = interchange::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Interchange.metrics(Density::Tab), interchange::TAB);
    // The folded tab shows only the directional sign, at radius 13 in the
    // sheet's 26 × 26 mini canvas, so one unit is one logical pixel.
    assert_eq!(interchange::TAB_BOX, 26.);
    assert_eq!(interchange::TAB_SIGN_RADIUS, 13.);
    assert_eq!(interchange::TAB_CENTRE, (13., 13.));
    let frame = interchange::Frame::tab(tab);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
}

#[test]
fn the_tables_pin_the_directions_and_the_detour_heights() {
    // PRD §46: "F selects up, right, down, left or northeast and sets the
    // detour height [76,95,78,90,74]".
    assert_eq!(interchange::DETOURS, [76., 95., 78., 90., 74.]);
    let directions = [
        interchange::Direction::Up,
        interchange::Direction::Right,
        interchange::Direction::Down,
        interchange::Direction::Left,
        interchange::Direction::NorthEast,
    ];
    for (index, want) in directions.iter().enumerate() {
        let form = index as u8;
        assert_eq!(interchange::direction(form), *want, "form {form}");
        assert_eq!(
            interchange::detour(form),
            interchange::DETOURS[index],
            "form {form}"
        );
    }
    // Past the five directions and four housings the first is read.
    assert_eq!(interchange::clamped_form(5), 0);
    assert_eq!(interchange::direction(9), interchange::Direction::Up);
    assert_eq!(interchange::detour(9), 76.);
    assert_eq!(interchange::clamped_cut(4), 0);
    assert_eq!(
        interchange::housing(7, interchange::SIGN_CENTRE, interchange::SIGN_RADIUS),
        interchange::housing(0, interchange::SIGN_CENTRE, interchange::SIGN_RADIUS)
    );
    assert!(!interchange::ring(7));
}

#[test]
fn the_arrow_strokes_point_where_f_says() {
    // Each arrow is a shaft and two head strokes in the unit box [-1, 1]² with
    // y down, the head strokes both meeting the shaft's tip.
    let cases = [
        (interchange::Direction::Up, (0., 1.), (0., -1.)),
        (interchange::Direction::Right, (-1., 0.), (1., 0.)),
        (interchange::Direction::Down, (0., -1.), (0., 1.)),
        (interchange::Direction::Left, (1., 0.), (-1., 0.)),
        (interchange::Direction::NorthEast, (-1., 1.), (1., -1.)),
    ];
    for (direction, tail, tip) in cases {
        let strokes = interchange::strokes(direction);
        let (shaft, head) = (strokes[0], &strokes[1..]);
        assert_eq!(shaft, [tail, tip], "{direction:?}");
        for stroke in head {
            assert_eq!(stroke[1], tip, "{direction:?}: a head leaves the tip");
            assert_ne!(stroke[0], tip, "{direction:?}");
        }
        // The placed strokes scale the unit box by the reach about the sign's
        // centre.
        let reach = interchange::ARROW_REACH;
        let placed = interchange::placed_strokes(direction, interchange::SIGN_CENTRE, reach);
        for (unit, sheet) in strokes.iter().zip(placed.iter()) {
            for (point, at) in unit.iter().zip(sheet.iter()) {
                assert!((at.0 - (interchange::SIGN_CENTRE.0 + point.0 * reach)).abs() < 1e-5);
                assert!((at.1 - (interchange::SIGN_CENTRE.1 + point.1 * reach)).abs() < 1e-5);
            }
        }
    }
    // The five arrows point five different ways.
    let directions: std::collections::BTreeSet<String> = (0..5u8)
        .map(|form| format!("{:?}", interchange::strokes(interchange::direction(form))))
        .collect();
    assert_eq!(directions.len(), 5);
}

#[test]
fn the_housings_pin_the_four_shapes_about_the_sign() {
    let centre = interchange::SIGN_CENTRE;
    let radius = interchange::SIGN_RADIUS;
    assert_eq!(
        interchange::housing(0, centre, radius),
        interchange::Housing::Disc { centre, radius }
    );
    assert_eq!(
        interchange::housing(1, centre, radius),
        interchange::Housing::Square { centre, radius }
    );
    assert_eq!(
        interchange::housing(2, centre, radius),
        interchange::Housing::Diamond { centre, radius }
    );
    assert_eq!(
        interchange::housing(3, centre, radius),
        interchange::Housing::Disc { centre, radius },
        "the concentric housing is the disc with an inner ring"
    );
    assert!(interchange::ring(3));
    for cut in [0u8, 1, 2] {
        assert!(!interchange::ring(cut), "C = {cut} draws no inner ring");
    }
    // The square is 28 units across about the centre.
    assert_eq!(
        interchange::square(centre, radius),
        [(4., 40.), (32., 40.), (32., 68.), (4., 68.)]
    );
    // The diamond's four corners stand 14 units from the centre, on the four
    // axes, so each reaches the 28-unit box's own edge.
    let diamond = interchange::diamond(centre, radius);
    assert_eq!(diamond, [(18., 40.), (32., 54.), (18., 68.), (4., 54.)]);
    for (x, y) in diamond {
        let (dx, dy) = (x - centre.0, y - centre.1);
        assert!((dx * dx + dy * dy - radius * radius).abs() < 1e-3);
    }
    // The folded tab keeps the four corners at radius 13 and the inner ring at
    // 10 units (PRD §46).
    assert_eq!(interchange::TAB_RING_RADIUS, 10.);
    let corners = interchange::diamond(interchange::TAB_CENTRE, interchange::TAB_SIGN_RADIUS);
    assert_eq!(
        corners,
        [(13., 0.), (26., 13.), (13., 26.), (0., 13.)],
        "the four corners of the diamond reach the tab's radius 13 box"
    );
    for (x, y) in corners {
        assert!((0. ..=26.).contains(&x) && (0. ..=26.).contains(&y));
    }
}

#[test]
fn the_sign_and_its_arrow_stay_inside_the_box_and_the_ring() {
    // Every housing fits the 28-unit box about the sign's centre, every arrow's
    // strokes stay inside the housing, and the C 3 inner ring clears both the
    // arrow and the edge of the sign (PRD §46).
    assert_eq!(interchange::SIGN_RADIUS * 2., 28.);
    assert_eq!(interchange::ARROW_STROKE, 2.4);
    for (centre, radius, reach, stroke, ring) in [
        (
            interchange::SIGN_CENTRE,
            interchange::SIGN_RADIUS,
            interchange::ARROW_REACH,
            interchange::ARROW_STROKE,
            interchange::RING_RADIUS,
        ),
        (
            interchange::TAB_CENTRE,
            interchange::TAB_SIGN_RADIUS,
            interchange::TAB_ARROW_REACH,
            interchange::TAB_ARROW_STROKE,
            interchange::TAB_RING_RADIUS,
        ),
    ] {
        for form in 0..5u8 {
            let direction = interchange::direction(form);
            let far = interchange::arrow_reach_box(direction, reach) + stroke / 2.;
            assert!(far < radius, "form {form}: the arrow leaves the sign");
            assert!(
                far < ring - interchange::RING_STROKE / 2.,
                "form {form}: the arrow crosses the C 3 inner ring, {far} against {ring}"
            );
            for stroke_points in interchange::placed_strokes(direction, centre, reach) {
                for (x, y) in stroke_points {
                    let (dx, dy) = (x - centre.0, y - centre.1);
                    let out = (dx * dx + dy * dy).sqrt() + stroke / 2.;
                    assert!(
                        out <= ring - interchange::RING_STROKE / 2.,
                        "form {form}: a stroke stands {out} from the centre"
                    );
                    assert!(x >= 0. && x <= interchange::SIGN_CENTRE.0 * 2.);
                }
            }
        }
        // The inner ring sits inside the sign's own disc.
        assert!(ring + interchange::RING_STROKE / 2. <= radius);
    }
    // The expanded sign's box is inside the sheet's canvas, and its leading
    // inset is clear of the plate's edge.
    let centre = interchange::SIGN_CENTRE;
    let radius = interchange::SIGN_RADIUS;
    assert!(centre.0 - radius >= interchange::SIGN_INSET);
    assert!(centre.0 + radius <= interchange::CANVAS_WIDTH);
    assert!(centre.1 - radius >= 0. && centre.1 + radius <= interchange::CANVAS_HEIGHT);
}

#[test]
fn the_route_bends_away_from_the_baseline_between_the_first_and_last_stop() {
    // PRD §46: "Draw a six-stop line below, bending away from y=86 between
    // x=72 and 236."
    assert_eq!(interchange::ROUTE_Y, 86.);
    assert_eq!(interchange::STOPS, 6);
    assert_eq!(interchange::STOP_START, 72.);
    assert_eq!(interchange::STOP_END, 236.);
    assert!((interchange::STOP_PITCH - 32.8).abs() < 1e-4);
    assert_eq!(interchange::DETOUR_X, 154.);
    assert_eq!(interchange::ROUTE_STROKE, 2.5);
    assert_eq!(interchange::STOP_RADIUS, 3.5);
    for form in 0..5u8 {
        let route = interchange::route(form);
        assert_eq!(
            route,
            [
                (72., 86.),
                (154., interchange::DETOURS[usize::from(form)]),
                (236., 86.),
            ],
            "form {form}"
        );
        // Outside the stops' span the line stands on the baseline.
        for x in [0., 40., 72.] {
            assert_eq!(interchange::route_y(form, x), 86., "form {form} at {x}");
        }
        for x in [236., 300., 380.] {
            assert_eq!(interchange::route_y(form, x), 86., "form {form} at {x}");
        }
    }
    // Two forms that bend opposite ways: F = 1 dips below the baseline and
    // F = 4 rises above it.
    assert!(interchange::detour(1) > 86.);
    assert!(interchange::detour(4) < 86.);
    assert_ne!(interchange::route(1), interchange::route(4));
}

#[test]
fn the_six_stops_stand_on_the_line_between_the_ends_of_the_bend() {
    for form in 0..5u8 {
        // The six stops stand on the line at the sheet's 32.8-unit pitch, from
        // the first to the last.
        let stops = interchange::stops(form);
        assert_eq!(stops.len(), interchange::STOPS);
        for (index, &(x, y)) in stops.iter().enumerate() {
            assert!((x - interchangeable_stop_x(index)).abs() < 1e-3, "{x}");
            assert!((y - interchange::route_y(form, x)).abs() < 1e-4);
        }
        assert_eq!(stops[0], (72., 86.));
        assert_eq!(stops[5], (236., 86.));
        // The stops only ever leave the baseline toward `F`'s own detour.
        let detour = interchange::DETOURS[usize::from(form)];
        let (low, high) = if detour < 86. {
            (detour, 86.)
        } else {
            (86., detour)
        };
        for &(_, y) in &stops {
            assert!((low..=high).contains(&y), "form {form}: stop at {y}");
        }
    }
}

/// The `index`-th stop's place along the line: `x = 72 + 32.8j`.
fn interchangeable_stop_x(index: usize) -> f32 {
    72. + 32.8 * index as f32
}

#[test]
fn the_route_its_stops_and_its_marker_stay_inside_the_canvas() {
    // Every vertex, stop and straight segment the route draws stays inside the
    // 380 × 108 sheet, below the top the words are held above.
    assert_eq!(interchange::MARKER_RADIUS, 5.);
    assert_eq!(interchange::MARKER_HOLE, 2.6);
    assert_eq!(interchange::ROUTE_TOP, 69.);
    assert_eq!(interchange::ROUTE_TOP, 74. - interchange::MARKER_RADIUS);
    for form in 0..5u8 {
        for &(x, y) in &interchange::route(form) {
            assert!((0. ..=interchange::CANVAS_WIDTH).contains(&x), "{x}");
            assert!((0. ..=interchange::CANVAS_HEIGHT).contains(&y), "{y}");
        }
        for &(x, y) in &interchange::stops(form) {
            assert!(x - interchange::STOP_RADIUS >= 0.);
            assert!(x + interchange::STOP_RADIUS <= interchange::CANVAS_WIDTH);
            assert!(y - interchange::STOP_RADIUS >= interchange::ROUTE_TOP);
            assert!(y + interchange::STOP_RADIUS <= interchange::CANVAS_HEIGHT);
        }
        // The marker's ring stays above the band's top and inside the canvas
        // wherever it stands on the route.
        let length = interchange::route_length(form);
        let steps = 64;
        for step in 0..=steps {
            let distance = length * step as f32 / steps as f32;
            let (x, y) = interchange::along(form, distance);
            assert!(x - interchange::MARKER_RADIUS >= 0., "form {form} at {x}");
            assert!(
                x + interchange::MARKER_RADIUS <= interchange::CANVAS_WIDTH,
                "form {form} at {x}"
            );
            assert!(
                y - interchange::MARKER_RADIUS >= interchange::ROUTE_TOP,
                "form {form} at {y}"
            );
            assert!(y + interchange::MARKER_RADIUS <= interchange::CANVAS_HEIGHT);
        }
    }
}

#[test]
fn the_route_band_holds_the_words_above_it() {
    // The art's band is the sheet below ROUTE_TOP at the plate's vertical
    // scale, and the bottom-anchored frame lines up with it in a standard plate
    // and in one grown for larger text (AX-02).
    let band = (interchange::CANVAS_HEIGHT - interchange::ROUTE_TOP) * interchange::PLATE_HEIGHT
        / interchange::CANVAS_HEIGHT;
    assert!((interchange::ART_BAND - band).abs() < 1e-4);
    assert!((interchange::ART_BAND - 36.4722).abs() < 1e-3);
    let plate = Rect::new(
        100.,
        20.,
        interchange::PLATE_WIDTH,
        interchange::PLATE_HEIGHT,
    );
    let frame = interchange::Frame::expanded(plate);
    assert_eq!((frame.ux, frame.uy), (399. / 380., 101. / 108.));
    assert!((frame.y - plate.top).abs() < 1e-3);
    let (_, top) = frame.point(0., interchange::ROUTE_TOP);
    assert!(
        (plate.bottom - top - interchange::ART_BAND).abs() < 1e-3,
        "the band's top is {top} in a plate ending at {}",
        plate.bottom
    );
    // A grown plate keeps the art at its own scale on the plate's foot and
    // adds the extra height above it.
    let grown = Rect::new(
        100.,
        20.,
        interchange::PLATE_WIDTH,
        interchange::PLATE_HEIGHT + 60.,
    );
    let tall = interchange::Frame::expanded(grown);
    assert_eq!(tall.ux, frame.ux);
    assert_eq!(tall.uy, frame.uy);
    assert!((grown.bottom - (tall.y + interchange::CANVAS_HEIGHT * tall.uy)).abs() < 1e-3);
    let (_, tall_top) = tall.point(0., interchange::ROUTE_TOP);
    assert!(
        ((grown.bottom - tall_top) - (plate.bottom - top)).abs() < 1e-3,
        "the route keeps its band above the plate's foot"
    );
    // The standard plate holds the model's two lines and its padding above the
    // band.
    let content = measure::body_height(interchange::PROJECT_SCALE * TEXT_SIZE)
        + measure::body_height(TEXT_SIZE)
        + interchange::EXPANDED.gap;
    assert!(
        content + 2. * interchange::V_PAD <= interchange::EXPANDED.height + 1e-3,
        "{content} outgrows the 101 px plate"
    );
    let text_area = interchange::PLATE_HEIGHT - interchange::ART_BAND;
    assert!(content <= text_area, "{content} against {text_area}");
}

#[test]
fn the_marker_travels_fifty_units_a_second_and_laps_the_route() {
    // PRD §46: "Interpolate a marker along the route at 50 units/s".
    assert_eq!(interchange::MARKER_RATE, 50.);
    for form in 0..5u8 {
        let length = interchange::route_length(form);
        let detour = interchange::detour(form);
        let half = ((interchange::DETOUR_X - interchange::STOP_START).powi(2)
            + (detour - interchange::ROUTE_Y).powi(2))
        .sqrt();
        assert!(
            (length - 2. * half).abs() < 1e-3,
            "form {form}: {length} against {}",
            2. * half
        );
        // At rest the marker stands at the first stop.
        assert_eq!(interchange::marker_at(form, 0.), (72., 86.));
        assert_eq!(interchange::marker(form, false), (72., 86.));
        // One second on, it has travelled 50 units along the line.
        let (x, y) = interchange::marker_at(form, 1.);
        let travelled = ((x - 72.).powi(2) + (y - 86.).powi(2)).sqrt();
        assert!((travelled - 50.).abs() < 1e-2, "form {form}: {travelled}");
        // A lap brings it back to the first stop, and it never leaves the line.
        let lap = f64::from(length) / interchange::MARKER_RATE;
        let (back_x, back_y) = interchange::marker_at(form, lap);
        assert!(
            (back_x - 72.).abs() < 1e-2 && (back_y - 86.).abs() < 1e-2,
            "{back_x} {back_y}"
        );
        let (x, y) = interchange::marker_at(form, 1. + lap);
        assert!((x - interchange::marker_at(form, 1.).0).abs() < 1e-2);
        assert!((y - interchange::marker_at(form, 1.).1).abs() < 1e-2);
        for elapsed in [0.5, 1.5, 2.5, 3.25, 600.75] {
            let (x, y) = interchange::marker_at(form, elapsed);
            assert!(
                (y - interchange::route_y(form, x)).abs() < 1e-3,
                "form {form}"
            );
            assert!((72. - 1e-2..=236. + 1e-2).contains(&x), "{x}");
        }
        // The marker reaches the detour's own height at its apex.
        let apex = interchange::along(form, length / 2.);
        assert!((apex.0 - interchange::DETOUR_X).abs() < 1e-2, "{apex:?}");
        assert!((apex.1 - detour).abs() < 1e-2, "{apex:?}");
        // Past the route's ends it stands still at them.
        assert_eq!(interchange::along(form, -1.), (72., 86.));
        assert_eq!(interchange::along(form, length + 10.), (236., 86.));
    }
    // The running clock's marker stands on the route too.
    for form in 0..5u8 {
        let (x, y) = interchange::marker(form, true);
        assert!((y - interchange::route_y(form, x)).abs() < 1e-3);
        assert!((72. - 1e-2..=236. + 1e-2).contains(&x));
    }
}

#[test]
fn the_arrow_is_stationary_and_independent_of_the_clock_and_the_activity() {
    // PRD §46: "Keep the arrow stationary and independent of terminal
    // navigation": the strokes are a function of F alone, the same at every
    // instant, at every cut and for every state the plate is drawn in.
    for form in 0..5u8 {
        let direction = interchange::direction(form);
        let want = interchange::strokes(direction);
        for elapsed in [0., 0.25, 1., 3.5, 900.] {
            let _ = interchange::marker_at(form, elapsed);
            assert_eq!(interchange::strokes(interchange::direction(form)), want);
        }
        for cut in 0..4u8 {
            let _ = interchange::housing(cut, interchange::SIGN_CENTRE, interchange::SIGN_RADIUS);
            assert_eq!(
                interchange::placed_strokes(
                    interchange::direction(form),
                    interchange::SIGN_CENTRE,
                    interchange::ARROW_REACH
                ),
                interchange::placed_strokes(
                    direction,
                    interchange::SIGN_CENTRE,
                    interchange::ARROW_REACH
                )
            );
        }
        // The arrow stands in the sign, never on the route: every point of
        // every stroke is inside the 28-unit sign's box, above the line.
        for stroke in interchange::placed_strokes(
            direction,
            interchange::SIGN_CENTRE,
            interchange::ARROW_REACH,
        ) {
            for (x, y) in stroke {
                assert!((4. ..=32.).contains(&x), "form {form}: {x}");
                assert!((40. ..=68.).contains(&y), "form {form}: {y}");
                assert!(
                    y < interchange::ROUTE_Y,
                    "form {form}: the arrow is below the line"
                );
            }
        }
    }
}

#[test]
fn interchange_is_style_twenty_one_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 21 is Interchange, and the treatments this test names beside it
    // are their own: 14 is Rose Window, 15 is Cassette, 16 is Primary, 22 is
    // Flyback, and 20 is a slot this build does not draw yet.
    assert_eq!(Style::of(Treatment::new(21).unwrap()), Style::Interchange);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Callsign);
    assert_eq!(
        Style::Interchange.metrics(Density::Expanded),
        interchange::EXPANDED
    );
    assert_eq!(Style::Interchange.stub(), 0.);
    assert_eq!(Style::Interchange.project_size(16.), 16. * 1.75);
    assert_eq!(Style::Interchange.lead(), interchange::TEXT_LEAD);
    assert_eq!(Style::Interchange.trail(), interchange::TEXT_TRAIL);
    assert_eq!(Style::Interchange.pad(), interchange::V_PAD);
}

#[test]
fn the_interchange_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = interchange_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 399.);
    assert_eq!(expanded.rect.height(), 101.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - interchange::TEXT_LEAD - interchange::TEXT_TRAIL;
    assert!((text_room - 345.).abs() < 0.01, "{text_room}");
    // The mask is the whole plate inside its 1 px border: the wayfinding
    // canvas covers the plate.
    assert_eq!(expanded.mask, interchange::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + interchange::BORDER);
    assert_eq!(expanded.mask.width(), 399. - 2. * interchange::BORDER);
    // The folded tab keeps the 26 px sign box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, interchange::tab_box(tab.rect, interchange::TAB));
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
    let identity = interchange_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - interchange::TEXT_LEAD - interchange::TEXT_TRAIL;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the room the label leaves"
    );
    // A longer heading is elided in the middle, whole graphemes kept, and never
    // reaches the far end where the ordinal stands.
    let heading = interchange_identity("Sidebar rewrite and review work");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(
        advance(
            Role::Project,
            project,
            interchange::PROJECT_SCALE * TEXT_SIZE
        ) <= text_room + 1e-3
    );
    let long = interchange_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(
        Role::Project,
        project,
        interchange::PROJECT_SCALE * TEXT_SIZE,
    );
    assert!(drawn <= text_room + 1e-3, "{drawn} px past {text_room} px");
    // The project stops short of the ordinal the plate stands apart at the far
    // end: its measured width and the gap beside it stay clear.
    let ordinal = text(&fitted.display, Role::Ordinal).expect("an ordinal");
    let far = advance(Role::Ordinal, &display::isolate(ordinal), TEXT_SIZE);
    assert!(
        drawn + interchange::EXPANDED.gap + far <= text_room + 1e-3,
        "the project {drawn} px and the ordinal {far} px overlap in {text_room} px"
    );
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
    let cjk = interchange_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, interchange::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    // The grown plate keeps its words above the route's band.
    let content = measure::body_height(interchange::PROJECT_SCALE * big)
        + measure::body_height(big)
        + interchange::EXPANDED.gap;
    assert!(
        grown.rect.height() >= content + 2. * interchange::V_PAD - 1e-3,
        "the grown plate {} is under {}",
        grown.rect.height(),
        content + 2. * interchange::V_PAD
    );
    assert!(
        grown.rect.height() - interchange::ART_BAND >= content + 2. * interchange::V_PAD - 1e-3,
        "the words would cross the route's band"
    );
    assert!(grown.rect.height() > interchange::EXPANDED.height);
}

#[test]
fn interchange_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = interchange_identity("Sidebar rewrite");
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
fn equal_cuts_and_forms_are_different_interchanges() {
    // Equal cuts with different forms draw different arrows and detours, and
    // equal forms with different cuts draw different housings and rings.
    for cut in 0..4u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 5, "C = {cut} repeats a plate");
        let folded: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Tab))
            .collect();
        assert_eq!(folded.len(), 5, "folded C = {cut} repeats a sign");
    }
    for form in 0..5u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
            .map(|cut| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 4, "F = {form} repeats a housing");
        let folded: std::collections::BTreeSet<Vec<u32>> =
            (0..4u8).map(|cut| shape(form, cut, Density::Tab)).collect();
        assert_eq!(folded.len(), 4, "folded F = {form} repeats a housing");
    }
}
