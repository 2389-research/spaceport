// ABOUTME: Pins Bower's QA-20 contract (Atlas volumeArt ix = 12, PRD §53): twenty fixtures, overflow, capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the canvas's own.
use super::*;

use super::bower::{TEXT_SIZE, advance, bower_identity, placed, reading_of, roles, text};
use crate::identity::bower;
use allocator::Owner;
use display::{Density, Display, Role};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::visible_text;
use palette::DYES;
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// A blossom's petals and centre pushed into a shape signature.
fn push_blossom(
    values: &mut Vec<u32>,
    centre: (f32, f32),
    radius: f32,
    phase: f32,
    form: u8,
    cut: u8,
) {
    values.extend([radius.to_bits(), phase.to_bits()]);
    for petal in bower::petals(centre, radius, phase, form) {
        for &(x, y) in &petal {
            values.extend([x.to_bits(), y.to_bits()]);
        }
    }
    values.push(bower::centre_radius(radius, cut).to_bits());
    values.push(u32::from(bower::centre_is_ink(cut)));
    match bower::opening_radius(radius, cut) {
        Some(opening) => values.extend([1, opening.to_bits()]),
        None => values.push(0),
    }
}

/// One plate's geometry as plain bits: the tile field's registration, the tile
/// blossoms, the medallion blossoms and, on the folded tab, the mini flower.
/// Two fixtures that drew the same design would answer the same shape.
fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values: Vec<u32> = Vec::new();
    values.extend([u32::from(form), u32::from(cut)]);
    match density {
        Density::Expanded => {
            for index in [0, 1, 14, 15, 45, bower::TILES - 1] {
                let (x, y) = bower::tile(index, form);
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.push(bower::tile_phase(form).to_bits());
            for leaf in bower::tile_leaves(bower::tile(1, form)) {
                for &(x, y) in &leaf {
                    values.extend([x.to_bits(), y.to_bits()]);
                }
            }
            push_blossom(
                &mut values,
                bower::tile(1, form),
                bower::TILE_FLOWER_RADIUS,
                bower::tile_phase(form),
                form,
                cut,
            );
            for x in bower::MEDALLION_XS {
                push_blossom(
                    &mut values,
                    (x, bower::MEDALLION_Y),
                    bower::MEDALLION_FLOWER,
                    0.,
                    form,
                    cut,
                );
            }
        }
        Density::Tab => {
            for (x, y) in bower::tab_discs(form) {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.extend([
                bower::TAB_DISC_RADIUS.to_bits(),
                bower::tab_centre_radius(cut).to_bits(),
            ]);
            match bower::tab_opening(cut) {
                Some(opening) => values.extend([1, opening.to_bits()]),
                None => values.push(0),
            }
        }
    }
    values
}

/// One plate's painted inks for `reading` at `form` and `cut`: the paper, the
/// petals, the leaves, the gold and the centre disc.
fn inks(reading: palette::Reading, cut: u8) -> (u32, u32, u32, u32, u32) {
    let mode = ColorMode::Full;
    let hue = 0;
    let petal = bower::petal_fill(reading, mode, hue);
    (
        reading.ground,
        petal,
        bower::leaf_fill(reading, mode, hue),
        bower::gold_stroke(reading, mode, hue),
        bower::centre_fill(reading, mode, hue, cut, petal),
    )
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_bowers() {
    let treatment = Treatment::new(bower::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut painted = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        painted.insert(inks(reading, inputs.cut));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a plate");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a flower");
    assert_eq!(painted.len(), 20, "the fixtures repeat a dye");
    // All five forms and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn bower_pins_the_fixture_01_frame() {
    // Fixture 01: R = 0, F = 2, C = 0, E = 2, D = 633415851, dye #ED4816.
    let identity = bower_identity("Sidebar rewrite");
    let inputs = identity.art.inputs.expect("fixture 01 holds a slot");
    assert_eq!(
        (
            inputs.dye,
            inputs.form,
            inputs.cut,
            inputs.index,
            inputs.detail
        ),
        (0, 2, 0, 2, 633_415_851)
    );
    assert_eq!(DYES[0], 0xED4816);
    // F = 2 draws five petals, 3.87 units wide in the tile and 6.88 in the
    // medallions, and shifts the tile field eight units sideways.
    assert_eq!(bower::petals_of(inputs.form), 5);
    assert!((bower::petal_wide(9., inputs.form) - 3.87).abs() < 1e-4);
    assert!((bower::petal_wide(16., inputs.form) - 6.88).abs() < 1e-4);
    assert_eq!(bower::tile(1, inputs.form), (8., 5.));
    assert_eq!(bower::tile_phase(inputs.form), 1.);
    // C = 0 keeps the gold centre at .22r with no opening and no ink.
    assert!((bower::centre_radius(9., inputs.cut) - 1.98).abs() < 1e-4);
    assert!((bower::centre_radius(16., inputs.cut) - 3.52).abs() < 1e-4);
    assert!(!bower::centre_is_ink(inputs.cut));
    assert_eq!(bower::opening_radius(9., inputs.cut), None);
    // The folded tab draws five outer discs on radius 9 and the 3-unit centre.
    assert_eq!(bower::tab_discs(inputs.form).len(), 5);
    assert_eq!(bower::tab_centre_radius(inputs.cut), 3.);
    assert_eq!(bower::tab_opening(inputs.cut), None);
    // The plate measures 393 × 116 and its words stand in the 225 px column.
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 393.);
    assert_eq!(expanded.rect.height(), 116.);
    assert!(text(&expanded.display, Role::Host).is_some());
    assert!(text(&expanded.display, Role::Ordinal).is_some());
    assert!(text(&expanded.display, Role::Code).is_some());
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
}

#[test]
fn an_exhausted_workspace_keeps_the_bower_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no tile, label or medallion is drawn (H-06).
    let treatment = Treatment::new(bower::TREATMENT).unwrap();
    let mut identity = bower_identity("Sidebar rewrite");
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    assert!(identity.art.inputs.is_none());
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert!(expanded.stub.is_none());
    assert_eq!(
        roles(&expanded),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded, Role::Ordinal), Some("#1"));
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 393.);
    assert_eq!(expanded.rect.height(), 116.);
    assert_eq!(expanded.mask, bower::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its flower box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, bower::tab_box(tab.rect, bower::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(bower::TREATMENT).unwrap();
    let owner = Owner::new(SCOPE, "twenty-first-owner");
    let identity = state::Commit {
        art: state::Art::of(&owner, None, treatment),
        label: label::Label {
            compact: "TF".to_owned(),
            headline: "Twenty first".to_owned(),
            host: "tinyboi".to_owned(),
            tab: Some(7),
            unnamed: false,
        },
        owner,
        slot: None,
        suffix: Some("ZZ".to_owned()),
    };
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert_eq!(text(&expanded, Role::Ordinal), Some("#7"));
    assert_eq!(text(&expanded, Role::Code), Some("ZZ"));
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 393.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_bower() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let bower = callsign.at_treatment(Treatment::new(bower::TREATMENT).unwrap());
    assert_eq!(bower.owner, callsign.owner);
    assert_eq!(bower.slot, callsign.slot);
    assert_eq!(bower.suffix, callsign.suffix);
    assert_eq!(bower.label, callsign.label);
    assert_eq!(
        bower.art.treatment,
        Treatment::new(bower::TREATMENT).unwrap()
    );
    let inputs = bower.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (2, 0, 2, 633_415_851)
    );
    assert_eq!(bower.art.hash, callsign.art.hash);
}

#[test]
fn the_tile_and_the_blossoms_are_fixed_across_activity() {
    // The tile registration, the petals and the label are the hash's; only a
    // working agent's expanded plate may swing its medallions, and a paused or
    // reduced-motion plate stands at the rest frame (PRD §53).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(bower::TREATMENT).unwrap();
    let plate = |window: &mut Harness| {
        window.focus(&owner);
        window.present(&owner);
        let commit = window
            .commit_for(&owner)
            .expect("a listed owner has an identity")
            .at_treatment(treatment);
        let inputs = commit.art.inputs.expect("the owner holds a dye");
        (
            commit.art,
            shape(inputs.form, inputs.cut, Density::Expanded),
            shape(inputs.form, inputs.cut, Density::Tab),
            (inputs.form, inputs.cut),
            window.claim().animates,
        )
    };
    window.agent = Some(AgentStatus::Working);
    let working = plate(&mut window);
    assert!(working.4, "a working agent's corner may move");
    window.agent = Some(AgentStatus::Idle);
    let idle = plate(&mut window);
    assert!(!idle.4, "an idle agent's corner animates nothing");
    assert_eq!(&working.0, &idle.0, "activity never redraws the art");
    assert_eq!(
        &working.3, &idle.3,
        "the forms are the hash's, not activity's"
    );
    assert_eq!(&working.1, &idle.1, "the tile's plate does not move");
    assert_eq!(&working.2, &idle.2, "the folded flower is fixed");
    // The paused medallions stand at phase zero, the Atlas rest frame.
    assert_eq!(bower::swing(false), 0.);
    assert_eq!(bower::swing_elapsed(false, 0.5), 0.);
    assert_eq!(bower::scene_swing(Density::Tab, true), 0.);
}

#[test]
fn bower_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(bower::TREATMENT).unwrap();
    let art = |window: &mut Harness| {
        window.focus(&owner);
        window.present(&owner);
        let commit = window
            .commit_for(&owner)
            .expect("a listed owner has an identity")
            .at_treatment(treatment);
        (commit.art, commit.slot, commit.suffix, commit.owner.clone())
    };
    let before = art(&mut window);
    assert!(before.0.inputs.is_some(), "the owner holds a dye");
    let inputs = before.0.inputs.expect("a dye");
    let plate = shape(inputs.form, inputs.cut, Density::Expanded);
    let folded = shape(inputs.form, inputs.cut, Density::Tab);
    // Save, reverse the list and restore: the map comes back as it was written.
    let saved = window.save();
    let reversed: Vec<allocator::SavedRecord> = saved.iter().rev().cloned().collect();
    window
        .restore(&reversed)
        .expect("a saved map restores in any order");
    assert_eq!(window.save(), saved, "the records come back canonical");
    // Reconnect on another boot and let the agent go idle: the art stands and
    // the paused corner animates nothing.
    window.connect("boot-2");
    window.agent = Some(AgentStatus::Idle);
    assert_eq!(art(&mut window), before);
    let paused = window.claim();
    assert!(!paused.animates, "an idle agent animates nothing");
    assert_eq!(bower::swing(paused.animates), 0.);
    // A theme change moves the words and nothing of the plate: `k = 27` is not
    // in the Atlas's nudge list, so the dark paper stands in both themes.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    for (name, reading) in [("dark", dark_reading), ("light", light_reading)] {
        assert_eq!(reading.mark, DYES[usize::from(inputs.dye)]);
        assert!(
            ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: the dye reads on the dark study"
        );
        assert!(
            luminance(reading.ground) < 0.32,
            "{name}: the study's paper is dark"
        );
    }
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "no theme nudge moves Bower's paper"
    );
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
    // A rename and a renumbered tab move the copy and nothing else: the art,
    // slot, code and owner are the fixture's own.
    window.rename(left, "agent-tubes nightlies");
    window.renumber("t0", 2);
    assert_eq!(art(&mut window), before);
    window.focus(&owner);
    window.present(&owner);
    let renamed = window
        .commit_for(&owner)
        .expect("the owner is listed")
        .at_treatment(treatment);
    assert_eq!(renamed.label.headline, "agent-tubes nightlies");
    assert_eq!(renamed.label.tab, Some(2));
    let placed = placed(&renamed, Density::Expanded);
    assert_eq!(text(&placed.display, Role::Ordinal), Some("#2"));
    let fitted = placed
        .display
        .project
        .as_deref()
        .expect("the renamed plate draws its project");
    assert!(
        advance(Role::Project, fitted, bower::PROJECT_SCALE * TEXT_SIZE)
            <= bower::PROJECT_MAX_WIDTH + 1e-3,
        "{fitted:?} left the Atlas name maximum"
    );
    // Removing the neighbour leaves the survivor's tile and blossoms untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the plate and its
    // edge, the label and its two borders, and for each of the 60 tiles and the
    // 2 medallions two leaves, the petals, a ringed centre and the `C = 2`
    // opening. A native frame and GPU cost measurement stays owed on #1384.
    assert_eq!(bower::TILES, 60);
    assert_eq!(bower::MEDALLION_XS.len(), 2);
    assert_eq!(bower::MAX_PRIMITIVES, 5 + 62 * 12);
    assert_eq!(bower::MAX_PRIMITIVES, 749);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = bower::primitive_count(form, cut, Density::Expanded);
            let tab = bower::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= bower::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= bower::MAX_PRIMITIVES, "{tab}");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, bower::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 2 (five petals) and C = 0 (a gold centre
    // with no opening): the plate, label and borders, then nine operations at
    // each of the 62 blooms.
    assert_eq!(
        bower::primitive_count(2, 0, Density::Expanded),
        5 + 62 * (4 + 5)
    );
    assert_eq!(bower::primitive_count(2, 0, Density::Tab), 1 + 5 + 1);
    // The `C = 2` opening adds one operation at every bloom and in the tab.
    assert_eq!(
        bower::primitive_count(2, 2, Density::Expanded),
        bower::primitive_count(2, 0, Density::Expanded) + 62
    );
    assert_eq!(bower::primitive_count(2, 2, Density::Tab), 1 + 5 + 1 + 1);
}
