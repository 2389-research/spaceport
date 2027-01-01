// ABOUTME: Pins Truss (PRD §38): the 383 × 116 exploded axonometric, its four plates, hatching, pitch and folded diamonds.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::truss;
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

/// One owner at treatment 13, with the owner's accepted slot and code.
pub(super) fn truss_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(truss::TREATMENT).unwrap())
}

/// The plate's material on the field the theme's polarity picks (Atlas
/// `newInk` `k = 12`: deep on a dark theme, pale on a light one).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::of(crate::caption::dark(theme));
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(truss::stock(wash, mode, field)), field, theme)
}

/// One plate's geometry as plain bits: the four plates' radii, top surfaces,
/// back rims, wall hatch, reverse hatch and selected plate in the expanded
/// plate, or the four stacked diamonds and the selected bar in the folded tab.
/// Two fixtures that drew the same design would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    let pitch = truss::PITCH_BASE;
    match density {
        Density::Expanded => {
            for index in 0..truss::PLATES {
                values.push(index as u32);
                values.push(u32::from(truss::selected(cut, index)));
                for (x, y) in truss::top_surface(index, form, pitch) {
                    values.extend([x.to_bits(), y.to_bits()]);
                }
                for (x, y) in truss::back_rim(index, form, pitch) {
                    values.extend([x.to_bits(), y.to_bits()]);
                }
                for (x, y, width, height) in truss::wall_hatch(index, form, pitch) {
                    values.extend([x.to_bits(), y.to_bits(), width.to_bits(), height.to_bits()]);
                }
                for [(x0, y0), (x1, y1)] in truss::top_hatch(index, form, pitch) {
                    values.extend([x0.to_bits(), y0.to_bits(), x1.to_bits(), y1.to_bits()]);
                }
            }
        }
        Density::Tab => {
            for index in 0..truss::PLATES {
                let filled = truss::selected(cut, index);
                values.push(index as u32);
                values.push(u32::from(filled));
                for (x, y) in truss::tab_diamond(index, form) {
                    values.extend([x.to_bits(), y.to_bits()]);
                }
                if filled {
                    let (x, y, width, height) = truss::tab_bar(index, form);
                    values.extend([x.to_bits(), y.to_bits(), width.to_bits(), height.to_bits()]);
                }
            }
        }
    }
    values
}

#[test]
fn the_truss_sheet_fixture_is_row_one_at_treatment_thirteen() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 13 prints P = 31240 (PRD §11 table, §38), so P = [3, 1, 2, 4,
    // 0] and R = 0 reads F = 3, C = 0, E = 3 with D = 4014870489 (PRD §38).
    let treatment = Treatment::new(13).unwrap();
    assert_eq!(permutation::permutation(treatment), [3, 1, 2, 4, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "31240");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 4_014_870_489,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    // F = 3 is radii [51,16,16,51] and tab radii [12,4,4,12], with C = 0's
    // filled plate at the bottom of the stack.
    assert_eq!(truss::radii(inputs.form), [51., 16., 16., 51.]);
    assert_eq!(truss::tab_radii(inputs.form), [12., 4., 4., 12.]);
    assert!(truss::selected(inputs.cut, 0));
    assert!(!truss::selected(inputs.cut, 1));
    assert_eq!(truss::pitch_at(0.), truss::PITCH_BASE);
}

#[test]
fn the_truss_plate_pins_the_383_by_116_plate() {
    let expanded = truss::EXPANDED;
    assert_eq!(expanded.width, 383.);
    assert_eq!(expanded.height, 116.);
    assert_eq!((expanded.narrowest, expanded.widest), (383., 383.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (6., 6., 6.)
    );
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, truss::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(truss::V_PAD, 12.);
    assert_eq!(truss::CANVAS_WIDTH, 380.);
    assert_eq!(truss::CANVAS_HEIGHT, 108.);
    assert_eq!(truss::PLATE_WIDTH, 383.);
    assert_eq!(truss::PLATE_HEIGHT, 116.);
    // The Atlas draws the project `7.6cqw` on the 383 px plate (29.108 px)
    // against the host `4.1cqw` (15.703 px), 1.8537 times the body.
    assert_eq!(truss::PROJECT_SCALE, 1.8537);
    assert!((truss::PROJECT_SCALE - 7.6 / 4.1).abs() < 1e-3);
    let host: f32 = 383. * 0.041;
    let project: f32 = 383. * 0.076;
    assert!((host - 15.703).abs() < 1e-3, "{host}");
    assert!((project - 29.108).abs() < 1e-3, "{project}");
    assert!((truss::PROJECT_SCALE - project / host).abs() < 1e-3);
}

#[test]
fn the_truss_lead_and_trail_pin_the_room() {
    // The text column starts at 38% of the plate and keeps 12 px at its
    // trailing edge: 383 − 145.54 − 12 = 225.46 px.
    assert!((truss::TEXT_LEAD - 145.54).abs() < 1e-4);
    assert!((truss::TEXT_LEAD - 383. * 0.38).abs() < 1e-4);
    assert_eq!(truss::TEXT_TRAIL, 12.);
    let room = 383. - truss::TEXT_LEAD - truss::TEXT_TRAIL;
    assert!((room - 225.46).abs() < 1e-3, "{room}");
    assert_eq!(truss::TEXT_TRAIL, truss::V_PAD);
}

#[test]
fn the_folded_tab_keeps_the_diamond_box_and_scale() {
    let tab = truss::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Truss.metrics(Density::Tab), truss::TAB);
    // The sheet's 26 × 26 mini canvas fills the 26 px art box, so one mini
    // unit is one logical pixel.
    let frame = truss::Frame::tab(tab);
    assert_eq!(frame.ux, 1.);
    assert_eq!(frame.uy, 1.);
    assert_eq!(truss::TAB_BOX, 26.);
    // The stacked diamonds' centres run down the 26-unit box from 21 on a
    // 5.5-unit pitch: 21, 15.5, 10 and 4.5.
    assert_eq!(truss::TAB_BASE_Y, 21.);
    assert_eq!(truss::TAB_PITCH, 5.5);
    let centres: Vec<f32> = (0..truss::PLATES)
        .map(|index| truss::tab_diamond(index, 0)[0].1)
        .collect();
    assert_eq!(centres, vec![21., 15.5, 10., 4.5]);
}

#[test]
fn the_radii_tables_pin_the_five_forms() {
    // The sheet's radii and tab radii, verbatim from PRD §38.
    assert_eq!(
        truss::RADII,
        [
            [52., 38., 26., 14.],
            [17., 28., 41., 53.],
            [17., 48., 48., 17.],
            [51., 16., 16., 51.],
            [34., 34., 34., 34.],
        ]
    );
    assert_eq!(
        truss::TAB_RADII,
        [
            [12., 9., 6., 3.],
            [3., 6., 9., 12.],
            [4., 12., 12., 4.],
            [12., 4., 4., 12.],
            [8., 8., 8., 8.],
        ]
    );
    for form in 0..5u8 {
        assert_eq!(truss::radii(form), truss::RADII[usize::from(form)]);
        assert_eq!(truss::tab_radii(form), truss::TAB_RADII[usize::from(form)]);
    }
    // Past the sheet's five forms and four cuts the first is read.
    assert_eq!(truss::clamped_form(5), 0);
    assert_eq!(truss::radii(5), truss::radii(0));
    assert_eq!(truss::tab_radii(9), truss::tab_radii(0));
    assert_eq!(truss::clamped_cut(4), 0);
    assert!(truss::selected(4, 0));
    assert!(!truss::selected(4, 1));
}

#[test]
fn the_expanded_stack_pins_the_four_isometric_plates() {
    assert_eq!(truss::AXIS_X, 68.);
    assert_eq!(truss::BASE_Y, 84.);
    assert_eq!(truss::PLATES, 4);
    assert_eq!(truss::THICKNESS, 7.);
    assert_eq!(truss::DEPTH_SHARE, 0.29);
    // The pinned frame: F = 3 has radii [51,16,16,51], C = 0 fills the bottom
    // plate, and at phase zero the pitch is 20 so the plate centres are 84,
    // 64, 44 and 24.
    let pitch = truss::PITCH_BASE;
    let centres: Vec<f32> = (0..truss::PLATES)
        .map(|index| truss::plate_centre(index, pitch))
        .collect();
    assert_eq!(centres, vec![84., 64., 44., 24.]);
    // The bottom plate: its top face is a rhombus about (68, 84) with
    // half-width 51 and half-depth 51·0.29 = 14.79, and its back rim sits 7
    // units lower.
    let top = truss::top_surface(0, 3, pitch);
    assert_eq!(top[0], (17., 84.));
    assert!((top[1].0 - 68.).abs() < 1e-4 && (top[1].1 - 98.79).abs() < 1e-4);
    assert_eq!(top[2], (119., 84.));
    assert!((top[3].0 - 68.).abs() < 1e-4 && (top[3].1 - 69.21).abs() < 1e-4);
    let rim = truss::back_rim(0, 3, pitch);
    assert_eq!(rim[0], (17., 91.));
    assert!((rim[1].1 - 105.79).abs() < 1e-4);
    // Every plate follows the same radius set bottom to top.
    for index in 0..truss::PLATES {
        let r = truss::radii(3)[index];
        let y = truss::plate_centre(index, pitch);
        let face = truss::top_surface(index, 3, pitch);
        assert_eq!(face[0], (68. - r, y));
        assert_eq!(face[2], (68. + r, y));
        assert!((face[1].1 - (y + r * 0.29)).abs() < 1e-4);
        assert!((face[3].1 - (y - r * 0.29)).abs() < 1e-4);
    }
}

#[test]
fn the_wall_hatching_pins_seventeen_vertical_straps() {
    assert_eq!(truss::WALL_HATCH_LINES, 17);
    let pitch = truss::PITCH_BASE;
    let straps = truss::wall_hatch(0, 3, pitch);
    assert_eq!(straps.len(), 17);
    assert_eq!(straps[0], (17., 84., 0.8, 7.));
    assert_eq!(straps[8].0, 68.);
    assert!((straps[8].1 - 98.79).abs() < 1e-4);
    assert_eq!(straps[16], (119., 84., 0.8, 7.));
    for (x, y, width, height) in &straps {
        assert!((17. ..=119.).contains(x), "{x}");
        assert!((84. - 1e-4..=98.79 + 1e-4).contains(y), "{y}");
        assert_eq!(*width, 0.8);
        assert_eq!(*height, 7.);
    }
}

#[test]
fn the_top_hatch_pins_five_reverse_lines_over_each_plate() {
    assert_eq!(truss::TOP_HATCH_LINES, 5);
    let pitch = truss::PITCH_BASE;
    let lines = truss::top_hatch(0, 3, pitch);
    assert_eq!(lines.len(), 5);
    let v = 51. / 6.;
    assert!((lines[0][0].0 - (68. - 51. + v)).abs() < 1e-4);
    assert!((lines[0][0].1 - (84. + v * 0.29)).abs() < 1e-4);
    assert!((lines[0][1].0 - (68. + v)).abs() < 1e-4);
    assert!((lines[0][1].1 - (84. - (51. - v) * 0.29)).abs() < 1e-4);
    for line in &lines {
        assert!(line[0].0 >= 17. && line[1].0 <= 119.);
        assert!(line[0].0 < line[1].0 && line[0].1 > line[1].1);
    }
}

#[test]
fn the_expanded_assembly_stays_in_the_canvas_and_left_of_the_project() {
    let ux = truss::PLATE_WIDTH / truss::CANVAS_WIDTH;
    for form in 0..5u8 {
        let radii = truss::radii(form);
        let widest = radii.iter().copied().fold(0., f32::max);
        // The whole assembly — wall straps included — stays inside the canvas
        // horizontally and ends left of the 38% project lead.
        let right = (truss::AXIS_X + widest + truss::WALL_HATCH_WIDTH) * ux;
        assert!(right <= truss::TEXT_LEAD, "form {form}: {right}");
        assert!(truss::AXIS_X - widest > 0., "form {form}");
        // Across the whole breathing range the top plate stays inside the
        // canvas and the bottom plate's rim ends above its lower edge.
        for elapsed in [0., 0.4, 1.2, 1.5, 2.4, 3.1, 4.3, 6.0] {
            let pitch = truss::pitch_at(elapsed);
            let top = truss::plate_centre(truss::PLATES - 1, pitch)
                - radii[truss::PLATES - 1] * truss::DEPTH_SHARE;
            let bottom =
                truss::plate_centre(0, pitch) + truss::THICKNESS + radii[0] * truss::DEPTH_SHARE;
            assert!(top >= 0., "form {form} at {elapsed}: {top}");
            assert!(bottom <= truss::CANVAS_HEIGHT, "form {form}: {bottom}");
        }
    }
}

#[test]
fn the_hatching_reverses_only_over_the_selected_plate() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    let field = Field::of(crate::caption::dark(&theme));
    for cut in 0..4u8 {
        for index in 0..truss::PLATES {
            let filled = truss::selected(cut, index);
            if filled {
                assert_eq!(
                    truss::top_fill(reading, field, true),
                    truss::ink(reading, field)
                );
                assert_eq!(truss::hatch_ink(reading, field, true), reading.ground);
            } else {
                assert_eq!(truss::top_fill(reading, field, false), reading.ground);
                assert_eq!(
                    truss::hatch_ink(reading, field, false),
                    truss::ink(reading, field)
                );
            }
        }
    }
    // The selected plate is C and only C, bottom zero to top three.
    for cut in 0..4u8 {
        let selected: Vec<usize> = (0..truss::PLATES)
            .filter(|&index| truss::selected(cut, index))
            .collect();
        assert_eq!(selected, vec![usize::from(cut)]);
    }
    // The folded tab fills its selected layer with the contrasting ink and
    // leaves the others on the ground; every layer is outlined in the
    // contrasting ink.
    let contrast = truss::contrast(reading, field);
    for cut in 0..4u8 {
        for index in 0..truss::PLATES {
            let filled = truss::selected(cut, index);
            let want = if filled { contrast } else { reading.ground };
            assert_eq!(truss::tab_fill(reading, field, filled), want);
        }
    }
    assert_ne!(contrast, reading.ground);
}

#[test]
fn the_smallest_selected_plate_still_reads_as_filled() {
    // Across every form and cut the selected plate's top face keeps more than
    // half its area as the dyed fill: the five reverse hatch strokes cover
    // under half of the smallest face (form 0's radius 14, top plate).
    let ux = truss::PLATE_WIDTH / truss::CANVAS_WIDTH;
    let uy = truss::PLATE_HEIGHT / truss::CANVAS_HEIGHT;
    let mut smallest = f32::INFINITY;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let index = usize::from(truss::clamped_cut(cut));
            let r = truss::radii(form)[index];
            smallest = smallest.min(r);
            let face_area = 2. * r * (r * truss::DEPTH_SHARE);
            let line_length = r * (1. + truss::DEPTH_SHARE * truss::DEPTH_SHARE).sqrt();
            let hatch_area = truss::TOP_HATCH_LINES as f32 * line_length * truss::TOP_HATCH_STROKE;
            assert!(
                hatch_area * 2. < face_area,
                "form {form} cut {cut}: hatch {hatch_area} against face {face_area}"
            );
            // The selected face is wide and tall enough to read at 1×.
            assert!(
                2. * r * ux >= 28.,
                "form {form} cut {cut}: {} px wide",
                2. * r * ux
            );
            assert!(
                2. * r * truss::DEPTH_SHARE * uy >= 8.,
                "form {form} cut {cut}: {} px tall",
                2. * r * truss::DEPTH_SHARE * uy
            );
        }
    }
    assert_eq!(smallest, 14., "the smallest radius is form 0's top plate");
}

#[test]
fn the_folded_diamonds_fill_the_selected_layer_inside_the_box() {
    // Every diamond stays inside the 26 × 26 mini canvas for every form and
    // cut, and the selected layer's bar spans exactly its width and centre.
    for form in 0..5u8 {
        for index in 0..truss::PLATES {
            let diamond = truss::tab_diamond(index, form);
            let r = truss::tab_radii(form)[index];
            let y = truss::TAB_BASE_Y - index as f32 * truss::TAB_PITCH;
            assert_eq!(diamond[0], (13. - r, y));
            assert_eq!(diamond[1], (13., y - 3.));
            assert_eq!(diamond[2], (13. + r, y));
            assert_eq!(diamond[3], (13., y + 3.));
            for (x, y) in diamond {
                assert!((0. ..=26.).contains(&x), "form {form} layer {index}: {x}");
                assert!((0. ..=26.).contains(&y), "form {form} layer {index}: {y}");
            }
            let bar = truss::tab_bar(index, form);
            assert!((bar.0 - (13. - r)).abs() < 1e-4);
            assert!((bar.1 - (y - 1.6)).abs() < 1e-4);
            assert!((bar.2 - 2. * r).abs() < 1e-4);
            assert_eq!(bar.3, 3.2);
            assert!(bar.0 >= 0. && bar.0 + bar.2 <= 26.);
        }
    }
    for cut in 0..4u8 {
        let filled: Vec<usize> = (0..truss::PLATES)
            .filter(|&index| truss::selected(cut, index))
            .collect();
        assert_eq!(filled, vec![usize::from(cut)]);
    }
}

#[test]
fn the_pitch_breathes_by_at_most_1_9_without_reordering_the_plates() {
    assert_eq!(truss::PITCH_BASE, 20.);
    assert_eq!(truss::PITCH_AMPLITUDE, 1.9);
    assert_eq!(truss::PITCH_RATE, 1.22);
    // Phase zero draws the base pitch and the frozen plate stays there.
    assert_eq!(truss::pitch_at(0.), 20.);
    assert_eq!(truss::pitch(false), 20.);
    // The quarter and three-quarter periods reach the extremes.
    let quarter = std::f64::consts::FRAC_PI_2 / truss::PITCH_RATE;
    assert!((truss::pitch_at(quarter) - 21.9).abs() < 1e-3);
    assert!((truss::pitch_at(quarter * 3.) - 18.1).abs() < 1e-3);
    // One full period sweeps the whole range and never reorders the plates.
    let period = std::f64::consts::TAU / truss::PITCH_RATE;
    let mut lowest = f32::INFINITY;
    let mut highest = f32::NEG_INFINITY;
    for step in 0..=200 {
        let elapsed = period * step as f64 / 200.;
        let pitch = truss::pitch_at(elapsed);
        lowest = lowest.min(pitch);
        highest = highest.max(pitch);
        assert!(
            (pitch - truss::PITCH_BASE).abs() <= truss::PITCH_AMPLITUDE + 1e-4,
            "{elapsed}: {pitch}"
        );
        assert!((18.1 - 1e-3..=21.9 + 1e-3).contains(&pitch), "{pitch}");
        for index in 1..truss::PLATES {
            assert!(
                truss::plate_centre(index - 1, pitch) > truss::plate_centre(index, pitch),
                "plate {index} overtook plate {} at {elapsed}",
                index - 1
            );
        }
    }
    assert!((lowest - 18.1).abs() < 1e-3, "{lowest}");
    assert!((highest - 21.9).abs() < 1e-3, "{highest}");
    // A huge elapsed time stays inside the range: the phase is reduced in f64.
    for elapsed in [1_000_003., 86_400. * 30.] {
        let pitch = truss::pitch_at(elapsed);
        assert!((18.1 - 1e-3..=21.9 + 1e-3).contains(&pitch), "{pitch}");
    }
    // The running plate stays in range too.
    let running = truss::pitch(true);
    assert!((18.1 - 1e-3..=21.9 + 1e-3).contains(&running), "{running}");
}

#[test]
fn truss_is_style_thirteen_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 13 is Truss, and the treatments this test names beside it are
    // their own: 12 is Gridline, 11 is Ex Libris, 10 is Waterfall, 14 is Rose
    // Window, 15 is Cassette, 16 is Primary, 20 is Afterimage, 21 is
    // Interchange, 22 is Flyback, 23 is Contact Sheet, 24 is Patchbay, and
    // 17 is International, 18 is Broadside and 19 is not drawn yet.
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(12).unwrap()), Style::Gridline);
    assert_eq!(Style::of(Treatment::new(11).unwrap()), Style::ExLibris);
    assert_eq!(Style::of(Treatment::new(10).unwrap()), Style::Waterfall);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(21).unwrap()), Style::Interchange);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(Style::Truss.metrics(Density::Expanded), truss::EXPANDED);
    assert_eq!(Style::Truss.stub(), 0.);
    assert_eq!(Style::Truss.project_size(16.), 16. * 1.8537);
    assert_eq!(Style::Truss.lead(), truss::TEXT_LEAD);
    assert_eq!(Style::Truss.trail(), truss::TEXT_TRAIL);
    assert_eq!(Style::Truss.pad(), truss::V_PAD);
}

#[test]
fn the_truss_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = truss_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 383.);
    assert_eq!(expanded.rect.height(), 116.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - truss::TEXT_LEAD - truss::TEXT_TRAIL;
    assert!((text_room - 225.46).abs() < 0.01, "{text_room}");
    // The mask is the whole plate inside its 1 px border: the assembly's
    // canvas covers the plate.
    assert_eq!(expanded.mask, truss::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + truss::BORDER);
    assert_eq!(expanded.mask.width(), 383. - 2. * truss::BORDER);
    // The folded tab keeps the 26 px diamond box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, truss::tab_box(tab.rect, truss::TAB));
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
    let identity = truss_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - truss::TEXT_LEAD - truss::TEXT_TRAIL;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the room the lead leaves"
    );
    // A longer heading is elided in the middle, whole graphemes kept, and never
    // crosses the trailing margin.
    let heading = truss_identity("Sidebar rewrite and review");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(advance(Role::Project, project, truss::PROJECT_SCALE * TEXT_SIZE) <= text_room + 1e-3);
    let long = truss_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(Role::Project, project, truss::PROJECT_SCALE * TEXT_SIZE);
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
    let cjk = truss_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, truss::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    // The grown plate keeps its words: the model's two lines and padding fit
    // the grown height, and the grown height is the standard content height.
    let content = measure::body_height(truss::PROJECT_SCALE * big)
        + measure::body_height(big)
        + truss::EXPANDED.gap;
    assert!(
        grown.rect.height() >= content + 2. * truss::V_PAD - 1e-3,
        "the grown plate {} is under {}",
        grown.rect.height(),
        content + 2. * truss::V_PAD
    );
    assert!(grown.rect.height() > truss::EXPANDED.height);
}

#[test]
fn truss_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = truss_identity("Sidebar rewrite");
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
fn equal_cuts_and_forms_are_different_trusses() {
    // Equal cuts with different forms draw different radii and hatching, and
    // equal forms with different cuts fill different plates.
    for cut in 0..4u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 5, "C = {cut} repeats a plate");
        let folded: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Tab))
            .collect();
        assert_eq!(folded.len(), 5, "folded C = {cut} repeats a diamond stack");
    }
    for form in 0..5u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
            .map(|cut| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 4, "F = {form} repeats a filled plate");
        let folded: std::collections::BTreeSet<Vec<u32>> =
            (0..4u8).map(|cut| shape(form, cut, Density::Tab)).collect();
        assert_eq!(folded.len(), 4, "folded F = {form} repeats a filled layer");
    }
}
