// ABOUTME: Pins Gold Seam's QA-20 contract (PRD §54): the twenty fixtures, 200% text, overflow, exhaustion and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the kintsugi plate's own.
use super::*;

use super::goldseam::{
    TEXT_SIZE, advance, goldseam_identity, placed, reading_of, roles, room, shape_at, text,
};
use crate::identity::goldseam;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_gold_seams() {
    let treatment = Treatment::new(goldseam::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate's full geometry: the 63 speckles, the repairs and the
        // boundary seams, all drawn from the fixture's own detail seed.
        plates.insert(shape_at(
            inputs.form,
            inputs.cut,
            inputs.detail,
            Density::Expanded,
            0.,
        ));
        folded.insert(shape_at(
            inputs.form,
            inputs.cut,
            inputs.detail,
            Density::Tab,
            0.,
        ));
        // The plate's own pigments: the dark dyed stock, the dye, the held
        // repair accent and the held light ink.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        let hue = super::goldseam::hue_of(Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            goldseam::repair_ink(reading, ColorMode::Full, hue),
            goldseam::light_ink(reading, ColorMode::Full, hue),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a kintsugi plate");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a design");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn gold_seam_grows_its_plate_at_two_hundred_percent_text() {
    let identity = goldseam_identity("Sidebar rewrite");
    assert_eq!(
        measure::expanded_height(Style::GoldSeam, TEXT_SIZE),
        goldseam::EXPANDED.height
    );
    let big = TEXT_SIZE * 2.;
    let inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let placement = place(&identity, &inputs).expect("the grown plate still fits");
    let content = goldseam::host_size(big) + big * goldseam::PROJECT_SCALE + goldseam::EXPANDED.gap;
    let expected = content + 2. * goldseam::V_PAD;
    assert!(
        expected > goldseam::EXPANDED.height,
        "the 200% content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), goldseam::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::GoldSeam, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, goldseam::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > goldseam::TAB.height);
}

#[test]
fn the_corner_band_covers_the_goldseam_plate_and_keeps_the_clip_inside() {
    let style = Style::GoldSeam;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        goldseam::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), goldseam::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), goldseam::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - goldseam::EXPANDED.width,
        0.,
        goldseam::EXPANDED.width,
        goldseam::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // Every point of the clipped outline stays inside the 368 × 104 plate.
    for (x, y) in goldseam::plate_outline(goldseam::PLATE_WIDTH, goldseam::PLATE_HEIGHT) {
        assert!(
            (0. ..=goldseam::PLATE_WIDTH).contains(&x)
                && (0. ..=goldseam::PLATE_HEIGHT).contains(&y),
            "({x}, {y}) leaves the plate"
        );
    }
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > goldseam::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_goldseam_art_stays_on_the_physical_left_under_rtl() {
    let identity = goldseam_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
        },
    )
    .expect("fits");
    // The clipped plate is the whole measured plate in both directions, and
    // the tab's 26 px art box leads from the physical left.
    assert_eq!(ltr.mask, goldseam::art_box(ltr.rect));
    assert_eq!(rtl.mask, goldseam::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + goldseam::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + goldseam::TAB.inset);
    assert_eq!(rtl_tab.display.line, tab.display.line);
    assert_eq!(
        roles(&rtl.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn an_exhausted_workspace_keeps_the_goldseam_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no speckles, repairs or glint are drawn (H-06).
    let treatment = Treatment::new(goldseam::TREATMENT).unwrap();
    let mut identity = goldseam_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 368.);
    assert_eq!(expanded.rect.height(), 104.);
    assert_eq!(expanded.mask, goldseam::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, goldseam::tab_box(tab.rect, goldseam::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(goldseam::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 368.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_gold_seam() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let kintsugi = callsign.at_treatment(Treatment::new(goldseam::TREATMENT).unwrap());
    assert_eq!(kintsugi.owner, callsign.owner);
    assert_eq!(kintsugi.slot, callsign.slot);
    assert_eq!(kintsugi.suffix, callsign.suffix);
    assert_eq!(kintsugi.label, callsign.label);
    assert_eq!(
        kintsugi.art.treatment,
        Treatment::new(goldseam::TREATMENT).unwrap()
    );
    let inputs = kintsugi.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (3, 0, 3, 3_333_647_044)
    );
    assert_eq!(kintsugi.art.hash, callsign.art.hash);
}

#[test]
fn the_repair_network_is_fixed_across_activity_and_only_the_glint_moves() {
    // The speckles, the repairs and the folded tab are the same while the
    // agent works and while it is idle; only a working agent's expanded plate
    // may move its glint, and a paused or reduced-motion plate stands at
    // t = 0 (PRD §54).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(goldseam::TREATMENT).unwrap();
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
            shape_at(
                inputs.form,
                inputs.cut,
                inputs.detail,
                Density::Expanded,
                0.,
            ),
            shape_at(inputs.form, inputs.cut, inputs.detail, Density::Tab, 0.),
            window.claim().animates,
        )
    };
    window.agent = Some(AgentStatus::Working);
    let working = plate(&mut window);
    assert!(working.3, "a working agent's corner may move");
    window.agent = Some(AgentStatus::Idle);
    let idle = plate(&mut window);
    assert!(!idle.3, "an idle agent's corner animates nothing");
    assert_eq!(&working.0, &idle.0, "activity never redraws the art");
    assert_eq!(
        &working.1, &idle.1,
        "the pinned rest-frame plate geometry is fixed"
    );
    assert_eq!(&working.2, &idle.2, "the folded tab is fixed");
    assert_eq!(goldseam::clock(false, Density::Expanded), 0.);
    assert_eq!(goldseam::clock(true, Density::Tab), 0.);
    // Only the glint's centre sits at the end of the expanded signature: the
    // network is the same at another elapsed time, and the folded tab never
    // reads a clock.
    let rest = shape_at(3, 0, 3_333_647_044, Density::Expanded, 0.);
    let moved = shape_at(3, 0, 3_333_647_044, Density::Expanded, 1.2);
    let glint = 2;
    assert_eq!(
        rest[..rest.len() - glint],
        moved[..moved.len() - glint],
        "the speckles and repairs stay in place"
    );
    assert_ne!(rest, moved, "the glint moves");
    assert_eq!(
        shape_at(3, 0, 3_333_647_044, Density::Tab, 0.),
        shape_at(3, 0, 3_333_647_044, Density::Tab, 1.2),
        "the folded tab never reads the clock"
    );
}

#[test]
fn gold_seam_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(goldseam::TREATMENT).unwrap();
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
    let plate = shape_at(
        inputs.form,
        inputs.cut,
        inputs.detail,
        Density::Expanded,
        0.,
    );
    let folded = shape_at(inputs.form, inputs.cut, inputs.detail, Density::Tab, 0.);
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
    assert_eq!(
        goldseam::clock(paused.animates, Density::Expanded),
        0.,
        "the paused plate stands at t = 0"
    );
    // A theme change moves the words and never the geometry or the paper: the
    // dark study is the same in both themes while the theme's own text colour
    // answers each one.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the dark dyed stock does not follow the theme"
    );
    assert_eq!(dark_reading.mark, light_reading.mark);
    let hue = super::goldseam::hue_of(Tint::Theme, &dark);
    let light_hue = super::goldseam::hue_of(Tint::Theme, &light);
    assert_eq!(
        goldseam::repair_ink(dark_reading, ColorMode::Full, hue),
        goldseam::repair_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_eq!(
        goldseam::light_ink(dark_reading, ColorMode::Full, hue),
        goldseam::light_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
    assert_eq!(
        shape_at(
            inputs.form,
            inputs.cut,
            inputs.detail,
            Density::Expanded,
            0.
        ),
        plate
    );
    assert_eq!(
        shape_at(inputs.form, inputs.cut, inputs.detail, Density::Tab, 0.),
        folded
    );
}

#[test]
fn a_rename_a_renumber_and_a_departure_leave_the_kintsugi_plate_alone() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(goldseam::TREATMENT).unwrap();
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
    let inputs = before.0.inputs.expect("the owner holds a dye");
    let plate = shape_at(
        inputs.form,
        inputs.cut,
        inputs.detail,
        Density::Expanded,
        0.,
    );
    let folded = shape_at(inputs.form, inputs.cut, inputs.detail, Density::Tab, 0.);
    // A rename and a renumbered tab move the copy and nothing else: the art,
    // slot, code and owner are the fixture's own.
    window.rename(left, "agent-tubes nightlies and verification sweep");
    window.renumber("t0", 2);
    assert_eq!(art(&mut window), before);
    window.focus(&owner);
    window.present(&owner);
    let renamed = window
        .commit_for(&owner)
        .expect("the owner is listed")
        .at_treatment(treatment);
    assert_eq!(
        renamed.label.headline,
        "agent-tubes nightlies and verification sweep"
    );
    assert_eq!(renamed.label.tab, Some(2));
    let placed = placed(&renamed, Density::Expanded);
    assert_eq!(text(&placed.display, Role::Ordinal), Some("#2"));
    let fitted = placed
        .display
        .project
        .as_deref()
        .expect("the renamed plate draws its project");
    assert!(fitted.starts_with("agent-"), "{fitted:?}");
    assert!(fitted.contains(spaceport_truncate::ELLIPSIS), "{fitted:?}");
    // Removing the neighbour leaves the survivor's kintsugi plate untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(
        shape_at(
            inputs.form,
            inputs.cut,
            inputs.detail,
            Density::Expanded,
            0.
        ),
        plate
    );
    assert_eq!(
        shape_at(inputs.form, inputs.cut, inputs.detail, Density::Tab, 0.),
        folded
    );
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the 63 glaze
    // speckles, the `F + 2` main repairs' sixteen leaves each, the three
    // boundary repairs' 32, 16 and 8 leaves, and the glint's twelve discs; the
    // folded tab paints its `F + 2` cracks. A native frame and GPU cost
    // measurement stays owed on #1384.
    let leaves: usize = goldseam::BOUNDARY
        .iter()
        .map(|boundary| 1_usize << boundary.level)
        .sum();
    assert_eq!(goldseam::BOUNDARY_LEAVES, leaves);
    let expected = goldseam::GLAZE_COUNT
        + (goldseam::BRANCH_BASE + usize::from(goldseam::FORM_LAST)) * goldseam::REPAIR_LEAVES
        + leaves
        + goldseam::GLINT_RINGS;
    assert_eq!(goldseam::MAX_PRIMITIVES, expected);
    assert_eq!(goldseam::MAX_PRIMITIVES, 227);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = goldseam::primitive_count(form, cut, Density::Expanded);
            let tab = goldseam::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= goldseam::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= goldseam::MAX_PRIMITIVES, "{tab}");
            assert_eq!(
                expanded,
                goldseam::GLAZE_COUNT
                    + (usize::from(form) + goldseam::BRANCH_BASE) * goldseam::REPAIR_LEAVES
                    + leaves
                    + goldseam::GLINT_RINGS
            );
            assert_eq!(tab, usize::from(form) + goldseam::BRANCH_BASE);
            most = most.max(expanded);
        }
    }
    assert_eq!(most, goldseam::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 3, C = 0 paints its five main repairs
    // and the folded tab's five cracks.
    assert_eq!(goldseam::primitive_count(3, 0, Density::Expanded), 211);
    assert_eq!(goldseam::primitive_count(3, 0, Density::Tab), 5);
    assert_eq!(goldseam::primitive_count(4, 3, Density::Expanded), 227);
    assert_eq!(goldseam::primitive_count(4, 3, Density::Tab), 6);
}
