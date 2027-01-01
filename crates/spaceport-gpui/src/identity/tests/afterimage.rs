// ABOUTME: Pins Afterimage (PRD §45): the 379 × 108 op-art plate, its warped checker field, nameplate and folded checker.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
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

/// The plate's material on the always-pale paper (PRD §45: "lightly dyed
/// paper").
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(afterimage::stock(wash, mode)), field, theme)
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
fn the_afterimage_plate_pins_the_379_by_108_plate_and_the_nameplate() {
    let expanded = afterimage::EXPANDED;
    assert_eq!(expanded.width, 379.);
    assert_eq!(expanded.height, 108.);
    assert_eq!((expanded.narrowest, expanded.widest), (379., 379.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (10., 10., 10.)
    );
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, afterimage::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(afterimage::V_PAD, 12.);
    assert_eq!(afterimage::CANVAS_WIDTH, 379.);
    assert_eq!(afterimage::CANVAS_HEIGHT, 108.);
    assert_eq!(afterimage::PLATE_WIDTH, 379.);
    assert_eq!(afterimage::PLATE_HEIGHT, 108.);
    assert_eq!(afterimage::CENTRE, (189.5, 54.));
    assert_eq!(afterimage::SHEAR_ORIGIN, 54.);
    // The host is the large line and the project is smaller: three quarters
    // of the body (PRD §45).
    assert_eq!(afterimage::PROJECT_SCALE, 0.75);
    // The 240 × 84 opaque rounded nameplate is centred at (69.5, 12), with a
    // 10 px corner radius and a 10 px text pad.
    assert_eq!(afterimage::NAMEPLATE_WIDTH, 240.);
    assert_eq!(afterimage::NAMEPLATE_HEIGHT, 84.);
    assert_eq!(afterimage::NAMEPLATE_LEFT, 69.5);
    assert_eq!(afterimage::NAMEPLATE_TOP, 12.);
    assert_eq!(afterimage::NAMEPLATE_RADIUS, 10.);
    assert_eq!(afterimage::NAMEPLATE_PAD, 10.);
    assert_eq!(
        afterimage::nameplate(),
        [(69.5, 12.), (309.5, 12.), (309.5, 96.), (69.5, 96.)]
    );
    let standard = afterimage::nameplate_box(Rect::new(0., 0., 379., 108.));
    assert_eq!(
        (
            standard.left,
            standard.top,
            standard.width(),
            standard.height()
        ),
        (69.5, 12., 240., 84.)
    );
    // A plate grown for larger text grows the nameplate with it so the words
    // never leave the opaque paper.
    let grown = afterimage::nameplate_box(Rect::new(0., 0., 379., 120.));
    assert_eq!(
        (grown.left, grown.top, grown.width(), grown.height()),
        (69.5, 12., 240., 96.)
    );
}

#[test]
fn the_afterimage_lead_and_trail_pin_the_text_room_inside_the_nameplate() {
    // The centred text column takes the nameplate's 69.5 px margin plus its
    // 10 px pad from each edge, leaving 220 px inside the 240 px nameplate.
    assert_eq!(afterimage::TEXT_LEAD, 79.5);
    assert_eq!(afterimage::TEXT_TRAIL, 79.5);
    assert_eq!(
        afterimage::TEXT_LEAD,
        afterimage::NAMEPLATE_LEFT + afterimage::NAMEPLATE_PAD
    );
    let room = 379. - afterimage::TEXT_LEAD - afterimage::TEXT_TRAIL;
    assert_eq!(room, 220.);
    assert_eq!(
        room,
        afterimage::NAMEPLATE_WIDTH - 2. * afterimage::NAMEPLATE_PAD
    );
    // The text is centred on the plate, which is to say on the nameplate.
    assert_eq!(afterimage::TEXT_LEAD, afterimage::TEXT_TRAIL);
}

#[test]
fn the_folded_tab_keeps_the_28_px_checker_box_and_scale() {
    let tab = afterimage::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 28., 7.));
    assert_eq!(Style::Afterimage.metrics(Density::Tab), afterimage::TAB);
    assert_eq!(afterimage::TAB_BOX, 28.);
    assert_eq!(afterimage::TAB_MARGIN, 2.);
    assert_eq!(afterimage::TAB_CHECKER, 28.);
    let frame = afterimage::Frame::tab(tab);
    assert_eq!(frame.ux, 1.);
    assert_eq!(frame.uy, 1.);
}

#[test]
fn the_tables_pin_the_tiles_amplitudes_shears_and_tab_cells() {
    // The sheet's tile sizes, horizontal amplitudes, shears and rotation,
    // verbatim from PRD §45.
    assert_eq!(afterimage::TILE_SIZES, [32., 23., 17., 12., 9.]);
    assert_eq!(afterimage::SINE_AMPLITUDES, [10., 2., 24., 5.]);
    assert_eq!(afterimage::SHEARS, [0., -0.4, 0., 0.55]);
    assert_eq!(afterimage::EXTENDED_CELLS, 2);
    assert_eq!(afterimage::VERTICAL_AMPLITUDE, 10.);
    assert_eq!(afterimage::WAVELENGTH, 108.);
    assert_eq!(afterimage::TAB_CELLS, 2);
    assert_eq!(afterimage::TAB_ROTATION, 0.39);
    for form in 0..5u8 {
        assert_eq!(
            afterimage::tile_size(form),
            afterimage::TILE_SIZES[usize::from(form)]
        );
        assert_eq!(afterimage::tab_cells(form), 2 + usize::from(form));
        assert_eq!(
            afterimage::tab_cell_size(form),
            afterimage::TAB_CHECKER / afterimage::tab_cells(form) as f32
        );
    }
    for cut in 0..4u8 {
        assert_eq!(
            afterimage::sine_amplitude(cut),
            afterimage::SINE_AMPLITUDES[usize::from(cut)]
        );
        assert_eq!(afterimage::shear(cut), afterimage::SHEARS[usize::from(cut)]);
        assert_eq!(afterimage::tab_rotation(cut), 0.39 * f32::from(cut));
    }
    // The vertical displacement is reversed for odd F.
    assert_eq!(afterimage::vertical_sign(0), 1.);
    assert_eq!(afterimage::vertical_sign(1), -1.);
    assert_eq!(afterimage::vertical_sign(2), 1.);
    assert_eq!(afterimage::vertical_sign(3), -1.);
    assert_eq!(afterimage::vertical_sign(4), 1.);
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
fn the_warp_pins_the_vertical_sine_the_horizontal_amplitude_and_the_shear() {
    // At the plate's centre every warp returns the point itself at phase zero.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let (x, y) =
                afterimage::warp(afterimage::CENTRE.0, afterimage::CENTRE.1, form, cut, 0.);
            assert!(
                (x - afterimage::CENTRE.0).abs() < 1e-4,
                "form {form} cut {cut}"
            );
            assert!(
                (y - afterimage::CENTRE.1).abs() < 1e-4,
                "form {form} cut {cut}"
            );
        }
    }
    // The vertical displacement only depends on x, and odd F reverses it about
    // the even F of the same tile.
    let x = 100.;
    for cut in 0..4u8 {
        let even = afterimage::warp(x, 20., 0, cut, 0.).1 - 20.;
        let odd = afterimage::warp(x, 20., 1, cut, 0.).1 - 20.;
        assert!((even + odd).abs() < 1e-4, "cut {cut}: {even} vs {odd}");
        assert!(even.abs() > 1e-3, "the sample is off the sine's node");
    }
    // The horizontal displacement at phase zero is the amplitude's sine across
    // y plus the shear about y = 54.
    let wave = std::f32::consts::TAU / afterimage::WAVELENGTH;
    for cut in 0..4u8 {
        for y in [0., 27., 54., 81., 108.] {
            for form in [0u8, 3] {
                let (x, _) = afterimage::warp(200., y, form, cut, 0.);
                let want = afterimage::sine_amplitude(cut)
                    * (wave * (y - afterimage::SHEAR_ORIGIN)).sin()
                    + afterimage::shear(cut) * (y - afterimage::SHEAR_ORIGIN);
                assert!(
                    (x - 200. - want).abs() < 1e-3,
                    "cut {cut} y {y}: {} against {want}",
                    x - 200.
                );
            }
        }
    }
    // The shear is linear about y = 54: the plate's top and bottom edges sit
    // on the horizontal sine's nodes, so their opposite displacements are
    // exactly twice the shear's pull.
    let d = 54.;
    let lean = |cut: u8| {
        let up = afterimage::warp(100., 54. - d, 0, cut, 0.).0 - 100.;
        let down = afterimage::warp(100., 54. + d, 0, cut, 0.).0 - 100.;
        (down - up) / (2. * d)
    };
    assert!((lean(0) - 0.).abs() < 1e-3, "{}", lean(0));
    assert!((lean(1) - -0.4).abs() < 1e-3, "{}", lean(1));
    assert!((lean(2) - 0.).abs() < 1e-3, "{}", lean(2));
    assert!((lean(3) - 0.55).abs() < 1e-3, "{}", lean(3));
    // Advancing the phase moves the waves: the same point answers new
    // displacements at the 0.52 rad/s phase.
    let still = afterimage::warp(100., 20., 0, 0, 0.);
    let turned = afterimage::warp(100., 20., 0, 0, 0.52);
    assert!((still.0 - turned.0).abs() > 1e-3);
    assert!((still.1 - turned.1).abs() > 1e-3);
}

#[test]
fn the_checker_grid_extends_two_cells_past_the_clip_and_covers_the_plate() {
    assert_eq!(afterimage::EXTENDED_CELLS, 2);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let tile = afterimage::tile_size(form);
            let reach_x = afterimage::sine_amplitude(cut)
                + afterimage::shear(cut).abs() * afterimage::SHEAR_ORIGIN;
            let reach_y = afterimage::VERTICAL_AMPLITUDE;
            let (min_i, max_i, min_j, max_j) = afterimage::grid_range(form, cut);
            let margin_x = 2. * tile + reach_x;
            let margin_y = 2. * tile + reach_y;
            assert!(
                (min_i as f32 * tile) <= -margin_x + 1e-4,
                "form {form} cut {cut}: left cells {min_i}"
            );
            assert!(
                (max_i as f32 * tile) >= afterimage::PLATE_WIDTH + margin_x - 1e-4,
                "form {form} cut {cut}: right cells {max_i}"
            );
            assert!(
                (min_j as f32 * tile) <= -margin_y + 1e-4,
                "form {form} cut {cut}: top cells {min_j}"
            );
            assert!(
                (max_j as f32 * tile) >= afterimage::PLATE_HEIGHT + margin_y - 1e-4,
                "form {form} cut {cut}: bottom cells {max_j}"
            );
            // Every sample point of the plate lies in a warped cell at the rest
            // frame and at a moving phase: the extended grid covers the clip.
            for phase in [0., 1.3] {
                let cells = afterimage::checks(form, cut, phase);
                for sx in 0..20 {
                    for sy in 0..11 {
                        let point = (
                            379. * (sx as f32 + 0.5) / 20.,
                            108. * (sy as f32 + 0.5) / 11.,
                        );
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
            // Equal cuts and forms share the parity of their cells: every cell
            // takes the opposite colour of its right neighbour.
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
    // Equal cuts with different forms draw different tiles, vertical signs or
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
fn the_folded_checker_rotates_and_keeps_its_light_margins() {
    assert_eq!(afterimage::TAB_BOX, 28.);
    assert_eq!(afterimage::TAB_MARGIN, 2.);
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
            if cut == 0 {
                assert_eq!(
                    checks.len(),
                    dark,
                    "form {form}: the unrotated checker keeps its dark cells"
                );
            } else {
                assert!(
                    !checks.is_empty() && checks.len() <= dark,
                    "form {form} cut {cut}: {} of {dark}",
                    checks.len()
                );
            }
            // Every partial check keeps the 2 px light margin: no polygon point
            // leaves the inner 26 × 26 square, and every polygon has area.
            for check in &checks {
                assert!(check.corners.len() >= 3, "form {form} cut {cut}");
                for &(x, y) in &check.corners {
                    assert!(
                        (afterimage::TAB_MARGIN - 1e-3..=afterimage::TAB_MARGIN + 24. + 1e-3)
                            .contains(&x),
                        "form {form} cut {cut}: x {x} left the light margin"
                    );
                    assert!(
                        (afterimage::TAB_MARGIN - 1e-3..=afterimage::TAB_MARGIN + 24. + 1e-3)
                            .contains(&y),
                        "form {form} cut {cut}: y {y} left the light margin"
                    );
                }
            }
        }
    }
    // C = 0's dark cells are the unrotated 14 × 14 corner squares clipped to
    // the inner 26 × 26 box: (2, 2)..(14, 14) and (14, 14)..(26, 26). C = 1
    // turns them by 0.39 radians about the box's centre.
    let cell = afterimage::tab_cell_size(0);
    assert!((cell - 14.).abs() < 1e-4);
    let flat = afterimage::tab_checks(0, 0);
    assert_eq!(flat.len(), 2);
    assert_eq!(
        flat[0].corners,
        vec![(2., 2.), (14., 2.), (14., 14.), (2., 14.)]
    );
    for want in [(14., 14.), (26., 14.), (26., 26.), (14., 26.)] {
        assert!(
            flat[1]
                .corners
                .iter()
                .any(|&(x, y)| (x - want.0).abs() < 1e-4 && (y - want.1).abs() < 1e-4),
            "{want:?} missing from {:?}",
            flat[1].corners
        );
    }
    let tilted = afterimage::tab_checks(0, 1);
    assert!(!tilted.is_empty());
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
    // 17 is International, 18 is Broadside and 19 is not drawn yet.
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(19).unwrap()), Style::Callsign);
    assert_eq!(Style::of(Treatment::new(21).unwrap()), Style::Interchange);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(
        Style::Afterimage.metrics(Density::Expanded),
        afterimage::EXPANDED
    );
    assert_eq!(Style::Afterimage.stub(), 0.);
    assert_eq!(Style::Afterimage.project_size(16.), 16. * 0.75);
    assert_eq!(Style::Afterimage.lead(), afterimage::TEXT_LEAD);
    assert_eq!(Style::Afterimage.trail(), afterimage::TEXT_TRAIL);
    assert_eq!(Style::Afterimage.pad(), afterimage::V_PAD);
}

#[test]
fn the_afterimage_placements_pin_the_plate_the_nameplate_and_the_checker_box() {
    let identity = afterimage_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 379.);
    assert_eq!(expanded.rect.height(), 108.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - afterimage::TEXT_LEAD - afterimage::TEXT_TRAIL;
    assert_eq!(text_room, 220.);
    // The mask is the whole plate inside its 1 px border: the checker field
    // covers the plate, and the opaque nameplate covers the centre.
    assert_eq!(expanded.mask, afterimage::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + afterimage::BORDER);
    assert_eq!(expanded.mask.width(), 379. - 2. * afterimage::BORDER);
    let nameplate = afterimage::nameplate_box(expanded.rect);
    assert_eq!(nameplate.width(), 240.);
    assert_eq!(nameplate.height(), 84.);
    assert_eq!(nameplate.left, expanded.rect.left + 69.5);
    assert_eq!(nameplate.top, expanded.rect.top + 12.);
    // The folded tab keeps the 28 px checker box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, afterimage::tab_box(tab.rect, afterimage::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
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
fn the_project_is_fitted_to_the_centred_room_the_nameplate_leaves() {
    let identity = afterimage_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = 220.;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the room the nameplate leaves"
    );
    // A longer heading is elided in the middle, whole graphemes kept, and never
    // crosses the nameplate's edge.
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
        ) <= text_room + 1e-3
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
    assert!(drawn <= text_room + 1e-3, "{drawn} px past {text_room} px");
    // At 200% text the heading stays inside the nameplate's room even in the
    // widest face: a one-em CJK run is elided to the same room.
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
    let drawn = wide_advance(Role::Project, project, afterimage::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    // The whole word column still fits the nameplate at 200% text, so the
    // standard 108 px plate holds it without growing.
    let content = measure::body_height(afterimage::PROJECT_SCALE * big)
        + measure::body_height(big)
        + afterimage::EXPANDED.gap;
    assert!(
        content <= afterimage::NAMEPLATE_HEIGHT,
        "the 200% content {content} outgrew the 84 px nameplate"
    );
    assert_eq!(grown.rect.height(), 108.);
    assert_eq!(grown.mask, afterimage::art_box(grown.rect));
    // At 300% text the content outgrows the standard plate and the plate grows
    // with the nameplate, as AX-02 asks.
    let huge = TEXT_SIZE * 3.;
    let huge_inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: huge,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let tall = place(&afterimage_identity("Sidebar rewrite"), &huge_inputs)
        .expect("the grown plate still fits");
    let expected = measure::body_height(afterimage::PROJECT_SCALE * huge)
        + measure::body_height(huge)
        + afterimage::EXPANDED.gap
        + 2. * afterimage::V_PAD;
    assert!(expected > afterimage::EXPANDED.height, "{expected}");
    assert!(
        (tall.rect.height() - expected).abs() < 0.01,
        "{}",
        tall.rect.height()
    );
    assert!(tall.rect.height() > afterimage::EXPANDED.height);
    let nameplate = afterimage::nameplate_box(tall.rect);
    let content = measure::body_height(afterimage::PROJECT_SCALE * huge)
        + measure::body_height(huge)
        + afterimage::EXPANDED.gap;
    assert!(
        nameplate.height() >= content - 1e-3,
        "the grown nameplate {} is under the words {content}",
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
    assert_eq!(expanded.display.stub, None);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.display.stub, None);
    assert_eq!(text(&tab.display, Role::Ordinal), Some("#1"));
}
