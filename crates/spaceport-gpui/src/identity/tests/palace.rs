// ABOUTME: Pins Palace (Atlas volumeArt ix = 17, D3.33): the 390 × 117 stepped marquee plate, its frames, fans, chasing bulbs and folded fan.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::palace;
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

/// One owner at treatment 33, with the owner's accepted slot and code.
pub(super) fn palace_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(palace::TREATMENT).unwrap())
}

/// The plate's material on the Atlas dark study's paper (Atlas `volumeInk`
/// `k = 32`: `luminance(#211c27) < .32`, so `dark` is true in both themes).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(palace::stock(wash, mode, field)), field, theme)
}

/// The tint hue the wash and ink use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    palace::hue(tint, theme)
}

/// Four points pushed into a shape signature, bit for bit.
fn push_points(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's pattern and geometry as plain bits at `step`: the marquee frames
/// and their widths, the ten fan bars and the 58 bulbs on the expanded plate;
/// the folded fan's bars, crossbands and inset outline in the tab. Two fixtures
/// that drew the same design would answer the same signature; at another step
/// only the bulbs move.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, step: u32) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for n in 0..palace::marquee_frame_count(cut) {
                push_points(&mut values, &palace::marquee_frame(n));
                values.push(palace::marquee_width(n).to_bits());
            }
            for bar in palace::fan_bars(form) {
                push_points(&mut values, &bar);
            }
            for j in 0..palace::BULB_COUNT {
                for row in 0..palace::BULB_ROWS.len() {
                    let (x, y) = palace::bulb_centre(j, row);
                    values.extend([x.to_bits(), y.to_bits()]);
                    values.push(palace::bulb_radius(step, form, j).to_bits());
                }
            }
        }
        Density::Tab => {
            for i in 0..palace::MINI_BAR_COUNT {
                let (x, y, width, height) = palace::mini_bar(form, i);
                values.extend([x.to_bits(), y.to_bits(), width.to_bits(), height.to_bits()]);
            }
            for (x, y, width, height) in palace::mini_bands(cut) {
                values.extend([x.to_bits(), y.to_bits(), width.to_bits(), height.to_bits()]);
            }
            push_points(&mut values, &palace::mini_outline());
        }
    }
    values
}

/// Whether `(x, y)` lies inside the stepped `.folio.t32` outline, by the
/// ray-casting rule, so the plate's concave corners are tested honestly.
fn inside_outline(x: f32, y: f32) -> bool {
    let outline = palace::plate_outline(palace::PLATE_WIDTH, palace::PLATE_HEIGHT);
    let mut inside = false;
    for index in 0..outline.len() {
        let (x1, y1) = outline[index];
        let (x2, y2) = outline[(index + 1) % outline.len()];
        if (y1 > y) != (y2 > y) {
            let crossing = x1 + (y - y1) * (x2 - x1) / (y2 - y1);
            if x < crossing {
                inside = !inside;
            }
        }
    }
    inside
}

/// The pinned fixture 01 frames, fans, chase and folded mini.
fn check_fixture_design() {
    // C = 0 draws one frame, the outer frame stroked two units wide.
    let frame = palace::marquee_frame(0);
    assert_eq!(
        frame,
        [
            (8., 24.),
            (51., 24.),
            (74., 6.),
            (316., 6.),
            (339., 24.),
            (382., 24.),
            (382., 93.),
            (339., 93.),
            (316., 111.),
            (74., 111.),
            (51., 93.),
            (8., 93.),
            (8., 24.),
        ]
    );
    // F = 1 makes the bar at j = −1 the tallest, at the full 44 units.
    assert_eq!(palace::fan_height(1, -2), 34.);
    assert_eq!(palace::fan_height(1, -1), 44.);
    assert_eq!(palace::fan_height(1, 0), 34.);
    assert_eq!(palace::fan_height(1, 1), 24.);
    assert_eq!(palace::fan_height(1, 2), 14.);
    // At rest (step 0) the bulbs lit on the F = 1 chase are j = 4, 9, 14, 19
    // and 24 on both rows.
    let lit: Vec<usize> = (0..palace::BULB_COUNT)
        .filter(|&j| palace::bulb_lit(0, 1, j))
        .collect();
    assert_eq!(lit, vec![4, 9, 14, 19, 24]);
    for j in 0..palace::BULB_COUNT {
        let want = if lit.contains(&j) { 2.25 } else { 1.1 };
        assert_eq!(palace::bulb_radius(0, 1, j), want, "bulb {j}");
    }
    // F = 1 makes the folded tab's second bar the tallest.
    assert_eq!(palace::mini_bar(1, 0), (2., 6., 3., 20.));
    assert_eq!(palace::mini_bar(1, 1), (7., 2., 3., 24.));
    assert_eq!(palace::mini_bar(1, 2), (12., 6., 3., 20.));
    assert_eq!(palace::mini_bar(1, 3), (17., 10., 3., 16.));
    assert_eq!(palace::mini_bar(1, 4), (22., 14., 3., 12.));
    // C = 0 draws no dark crossband; the inset accent outline still stands.
    assert!(palace::mini_bands(0).is_empty());
    assert_eq!(
        palace::mini_outline(),
        [(3., 3.), (25., 3.), (25., 25.), (3., 25.), (3., 3.)]
    );
}

#[test]
fn the_palace_fixture_is_row_one_at_treatment_thirty_three() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 33 prints P = 14320, so P = [1, 4, 3, 2, 0] and R = 0 reads
    // F = 1, C = 0, E = 1 with D = 1326715232.
    let treatment = Treatment::new(33).unwrap();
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
            detail: 1_326_715_232,
            dye: 0,
            form: 1,
            index: 1,
        }
    );
    assert_eq!(palace::TREATMENT, 33);
    assert_eq!(palace::marquee_frame_count(inputs.cut), 1);
    assert_eq!(palace::marquee_width(0), 2.);
    check_fixture_design();
}

#[test]
fn the_palace_plate_pins_the_390_by_117_plate_and_stepped_outline() {
    let expanded = palace::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (390., 117.));
    assert_eq!((expanded.narrowest, expanded.widest), (390., 390.));
    // The stepped `.folio.t32` clip-path is the plate's one outline, so the
    // Atlas `.folio:not(.mini)` base 4 px border-radius is not applied.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 10.);
    assert_eq!(palace::LINE_GAP, palace::BASELINE_SPAN - palace::LINE_SIZE);
    assert_eq!(palace::LINE_GAP, 10.);
    assert_eq!(
        (
            palace::HOST_BASELINE,
            palace::LINE_BASELINE,
            palace::LINE_SIZE
        ),
        (64., 87., 13.)
    );
    assert_eq!(expanded.inset, palace::TEXT_LEAD);
    assert_eq!(expanded.inset, 86.);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(palace::V_PAD, 12.);
    assert_eq!(palace::CANVAS_WIDTH, 390.);
    assert_eq!(palace::CANVAS_HEIGHT, 117.);
    assert_eq!(palace::PLATE_WIDTH, 390.);
    assert_eq!(palace::PLATE_HEIGHT, 117.);
    assert_eq!(palace::BORDER, 1.);
    // The Atlas host is 47 px against the 13 px lower line: 3.6154× the body.
    assert!((palace::HOST_SCALE - 47. / 13.).abs() < 1e-6);
    assert!((palace::HOST_SCALE - 3.6154).abs() < 1e-4);
    assert_eq!(palace::PROJECT_SCALE, 1.);
    check_plate_outline();
}

/// The stepped `.folio.t32` clip-path's twelve corners on the 390 × 117 plate,
/// and its concave notch corners.
fn check_plate_outline() {
    let outline = palace::plate_outline(palace::PLATE_WIDTH, palace::PLATE_HEIGHT);
    let want = [
        (0., 18.72),
        (50.7, 18.72),
        (70.2, 0.),
        (323.7, 0.),
        (343.2, 18.72),
        (390., 18.72),
        (390., 98.28),
        (343.2, 98.28),
        (323.7, 117.),
        (70.2, 117.),
        (50.7, 98.28),
        (0., 98.28),
    ];
    for (got, want) in outline.iter().zip(want) {
        assert!(
            (got.0 - want.0).abs() < 1e-2 && (got.1 - want.1).abs() < 1e-2,
            "{got:?}"
        );
    }
    assert!(inside_outline(195., 58.5));
    assert!(!inside_outline(10., 2.));
    assert!(!inside_outline(380., 115.));
    assert!(inside_outline(70.2, 10.));
    assert!(inside_outline(20., 30.));
}

#[test]
fn the_marquee_frames_pin_the_atlas_nesting() {
    assert_eq!(palace::MARQUEE_MAX_FRAME, 3);
    for cut in 0..4u8 {
        assert_eq!(palace::marquee_frame_count(cut), cut + 1);
        for n in 0..palace::marquee_frame_count(cut) {
            let frame = palace::marquee_frame(n);
            assert_eq!(frame.len(), 13);
            assert_eq!(frame[0], frame[12], "the closing point repeats the first");
            let x = 8. + 6. * f32::from(n);
            let y = 24. + 5. * f32::from(n);
            let top = 6. + 4. * f32::from(n);
            let shift = 5. * f32::from(n);
            assert_eq!(
                frame,
                [
                    (x, y),
                    (51. + shift, y),
                    (74. + shift, top),
                    (316. - shift, top),
                    (339. - shift, y),
                    (390. - x, y),
                    (390. - x, 117. - y),
                    (339. - shift, 117. - y),
                    (316. - shift, 117. - top),
                    (74. + shift, 117. - top),
                    (51. + shift, 117. - y),
                    (x, 117. - y),
                    (x, y),
                ]
            );
            assert_eq!(palace::marquee_width(n), if n == 0 { 2. } else { 1. });
            for &(px_, py_) in &frame {
                assert!(
                    inside_outline(px_, py_),
                    "frame {n} leaves the stepped plate at ({px_}, {py_})"
                );
            }
        }
    }
    // Out-of-range frames clamp to the innermost, and cuts past the study's
    // four clamp to the first.
    assert_eq!(palace::marquee_frame(u8::MAX), palace::marquee_frame(3));
    assert_eq!(palace::marquee_frame_count(u8::MAX), 1);
    // The frames nest: each inner frame's top edge sits below the outer's.
    assert!(palace::marquee_frame(1)[2].1 > palace::marquee_frame(0)[2].1);
    assert!(palace::marquee_frame(2)[2].1 > palace::marquee_frame(1)[2].1);
}

#[test]
fn the_fans_pin_the_five_bars_and_form_heights() {
    assert_eq!(palace::FAN_XS, [46., 344.]);
    assert_eq!(palace::FAN_Y, 58.);
    assert_eq!(palace::FAN_ROTATION, 0.07);
    assert_eq!(palace::fan_bars(0).len(), 10);
    for form in 0..5u8 {
        assert_eq!(palace::fan_bars(form).len(), 10);
        let mut tallest = (0i32, 0.);
        for j in -2..=2 {
            let drop = (j + 2 - i32::from(form)).abs();
            let want = 44. - 10. * drop as f32;
            let height = palace::fan_height(form, j);
            assert_eq!(height, want, "form {form} j {j}");
            if height > tallest.1 {
                tallest = (j, height);
            }
            for x in palace::FAN_XS {
                let bar = palace::fan_bar(form, x, j);
                for &(px_, py_) in &bar {
                    assert!(
                        inside_outline(px_, py_),
                        "form {form} j {j} fan at {x} leaves the plate: ({px_}, {py_})"
                    );
                }
                // The bar's centre stays near its fan's axis: the small
                // rotation never swings it out of the plate.
                let cx = (bar[0].0 + bar[1].0 + bar[2].0 + bar[3].0) / 4.;
                let cy = (bar[0].1 + bar[1].1 + bar[2].1 + bar[3].1) / 4.;
                assert!((cx - x).abs() < 14., "form {form} j {j}: {cx}");
                assert!((cy - 58.).abs() < 24., "form {form} j {j}: {cy}");
            }
        }
        // The tallest bar stands at j = F − 2, at 44 units.
        assert_eq!(tallest, (i32::from(form) - 2, 44.), "form {form}");
    }
    // Out-of-range j clamps to the outer bars.
    assert_eq!(palace::fan_height(0, 99), palace::fan_height(0, 2));
    assert_eq!(palace::fan_height(0, -99), palace::fan_height(0, -2));
    assert_eq!(palace::fan_bar(u8::MAX, 46., 0), palace::fan_bar(0, 46., 0));
}

/// The two bulb rows: 29 bulbs a row, centred on the 8-unit pitch and inside
/// the stepped outline at their widest radius.
fn check_bulb_rows() {
    assert_eq!(palace::bulb_centre(0, 0), (83., 16.));
    assert_eq!(palace::bulb_centre(28, 0), (307., 16.));
    assert_eq!(palace::bulb_centre(0, 1), (83., 101.));
    assert_eq!(palace::bulb_centre(28, 1), (307., 101.));
    assert_eq!(palace::bulb_centre(usize::MAX, 0), (307., 16.));
    assert_eq!(palace::bulb_centre(0, usize::MAX), (83., 101.));
    let radius = palace::BULB_LIT_RADIUS;
    for j in 0..palace::BULB_COUNT {
        let (x, _) = palace::bulb_centre(j, 0);
        assert_eq!(x, 83. + 8. * j as f32);
        for row in 0..2 {
            let (x, y) = palace::bulb_centre(j, row);
            for (dx, dy) in [(-radius, 0.), (radius, 0.), (0., -radius), (0., radius)] {
                assert!(
                    inside_outline(x + dx, y + dy),
                    "bulb {j} row {row} leaves the plate at ({}, {})",
                    x + dx,
                    y + dy
                );
            }
        }
    }
}

/// The chase's clock: eight steps a second (`floor(8t)`), and every fifth bulb
/// lit on a row, shifted by `F` and the step.
fn check_bulb_chase() {
    assert_eq!(palace::step_at(0.), 0);
    assert_eq!(palace::step_at(0.124), 0);
    assert_eq!(palace::step_at(0.125), 1);
    assert_eq!(palace::step_at(1.), 8);
    assert_eq!(palace::step_at(2.5), 20);
    assert_eq!(palace::step_at(-1.), 0);
    assert_eq!(palace::step_at(f64::NAN), 0);
    for form in 0..5u8 {
        for step in 0..10u32 {
            let lit: Vec<usize> = (0..palace::BULB_COUNT)
                .filter(|&j| palace::bulb_lit(step, form, j))
                .collect();
            for j in 0..palace::BULB_COUNT {
                let want = (step as usize + j + usize::from(form)).is_multiple_of(5);
                assert_eq!(palace::bulb_lit(step, form, j), want);
                assert_eq!(
                    palace::bulb_radius(step, form, j),
                    if want { 2.25 } else { 1.1 }
                );
            }
            assert!(matches!(lit.len(), 5 | 6), "{form} {step}: {lit:?}");
        }
    }
    // A paused plate and the folded tab read no clock.
    assert_eq!(palace::step(false, Density::Expanded), 0);
    assert_eq!(palace::step(true, Density::Tab), 0);
}

#[test]
fn the_bulbs_chase_along_both_rows_at_eight_steps_a_second() {
    assert_eq!(palace::BULB_COUNT, 29);
    assert_eq!(palace::BULB_ROWS, [16., 101.]);
    assert_eq!(palace::BULB_ROW_TOP, 16.);
    assert_eq!(palace::BULB_ROW_BOTTOM, 101.);
    assert_eq!(palace::BULB_LIT_RADIUS, 2.25);
    assert_eq!(palace::BULB_DIM_RADIUS, 1.1);
    assert_eq!(palace::BULB_CYCLE, 5);
    check_bulb_rows();
    check_bulb_chase();
}

#[test]
fn the_folded_fan_pins_the_mini_bars_crossbands_and_outline() {
    let tab = palace::TAB;
    assert_eq!((tab.width, tab.height), (148., 32.));
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // Atlas `.folio.mini { border-radius: 5px }`: `t32` is in neither the zero
    // group nor the pill group.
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
    assert_eq!(Style::Palace.metrics(Density::Tab), tab);
    assert_eq!(palace::MINI_BOX, 28.);
    let frame = palace::Frame::tab(tab);
    assert!((frame.u - 26. / 28.).abs() < 1e-6);
    check_mini_bars();
    check_mini_crossbands_and_outline();
    assert_eq!(palace::CIRCLE_SAMPLES, 64);
    assert_eq!(palace::circle_points((0., 0.), 1.).len(), 64);
}

/// The folded tab's five bars: `box(2 + 5i, 2 + |i − F| · 4, 3, 24 − |i − F| · 4)`,
/// the tallest at `i = F` and every bar inside the 28 × 28 mini canvas.
fn check_mini_bars() {
    for form in 0..5u8 {
        let mut tallest = (0usize, 0.);
        for i in 0..5usize {
            let (x, y, width, height) = palace::mini_bar(form, i);
            let off = (i as i32 - i32::from(form)).abs() as f32 * 4.;
            assert_eq!(
                (x, y, width, height),
                (2. + 5. * i as f32, 2. + off, 3., 24. - off)
            );
            assert!((0. ..=28.).contains(&x) && (0. ..=28.).contains(&y));
            assert!(x + width <= 28. && y + height <= 26.);
            if height > tallest.1 {
                tallest = (i, height);
            }
        }
        // The tallest bar is the one at i = F.
        assert_eq!(tallest, (usize::from(form), 24.), "form {form}");
    }
    assert_eq!(palace::mini_bar(0, usize::MAX), palace::mini_bar(0, 4));
    assert_eq!(palace::mini_bar(u8::MAX, 0), palace::mini_bar(0, 0));
}

/// The folded tab's `C` dark crossbands and its inset accent outline.
fn check_mini_crossbands_and_outline() {
    assert_eq!(palace::mini_band(0), (0., 19., 28., 3.));
    assert_eq!(palace::mini_band(1), (0., 14., 28., 3.));
    assert_eq!(palace::mini_band(2), (0., 9., 28., 3.));
    assert_eq!(palace::mini_band(3), (0., 4., 28., 3.));
    for cut in 0..4u8 {
        assert_eq!(palace::mini_bands(cut).len(), usize::from(cut));
    }
    assert!(palace::mini_bands(u8::MAX).is_empty());
    // The inset accent outline is 1 px wide, 3 units in from the canvas edge.
    assert_eq!(palace::MINI_OUTLINE_INSET, 3.);
    assert_eq!(palace::MINI_OUTLINE_WIDTH, 1.);
    let outline = palace::mini_outline();
    assert_eq!(outline[0], outline[4]);
    for &(x, y) in &outline {
        assert!((3. ..=25.).contains(&x) && (3. ..=25.).contains(&y));
    }
}

#[test]
fn the_palace_placements_pin_the_plate_and_art_boxes() {
    let identity = palace_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 390.);
    assert_eq!(expanded.rect.height(), 117.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The whole plate is the art box: the stepped clip-path is the plate's own
    // shape.
    assert_eq!(expanded.mask, palace::art_box(expanded.rect));
    assert_eq!(expanded.mask, expanded.rect);
    let room = expanded.rect.width() - palace::TEXT_LEAD - palace::TEXT_TRAIL;
    assert_eq!(room, palace::LINE_MAX_WIDTH);
    assert_eq!(room, 218.);
    // The folded tab keeps the 26 px art box at the leading inset.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, palace::tab_box(tab.rect, palace::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!((tab.mask.width() - 26.).abs() < 1e-4);
    assert!((tab.mask.height() - 26.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
    let frame = palace::Frame::expanded(expanded.rect);
    assert_eq!(frame.x, expanded.rect.left);
    assert_eq!(frame.y, expanded.rect.top);
    assert_eq!(frame.u, 1.);
    // A plate grown for larger text centres the 117-unit canvas vertically.
    let grown = palace::Frame::expanded(Rect::new(0., 0., 390., 145.));
    assert_eq!(grown.y, 14.);
}

#[test]
fn the_project_and_host_are_fitted_to_the_centred_column() {
    let identity = palace_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.display.project.as_deref(), Some("agent-tubes"));
    // The project is fitted into the 218 px lower line less the separator and
    // the ordinal, never dropping the ordinal.
    let heading = palace_identity("Sidebar rewrite and verification sweep");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(!project.is_empty(), "{project:?}");
    assert_eq!(text(&elided.display, Role::Ordinal), Some("#1"));
    assert_eq!(text(&elided.display, Role::Code), Some("KJ"));
    // A host wider than 254 px is elided to the Atlas host ceiling.
    let wide = commit(
        FIRST,
        "Sidebar rewrite",
        "a-very-long-hostname-that-outgrows-the-atlas-254-px-host-ceiling",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(palace::TREATMENT).unwrap());
    let fitted = placed(&wide, Density::Expanded);
    let host = text(&fitted.display, Role::Host).expect("a host line");
    assert!(host.contains(spaceport_truncate::ELLIPSIS), "{host:?}");
    let shaped = advance(
        Role::Host,
        &display::isolate(host),
        palace::host_size(TEXT_SIZE),
    );
    assert!(shaped <= palace::HOST_MAX_WIDTH, "{shaped}");
    // A short host stays whole on the upper line.
    let short = placed(&identity, Density::Expanded);
    assert_eq!(text(&short.display, Role::Host), Some("tinyboi"));
}

#[test]
fn palace_is_style_thirty_three_and_pins_the_sibling_fallbacks() {
    // Treatment 33 is Palace; 32 is Cut & Paste, 30 is Fair Isle, 28 is Bower,
    // 27 is Breakwater, 26 is Herbarium, 25 stays Phase Portrait, 36 is
    // WindowShade, 37 and 38 keep Callsign and 39 is Tracker. The Atlas table and `Style::of` are the source of
    // truth.
    assert_eq!(Style::of(Treatment::new(33).unwrap()), Style::Palace);
    assert_eq!(Style::of(Treatment::new(32).unwrap()), Style::CutPaste);
    assert_eq!(Style::of(Treatment::new(30).unwrap()), Style::FairIsle);
    assert_eq!(Style::of(Treatment::new(28).unwrap()), Style::Bower);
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
    assert_eq!(Style::Palace.metrics(Density::Expanded), palace::EXPANDED);
    assert_eq!(Style::Palace.metrics(Density::Tab), palace::TAB);
    assert_eq!(Style::Palace.stub(), 0.);
    assert_eq!(Style::Palace.project_size(13.), 13.);
    assert_eq!(Style::Palace.lead(), palace::TEXT_LEAD);
    assert_eq!(Style::Palace.trail(), palace::TEXT_TRAIL);
    assert_eq!(Style::Palace.pad(), palace::V_PAD);
}

#[test]
fn out_of_range_forms_and_cuts_clamp_to_the_first_design() {
    assert_eq!(palace::clamped_form(5), 0);
    assert_eq!(palace::clamped_form(u8::MAX), 0);
    assert_eq!(palace::clamped_cut(4), 0);
    assert_eq!(palace::clamped_cut(u8::MAX), 0);
    for j in -2..=2 {
        assert_eq!(palace::fan_height(u8::MAX, j), palace::fan_height(0, j));
        assert_eq!(
            palace::fan_bar(u8::MAX, 344., j),
            palace::fan_bar(0, 344., j)
        );
    }
    for i in 0..palace::MINI_BAR_COUNT {
        assert_eq!(palace::mini_bar(u8::MAX, i), palace::mini_bar(0, i));
    }
    assert_eq!(
        palace::bulb_radius(7, u8::MAX, 3),
        palace::bulb_radius(7, 0, 3)
    );
    assert_eq!(
        palace::bulb_lit(u32::MAX, u8::MAX, usize::MAX),
        palace::bulb_lit(u32::MAX, 0, usize::MAX)
    );
    assert_eq!(palace::marquee_frame_count(u8::MAX), 1);
    assert_eq!(
        palace::plate_outline(palace::PLATE_WIDTH, palace::PLATE_HEIGHT).len(),
        12
    );
}
