// ABOUTME: Pins Herbarium (PRD §51): the 374 x 114 plate, the speckles, the fronds, the sprig, the tab and the inks.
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

/// The plate's material on the always-dark stock (Atlas `volumeInk` `k = 25`:
/// `lum(#063a8a) < .32`, so the stock is dark in both themes, and `k = 25` is
/// in no theme-nudge list, so neither theme moves it).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    let stocked = herbarium::stock(wash, mode, field);
    Reading::of(Some(stocked), field, theme)
}

/// One plate's geometry as plain bits: the stems and every leaf at one
/// density. Two fixtures that drew the same design would answer the same
/// shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for stem in herbarium::stems(form, cut) {
                values.extend([
                    stem.angle.to_bits(),
                    stem.origin.0.to_bits(),
                    stem.origin.1.to_bits(),
                ]);
            }
            for stem in 0..herbarium::plant(form) {
                for leaf in herbarium::leaves(form, cut, stem) {
                    values.extend([
                        leaf.angle.to_bits(),
                        leaf.length.to_bits(),
                        leaf.origin.0.to_bits(),
                        leaf.width.to_bits(),
                        u32::from(leaf.ink),
                    ]);
                }
            }
        }
        Density::Tab => {
            for stem in herbarium::tab_stems(form, cut) {
                values.push(stem.angle.to_bits());
                for leaf in stem.leaves {
                    values.extend([
                        leaf.from.0.to_bits(),
                        leaf.from.1.to_bits(),
                        leaf.to.0.to_bits(),
                        leaf.to.1.to_bits(),
                    ]);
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
    // F = 3 is five stems with a frond 2 units wide; C = 0 adds no tilt and
    // keeps every node, so the pinned fixture draws 150 leaves.
    assert_eq!(herbarium::plant(inputs.form), 5);
    assert_eq!(herbarium::frond(inputs.form), 2.);
    assert_eq!(herbarium::tilt(inputs.cut), 0.);
    assert_eq!(herbarium::node_step(inputs.form, inputs.cut), 1);
    assert_eq!(herbarium::nodes(inputs.form, inputs.cut).len(), 15);
    assert_eq!(herbarium::leaves(inputs.form, inputs.cut, 0).len(), 30);
    assert_eq!(herbarium::stems(inputs.form, inputs.cut).len(), 5);
}

#[test]
fn the_herbarium_plate_pins_the_374_by_114_plate() {
    let expanded = herbarium::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (374., 114.));
    assert_eq!((expanded.narrowest, expanded.widest), (374., 374.));
    // The Atlas `.folio.t25{border-radius:0 0 38px 0}`: square leading corners
    // and one 38 px trailing corner.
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
    // The Atlas draws the project name at 34 px against the 16 px host line,
    // 2.125 times the body.
    assert_eq!(herbarium::PROJECT_SCALE, 2.125);
    assert!((herbarium::PROJECT_SCALE - 34. / 16.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(26).unwrap()), Style::Herbarium);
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
    // column, and the plate keeps the fans clear at its trailing edge.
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
}

#[test]
fn the_folded_tab_keeps_the_botanical_box_and_scale() {
    let tab = herbarium::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // The Atlas mini badge's one 15 px trailing corner.
    assert_eq!(tab.corners_left, 0.);
    assert_eq!(tab.corners_right, 0.);
    assert_eq!(tab.corners_bottom_right, 15.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(herbarium::MINI_BOX, 28.);
    let frame = herbarium::Frame::tab(tab);
    assert!((frame.u - 26. / 28.).abs() < 1e-6);
    assert_eq!(frame.point(14., 14.), (13., 13.));
    // Every form and cut keeps its stem count and converges its roots on the
    // one point the Atlas states.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let stems = herbarium::tab_stems(form, cut);
            assert_eq!(stems.len(), herbarium::plant(form));
            for stem in &stems {
                assert_eq!(
                    stem.leaves.len(),
                    2 * herbarium::tab_pairs(cut),
                    "form {form} cut {cut}"
                );
            }
        }
    }
}

#[test]
fn the_speckles_follow_the_atlas_park_miller_stream() {
    // 1150 speckles seeded by D: x, then y, then a radius up to 0.8 unit.
    assert_eq!(herbarium::SPECKLES, 1150);
    assert_eq!(herbarium::SPECKLE_RADIUS, 0.8);
    assert_eq!(herbarium::SPECKLE_ALPHA, 0x29);
    let speckles = herbarium::speckles(1_438_874_380);
    assert_eq!(speckles.len(), herbarium::SPECKLES);
    // The first speckle of the pinned fixture 01 against the Atlas sequence:
    // the stream's first three draws are 0.1622158, 0.36106968, 0.49807867.
    let first = speckles[0];
    assert!((first.x - 0.162_215_8 * 374.).abs() < 1e-3, "{}", first.x);
    assert!((first.y - 0.361_069_68 * 114.).abs() < 1e-3, "{}", first.y);
    assert!((first.r - 0.498_078_67 * 0.8).abs() < 1e-5, "{}", first.r);
    // The third speckle repeats the order: x, then y, then r.
    let third = speckles[2];
    assert!((third.x - 0.987_956_7 * 374.).abs() < 1e-2, "{}", third.x);
    assert!((third.y - 0.587_778 * 114.).abs() < 1e-2, "{}", third.y);
    assert!((third.r - 0.784_383_7 * 0.8).abs() < 1e-5, "{}", third.r);
    // Every speckle lands on the plate at a radius inside the Atlas bound, and
    // a different seed places a different field.
    for speckle in &speckles {
        assert!((0. ..=herbarium::PLATE_WIDTH).contains(&speckle.x));
        assert!((0. ..=herbarium::PLATE_HEIGHT).contains(&speckle.y));
        assert!((0. ..=herbarium::SPECKLE_RADIUS).contains(&speckle.r));
    }
    assert_ne!(herbarium::speckles(7), speckles);
    // A seed of zero stays inside the unit interval rather than running away.
    let zero = herbarium::speckles(0);
    assert_eq!(zero.len(), herbarium::SPECKLES);
    assert!(zero.iter().all(|speckle| speckle.r >= 0.));
}

#[test]
fn the_fronds_fan_from_eleven_units_around_two_ninety_seven() {
    // F picks the stem count [1,2,3,5,4] and the frond width [9,3,5,2,8].
    assert_eq!(herbarium::PLANT, [1, 2, 3, 5, 4]);
    assert_eq!(herbarium::FROND, [9., 3., 5., 2., 8.]);
    assert_eq!(herbarium::clamped_form(5), 0);
    assert_eq!(herbarium::clamped_cut(4), 0);
    assert_eq!(herbarium::STEM_ROOT_X, 297.);
    assert_eq!(herbarium::STEM_ROOT_Y, 120.);
    assert_eq!(herbarium::STEM_SPACING, 11.);
    assert_eq!(herbarium::STEM_LENGTH, 125.);
    assert_eq!(herbarium::STEM_STROKE, 1.45);
    assert_eq!(herbarium::STEM_BASE_ANGLE, -1.57);
    assert_eq!(herbarium::STEM_TURN, 0.32);
    assert_eq!(herbarium::CUT_TILT, [0., -0.42, 0.42, 0.05]);
    // The roots stand 11 units apart about x = 297, below the plate's lower
    // edge, so the fan grows up from under it.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let stems = herbarium::stems(form, cut);
            assert_eq!(stems.len(), herbarium::plant(form));
            let count = stems.len() as f32;
            for (index, stem) in stems.iter().enumerate() {
                let place = index as f32 - (count - 1.) / 2.;
                assert_eq!(stem.origin.0, 297. + place * 11.);
                assert_eq!(stem.origin.1, 120.);
                assert!(
                    stem.origin.1 >= herbarium::PLATE_HEIGHT,
                    "form {form} cut {cut} stem {index} roots inside the plate"
                );
                assert!(
                    (stem.angle - (-1.57 + herbarium::CUT_TILT[usize::from(cut)] + place * 0.32))
                        .abs()
                        < 1e-5
                );
                assert_eq!(stem.length, 125.);
                assert_eq!(stem.stroke, 1.45);
            }
            // The middle stem of an odd fan stands upright at the C cut's own
            // tilt; the widest spread stays a fan, never a straight row.
            if stems.len() % 2 == 1 {
                let middle = &stems[stems.len() / 2];
                assert!(
                    (middle.angle - (-1.57 + herbarium::CUT_TILT[usize::from(cut)])).abs() < 1e-5
                );
            }
        }
    }
}

#[test]
fn the_nodes_thin_to_every_fifth_leaf_at_cut_three() {
    // i = 0..15 stepping 5 for C = 3, 3 for F = 0, 2 for F = 4 and 1 otherwise.
    assert_eq!(herbarium::NODES, 15);
    assert_eq!(herbarium::node_step(0, 3), 5);
    assert_eq!(herbarium::node_step(3, 3), 5);
    assert_eq!(herbarium::node_step(0, 0), 3);
    assert_eq!(herbarium::node_step(4, 1), 2);
    assert_eq!(herbarium::node_step(1, 0), 1);
    assert_eq!(herbarium::node_step(3, 2), 1);
    assert_eq!(herbarium::nodes(0, 3), vec![0, 5, 10]);
    assert_eq!(herbarium::nodes(0, 0), vec![0, 3, 6, 9, 12]);
    assert_eq!(herbarium::nodes(4, 0), vec![0, 2, 4, 6, 8, 10, 12, 14]);
    assert_eq!(
        herbarium::nodes(3, 0),
        (0..15).collect::<Vec<usize>>(),
        "the fullest form draws every node"
    );
}

#[test]
fn the_leaves_grow_along_the_stem_in_pairs() {
    // The nodes' leaves: (14 + 16 sin(i/14 pi))(1 - i/32) long, turned
    // ±(0.81 + 0.24 cos(i/6)), at (14 + 7i, 0) in the stem's own frame.
    assert_eq!(herbarium::LEAF_FIRST, 14.);
    assert_eq!(herbarium::LEAF_SPACING, 7.);
    assert_eq!(herbarium::LEAF_ANGLE_BASE, 0.81);
    assert_eq!(herbarium::LEAF_ANGLE_SWING, 0.24);
    assert_eq!(herbarium::LEAF_ANGLE_TURN, 6.);
    assert_eq!(herbarium::LEAF_ALPHA, 0xbf);
    // Node 0: 14 long, ±(0.81 + 0.24) radians, rooted at the stem's 14th unit.
    assert!((herbarium::leaf_length(0) - 14.).abs() < 1e-5);
    assert!((herbarium::leaf_angle(0, 1.) - 1.05).abs() < 1e-5);
    assert!((herbarium::leaf_angle(0, -1.) + 1.05).abs() < 1e-5);
    let stem_leaves = herbarium::leaves(3, 0, 0);
    assert_eq!(stem_leaves.len(), 30);
    assert_eq!(stem_leaves[0].origin, (14., 0.));
    assert_eq!(stem_leaves[1].origin, (14., 0.));
    // The pair is drawn on the −1 side first and the +1 side second.
    assert!(stem_leaves[0].angle < 0.);
    assert!(stem_leaves[1].angle > 0.);
    assert_eq!(stem_leaves[0].angle, -stem_leaves[1].angle);
    assert_eq!(stem_leaves[0].width, 2.);
    // Every leaf stays inside the stem's own length and inside the plate's
    // canvas once the stem turns.
    for (index, leaf) in stem_leaves.iter().enumerate() {
        assert!(leaf.length > 0., "leaf {index} has no length");
        assert!(
            leaf.origin.0 < herbarium::STEM_LENGTH,
            "leaf {index} roots past the stem's tip"
        );
        assert!(!leaf.ink, "the first stem's leaves take the dyed accent");
    }
    // The second stem's leaves take the study's ink `F`; no other stem's do.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for stem in 0..herbarium::plant(form) {
                let ink = herbarium::leaves(form, cut, stem)
                    .iter()
                    .all(|leaf| leaf.ink == (stem == 1));
                assert!(ink, "form {form} cut {cut} stem {stem}");
            }
        }
    }
}

#[test]
fn the_leaf_is_the_atlas_bezier() {
    // leaf(x, y, angle, len, wide, v): out along the upper side through
    // (len*.18, -wide*.8) and (len*.65, -wide) to (len, 0), and back along the
    // lower side through (len*.55, wide) and (len*.2, wide) to (0, 0).
    let [upper, lower] = herbarium::leaf_outline(25., 3.);
    assert_eq!(upper.control_a, (25. * 0.18, -3. * 0.8));
    assert_eq!(upper.control_b, (25. * 0.65, -3.));
    assert_eq!(upper.end, (25., 0.));
    assert_eq!(lower.control_a, (25. * 0.55, 3.));
    assert_eq!(lower.control_b, (25. * 0.2, 3.));
    assert_eq!(lower.end, (0., 0.));
    // The two sides mirror one another across the leaf's own axis.
    assert_eq!(upper.control_a.1, -lower.control_b.1 * 0.8);
    assert_eq!(upper.control_b.1, -lower.control_a.1);
    // A leaf of no width is a line along its own axis.
    let [flat_upper, _] = herbarium::leaf_outline(10., 0.);
    assert_eq!(flat_upper.control_a.1, 0.);
    assert_eq!(flat_upper.control_b.1, 0.);
}

#[test]
fn the_sprig_carries_seven_fine_leaves_in_the_ink() {
    // The sprig: rooted at (285, 114), at rest −1.45 radians, its 94-unit line
    // stroked 1.2 wide, and seven 25 x 3 leaves at (21 + 11i, 0) in the ink.
    assert_eq!(herbarium::SPRIG_ROOT, (285., 114.));
    assert_eq!(herbarium::SPRIG_REST, -1.45);
    assert_eq!(herbarium::SPRIG_LENGTH, 94.);
    assert_eq!(herbarium::SPRIG_STROKE, 1.2);
    assert_eq!(herbarium::SPRIG_LEAVES, 7);
    assert_eq!(herbarium::SPRIG_LEAF_FIRST, 21.);
    assert_eq!(herbarium::SPRIG_LEAF_SPACING, 11.);
    assert_eq!(herbarium::SPRIG_LEAF_ANGLE, 0.85);
    assert_eq!(herbarium::SPRIG_LEAF_LENGTH, 25.);
    assert_eq!(herbarium::SPRIG_LEAF_WIDTH, 3.);
    let leaves = herbarium::sprig_leaves();
    assert_eq!(leaves.len(), 7);
    for (index, leaf) in leaves.iter().enumerate() {
        assert_eq!(leaf.origin, (21. + 11. * index as f32, 0.));
        assert_eq!(leaf.length, 25.);
        assert_eq!(leaf.width, 3.);
        assert!(leaf.ink, "every sprig leaf takes the ink");
        let want = if index % 2 == 1 { 0.85 } else { -0.85 };
        assert!((leaf.angle - want).abs() < 1e-6);
    }
    let stem = herbarium::sprig_stem(herbarium::sway_at(0.));
    assert_eq!(stem.origin, (285., 114.));
    assert_eq!(stem.angle, herbarium::SPRIG_REST);
    assert_eq!(stem.length, 94.);
    assert_eq!(stem.stroke, 1.2);
}

#[test]
fn the_sprig_sways_only_in_the_plate_and_only_when_it_may() {
    // The sprig sways 0.06 radians at 1.25 radians a second, and only on an
    // expanded plate that may animate.
    assert_eq!(herbarium::SPRIG_SWAY, 0.06);
    assert_eq!(herbarium::SPRIG_RATE, 1.25);
    // The rest frame is t = 0; two seconds in, the sprig has swung by
    // 0.06 sin(2.5).
    assert_eq!(herbarium::sway_at(0.), herbarium::SPRIG_REST);
    assert!(
        (herbarium::sway_at(2.) - (-1.45 + 0.06 * 2.5_f32.sin())).abs() < 1e-3,
        "{}",
        herbarium::sway_at(2.)
    );
    // The sway stays within its 0.06 radians of the rest angle.
    for step in 0..50 {
        let angle = herbarium::sway_at(f64::from(step) * 0.37);
        assert!(
            (angle - herbarium::SPRIG_REST).abs() <= herbarium::SPRIG_SWAY + 1e-5,
            "step {step}: {angle}"
        );
    }
    // Where the plate may not animate, or on the folded tab, the sprig stands
    // at its rest frame.
    assert_eq!(
        herbarium::sway(false, Density::Expanded),
        herbarium::SPRIG_REST
    );
    assert_eq!(herbarium::sway(true, Density::Tab), herbarium::SPRIG_REST);
    assert_eq!(herbarium::sway(false, Density::Tab), herbarium::SPRIG_REST);
    let turning = herbarium::sway(true, Density::Expanded);
    assert!(
        (turning - herbarium::SPRIG_REST).abs() <= herbarium::SPRIG_SWAY + 1e-5,
        "the running sway stays within its own swing: {turning}"
    );
}

#[test]
fn the_folded_tab_converges_its_roots_and_keeps_the_lean() {
    // Converge roots at (14, 27); keep the stem count; the uth stem turns
    // (u - (plant-1)/2)*0.5 plus C's tilt [0, -0.44, 0.44, 0.08].
    assert_eq!(herbarium::TAB_ROOT, (14., 27.));
    assert_eq!(herbarium::TAB_TURN, 0.5);
    assert_eq!(herbarium::TAB_TILT, [0., -0.44, 0.44, 0.08]);
    assert_eq!(herbarium::TAB_STEM_LENGTH, 22.);
    assert_eq!(herbarium::TAB_STEM_STROKE, 1.8);
    // One pair for C = 3, four otherwise.
    assert_eq!(herbarium::tab_pairs(3), 1);
    assert_eq!(herbarium::tab_pairs(0), 4);
    // The lone stem at F = 0 leans by the cut's own tilt.
    for cut in 0..4u8 {
        let stems = herbarium::tab_stems(0, cut);
        assert_eq!(stems.len(), 1);
        assert_eq!(stems[0].angle, herbarium::TAB_TILT[usize::from(cut)]);
    }
    // A five-stem tab leans its outer stems to ±1 radian either side.
    let stems = herbarium::tab_stems(3, 0);
    assert_eq!(stems.len(), 5);
    assert_eq!(stems[0].angle, -1.);
    assert_eq!(stems[2].angle, 0.);
    assert_eq!(stems[4].angle, 1.);
}

#[test]
fn the_folded_tab_draws_its_leaf_pairs_from_the_form_and_the_cut() {
    // Every leaf stroke runs up and out from its stem: the tip is 5 units
    // higher than the pair's own root, and the pairs step 5 units apart.
    assert_eq!(herbarium::TAB_PAIR_FIRST, 4.);
    assert_eq!(herbarium::TAB_PAIR_STEP, 5.);
    assert_eq!(herbarium::TAB_PAIR_RISE, 5.);
    assert_eq!(herbarium::TAB_SPREAD, 6.);
    assert_eq!(herbarium::TAB_PLANT_SHARE, 0.8);
    assert_eq!(herbarium::TAB_LEAF_STROKE, 0.4);
    let stems = herbarium::tab_stems(3, 0);
    assert_eq!(stems[0].leaves.len(), 8, "four pairs on each stem");
    for (index, leaf) in stems[0].leaves.iter().enumerate() {
        assert_eq!(leaf.from.0, 0.);
        assert_eq!(leaf.to.1, leaf.from.1 - 5.);
        let want = if index % 2 == 0 { -1. } else { 1. };
        assert_eq!(leaf.to.0, want * (6. - 0.8 * 5.));
        assert_eq!(leaf.from.1, -4. - 5. * (index / 2) as f32);
    }
    // The C = 3 tab draws one pair a stem.
    let thinned = herbarium::tab_stems(3, 3);
    assert!(
        thinned.iter().all(|stem| stem.leaves.len() == 2),
        "C = 3 thins the tab to one pair a stem"
    );
    // The stroke is the form's frond width at 0.4, and every pair reaches
    // across its own stem.
    for form in 0..5u8 {
        let spread = 6. - 0.8 * herbarium::plant(form) as f32;
        assert!(spread > 0., "form {form} reaches across its own stem");
        for cut in 0..4u8 {
            for stem in herbarium::tab_stems(form, cut) {
                for leaf in &stem.leaves {
                    assert_eq!(leaf.to.0.abs(), spread);
                }
            }
        }
    }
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
    // The expanded frame is the plate's own 374 x 114 canvas at one unit per
    // pixel, so the fronds sit at the Atlas's own coordinates.
    let frame = herbarium::Frame::expanded(rect);
    assert_eq!(frame.u, 1.);
    assert_eq!(frame.point(297., 120.), (307., 140.));
    assert_eq!(frame.point(0., 0.), (10., 20.));
    // A grown plate keeps the sheet's own scale and centres it (AX-02).
    let grown = herbarium::Frame::expanded(Rect::new(0., 0., 374., 154.));
    assert_eq!(grown.u, 1.);
    assert_eq!(grown.point(297., 120.), (297., 20. + 120.));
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
    // k = 25 is in no theme-nudge list, so the stock answers neither theme.
    assert_eq!(
        herbarium::paper(dye),
        palette::blend(herbarium::STUDY_PAPER, dye, herbarium::PAPER_DYE_SHARE)
    );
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
    let light_theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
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
    // Mono and Tinted keep the shared model's mapped deep ground.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, theme.primary()).expect("a dye");
        let stocked = herbarium::stock(wash, mode, Field::Deep);
        assert_eq!(stocked.ground, wash.ground);
    }
    // The stock is dark in both themes, and neither theme nudges it: k = 25 is
    // not in the Atlas's [15, 16, 20, 24, 30] list.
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
    assert_eq!(dark.ground, light.ground);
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
    assert_eq!(expanded, 1150 + 5 * (1 + 30) + 1 + 7);
    assert_eq!(tab, 5 * (1 + 8), "the folded tab paints its stems alone");
    assert!(tab < expanded, "the tab paints less than the plate");
    // Every form and cut stays inside the bound, and the thinned cut draws
    // fewer leaves than the same form at C = 0.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            assert!(
                herbarium::primitive_count(form, cut, Density::Expanded)
                    <= herbarium::MAX_PRIMITIVES
            );
            assert!(herbarium::primitive_count(form, cut, Density::Tab) < expanded);
        }
        assert!(
            herbarium::primitive_count(form, 3, Density::Expanded)
                < herbarium::primitive_count(form, 0, Density::Expanded),
            "form {form}: C = 3 thins the leaves"
        );
    }
}
