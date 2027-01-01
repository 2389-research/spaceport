// ABOUTME: Pins Afterimage (Atlas volumeArt ix = 4): the 379 × 108 op-art plate, its warped checker field, pill nameplate and folded checker.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::afterimage;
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

/// One owner at treatment 20, with the owner's accepted slot and code.
pub(super) fn afterimage_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(afterimage::TREATMENT).unwrap())
}

/// The plate's material on the Atlas light study's paper.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(afterimage::stock(wash, mode)), field, theme)
}

/// The tint hue the wash and ink use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    afterimage::hue(tint, theme.primary())
}

/// Four points pushed into a shape signature, bit for bit.
fn push_corners(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits: the tile, amplitude, shear and vertical
/// sign, every checker cell's warped corners and parity, and in the folded tab
/// its rotated and clipped dark checks. Two fixtures that drew the same design
/// would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    values.extend([
        afterimage::tile_size(form).to_bits(),
        afterimage::sine_amplitude(cut).to_bits(),
        afterimage::shear(cut).to_bits(),
        afterimage::vertical_sign(form).to_bits(),
    ]);
    match density {
        Density::Expanded => {
            for check in afterimage::checks(form, cut, 0.) {
                values.extend([check.col as u32, check.row as u32, u32::from(check.dark)]);
                push_corners(&mut values, &check.corners);
            }
        }
        Density::Tab => {
            values.push(afterimage::tab_cells(form) as u32);
            values.push(afterimage::tab_cell_size(form).to_bits());
            values.push(afterimage::tab_rotation(cut).to_bits());
            for check in afterimage::tab_checks(form, cut) {
                values.extend([check.col as u32, check.row as u32]);
                push_corners(&mut values, &check.corners);
            }
        }
    }
    values
}

/// Whether `point` is inside the convex polygon `corners`.
fn contains(corners: &[(f32, f32)], point: (f32, f32)) -> bool {
    let mut inside = false;
    for index in 0..corners.len() {
        let a = corners[index];
        let b = corners[(index + 1) % corners.len()];
        if (a.1 > point.1) != (b.1 > point.1)
            && point.0 < (b.0 - a.0) * (point.1 - a.1) / (b.1 - a.1) + a.0
        {
            inside = !inside;
        }
    }
    inside
}

/// The Atlas warp's expected `(dx, dy)` at `(x, y)` for `form`, `cut` and
/// `phase`, written from the `volumeArt` `ix === 4` branch.
fn expected_warp(x: f32, y: f32, form: u8, cut: u8, phase: f32) -> (f32, f32) {
    let amplitudes = [10., 2., 24., 5.];
    let shears = [0., -0.4, 0., 0.55];
    let sign = if form % 2 == 1 { -1. } else { 1. };
    let dx = (y * 0.055 + phase).sin() * amplitudes[usize::from(cut)]
        + (y - 54.) * shears[usize::from(cut)];
    let dy = sign
        * (8. * (x * 0.063 + phase + f32::from(form)).sin() + 6. * (x * 0.023 + y * 0.033).cos());
    (x + dx, y + dy)
}

#[test]
fn the_afterimage_sheet_fixture_is_row_one_at_treatment_twenty() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 20 prints P = 34120 (PRD §11 table, §45), so P = [3, 4, 1, 2,
    // 0] and R = 0 reads F = 3, C = 0, E = 3 with D = 1313472163 (PRD §45).
    let treatment = Treatment::new(20).unwrap();
    assert_eq!(permutation::permutation(treatment), [3, 4, 1, 2, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "34120");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_313_472_163,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    // F = 3 selects the 12-unit tile and the reversed vertical displacement;
    // C = 0 the 10-unit horizontal sine and no shear.
    assert_eq!(afterimage::tile_size(inputs.form), 12.);
    assert_eq!(afterimage::vertical_sign(inputs.form), -1.);
    assert_eq!(afterimage::sine_amplitude(inputs.cut), 10.);
    assert_eq!(afterimage::shear(inputs.cut), 0.);
    assert_eq!(afterimage::tab_cells(inputs.form), 5);
    assert_eq!(afterimage::phase_at(0.), 0.);
}

#[test]
fn the_afterimage_plate_pins_the_379_by_108_plate_and_corners() {
    let expanded = afterimage::EXPANDED;
    assert_eq!(expanded.width, 379.);
    assert_eq!(expanded.height, 108.);
    assert_eq!((expanded.narrowest, expanded.widest), (379., 379.));
    // Atlas `.folio.t19 { border-radius: 48px 5px 5px 48px }`.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (48., 5., 5.)
    );
    assert_eq!(expanded.gap, afterimage::LINE_GAP);
    assert_eq!(expanded.inset, afterimage::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(afterimage::V_PAD, 12.);
    assert_eq!(afterimage::CANVAS_WIDTH, 379.);
    assert_eq!(afterimage::CANVAS_HEIGHT, 108.);
    assert_eq!(afterimage::PLATE_WIDTH, 379.);
    assert_eq!(afterimage::PLATE_HEIGHT, 108.);
    assert_eq!(afterimage::SHEAR_ORIGIN, 54.);
    // The Atlas draws the host at 40 px and the lower line at 14 px: the small
    // line is the body size, so the host is 40/14 times the body.
    assert_eq!(afterimage::PROJECT_SCALE, 1.);
    assert_eq!(afterimage::HOST_SIZE, 40.);
    assert_eq!(afterimage::LINE_SIZE, 14.);
    assert!((afterimage::HOST_SCALE - 40. / 14.).abs() < 1e-6);
    assert!((afterimage::host_size(14.) - 40.).abs() < 1e-4);
    assert!((afterimage::host_size(12.) - 12. * 40. / 14.).abs() < 1e-4);
}

#[test]
fn the_pill_and_centred_lines_pin_the_atlas_geometry() {
    // The pill is `bevel(14, 12, 240, 84, P)` with radius 42.
    assert_eq!(afterimage::NAMEPLATE_LEFT, 14.);
    assert_eq!(afterimage::NAMEPLATE_TOP, 12.);
    assert_eq!(afterimage::NAMEPLATE_WIDTH, 240.);
    assert_eq!(afterimage::NAMEPLATE_HEIGHT, 84.);
    assert_eq!(afterimage::NAMEPLATE_RADIUS, 42.);
    assert_eq!(
        afterimage::nameplate(),
        [(14., 12.), (254., 12.), (254., 96.), (14., 96.)]
    );
    let standard = afterimage::nameplate_box(Rect::new(0., 0., 379., 108.));
    assert_eq!(
        (
            standard.left,
            standard.top,
            standard.width(),
            standard.height()
        ),
        (14., 12., 240., 84.)
    );
    // A plate grown for larger text grows the pill with it so the words never
    // leave the opaque paper.
    let grown = afterimage::nameplate_box(Rect::new(0., 0., 379., 120.));
    assert_eq!(
        (grown.left, grown.top, grown.width(), grown.height()),
        (14., 12., 240., 96.)
    );
    // The two centred lines: host at (132, 54), project/ordinal at (132, 78).
    assert_eq!(afterimage::TEXT_CENTRE_X, 132.);
    assert_eq!(afterimage::HOST_BASELINE, 54.);
    assert_eq!(afterimage::LINE_BASELINE, 78.);
    assert_eq!(afterimage::HOST_MAX_WIDTH, 188.);
    assert_eq!(afterimage::LINE_MAX_WIDTH, 190.);
    assert_eq!(afterimage::SEPARATOR, " / ");
    assert_eq!(
        afterimage::BASELINE_SPAN,
        afterimage::LINE_BASELINE - afterimage::HOST_BASELINE
    );
    assert_eq!(
        afterimage::LINE_GAP,
        afterimage::BASELINE_SPAN - afterimage::LINE_SIZE
    );
}

#[test]
fn the_afterimage_lead_and_trail_pin_the_centred_text_room() {
    // The lower line's 190 px maximum centred at x = 132 spans 37..227; the
    // host's 188 px maximum spans 38..226, both inside the 14..254 pill.
    assert_eq!(afterimage::TEXT_LEAD, 37.);
    assert_eq!(afterimage::TEXT_TRAIL, 152.);
    assert_eq!(
        afterimage::TEXT_LEAD + afterimage::TEXT_TRAIL + afterimage::LINE_MAX_WIDTH,
        afterimage::PLATE_WIDTH
    );
    assert_eq!(
        afterimage::TEXT_LEAD,
        afterimage::TEXT_CENTRE_X - afterimage::LINE_MAX_WIDTH / 2.
    );
    assert_eq!(
        afterimage::PLATE_WIDTH - afterimage::TEXT_TRAIL,
        afterimage::TEXT_CENTRE_X + afterimage::LINE_MAX_WIDTH / 2.
    );
    let host_left = afterimage::TEXT_CENTRE_X - afterimage::HOST_MAX_WIDTH / 2.;
    let host_right = afterimage::TEXT_CENTRE_X + afterimage::HOST_MAX_WIDTH / 2.;
    assert_eq!((host_left, host_right), (38., 226.));
}

#[test]
fn the_folded_tab_keeps_the_28_px_checker_box_and_scale() {
    let tab = afterimage::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 26.);
    assert_eq!(tab.corners_right, 26.);
    assert_eq!(tab.corners_bottom_right, 26.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (5., 28., 7.));
    assert_eq!(Style::Afterimage.metrics(Density::Tab), afterimage::TAB);
    assert_eq!(afterimage::TAB_BOX, 28.);
    let frame = afterimage::Frame::tab(tab);
    assert_eq!(frame.ux, 1.);
    assert_eq!(frame.uy, 1.);
}

/// Checks `F`'s tile sizes and the folded tab's cell counts and sizes.
fn check_form_tables() {
    for form in 0..5u8 {
        assert_eq!(
            afterimage::tile_size(form),
            afterimage::TILE_SIZES[usize::from(form)]
        );
        assert_eq!(afterimage::tab_cells(form), 2 + usize::from(form));
        assert_eq!(
            afterimage::tab_cell_size(form),
            afterimage::TAB_BOX / afterimage::tab_cells(form) as f32
        );
    }
    // The vertical displacement is reversed for odd F.
    let signs: Vec<f32> = (0..5u8).map(afterimage::vertical_sign).collect();
    assert_eq!(signs, vec![1., -1., 1., -1., 1.]);
}

/// Checks `C`'s horizontal amplitudes, shears and folded rotations.
fn check_cut_tables() {
    for cut in 0..4u8 {
        assert_eq!(
            afterimage::sine_amplitude(cut),
            afterimage::SINE_AMPLITUDES[usize::from(cut)]
        );
        assert_eq!(afterimage::shear(cut), afterimage::SHEARS[usize::from(cut)]);
        assert_eq!(afterimage::tab_rotation(cut), 0.39 * f32::from(cut));
    }
}

#[test]
fn the_tables_pin_the_tiles_amplitudes_shears_and_tab_cells() {
    // The Atlas `volumeArt` `ix === 4` branch's tables and rates, verbatim.
    assert_eq!(afterimage::TILE_SIZES, [32., 23., 17., 12., 9.]);
    assert_eq!(afterimage::SINE_AMPLITUDES, [10., 2., 24., 5.]);
    assert_eq!(afterimage::SHEARS, [0., -0.4, 0., 0.55]);
    assert_eq!(afterimage::EXTENDED_CELLS, 2);
    assert_eq!(afterimage::HORIZONTAL_FREQUENCY, 0.055);
    assert_eq!(afterimage::VERTICAL_FREQUENCY, 0.063);
    assert_eq!(afterimage::VERTICAL_COS_X_FREQUENCY, 0.023);
    assert_eq!(afterimage::VERTICAL_COS_Y_FREQUENCY, 0.033);
    assert_eq!(afterimage::VERTICAL_SINE_AMPLITUDE, 8.);
    assert_eq!(afterimage::VERTICAL_COS_AMPLITUDE, 6.);
    assert_eq!(afterimage::TAB_CELLS, 2);
    assert_eq!(afterimage::TAB_ROTATION, 0.39);
    check_form_tables();
    check_cut_tables();
}

#[test]
fn past_the_tables_the_first_entry_is_read() {
    // Past the sheet's five forms and four cuts the first is read.
    assert_eq!(afterimage::clamped_form(5), 0);
    assert_eq!(afterimage::tile_size(9), afterimage::tile_size(0));
    assert_eq!(afterimage::sine_amplitude(9), afterimage::sine_amplitude(0));
    assert_eq!(afterimage::shear(9), afterimage::shear(0));
    assert_eq!(afterimage::clamped_cut(4), 0);
    assert_eq!(afterimage::tab_rotation(7), afterimage::tab_rotation(0));
    assert_eq!(afterimage::vertical_sign(9), 1.);
}

#[test]
fn the_warp_pins_the_atlas_horizontal_vertical_terms_and_phase() {
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for phase in [0., 1.3, 3.7] {
                for (x, y) in [(0., 0.), (100., 20.), (189.5, 54.), (379., 108.)] {
                    let want = expected_warp(x, y, form, cut, phase);
                    let got = afterimage::warp(x, y, form, cut, phase);
                    assert!(
                        (got.0 - want.0).abs() < 1e-3 && (got.1 - want.1).abs() < 1e-3,
                        "form {form} cut {cut} phase {phase} at ({x}, {y}): {got:?} against {want:?}"
                    );
                }
            }
        }
    }
    // The vertical term's `+ id` phase offset keeps equal-parity forms apart
    // even at the same x, and an odd form reverses the whole bracket.
    let even_a = afterimage::warp(100., 20., 0, 0, 0.).1;
    let even_b = afterimage::warp(100., 20., 2, 0, 0.).1;
    assert!((even_a - even_b).abs() > 1e-3);
    let odd_a = afterimage::warp(100., 20., 1, 0, 0.).1;
    let odd_b = afterimage::warp(100., 20., 3, 0, 0.).1;
    assert!((odd_a - odd_b).abs() > 1e-3);
    // The shear is linear about y = 54: at C = 1 and C = 3 the horizontal
    // displacement changes with y by the shear's slope around the origin.
    for (cut, slope) in [(1u8, -0.4f32), (3, 0.55)] {
        let up = afterimage::warp(100., 54. - 1., 0, cut, 0.);
        let down = afterimage::warp(100., 54. + 1., 0, cut, 0.);
        let expected_difference = 2. * slope
            + afterimage::sine_amplitude(cut)
                * ((55.0_f32 * afterimage::HORIZONTAL_FREQUENCY).sin()
                    - (53.0_f32 * afterimage::HORIZONTAL_FREQUENCY).sin());
        assert!(
            ((down.0 - up.0) - expected_difference).abs() < 1e-3,
            "cut {cut}: {} against {expected_difference}",
            down.0 - up.0
        );
    }
    // Advancing the phase moves the waves: the same point answers new
    // displacements at the 0.52 rad/s phase.
    let still = afterimage::warp(100., 20., 0, 0, 0.);
    let turned = afterimage::warp(100., 20., 0, 0, 0.52);
    assert!((still.0 - turned.0).abs() > 1e-3);
    assert!((still.1 - turned.1).abs() > 1e-3);
}

#[test]
fn the_checker_grid_matches_the_atlas_loop_bounds_and_covers_the_interior() {
    // `for (i = −2; i < 2 + W / s; i++)` and the same for j: the half-open
    // upper bounds are ceil(2 + W / s) and ceil(2 + H / s).
    let bounds = [
        (-2, 14, -2, 6),
        (-2, 19, -2, 7),
        (-2, 25, -2, 9),
        (-2, 34, -2, 11),
        (-2, 45, -2, 14),
    ];
    for form in 0..5u8 {
        let tile = afterimage::tile_size(form);
        let want = (
            -afterimage::EXTENDED_CELLS,
            (afterimage::EXTENDED_CELLS as f32 + afterimage::PLATE_WIDTH / tile).ceil() as i32,
            -afterimage::EXTENDED_CELLS,
            (afterimage::EXTENDED_CELLS as f32 + afterimage::PLATE_HEIGHT / tile).ceil() as i32,
        );
        assert_eq!(afterimage::grid_range(form), want, "form {form}");
        assert_eq!(want, bounds[usize::from(form)], "form {form}");
        let (min_i, max_i, min_j, max_j) = want;
        assert!(min_i as f32 * tile <= -afterimage::EXTENDED_CELLS as f32 * tile);
        assert!(max_i as f32 * tile > afterimage::PLATE_WIDTH);
        assert!(min_j as f32 * tile <= -afterimage::EXTENDED_CELLS as f32 * tile);
        assert!(max_j as f32 * tile > afterimage::PLATE_HEIGHT);
    }
    // Every sample point of the plate's interior is covered by a warped cell
    // at both the rest frame and a moving phase. The Atlas loop's exact bounds
    // may leave a sliver at the extreme rounded corners where the warp pulls
    // the grid past the loop, so the check keeps a 15 px inset from the edges.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for phase in [0., 1.3] {
                let cells = afterimage::checks(form, cut, phase);
                for sx in 0..20 {
                    for sy in 0..11 {
                        let point = (
                            379. * (sx as f32 + 0.5) / 20.,
                            108. * (sy as f32 + 0.5) / 11.,
                        );
                        if !(15. ..=379. - 15.).contains(&point.0)
                            || !(15. ..=108. - 15.).contains(&point.1)
                        {
                            continue;
                        }
                        assert!(
                            cells.iter().any(|cell| contains(&cell.corners, point)),
                            "form {form} cut {cut} phase {phase}: {point:?} uncovered"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_checker_cells_are_a_watertight_checkerboard() {
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let cells = afterimage::checks(form, cut, 0.);
            assert!(!cells.is_empty());
            let mut grid = std::collections::BTreeMap::new();
            for cell in &cells {
                assert_eq!(
                    cell.dark,
                    (cell.col + cell.row).rem_euclid(2) == 0,
                    "form {form} cut {cut}"
                );
                // Every warped cell stays convex and keeps its clockwise order.
                let corners = cell.corners;
                let mut sign = 0.;
                for index in 0..4 {
                    let a = corners[index];
                    let b = corners[(index + 1) % 4];
                    let c = corners[(index + 2) % 4];
                    let cross = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
                    if index == 0 {
                        sign = cross;
                    } else {
                        assert!(
                            cross * sign > 0.,
                            "form {form} cut {cut}: cell is not convex"
                        );
                    }
                }
                grid.insert((cell.col, cell.row), corners);
            }
            // A right neighbour shares its left edge with this cell's right
            // edge, bit for bit: adjacent cells meet without a gap.
            for ((col, row), corners) in &grid {
                if let Some(right) = grid.get(&(col + 1, *row)) {
                    assert_eq!(corners[1], right[0], "form {form} cut {cut} ({col}, {row})");
                    assert_eq!(corners[2], right[3], "form {form} cut {cut} ({col}, {row})");
                }
                if let Some(below) = grid.get(&(*col, row + 1)) {
                    assert_eq!(corners[3], below[0], "form {form} cut {cut} ({col}, {row})");
                    assert_eq!(corners[2], below[1], "form {form} cut {cut} ({col}, {row})");
                }
            }
        }
    }
}

#[test]
fn equal_cuts_and_forms_are_different_afterimages() {
    // Equal cuts with different forms draw different tiles, vertical terms or
    // cell counts; equal forms with different cuts draw different amplitudes,
    // shears or rotations.
    for cut in 0..4u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 5, "C = {cut} repeats a checker field");
        let folded: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Tab))
            .collect();
        assert_eq!(folded.len(), 5, "folded C = {cut} repeats a checker");
    }
    for form in 0..5u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
            .map(|cut| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 4, "F = {form} repeats a checker field");
        let folded: std::collections::BTreeSet<Vec<u32>> =
            (0..4u8).map(|cut| shape(form, cut, Density::Tab)).collect();
        assert_eq!(folded.len(), 4, "folded F = {form} repeats a checker");
    }
}

#[test]
fn the_folded_checker_rotates_and_is_clipped_to_the_28_px_box() {
    assert_eq!(afterimage::TAB_BOX, 28.);
    // Rotating a point about the 28 × 28 box's centre: a quarter turn sends
    // the upper-left corner to the upper right.
    let turned = afterimage::rotate((0., 0.), (14., 14.), std::f32::consts::FRAC_PI_2);
    assert!((turned.0 - 28.).abs() < 1e-4, "{turned:?}");
    assert!((turned.1 - 0.).abs() < 1e-4, "{turned:?}");
    for form in 0..5u8 {
        let cells = afterimage::tab_cells(form);
        assert_eq!(cells, 2 + usize::from(form));
        let square = cells * cells;
        let dark = square.div_ceil(2);
        for cut in 0..4u8 {
            let checks = afterimage::tab_checks(form, cut);
            let angle = afterimage::tab_rotation(cut);
            assert!((angle - 0.39 * f32::from(cut)).abs() < 1e-6);
            assert_eq!(
                checks.len(),
                dark,
                "form {form} cut {cut}: the clipped checker keeps its dark cells"
            );
            for check in &checks {
                assert!(check.corners.len() >= 3, "form {form} cut {cut}");
                for &(x, y) in &check.corners {
                    assert!(
                        (-1e-3..=afterimage::TAB_BOX + 1e-3).contains(&x)
                            && (-1e-3..=afterimage::TAB_BOX + 1e-3).contains(&y),
                        "form {form} cut {cut}: ({x}, {y}) left the 28 × 28 box"
                    );
                }
            }
        }
    }
    // C = 0's dark cells are the unrotated 14 × 14 corner squares: (0, 0)..(14,
    // 14) and (14, 14)..(28, 28). C = 1 turns them by 0.39 radians about the
    // box's centre.
    let cell = afterimage::tab_cell_size(0);
    assert!((cell - 14.).abs() < 1e-4);
    let flat = afterimage::tab_checks(0, 0);
    assert_eq!(flat.len(), 2);
    assert_eq!(
        flat[0].corners,
        vec![(0., 0.), (14., 0.), (14., 14.), (0., 14.)]
    );
    assert_eq!(
        flat[1].corners,
        vec![(14., 14.), (28., 14.), (28., 28.), (14., 28.)]
    );
    let tilted = afterimage::tab_checks(0, 1);
    assert_eq!(tilted.len(), 2);
    assert_ne!(tilted[0].corners, flat[0].corners);
}

#[test]
fn the_checker_phase_advances_at_052_rad_a_second_and_stops_at_rest() {
    assert_eq!(afterimage::PHASE_RATE, 0.52);
    // A plate that may not animate stands at the rest frame.
    assert_eq!(afterimage::phase(false), 0.);
    assert_eq!(afterimage::phase_at(0.), 0.);
    assert!(
        (afterimage::phase_at(1.) - 0.52).abs() < 1e-5,
        "{}",
        afterimage::phase_at(1.)
    );
    let period = f64::from(std::f32::consts::TAU) / afterimage::PHASE_RATE;
    assert!(
        afterimage::phase_at(period).abs() < 1e-4,
        "{}",
        afterimage::phase_at(period)
    );
    assert!((afterimage::phase_at(1. + period) - afterimage::phase_at(1.)).abs() < 1e-4);
    // A huge elapsed time is reduced in f64 first, so it stays inside one turn.
    for elapsed in [1_000_003., 86_400. * 30.] {
        let phase = afterimage::phase_at(elapsed);
        assert!(
            (0. ..std::f32::consts::TAU).contains(&phase),
            "{elapsed}: {phase}"
        );
    }
    let running = afterimage::phase(true);
    assert!((0. ..std::f32::consts::TAU).contains(&running), "{running}");
}

#[test]
fn afterimage_is_style_twenty_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 20 is Afterimage, and the treatments this test names beside it
    // are their own: 15 is Cassette, 14 is Rose Window, 16 is Primary, 21 is
    // Interchange, 22 is Flyback, 23 is Contact Sheet, 24 is Patchbay, and
    // 17–18 are not drawn by this build yet.
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(19).unwrap()), Style::Confetti);
    assert_eq!(Style::of(Treatment::new(21).unwrap()), Style::Interchange);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(
        Style::Afterimage.metrics(Density::Expanded),
        afterimage::EXPANDED
    );
    assert_eq!(Style::Afterimage.stub(), 0.);
    assert_eq!(Style::Afterimage.project_size(16.), 16.);
    assert!((afterimage::host_size(16.) - 16. * 40. / 14.).abs() < 1e-4);
    assert_eq!(Style::Afterimage.lead(), afterimage::TEXT_LEAD);
    assert_eq!(Style::Afterimage.trail(), afterimage::TEXT_TRAIL);
    assert_eq!(Style::Afterimage.pad(), afterimage::V_PAD);
}

#[test]
fn the_afterimage_placements_pin_the_plate_the_pill_and_the_checker_box() {
    let identity = afterimage_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 379.);
    assert_eq!(expanded.rect.height(), 108.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The mask is the whole plate inside its 1 px border: the checker field
    // covers the plate, and the opaque pill covers the left part.
    assert_eq!(expanded.mask, afterimage::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + afterimage::BORDER);
    assert_eq!(expanded.mask.width(), 379. - 2. * afterimage::BORDER);
    let nameplate = afterimage::nameplate_box(expanded.rect);
    assert_eq!(nameplate.width(), 240.);
    assert_eq!(nameplate.height(), 84.);
    assert_eq!(nameplate.left, expanded.rect.left + 14.);
    assert_eq!(nameplate.top, expanded.rect.top + 12.);
    // The folded tab keeps the 28 px checker box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, afterimage::tab_box(tab.rect, afterimage::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 5.);
    assert!(
        (tab.mask.width() - 28.).abs() < 1e-4,
        "{}",
        tab.mask.width()
    );
    assert!(
        (tab.mask.height() - 28.).abs() < 1e-4,
        "{}",
        tab.mask.height()
    );
    assert!(
        (tab.mask.top - (tab.rect.top + (tab.rect.height() - 28.) / 2.)).abs() < 1e-3,
        "{}",
        tab.mask.top
    );
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn the_project_is_fitted_to_the_centred_room_the_lower_line_leaves() {
    let identity = afterimage_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    // The lower line is 190 px; the separator and the literal ordinal take
    // their own shaped widths from it.
    let reserved = advance(Role::Ordinal, "#1", TEXT_SIZE)
        + advance(Role::Ordinal, afterimage::SEPARATOR, TEXT_SIZE);
    let project_room = afterimage::LINE_MAX_WIDTH - reserved;
    assert_eq!(project_room, 190. - 14.4 - 21.6);
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the room the lower line leaves"
    );
    // A longer heading is elided in the middle, whole graphemes kept, and never
    // crosses the lower line's maximum.
    let heading = afterimage_identity("Sidebar rewrite and review of the nightly pipeline");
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
            afterimage::PROJECT_SCALE * TEXT_SIZE
        ) <= project_room + 1e-3
    );
    let long = afterimage_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(
        Role::Project,
        project,
        afterimage::PROJECT_SCALE * TEXT_SIZE,
    );
    assert!(
        drawn <= project_room + 1e-3,
        "{drawn} px past {project_room} px"
    );
    // At 200% text the heading stays inside the lower line's room even in the
    // widest face, and the host is elided to the Atlas 188 px maximum.
    let big = TEXT_SIZE * 2.;
    let wide_inputs = Inputs {
        advance: &wide_advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let cjk = afterimage_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the plate draws the project");
    let wide_reserved = wide_advance(Role::Ordinal, "#1", big)
        + wide_advance(Role::Ordinal, afterimage::SEPARATOR, big);
    let wide_room = afterimage::LINE_MAX_WIDTH - wide_reserved;
    let drawn = wide_advance(Role::Project, project, afterimage::PROJECT_SCALE * big);
    assert!(drawn <= wide_room + 1e-3, "{project:?} is {drawn} px");
    let host = text(&grown.display, Role::Host).expect("the host stays");
    assert!(
        wide_advance(Role::Host, host, afterimage::host_size(big))
            <= afterimage::HOST_MAX_WIDTH + 1e-3,
        "the host {host:?} left the Atlas 188 px maximum"
    );
}

#[test]
fn the_afterimage_plate_grows_when_text_outgrows_the_sheet() {
    // The host and lower lines at 200% text outgrow the standard 108 px plate,
    // so the plate grows with its content and padding (AX-02).
    let identity = afterimage_identity("Sidebar rewrite");
    let big = TEXT_SIZE * 2.;
    let inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let grown = place(&identity, &inputs).expect("the grown plate still fits");
    let content =
        afterimage::host_size(big) + afterimage::PROJECT_SCALE * big + afterimage::LINE_GAP;
    let expected = content + 2. * afterimage::V_PAD;
    assert!(
        expected > afterimage::PLATE_HEIGHT,
        "the 200% content {content} outgrew the 108 px plate"
    );
    assert_eq!(grown.rect.height(), expected);
    assert_eq!(grown.rect.width(), 379.);
    assert_eq!(grown.mask, afterimage::art_box(grown.rect));
    let nameplate = afterimage::nameplate_box(grown.rect);
    assert!(
        nameplate.height() >= content - 1e-3,
        "the grown pill {} is under the words {content}",
        nameplate.height()
    );
    // At 300% text the same ladder holds.
    let huge = TEXT_SIZE * 3.;
    let huge_inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: huge,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let tall = place(&identity, &huge_inputs).expect("the grown plate still fits");
    let content =
        afterimage::host_size(huge) + afterimage::PROJECT_SCALE * huge + afterimage::LINE_GAP;
    let expected = content + 2. * afterimage::V_PAD;
    assert!(expected > afterimage::PLATE_HEIGHT, "{expected}");
    assert!(
        (tall.rect.height() - expected).abs() < 0.01,
        "{}",
        tall.rect.height()
    );
    let nameplate = afterimage::nameplate_box(tall.rect);
    assert!(
        nameplate.height() >= content - 1e-3,
        "the grown pill {} is under the words {content}",
        nameplate.height()
    );
}

#[test]
fn afterimage_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = afterimage_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(
        roles(&expanded.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded.display, Role::Host), Some("tinyboi"));
    assert_eq!(text(&expanded.display, Role::Ordinal), Some("#1"));
    assert_eq!(text(&expanded.display, Role::Code), Some("KJ"));
    assert_eq!(expanded.display.project.as_deref(), Some("Sidebar rewrite"));
    assert_eq!(expanded.display.stub, None);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.display.stub, None);
    assert_eq!(text(&tab.display, Role::Ordinal), Some("#1"));
}
