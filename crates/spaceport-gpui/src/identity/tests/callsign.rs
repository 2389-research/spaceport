// ABOUTME: Pins Callsign's sheet: its plate geometry, its fixture row, and what a rename may not move.
// ABOUTME: Headless: the placements are the measure step's, so the pins need no window.
use super::*;

use display::{Density, Role};
use fixtures::{FIRST, commit};
use measure::{Inputs, Rect, place};
use palette::{DYES, Field, Wash};
use signs::SIGNS;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
const TEXT_SIZE: f32 = 12.;

/// The Callsign sheet's worked fixture: `R=0 F=2 C=0 E=2 D=315680141`, dye
/// `#ED4816` and `P = 24310` at treatment 01 (PRD §26).
#[test]
fn the_callsign_sheet_fixture_is_row_one_of_the_published_table() {
    let fixture = &fixtures::FIXTURES[FIRST];
    assert_eq!(fixture.sign, 0);
    assert_eq!(fixture.dye, 0);
    // Sign 0 is Bolt, and dye 0 is the sheet's #ED4816.
    assert_eq!(SIGNS[usize::from(fixture.sign)].name, "Bolt");
    assert_eq!(DYES[usize::from(fixture.dye)], 0xED4816);
    // P = [2, 4, 3, 1, 0] for treatment 01, so R=0 reads F=2, C=0, E=2.
    let treatment = Treatment::new(1).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 4, 3, 1, 0]);
    let inputs = permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!((inputs.form, inputs.cut, inputs.index), (2, 0, 2));
    assert_eq!(inputs.detail, 315_680_141);
}

#[test]
fn the_expanded_plate_is_283_by_78_with_a_49_px_mark() {
    let expanded = Density::Expanded.metrics();
    assert_eq!(expanded.width, 283.);
    assert_eq!(expanded.height, 78.);
    assert_eq!(expanded.inset, 14.);
    assert_eq!(expanded.corners_left, 13.);
    assert_eq!(expanded.corners_right, 13.);
    assert_eq!(expanded.corners_bottom_right, 13.);
    assert_eq!(expanded.mark, 49.);
    // The folded tab keeps the silhouette at 19 px before the initials.
    let tab = Density::Tab.metrics();
    assert_eq!(tab.mark, 19.);
}

#[test]
fn the_placements_clip_the_sign_to_the_mark_and_the_silhouette() {
    // The box the art is clipped to is the mark's own box at both sizes, so the
    // fit §26 asks for lands on the geometry the measure step returned.
    for density in [Density::Expanded, Density::Tab] {
        let placement = placed(
            &commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ")),
            density,
        );
        let metrics = density.metrics();
        assert!((placement.mask.width() - metrics.mark).abs() < 1e-3);
        assert!((placement.mask.height() - metrics.mark).abs() < 1e-3);
        assert!(placement.mask.left >= placement.rect.left);
        assert!(placement.mask.right <= placement.rect.right);
    }
}

#[test]
fn a_rename_keeps_the_path_and_the_dye() {
    let before = placed(
        &commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ")),
        Density::Expanded,
    );
    let after = placed(
        &commit(FIRST, "Sidebar refactor", "tinyboi", Some(3), Some("KJ")),
        Density::Expanded,
    );
    // The words change…
    assert_ne!(before.display.project, after.display.project);
    // …and the art does not: sign and dye come from the accepted slot alone.
    assert_eq!(before.display.commit.slot, after.display.commit.slot);
    assert!(wash(&before).is_some(), "the fixture holds a slot to dye");
    assert_eq!(wash(&before), wash(&after));
}

#[test]
fn a_resize_repaints_the_same_dye_at_the_smaller_size() {
    let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let expanded = placed(&identity, Density::Expanded);
    let tab = placed(&identity, Density::Tab);
    // The mark's box shrinks, and no colour moves with it.
    assert!(tab.mask.width() < expanded.mask.width());
    assert!(wash(&expanded).is_some(), "the fixture holds a slot to dye");
    assert_eq!(wash(&expanded), wash(&tab));
    assert_eq!(expanded.display.commit.slot, tab.display.commit.slot);
}

#[test]
fn a_theme_change_moves_the_plate_and_never_the_dye() {
    // R follows the accepted slot: a pale and a deep field paint the same dye,
    // and only the ground it sits on changes.
    for dye in 0..20u8 {
        let pale = Wash::of(dye, ColorMode::Full, Field::Pale, Tint::Theme, 0).unwrap();
        let deep = Wash::of(dye, ColorMode::Full, Field::Deep, Tint::Theme, 0).unwrap();
        assert_eq!(pale.mark, deep.mark);
        assert_ne!(pale.ground, deep.ground);
    }
}

#[test]
fn the_twenty_fixtures_paint_twenty_distinct_signs() {
    // The QA-20 artwork row: 20 fixtures, 20 signs, and in Mono the shape is all
    // there is to tell two sessions apart.
    let signs: Vec<u8> = fixtures::FIXTURES
        .iter()
        .map(|fixture| fixture.sign)
        .collect();
    assert_eq!(signs.len(), 20);
    let mut unique = signs.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 20, "the fixtures repeat a sign");
    for sign in signs {
        assert!(signs::sign(sign).is_some());
    }
}

/// The placement one identity gets at one density, in a pane with room.
fn placed(identity: &state::Commit, density: Density) -> measure::Placement {
    let advance = |_role: Role, text: &str, at: f32| text.chars().count() as f32 * at * 0.6;
    place(
        identity,
        &Inputs {
            advance: &advance,
            obstacles: &[],
            rtl: false,
            start: density,
            text_size: TEXT_SIZE,
            usable: Rect::new(0., 0., 1200., 720.),
        },
    )
    .unwrap_or_else(|| panic!("{density:?} fits a 1200 × 720 pane"))
}

/// The material one placement's accepted slot is painted in.
fn wash(placement: &measure::Placement) -> Option<Wash> {
    let slot = placement.display.commit.slot?;
    Wash::of(slot.dye, ColorMode::Full, Field::Pale, Tint::Theme, 0)
}
