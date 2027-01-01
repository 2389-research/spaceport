// ABOUTME: Pins Interchange (Atlas volumeArt ix = 5, PRD §46): the 399 × 101 plate, its stopIcon, route, stops, marker and inks.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the canvas's own.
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

/// The plate's material on the dark study the Atlas `volumeInk` `k = 20`
/// states (`dark = lum(#101a29) < .32` is true, with the 6.2% paper nudge on a
/// dark theme), as `paint::reading` builds it.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(
        Some(interchange::stock(wash, mode, crate::caption::dark(theme))),
        field,
        theme,
    )
}

/// Points pushed into a shape signature, bit for bit.
fn push_points(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits: the sign's place and radius, `C`'s
/// housing and ring, `F`'s arrow polygon, and on the expanded plate the route,
/// its six stops and the marker at rest. Two fixtures that drew the same
/// design would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    let (centre, radius) = match density {
        Density::Expanded => (interchange::SIGN_CENTRE, interchange::SIGN_RADIUS),
        Density::Tab => (interchange::TAB_CENTRE, interchange::TAB_SIGN_RADIUS),
    };
    values.extend([
        centre.0.to_bits(),
        centre.1.to_bits(),
        radius.to_bits(),
        u32::from(interchange::ring(cut)),
    ]);
    match interchange::housing(cut) {
        interchange::Housing::Disc => values.push(0),
        interchange::Housing::Square => values.push(1),
        interchange::Housing::Burst => values.push(2),
        interchange::Housing::Ringed => values.push(3),
    }
    push_points(&mut values, &interchange::hub(cut, centre, radius));
    push_points(&mut values, &interchange::arrow(centre, radius, form));
    if density == Density::Expanded {
        push_points(&mut values, &interchange::route(form));
        push_points(&mut values, &interchange::stops(form));
        if let Some(marker) = interchange::marker(form, false) {
            values.extend([marker.0.to_bits(), marker.1.to_bits()]);
        }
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
    // F = 4 is the north-east arrow at the 74-unit detour with its split at
    // 188 + 36 = 224, and C = 0 the disc with no ring.
    assert_eq!(interchange::arrow_angle(inputs.form), -0.79);
    assert_eq!(interchange::detour(inputs.form), 74.);
    assert_eq!(
        interchange::route(inputs.form),
        [
            (0., 86.),
            (72., 86.),
            (83., 74.),
            (224., 74.),
            (236., 86.),
            (399., 86.),
        ]
    );
    assert_eq!(interchange::housing(inputs.cut), interchange::Housing::Disc);
    assert!(!interchange::ring(inputs.cut));
}

#[test]
fn the_interchange_plate_pins_the_399_by_101_plate() {
    let expanded = interchange::EXPANDED;
    assert_eq!(expanded.width, 399.);
    assert_eq!(expanded.height, 101.);
    assert_eq!((expanded.narrowest, expanded.widest), (399., 399.));
    // The Atlas draws Interchange in its own 399 × 101 canvas, one unit per
    // plate pixel, with 8 px expanded corners (`.folio.t20`).
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (8., 8., 8.)
    );
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, interchange::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(interchange::V_PAD, 12.);
    assert_eq!(interchange::CANVAS_WIDTH, 399.);
    assert_eq!(interchange::CANVAS_HEIGHT, 101.);
    assert_eq!(interchange::PLATE_WIDTH, 399.);
    assert_eq!(interchange::PLATE_HEIGHT, 101.);
    // The Atlas sets the mono row at 14 px against the 41 px host and the 24 px
    // ordinal, so at the default 14 px body each draws at its own Atlas size.
    assert_eq!(interchange::PROJECT_SCALE, 1.);
    assert_eq!(interchange::HOST_SCALE, 41. / 14.);
    assert_eq!(interchange::ORDINAL_SCALE, 24. / 14.);
    assert_eq!(interchange::host_size(14.), 41.);
    assert_eq!(interchange::ordinal_size(14.), 24.);
    assert_eq!(Style::Interchange.project_size(14.), 14.);
}

#[test]
fn the_interchange_text_columns_pin_the_atlas_origins() {
    // The Atlas sets the host at x = 85, the mono row two units in at 87 and
    // the ordinal by itself at 313 with a 53 px maximum width.
    assert_eq!(interchange::TEXT_LEAD, 85.);
    assert_eq!(interchange::MONO_LEAD, 87.);
    assert_eq!(interchange::MONO_INDENT, 2.);
    assert_eq!(interchange::ORDINAL_X, 313.);
    assert_eq!(interchange::ORDINAL_MAX_WIDTH, 53.);
    assert_eq!(interchange::HOST_MAX_WIDTH, 207.);
    assert_eq!(interchange::TEXT_TRAIL, 86.);
    assert_eq!(
        interchange::TEXT_TRAIL,
        interchange::PLATE_WIDTH - interchange::ORDINAL_X
    );
    // The room between the lead and the ordinal's box is 228 px; the mono row
    // stops 6 px short of the ordinal at 313, 220 px from its 87 origin.
    let room = 399. - interchange::TEXT_LEAD - interchange::TEXT_TRAIL;
    assert!((room - 228.).abs() < 1e-4, "{room}");
    assert!((interchange::mono_room() - 220.).abs() < 1e-4);
    assert_eq!(
        interchange::mono_room(),
        interchange::ORDINAL_X - interchange::MONO_LEAD - interchange::EXPANDED.gap
    );
    // The host's 207 px maximum clears the ordinal's box, and the ordinal's box
    // (313..366) clears the plate's trailing edge.
    const {
        assert!(interchange::TEXT_LEAD + interchange::HOST_MAX_WIDTH <= interchange::ORDINAL_X);
        assert!(interchange::ORDINAL_X + interchange::ORDINAL_MAX_WIDTH < interchange::PLATE_WIDTH);
    }
    assert!(interchange::HOST_MAX_WIDTH <= room);
    // The Atlas baselines: the host's foot at 47, the mono row's at 67 and the
    // ordinal's at 54.
    assert_eq!(interchange::HOST_BASELINE, 47.);
    assert_eq!(interchange::MONO_BASELINE, 67.);
    assert_eq!(interchange::ORDINAL_BASELINE, 54.);
    assert_eq!(interchange::ORDINAL_LIFT, 13.);
    // A 41 px host, a 6 px gap and a 14 px mono row put the host's foot on 47
    // and the mono row's foot on 67 at the default 14 px body.
    assert_eq!(
        interchange::MONO_BASELINE - 14. - interchange::EXPANDED.gap,
        interchange::HOST_BASELINE
    );
    assert_eq!(
        (interchange::HOST_BASELINE - 41.) + 41. + interchange::EXPANDED.gap + 14.,
        interchange::MONO_BASELINE
    );
}

#[test]
fn the_folded_tab_keeps_the_sign_box_and_radius_thirteen() {
    let tab = interchange::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // `.folio.mini { border-radius: 5px }`, which `t20` does not override.
    assert_eq!(tab.corners_left, 5.);
    assert_eq!(tab.corners_right, 5.);
    assert_eq!(tab.corners_bottom_right, 5.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Interchange.metrics(Density::Tab), interchange::TAB);
    // The folded tab draws the Atlas mini `stopIcon(14, 14, 13)` on its 28 × 28
    // canvas in a 26 px art box.
    assert_eq!(interchange::TAB_BOX, 28.);
    assert_eq!(interchange::TAB_SIGN_RADIUS, 13.);
    assert_eq!(interchange::TAB_CENTRE, (14., 14.));
    let frame = interchange::Frame::tab(tab);
    assert!((frame.u - 26. / 28.).abs() < 1e-6);
}

#[test]
fn the_tables_pin_the_detours_and_the_arrow_angles() {
    // PRD §46: "F selects up, right, down, left or northeast and sets the
    // detour height [76,95,78,90,74]"; the Atlas turns the arrow polygon by
    // [-1.57, 0, 1.57, PI, -.79].
    assert_eq!(interchange::DETOURS, [76., 95., 78., 90., 74.]);
    assert_eq!(
        interchange::ARROW_ANGLES,
        [-1.57, 0., 1.57, std::f32::consts::PI, -0.79]
    );
    for form in 0..5u8 {
        assert_eq!(
            interchange::arrow_angle(form),
            interchange::ARROW_ANGLES[usize::from(form)],
            "form {form}"
        );
        assert_eq!(
            interchange::detour(form),
            interchange::DETOURS[usize::from(form)],
            "form {form}"
        );
    }
    // Past the five forms and four housings the first is read.
    assert_eq!(interchange::clamped_form(5), 0);
    assert_eq!(interchange::arrow_angle(9), -1.57);
    assert_eq!(interchange::detour(9), 76.);
    assert_eq!(interchange::clamped_cut(4), 0);
    assert_eq!(interchange::housing(7), interchange::housing(0));
    assert!(!interchange::ring(7));
}

#[test]
fn the_arrow_points_where_f_says() {
    // The Atlas arrow polygon in the sign's own units, pointing right.
    let r = 1.;
    let outline = interchange::arrow_outline(r);
    assert_eq!(
        outline,
        [
            (-0.67, -0.11),
            (0.12, -0.11),
            (0.12, -0.51),
            (0.72, 0.),
            (0.12, 0.51),
            (0.12, 0.11),
            (-0.67, 0.11),
        ]
    );
    // Scaled by the sign's radius and turned about its centre: the tip of the
    // right-hand arrow reaches .72r on the x axis, and each form's tip points
    // into its own quadrant.
    let centre = interchange::SIGN_CENTRE;
    let radius = interchange::SIGN_RADIUS;
    let reach = interchange::ARROW_REACH * radius;
    assert!((reach - 20.16).abs() < 1e-4, "{reach}");
    let tip = |form: u8| interchange::arrow(centre, radius, form)[3];
    let (x, y) = tip(1);
    assert!((x - (centre.0 + reach)).abs() < 1e-3, "{x}");
    assert!((y - centre.1).abs() < 1e-3, "{y}");
    // Up (F = 0) and down (F = 2): the tip stands above and below the centre.
    let (_, up) = tip(0);
    let (_, down) = tip(2);
    assert!(up < centre.1 - reach + 1., "{up}");
    assert!(down > centre.1 + reach - 1., "{down}");
    // Left (F = 3): the tip stands to the left.
    let (left, _) = tip(3);
    assert!(left < centre.0 - reach + 1., "{left}");
    // North-east (F = 4): the tip stands right and up, 0.79 rad off the axis.
    let (ne_x, ne_y) = tip(4);
    assert!(ne_x > centre.0 + 0.4 * reach, "{ne_x}");
    assert!(ne_y < centre.1 - 0.4 * reach, "{ne_y}");
    let angle = (-0.79f32).sin_cos();
    assert!((ne_x - (centre.0 + reach * angle.1)).abs() < 1e-3);
    assert!((ne_y - (centre.1 + reach * angle.0)).abs() < 1e-3);
    // The five arrows point five different ways.
    let arrows: std::collections::BTreeSet<String> = (0..5u8)
        .map(|form| format!("{:?}", interchange::arrow(centre, radius, form)))
        .collect();
    assert_eq!(arrows.len(), 5);
}

#[test]
fn the_housings_pin_the_four_cuts_about_the_sign() {
    let centre = interchange::SIGN_CENTRE;
    let radius = interchange::SIGN_RADIUS;
    assert_eq!(interchange::housing(0), interchange::Housing::Disc);
    assert_eq!(interchange::housing(1), interchange::Housing::Square);
    assert_eq!(interchange::housing(2), interchange::Housing::Burst);
    assert_eq!(interchange::housing(3), interchange::Housing::Ringed);
    assert!(interchange::ring(3));
    for cut in [0u8, 1, 2] {
        assert!(!interchange::ring(cut), "C = {cut} draws no paper ring");
    }
    // C = 0 and C = 3 are the 28-unit disc about (43, 40).
    for cut in [0u8, 3] {
        let hub = interchange::hub(cut, centre, radius);
        assert_eq!(hub.len(), interchange::CIRCLE_SAMPLES);
        for (x, y) in hub {
            let (dx, dy) = (x - centre.0, y - centre.1);
            assert!((dx * dx + dy * dy - radius * radius).abs() < 1e-2);
        }
    }
    // C = 1 is box(15, 12, 56, 56).
    assert_eq!(
        interchange::hub(1, centre, radius),
        vec![(15., 12.), (71., 12.), (71., 68.), (15., 68.)]
    );
    assert_eq!(
        interchange::square(centre, radius),
        [(15., 12.), (71., 12.), (71., 68.), (15., 68.)]
    );
    // C = 2 is burst(43, 40, 4, 28·.56, 28): eight vertices at i·π/4, the
    // outer radius 28 on even i and the inner 15.68 on odd i.
    check_burst(centre, radius);
    assert!((radius * interchange::BURST_INNER - 15.68).abs() < 1e-3);
    // C = 3 adds the paper ring at r·.83, r·.095 wide: 23.24 at 2.66.
    assert!((radius * interchange::RING_RADIUS - 23.24).abs() < 1e-3);
    assert!((radius * interchange::RING_STROKE - 2.66).abs() < 1e-3);
    // The folded tab keeps the same four cuts at radius 13 on the 28-unit mini
    // canvas.
    let tabs = interchange::TAB_CENTRE;
    let tr = interchange::TAB_SIGN_RADIUS;
    assert_eq!(
        interchange::hub(1, tabs, tr),
        vec![(1., 1.), (27., 1.), (27., 27.), (1., 27.)]
    );
    for cut in 0..4u8 {
        for (x, y) in interchange::hub(cut, tabs, tr) {
            assert!((0. ..=28.).contains(&x) && (0. ..=28.).contains(&y));
        }
    }
}

/// Checks the `C` = 2 burst's eight vertices against the Atlas
/// `burst(x, y, 4, r·.56, r)`: `i · π / 4` from angle zero, the outer radius
/// `r` on even `i` and the inner `r·.56` on odd `i` (`i % 2 ? a : b`).
fn check_burst(centre: (f32, f32), radius: f32) {
    let burst = interchange::burst(centre, radius);
    assert_eq!(burst.len(), 2 * interchange::BURST_POINTS);
    for (index, &(x, y)) in burst.iter().enumerate() {
        let (dx, dy) = (x - centre.0, y - centre.1);
        let want = if index % 2 == 0 {
            radius
        } else {
            radius * interchange::BURST_INNER
        };
        let out = (dx * dx + dy * dy).sqrt();
        assert!((out - want).abs() < 1e-3, "{index}: {out} against {want}");
        let angle = index as f32 * std::f32::consts::PI / interchange::BURST_POINTS as f32;
        assert!((x - (centre.0 + want * angle.cos())).abs() < 1e-3);
        assert!((y - (centre.1 + want * angle.sin())).abs() < 1e-3);
    }
}

#[test]
fn the_sign_and_its_arrow_stay_inside_the_box_and_the_ring() {
    // Every housing fits the sign's box, every arrow's polygon stays inside the
    // sign and inside the C = 3 paper ring, and the ring sits inside the sign.
    assert_eq!(interchange::SIGN_RADIUS * 2., 56.);
    assert_eq!(interchange::ARROW_REACH, 0.72);
    for (centre, radius) in [
        (interchange::SIGN_CENTRE, interchange::SIGN_RADIUS),
        (interchange::TAB_CENTRE, interchange::TAB_SIGN_RADIUS),
    ] {
        let ring_outer = radius * interchange::RING_RADIUS + radius * interchange::RING_STROKE / 2.;
        let ring_inner = radius * interchange::RING_RADIUS - radius * interchange::RING_STROKE / 2.;
        assert!(
            ring_outer <= radius,
            "{ring_outer} leaves the {radius} sign"
        );
        assert!(
            ring_inner > radius * interchange::ARROW_REACH,
            "the ring cuts the arrow"
        );
        for cut in 0..4u8 {
            for (x, y) in interchange::hub(cut, centre, radius) {
                if cut == 1 {
                    // The C = 1 square is the box(x − r, y − r, 2r, 2r) cut into
                    // the sign's own box, its corners at r·√2 from the centre.
                    assert!((centre.0 - radius..=centre.0 + radius).contains(&x));
                    assert!((centre.1 - radius..=centre.1 + radius).contains(&y));
                    continue;
                }
                let (dx, dy) = (x - centre.0, y - centre.1);
                let out = (dx * dx + dy * dy).sqrt();
                assert!(
                    out <= radius + 1e-3,
                    "C = {cut}: a housing point stands {out} from the centre"
                );
            }
        }
        for form in 0..5u8 {
            for (x, y) in interchange::arrow(centre, radius, form) {
                let (dx, dy) = (x - centre.0, y - centre.1);
                let out = (dx * dx + dy * dy).sqrt();
                assert!(
                    out <= radius * interchange::ARROW_REACH + 1e-3,
                    "form {form}: {out}"
                );
            }
        }
    }
    // The expanded sign stays inside the 399 × 101 canvas with its housing.
    let centre = interchange::SIGN_CENTRE;
    let radius = interchange::SIGN_RADIUS;
    assert!(centre.0 - radius >= 0. && centre.0 + radius <= interchange::CANVAS_WIDTH);
    assert!(centre.1 - radius >= 0. && centre.1 + radius <= interchange::CANVAS_HEIGHT);
}

#[test]
fn the_route_runs_edge_to_edge_through_the_atlas_bends() {
    // The Atlas route: [[0,86],[72,86],[83,y],[188+9F,y],[236,86],[399,86]]
    // stroked in A at 5, with y = [76,95,78,90,74][F].
    assert_eq!(interchange::ROUTE_Y, 86.);
    assert_eq!(interchange::ROUTE_STROKE, 5.);
    assert_eq!(interchange::ROUTE_LEAD_X, 72.);
    assert_eq!(interchange::ROUTE_BEND_X, 83.);
    assert_eq!(interchange::ROUTE_SPLIT_BASE, 188.);
    assert_eq!(interchange::ROUTE_SPLIT_STEP, 9.);
    assert_eq!(interchange::ROUTE_RETURN_X, 236.);
    for form in 0..5u8 {
        let y = interchange::DETOURS[usize::from(form)];
        let split = 188. + 9. * f32::from(form);
        assert_eq!(
            interchange::route(form),
            [
                (0., 86.),
                (72., 86.),
                (83., y),
                (split, y),
                (236., 86.),
                (399., 86.),
            ],
            "form {form}"
        );
    }
    // Two forms that bend opposite ways: F = 1 dips below the baseline and F = 4
    // rises above it.
    assert!(interchange::detour(1) > 86.);
    assert!(interchange::detour(4) < 86.);
    assert_ne!(interchange::route(1), interchange::route(4));
}

#[test]
fn the_six_stops_stand_at_the_atlas_crossings() {
    assert_eq!(interchange::STOPS, 6);
    assert_eq!(interchange::STOP_XS, [33., 108., 164., 247., 310., 376.]);
    assert_eq!(interchange::STOP_RADIUS, 5.);
    assert_eq!(interchange::STOP_STROKE, 2.);
    for form in 0..5u8 {
        let y = interchange::DETOURS[usize::from(form)];
        assert_eq!(
            interchange::stops(form),
            [
                (33., 86.),
                (108., y),
                (164., y),
                (247., 86.),
                (310., 86.),
                (376., 86.),
            ],
            "form {form}"
        );
        // Each stop is inside the plate with its 5-unit disc and 2-unit ring.
        for &(x, y) in &interchange::stops(form) {
            let reach = interchange::STOP_RADIUS + interchange::STOP_STROKE / 2.;
            assert!(x - reach >= 0. && x + reach <= interchange::CANVAS_WIDTH);
            assert!(y - reach >= 0. && y + reach <= interchange::CANVAS_HEIGHT);
        }
    }
}

/// The route's own y at sheet x: walking the polyline's segments.
pub(super) fn route_y_at(form: u8, x: f32) -> f32 {
    let route = interchange::route(form);
    for pair in route.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if x >= a.0 && x <= b.0 {
            return a.1 + (x - a.0) / (b.0 - a.0) * (b.1 - a.1);
        }
    }
    route[route.len() - 1].1
}

#[test]
fn the_marker_travels_the_route_at_fifty_units_a_second() {
    // Atlas `x = (t·50) % 399`, `route.findIndex(q => q[0] > x)`, `if (i < 1)
    // return`, interpolating along the segment that crosses x.
    assert_eq!(interchange::MARKER_RATE, 50.);
    assert_eq!(interchange::MARKER_RADIUS, 6.);
    assert_eq!(interchange::MARKER_STROKE, 2.);
    // Before the route's first vertex and past its last, no marker is drawn.
    for form in 0..5u8 {
        assert_eq!(interchange::marker_x(form, -1.), None);
        assert_eq!(interchange::marker_x(form, -1e-3), None);
        assert_eq!(interchange::marker_x(form, 399.), None);
        assert_eq!(interchange::marker_x(form, 400.), None);
        // At rest the marker stands at the route's first vertex.
        assert_eq!(interchange::marker(form, false), Some((0., 86.)));
        assert_eq!(interchange::marker_at(form, 0.), Some((0., 86.)));
    }
    for form in 0..5u8 {
        let y = interchange::DETOURS[usize::from(form)];
        // One second on, x = 50: the marker is on the straight lead-in.
        assert_eq!(interchange::marker_at(form, 1.), Some((50., 86.)));
        // At x = 100 it stands on the detour's own line.
        assert_eq!(interchange::marker_at(form, 2.), Some((100., y)));
        // At x = 250 it is back on the baseline past the return.
        assert_eq!(interchange::marker_at(form, 5.), Some((250., 86.)));
        // Every elapsed time puts the marker on the route at its own x.
        for elapsed in [0., 0.5, 1.4, 1.5, 1.7, 2.5, 3.25, 4., 7., 600.75] {
            let span = f64::from(interchange::CANVAS_WIDTH);
            let x = (elapsed * interchange::MARKER_RATE).rem_euclid(span) as f32;
            let (mx, my) = interchange::marker_at(form, elapsed).expect("a marker in the span");
            assert!((mx - x).abs() < 1e-3, "form {form}: {mx} against {x}");
            assert!(
                (my - route_y_at(form, mx)).abs() < 1e-3,
                "form {form} at {mx}"
            );
        }
        // A lap of the 399-unit canvas brings it back to the start.
        let lap = 399. / 50.;
        let first = interchange::marker_at(form, 1.);
        let again = interchange::marker_at(form, 1. + lap);
        assert_eq!(first, again);
        assert_eq!(interchange::marker_at(form, lap), Some((0., 86.)));
    }
    // The running clock's marker stands on the route too.
    for form in 0..5u8 {
        let (x, y) = interchange::marker(form, true).expect("a marker in the span");
        assert!((0. ..399.).contains(&x), "{x}");
        assert!((y - route_y_at(form, x)).abs() < 1e-3, "form {form}");
    }
}

#[test]
fn the_arrow_is_stationary_and_independent_of_the_clock_and_the_activity() {
    // PRD §46: "Keep the arrow stationary and independent of terminal
    // navigation": the polygon is a function of F alone, the same at every
    // instant, at every cut and for every state the plate is drawn in.
    for form in 0..5u8 {
        let want = interchange::arrow(interchange::SIGN_CENTRE, interchange::SIGN_RADIUS, form);
        for elapsed in [0., 0.25, 1., 3.5, 900.] {
            let _ = interchange::marker_at(form, elapsed);
            assert_eq!(
                interchange::arrow(interchange::SIGN_CENTRE, interchange::SIGN_RADIUS, form),
                want
            );
        }
        for cut in 0..4u8 {
            let _ = interchange::housing(cut);
            assert_eq!(
                interchange::arrow(interchange::SIGN_CENTRE, interchange::SIGN_RADIUS, form),
                want
            );
        }
        // The arrow stands in the sign, never on the route: every point of the
        // polygon is inside the 56-unit sign's box, above the route.
        for (x, y) in want {
            assert!((15. ..=71.).contains(&x), "form {form}: {x}");
            assert!((12. ..=68.).contains(&y), "form {form}: {y}");
            assert!(
                y < interchange::ROUTE_Y,
                "form {form}: the arrow is below the route"
            );
        }
    }
}

#[test]
fn interchange_is_style_twenty_one_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 21 is Interchange, and the treatments this test names beside it
    // are their own: 14 is Rose Window, 15 is Cassette, 16 is Primary, 20 is
    // Afterimage and 22 is Flyback.
    assert_eq!(Style::of(Treatment::new(21).unwrap()), Style::Interchange);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(
        Style::Interchange.metrics(Density::Expanded),
        interchange::EXPANDED
    );
    assert_eq!(Style::Interchange.stub(), 0.);
    assert_eq!(Style::Interchange.project_size(16.), 16.);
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
    assert!((text_room - 228.).abs() < 0.01, "{text_room}");
    // The mask is the whole plate inside its 1 px border: the wayfinding canvas
    // covers the plate.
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
fn the_host_and_the_mono_row_are_fitted_to_the_atlas_limits() {
    let identity = interchange_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let host = text(&expanded.display, Role::Host).expect("a host");
    let host_at = interchange::host_size(TEXT_SIZE);
    // The host fits the Atlas's 207 px maximum in its own 41/14 size.
    let drawn = advance(Role::Host, host, host_at);
    assert!(drawn <= interchange::HOST_MAX_WIDTH + 1e-3, "{drawn}");
    assert_eq!(host, "tinyboi", "the whole host fits the Atlas's maximum");
    // The project is set on the mono row at the body size and fits the room
    // between its 87 origin and the ordinal's box at 313, leaving the code.
    let project = expanded.display.project.as_deref().expect("a project line");
    assert_eq!(project, "agent-tubes");
    let code = text(&expanded.display, Role::Code).expect("a code");
    let code_width = advance(Role::Code, &display::isolate(code), TEXT_SIZE);
    let project_width = advance(
        Role::Project,
        project,
        interchange::PROJECT_SCALE * TEXT_SIZE,
    );
    assert!(
        project_width + interchange::EXPANDED.gap + code_width <= interchange::mono_room() + 1e-3
    );
    // A longer heading is elided in the middle, whole graphemes kept, and never
    // reaches the ordinal's box.
    let heading = interchange_identity("Sidebar rewrite and review work");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(
        Role::Project,
        project,
        interchange::PROJECT_SCALE * TEXT_SIZE,
    );
    let room = interchange::mono_room() - (code_width + interchange::EXPANDED.gap);
    assert!(drawn <= room + 1e-3, "{drawn} px past {room} px");
    // A long host is elided to the Atlas's 207 px maximum, never past it.
    let long = commit(
        FIRST,
        "Sidebar rewrite",
        "a-very-long-hypervisor-host-name-that-runs-past-the-plate",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(interchange::TREATMENT).unwrap());
    let fitted = placed(&long, Density::Expanded);
    let host = text(&fitted.display, Role::Host).expect("a host");
    assert!(host.contains(spaceport_truncate::ELLIPSIS), "{host:?}");
    let drawn = advance(Role::Host, host, host_at);
    assert!(drawn <= interchange::HOST_MAX_WIDTH + 1e-3, "{drawn} px");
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
    let room = interchange::mono_room() - (code_width + interchange::EXPANDED.gap);
    assert!(drawn <= room + 1e-3, "{project:?} is {drawn} px");
    let host = text(&grown.display, Role::Host).expect("the grown plate keeps a host");
    let drawn = wide_advance(Role::Host, host, interchange::host_size(big));
    assert!(drawn <= interchange::HOST_MAX_WIDTH + 1e-3, "{drawn} px");
    // The grown plate keeps its words above the route's band.
    let content =
        interchange::host_size(big) + interchange::PROJECT_SCALE * big + interchange::EXPANDED.gap;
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
    // Equal cuts with different forms draw different arrows, detours and
    // splits, and equal forms with different cuts draw different housings and
    // rings.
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
