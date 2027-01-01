// ABOUTME: Pins Herbarium (PRD §51): the 374 x 114 plate, the frond fan, dust, sprig, tab and inks.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas volume study's own.
use super::*;

use crate::identity::herbarium;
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

/// One owner at treatment 26, with the owner's accepted slot and code.
pub(super) fn herbarium_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(herbarium::TREATMENT).unwrap())
}

/// The plate's material on the always-dark study stock (Atlas `volumeInk`
/// `k = 25`: `lum(#063a8a) < .32`, so the stock is dark in both themes with no
/// theme nudge).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    let stocked = herbarium::stock(wash, mode, field);
    Reading::of(Some(stocked), field, theme)
}

/// A value pushed onto a flat bit signature.
fn push(values: &mut Vec<u32>, x: f32, y: f32) {
    values.push(x.to_bits());
    values.push(y.to_bits());
}

/// One plate's geometry as plain bits: the stems and their leaf polygons at
/// one density (the expanded fan or the folded tab's stems). Two fixtures that
/// drew the same design would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    for stem in 0..herbarium::stem_count(form) {
        match density {
            Density::Expanded => {
                let origin = herbarium::stem_origin(form, stem);
                push(&mut values, origin.0, origin.1);
                for (x, y) in herbarium::stem_line(form, cut, stem) {
                    push(&mut values, x, y);
                }
                for node in herbarium::nodes(form, cut) {
                    for side in [-1_i8, 1] {
                        for (x, y) in herbarium::leaf_polygon(form, cut, stem, node, side) {
                            push(&mut values, x, y);
                        }
                    }
                }
            }
            Density::Tab => {
                for (x, y) in herbarium::tab_stem(form, cut, stem) {
                    push(&mut values, x, y);
                }
                for index in 0..herbarium::tab_leaf_pairs(cut) {
                    for side in [-1_i8, 1] {
                        for (x, y) in herbarium::tab_leaf(form, cut, stem, index, side) {
                            push(&mut values, x, y);
                        }
                    }
                }
            }
        }
    }
    values
}

#[test]
fn the_herbarium_sheet_fixture_is_row_one_at_treatment_twenty_six() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 26 prints P = 31240 (PRD §51), so P = [3, 1, 2, 4, 0] and
    // R = 0 reads F = 3, C = 0, E = 3 with D = 1438874380.
    let treatment = Treatment::new(26).unwrap();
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
            detail: 1_438_874_380,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    // F = 3 is five stems of two-unit fronds, every node of the fan, C = 0
    // adding no tilt.
    assert_eq!(herbarium::stem_count(inputs.form), 5);
    assert_eq!(herbarium::frond_width(inputs.form), 2.);
    assert_eq!(herbarium::node_step(inputs.form, inputs.cut), 1);
    assert_eq!(herbarium::nodes(inputs.form, inputs.cut).len(), 15);
    // Five roots 11 units apart about x = 297, all below the 114 px plate.
    assert_eq!(herbarium::stem_origin(inputs.form, 0), (275., 120.));
    assert_eq!(herbarium::stem_origin(inputs.form, 2), (297., 120.));
    assert_eq!(herbarium::stem_origin(inputs.form, 4), (319., 120.));
    // Successive stems lean 0.32 rad apart about −1.57.
    assert!((herbarium::stem_angle(inputs.form, inputs.cut, 0) - (-1.57 - 0.64)).abs() < 1e-4);
    assert!((herbarium::stem_angle(inputs.form, inputs.cut, 2) - (-1.57)).abs() < 1e-6);
    assert!((herbarium::stem_angle(inputs.form, inputs.cut, 4) - (-1.57 + 0.64)).abs() < 1e-4);
    // The folded tab keeps the count and the lean around (14, 27).
    assert_eq!(herbarium::tab_leaf_pairs(inputs.cut), 4);
    assert_eq!(herbarium::tab_leaf_width(inputs.form), 0.8);
    assert!(herbarium::tab_angle(inputs.form, inputs.cut, 2).abs() < 1e-6);
    let stem = herbarium::tab_stem(inputs.form, inputs.cut, 2);
    assert_eq!(stem[0], (14., 27.));
    assert!((stem[1].0 - 14.).abs() < 1e-5);
    assert!((stem[1].1 - 5.).abs() < 1e-5);
}

#[test]
fn the_herbarium_plate_pins_the_374_by_114_plate() {
    let expanded = herbarium::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (374., 114.));
    assert_eq!((expanded.narrowest, expanded.widest), (374., 374.));
    // The Atlas `.folio.t25{border-radius:0 0 38px 0}`: square corners with a
    // 38 px lower-right corner.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 38.)
    );
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, herbarium::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(herbarium::V_PAD, 12.);
    assert_eq!(herbarium::PLATE_WIDTH, 374.);
    assert_eq!(herbarium::PLATE_HEIGHT, 114.);
    assert_eq!(herbarium::CANVAS_WIDTH, 374.);
    assert_eq!(herbarium::CANVAS_HEIGHT, 114.);
    // The Atlas draws the project name at 34 px against the 16 px host,
    // 2.125 times the body.
    assert_eq!(herbarium::PROJECT_SCALE, 2.125);
    assert_eq!(herbarium::PROJECT_SCALE, 34. / 16.);
    assert_eq!(Style::of(Treatment::new(26).unwrap()), Style::Herbarium);
    // Treatment 25 stays Phase Portrait and 27 waits on Callsign until D3.27.
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::new(27).unwrap()), Style::Callsign);
    assert_eq!(
        Style::Herbarium.metrics(Density::Expanded),
        herbarium::EXPANDED
    );
    assert_eq!(Style::Herbarium.metrics(Density::Tab), herbarium::TAB);
    assert_eq!(Style::Herbarium.lead(), herbarium::TEXT_LEAD);
    assert_eq!(Style::Herbarium.trail(), herbarium::TEXT_TRAIL);
    assert_eq!(Style::Herbarium.pad(), herbarium::V_PAD);
    assert_eq!(Style::Herbarium.project_size(16.), 16. * 2.125);
    assert_eq!(Style::Herbarium.stub(), 0.);
}

#[test]
fn the_herbarium_lead_and_trail_pin_the_text_field() {
    // The text column starts at x = 18, the project gets the Atlas's 193-unit
    // column, and the plate keeps the rest clear at its trailing edge.
    assert_eq!(herbarium::TEXT_LEAD, 18.);
    assert_eq!(herbarium::NAME_MAX, 193.);
    assert_eq!(herbarium::TEXT_TRAIL, 163.);
    assert_eq!(herbarium::HOST_LEAD, 4.);
    assert_eq!(
        herbarium::TEXT_LEAD + herbarium::NAME_MAX + herbarium::TEXT_TRAIL,
        herbarium::PLATE_WIDTH
    );
    let room = herbarium::PLATE_WIDTH - herbarium::TEXT_LEAD - herbarium::TEXT_TRAIL;
    assert_eq!(room, 193.);
    // The text column ends clear of the leftmost stem root, and every root
    // grows from below the plate's lower edge (PRD §51: "an open fan of fronds
    // growing from below the lower edge").
    const {
        assert!(
            herbarium::TEXT_LEAD + herbarium::NAME_MAX
                <= herbarium::STEM_X - 2. * herbarium::STEM_STEP
        );
        assert!(herbarium::STEM_ROOT_Y > herbarium::PLATE_HEIGHT);
    }
    assert_eq!(herbarium::STEM_ROOT_Y, 120.);
    for form in 0..5u8 {
        for stem in 0..herbarium::stem_count(form) {
            assert_eq!(herbarium::stem_origin(form, stem).1, 120.);
            assert!(herbarium::stem_origin(form, stem).0 > 0.);
            assert!(herbarium::stem_origin(form, stem).0 < herbarium::PLATE_WIDTH);
        }
    }
}

/// Checks every folded tab stem's root, upward stroke and leaf pairs for
/// `form` and `cut`.
fn check_tab_stems(form: u8, cut: u8) {
    assert_eq!(herbarium::tab_leaf_pairs(cut), if cut == 3 { 1 } else { 4 });
    assert_eq!(
        herbarium::tab_leaf_width(form),
        herbarium::FRONDS[usize::from(form)] * 0.4
    );
    for stem in 0..herbarium::stem_count(form) {
        let line = herbarium::tab_stem(form, cut, stem);
        assert_eq!(line[0], (14., 27.));
        assert!(line[1].1 < 27., "form {form} cut {cut} stem {stem}");
        for index in 0..herbarium::tab_leaf_pairs(cut) {
            for side in [-1_i8, 1] {
                let leaf = herbarium::tab_leaf(form, cut, stem, index, side);
                assert!(leaf[0].1 < 27., "the leaf sits above the root");
                let plant = herbarium::stem_count(form) as f32;
                let reach = side as f32 * (6. - plant * 0.8);
                let (dx, dy) = (leaf[1].0 - leaf[0].0, leaf[1].1 - leaf[0].1);
                let expected = (reach * reach + 25.).sqrt();
                assert!(
                    ((dx * dx + dy * dy).sqrt() - expected).abs() < 1e-3,
                    "the leaf stroke keeps its reach and five-unit rise"
                );
                let other = herbarium::tab_leaf(form, cut, stem, index, -side);
                let (ox, oy) = (other[1].0 - other[0].0, other[1].1 - other[0].1);
                assert!(
                    ((ox * ox + oy * oy).sqrt() - expected).abs() < 1e-3,
                    "the paired strokes mirror across the stem"
                );
            }
        }
    }
}

#[test]
fn the_folded_tab_keeps_the_mini_canvas_and_corners() {
    let tab = herbarium::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // The Atlas `.folio.mini.t25{border-radius:0 0 15px 0}`.
    assert_eq!(tab.corners_left, 0.);
    assert_eq!(tab.corners_right, 0.);
    assert_eq!(tab.corners_bottom_right, 15.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(herbarium::MINI_BOX, 28.);
    let frame = herbarium::Frame::tab(tab);
    assert!((frame.u - 26. / 28.).abs() < 1e-6);
    assert!((frame.point(14., 27.).0 - 13.).abs() < 1e-5);
    assert!((frame.point(14., 27.).1 - 27. * 26. / 28.).abs() < 1e-5);
    // Every folded stem's root converges at (14, 27), points upward, and
    // carries four leaf pairs, or one for C = 3.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            check_tab_stems(form, cut);
        }
    }
}

/// Checks one leaf polygon lies inside its own frame: from the base out to
/// its length along the leaf, within the frond's width across it, with the
/// two sides leaning opposite ways.
fn check_leaf(form: u8, cut: u8, stem: usize, node: usize, stem_angle: f32) {
    let length = herbarium::leaf_length(node);
    let expected = (herbarium::LEAF_BASE_LENGTH
        + herbarium::LEAF_SWELL
            * ((node as f32 / herbarium::LEAF_LENGTH_TURN) * std::f32::consts::PI).sin())
        * (1. - node as f32 / herbarium::LEAF_TAPER);
    assert!((length - expected).abs() < 1e-4);
    assert!((7.8..=30.).contains(&length));
    for side in [-1_i8, 1] {
        let polygon = herbarium::leaf_polygon(form, cut, stem, node, side);
        assert_eq!(polygon.len(), 2 * herbarium::LEAF_SAMPLES);
        let base = herbarium::leaf_base(form, cut, stem, node);
        assert!((polygon[0].0 - base.0).abs() < 1e-3);
        assert!((polygon[0].1 - base.1).abs() < 1e-3);
        let leaf_angle = stem_angle + herbarium::leaf_angle(node, side);
        let (sin, cos) = leaf_angle.sin_cos();
        for &(x, y) in &polygon {
            let (rx, ry) = (x - base.0, y - base.1);
            let along = rx * cos + ry * sin;
            let across = -rx * sin + ry * cos;
            assert!(
                along >= -1e-2 && along <= length + 1e-2,
                "form {form} cut {cut} stem {stem} node {node}: along {along}"
            );
            assert!(
                across.abs() <= herbarium::FRONDS[usize::from(form)] + 1e-2,
                "form {form} cut {cut} stem {stem} node {node}: across {across}"
            );
        }
        assert!(
            (herbarium::leaf_angle(node, side) + herbarium::leaf_angle(node, -side)).abs() < 1e-5
        );
    }
}

/// Checks one stem's root, angle, length and every node's leaves.
fn check_stem(form: u8, cut: u8, stem: usize, stems: usize) {
    let origin = herbarium::stem_origin(form, stem);
    assert_eq!(origin.1, herbarium::STEM_ROOT_Y);
    let across = stem as f32 - (stems as f32 - 1.) / 2.;
    assert!((origin.0 - (herbarium::STEM_X + across * herbarium::STEM_STEP)).abs() < 1e-4);
    let angle = herbarium::stem_angle(form, cut, stem);
    let expected = herbarium::STEM_BASE_ANGLE
        + herbarium::TILT[usize::from(cut)]
        + across * herbarium::STEM_LEAN;
    assert!((angle - expected).abs() < 1e-5);
    let line = herbarium::stem_line(form, cut, stem);
    assert_eq!(line[0], origin);
    let (dx, dy) = (line[1].0 - origin.0, line[1].1 - origin.1);
    assert!(((dx * dx + dy * dy).sqrt() - herbarium::STEM_LENGTH).abs() < 1e-3);
    for node in herbarium::nodes(form, cut) {
        check_leaf(form, cut, stem, node, angle);
    }
}

#[test]
fn the_fan_follows_form_and_cut() {
    // F picks the stem counts [1, 2, 3, 5, 4] and the frond widths
    // [9, 3, 5, 2, 8]; C adds [0, -.42, .42, .05] to the tilt and thins C = 3
    // to every fifth node.
    assert_eq!(herbarium::STEMS, [1, 2, 3, 5, 4]);
    assert_eq!(herbarium::FRONDS, [9., 3., 5., 2., 8.]);
    assert_eq!(herbarium::TILT, [0., -0.42, 0.42, 0.05]);
    assert_eq!(herbarium::clamped_form(5), 0);
    assert_eq!(herbarium::clamped_cut(4), 0);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let stems = herbarium::stem_count(form);
            assert_eq!(stems, herbarium::STEMS[usize::from(form)]);
            let step = herbarium::node_step(form, cut);
            let expected = match (form, cut) {
                (_, 3) => 5,
                (0, _) => 3,
                (4, _) => 2,
                _ => 1,
            };
            assert_eq!(step, expected);
            let nodes = herbarium::nodes(form, cut);
            assert_eq!(nodes[0], 0);
            assert!(nodes.iter().all(|&node| node < 15 && node % step == 0));
            assert_eq!(nodes.len(), 15_usize.div_ceil(step));
            for stem in 0..stems {
                check_stem(form, cut, stem, stems);
            }
        }
    }
}

#[test]
fn the_dust_is_seeded_by_the_detail_seed() {
    // The Atlas `for (i < 1150) disk(rand()*W, rand()*H, rand()*.8)`: the
    // Park-Miller stream seeded by `D` draws x, then y, then the radius.
    let detail = 1_438_874_380_u32;
    let particles = herbarium::dust(detail);
    assert_eq!(particles.len(), herbarium::SPECKLES);
    for particle in &particles {
        assert!((0. ..herbarium::PLATE_WIDTH).contains(&particle.x));
        assert!((0. ..herbarium::PLATE_HEIGHT).contains(&particle.y));
        assert!((0. ..=herbarium::SPECKLE_RADIUS).contains(&particle.radius));
    }
    let mut state = u64::from(detail);
    let next = |state: &mut u64| {
        *state = (*state * 16_807) % 2_147_483_647;
        ((*state as f64 - 1.) / 2_147_483_646.) as f32
    };
    let first = particles[0];
    assert!((first.x - next(&mut state) * herbarium::PLATE_WIDTH).abs() < 1e-4);
    assert!((first.y - next(&mut state) * herbarium::PLATE_HEIGHT).abs() < 1e-4);
    assert!((first.radius - next(&mut state) * herbarium::SPECKLE_RADIUS).abs() < 1e-5);
    // Another owner's seed scatters other flecks; the same seed repeats.
    assert_eq!(herbarium::dust(detail), particles);
    assert_ne!(herbarium::dust(detail + 1), particles);
}

#[test]
fn the_sprig_sways_at_its_atlas_angle_and_rests_at_zero() {
    // The Atlas `at(285, 114, -1.45 + .06 * sin(t * 1.25), ...)` sprig.
    assert_eq!(herbarium::SPRIG_PIVOT, (285., 114.));
    assert_eq!(herbarium::SPRIG_BASE_ANGLE, -1.45);
    assert_eq!(herbarium::SPRIG_SWAY, 0.06);
    assert_eq!(herbarium::SPRIG_RATE, 1.25);
    assert_eq!(herbarium::sprig_sway(0.), 0.);
    assert!((herbarium::sprig_sway(2.) - (0.06 * (2.5_f64).sin()) as f32).abs() < 1e-6);
    // Where the plate may not animate, or on the folded tab, the sprig angle
    // is its rest angle.
    assert_eq!(herbarium::sprig(false, Density::Expanded), -1.45);
    assert_eq!(herbarium::sprig(false, Density::Tab), -1.45);
    assert_eq!(herbarium::sprig(true, Density::Tab), -1.45);
    let running = herbarium::sprig(true, Density::Expanded);
    assert!((running - (-1.45)).abs() <= 0.06 + 1e-6, "{running}");
    // Its stem runs 94 units from the pivot at the rest angle.
    let stem = herbarium::sprig_stem(herbarium::SPRIG_BASE_ANGLE);
    assert_eq!(stem[0], (285., 114.));
    let (sin, cos) = herbarium::SPRIG_BASE_ANGLE.sin_cos();
    assert!((stem[1].0 - (285. + 94. * cos)).abs() < 1e-3);
    assert!((stem[1].1 - (114. + 94. * sin)).abs() < 1e-3);
}

#[test]
fn the_sprig_keeps_its_leaves_and_the_fans_keep_their_shape() {
    assert_eq!(herbarium::SPRIG_LEAVES, 7);
    assert_eq!(herbarium::SPRIG_LEAF_LENGTH, 25.);
    assert_eq!(herbarium::SPRIG_LEAF_WIDTH, 3.);
    for index in 0..herbarium::SPRIG_LEAVES {
        let polygon = herbarium::sprig_leaf(herbarium::SPRIG_BASE_ANGLE, index);
        assert_eq!(polygon.len(), 2 * herbarium::LEAF_SAMPLES);
    }
    // The one-stem (F = 0) and five-stem (F = 3) fans keep their identifying
    // shape; only the sprig moves.
    let one = shape(0, 0, Density::Expanded);
    let five = shape(3, 0, Density::Expanded);
    assert_eq!(herbarium::stem_count(0), 1);
    assert_eq!(herbarium::stem_count(3), 5);
    assert_ne!(one, five);
    assert_ne!(herbarium::sprig_sway(0.8), herbarium::sprig_sway(0.));
    assert_eq!(shape(0, 0, Density::Expanded), one);
    assert_eq!(shape(3, 0, Density::Expanded), five);
    // The folded tab still knows the stem count of both reductions.
    assert_ne!(shape(0, 0, Density::Tab), shape(3, 0, Density::Tab));
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let rect = Rect::new(10., 20., 374., 114.);
    let expanded = herbarium::art_box(rect);
    assert_eq!(
        (
            expanded.left,
            expanded.top,
            expanded.width(),
            expanded.height()
        ),
        (11., 21., 372., 112.)
    );
    let tab = herbarium::tab_box(rect, herbarium::TAB);
    assert_eq!(
        (tab.left, tab.top, tab.width(), tab.height()),
        (
            10. + herbarium::TAB.inset,
            20. + (114. - herbarium::TAB.mark) / 2.,
            26.,
            26.
        )
    );
    // The expanded frame is the plate's own 374 × 114 canvas at one unit per
    // pixel, so the fan sits at the Atlas's own coordinates.
    let frame = herbarium::Frame::expanded(rect);
    assert_eq!(frame.u, 1.);
    assert_eq!(frame.point(0., 0.), (10., 20.));
    assert_eq!(frame.point(297., 120.), (307., 140.));
    // A grown plate keeps the sheet's own scale and centres it (AX-02).
    let grown = herbarium::Frame::expanded(Rect::new(0., 0., 374., 154.));
    assert_eq!(grown.u, 1.);
    assert_eq!(grown.point(297., 120.), (297., 140.));
    // A sheet rectangle scales both ways.
    let (x, y, w, h) = frame.rect(297., 120., 22., 4.);
    assert_eq!((x, y, w, h), (307., 140., 22., 4.));
}

#[test]
fn the_inks_follow_the_volume_ink_model() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let dye = 0x00ED_4816;
    let hue = herbarium::hue(Tint::Theme, &theme);
    assert_eq!(
        herbarium::paper(dye),
        palette::blend(0x0006_3A8A, dye, 0.28)
    );
    assert_eq!(herbarium::PAPER_DYE_SHARE, 0.28);
    assert_eq!(herbarium::INK_DYE_SHARE, 0.11);
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(reading.mark, dye);
    assert_eq!(
        herbarium::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        herbarium::ink(reading, ColorMode::Full, hue),
        palette::blend(0x00F0_FAFF, dye, 0.11)
    );
    assert_eq!(
        herbarium::dye_ink(reading, ColorMode::Full, hue),
        palette::blend(herbarium::soft(reading), 0x009E_DCFD, 0.14)
    );
    assert_eq!(
        herbarium::companion_ink(reading, ColorMode::Full, hue),
        palette::blend(reading.mark, 0x00B5_FBEB, 0.22)
    );
    assert_eq!(
        herbarium::accent_ink(reading, ColorMode::Full, hue),
        palette::blend(reading.contour, 0x00FF_E9AE, 0.45)
    );
    assert_eq!(herbarium::deep(reading), reading.ground);
    assert_eq!(
        herbarium::light(reading, ColorMode::Full, hue),
        herbarium::ink(reading, ColorMode::Full, hue)
    );
    // The study's stops are the Atlas volume table's row for Herbarium.
    assert_eq!(herbarium::STUDY_PAPER, 0x0006_3A8A);
    assert_eq!(herbarium::STUDY_INK, 0x00F0_FAFF);
    assert_eq!(herbarium::STUDY_A, 0x009E_DCFD);
    assert_eq!(herbarium::STUDY_B, 0x00B5_FBEB);
    assert_eq!(herbarium::STUDY_Y, 0x00FF_E9AE);
}

#[test]
fn the_stock_follows_the_field_the_colour_mode_and_the_theme() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let wash = Wash::of(
        0,
        ColorMode::Full,
        Field::Deep,
        Tint::Theme,
        theme.primary(),
    )
    .expect("a wash for dye 0");
    let full = herbarium::stock(wash, ColorMode::Full, Field::Deep);
    assert_eq!(full.ground, herbarium::paper(wash.mark));
    assert_eq!(full.stock, full.ground);
    // k = 25 is not in the Atlas's theme-nudge list, so the study's stock and
    // its AX-02 ground take no theme: both themes share the ground while each
    // theme's words answer its own theme.
    let light_theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    let light = reading_of(0, ColorMode::Full, Tint::Theme, &light_theme);
    assert_eq!(dark.ground, light.ground);
    assert_ne!(dark.text, light.text);
    // Mono and Tinted keep the shared model's mapped deep ground.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, theme.primary()).expect("a dye");
        let stocked = herbarium::stock(wash, mode, Field::Deep);
        assert_eq!(stocked.ground, wash.ground);
    }
    // The stock is dark in both themes.
    let dark = reading_of(4, ColorMode::Full, Tint::Theme, &theme);
    let light = reading_of(4, ColorMode::Full, Tint::Theme, &light_theme);
    assert!(
        spaceport_settings::contrast::luminance(dark.ground) < 0.1,
        "{:06x}",
        dark.ground
    );
    assert!(
        spaceport_settings::contrast::luminance(light.ground) < 0.1,
        "{:06x}",
        light.ground
    );
    assert_eq!(dark.mark, light.mark);
    assert_ne!(dark.text, light.text);
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let expanded = herbarium::primitive_count(3, 0, Density::Expanded);
    let tab = herbarium::primitive_count(3, 0, Density::Tab);
    assert_eq!(
        expanded,
        herbarium::MAX_PRIMITIVES,
        "the pinned frame's count"
    );
    assert_eq!(expanded, 1150 + 5 + 5 * 15 * 2 + 7 + 1);
    assert_eq!(tab, 5 * (1 + 2 * 4), "the folded tab's five stems");
    assert!(tab < expanded, "the tab paints less than the plate");
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = herbarium::primitive_count(form, cut, Density::Expanded);
            assert!(expanded <= herbarium::MAX_PRIMITIVES);
            // C = 3 thins the leaves, so the count drops.
            let thinned = herbarium::primitive_count(form, 3, Density::Expanded);
            assert!(thinned <= expanded);
            let tab = herbarium::primitive_count(form, cut, Density::Tab);
            assert!(tab <= 5 * (1 + 2 * 4));
        }
    }
}
