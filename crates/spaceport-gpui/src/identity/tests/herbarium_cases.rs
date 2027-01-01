// ABOUTME: Pins Herbarium's QA-20 contract (PRD §51): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas volume study's own.
use super::*;

use super::herbarium::{
    TEXT_SIZE, advance, herbarium_identity, placed, reading_of, roles, room, shape, text,
};
use crate::identity::herbarium;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use palette::DYES;
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_herbariums() {
    let treatment = Treatment::new(herbarium::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = herbarium::hue(Tint::Theme, &theme);
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate itself: the stem count, the frond width and every leaf
        // polygon of the expanded fan and the folded stems.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the dark stock, the dye, the second ink
        // and the study's ink and dyed accent.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            reading.contour,
            herbarium::ink(reading, ColorMode::Full, hue),
            herbarium::dye_ink(reading, ColorMode::Full, hue),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a fan");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a stem set");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five stem counts and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn herbarium_grows_its_plate_at_two_hundred_percent_text() {
    // Herbarium has no fixed band: a plate grown for larger text adds the
    // content height with the anchor's padding, as Phase Portrait does, and the
    // canvas keeps its own scale inside the grown plate (PRD §51, AX-02).
    let identity = herbarium_identity("Sidebar rewrite");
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
    let content = measure::body_height(big * herbarium::PROJECT_SCALE)
        + measure::body_height(big)
        + herbarium::EXPANDED.gap;
    let expected = content + 2. * herbarium::V_PAD;
    assert!(
        expected > herbarium::EXPANDED.height,
        "the content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), herbarium::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Herbarium, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, herbarium::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > herbarium::TAB.height);
}

#[test]
fn the_corner_band_covers_the_herbarium_plate_and_its_fan() {
    let style = Style::Herbarium;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        herbarium::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), herbarium::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), herbarium::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - herbarium::EXPANDED.width,
        0.,
        herbarium::EXPANDED.width,
        herbarium::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The fan grows from below the plate's lower edge, its roots clear of the
    // text column, and its high leaves and outer fronds are clipped by the
    // plate.
    let ux = herbarium::PLATE_WIDTH / herbarium::CANVAS_WIDTH;
    let uy = herbarium::PLATE_HEIGHT / herbarium::CANVAS_HEIGHT;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let mut visible = 0_usize;
            for stem in 0..herbarium::stem_count(form) {
                let origin = herbarium::stem_origin(form, stem);
                assert!(
                    origin.1 * uy > herbarium::PLATE_HEIGHT,
                    "root below the edge"
                );
                assert!(
                    origin.0 * ux >= herbarium::TEXT_LEAD + herbarium::NAME_MAX,
                    "root clear of the text column: {}",
                    origin.0
                );
                for node in herbarium::nodes(form, cut) {
                    for side in [-1_i8, 1] {
                        for (x, y) in herbarium::leaf_polygon(form, cut, stem, node, side) {
                            if (0. ..=herbarium::PLATE_WIDTH).contains(&(x * ux))
                                && (0. ..=herbarium::PLATE_HEIGHT).contains(&(y * uy))
                            {
                                visible += 1;
                            }
                        }
                    }
                }
            }
            assert!(
                visible > 0,
                "form {form} cut {cut}: no frond reaches the plate"
            );
        }
    }
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > herbarium::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_herbarium_art_stays_on_the_physical_left_under_rtl() {
    let identity = herbarium_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The fan's canvas is the plate inside its border in both directions, and
    // the tab's mini box leads from the physical left.
    assert_eq!(ltr.mask, herbarium::art_box(ltr.rect));
    assert_eq!(rtl.mask, herbarium::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + herbarium::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + herbarium::TAB.inset);
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_herbarium_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no dust, fan or sprig is drawn (H-06).
    let treatment = Treatment::new(herbarium::TREATMENT).unwrap();
    let mut identity = herbarium_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 374.);
    assert_eq!(expanded.rect.height(), 114.);
    // The plate is still measured; only its fan goes.
    assert_eq!(expanded.mask, herbarium::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its mini box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, herbarium::tab_box(tab.rect, herbarium::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(herbarium::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 374.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_herbarium() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let herbarium = callsign.at_treatment(Treatment::new(herbarium::TREATMENT).unwrap());
    assert_eq!(herbarium.owner, callsign.owner);
    assert_eq!(herbarium.slot, callsign.slot);
    assert_eq!(herbarium.suffix, callsign.suffix);
    assert_eq!(herbarium.label, callsign.label);
    assert_eq!(
        herbarium.art.treatment,
        Treatment::new(herbarium::TREATMENT).unwrap()
    );
    let inputs = herbarium.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (3, 0, 3, 1_438_874_380)
    );
    assert_eq!(herbarium.art.hash, callsign.art.hash);
}

#[test]
fn the_fan_and_sprig_are_fixed_across_activity() {
    // The plate's geometry, fan and folded stems are the same while the agent
    // works and while it is idle; only a working agent's expanded plate may
    // sway the sprig, and its rest frame is the pinned base angle (PRD §51).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(herbarium::TREATMENT).unwrap();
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
    assert_eq!(&working.1, &idle.1, "the pinned fan is fixed");
    assert_eq!(&working.2, &idle.2, "the folded stems are fixed");
    // The sprig stands at its rest angle where it may not move.
    assert_eq!(herbarium::sprig(false, Density::Expanded), -1.45);
    assert_eq!(herbarium::sprig_sway(0.), 0.);
}

#[test]
fn herbarium_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(herbarium::TREATMENT).unwrap();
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
    assert_eq!(herbarium::sprig(paused.animates, Density::Expanded), -1.45);
    // A theme change moves the words and never the geometry: the study's stock
    // takes no theme nudge, while each theme's words answer its own theme.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dye = DYES[usize::from(inputs.dye)];
    assert_eq!(
        herbarium::paper(dye),
        palette::blend(herbarium::STUDY_PAPER, dye, 0.28)
    );
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(dark_reading.mark, light_reading.mark);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the study is not in the Atlas's theme-nudge list"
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
    assert!(fitted.starts_with("agent-"), "{fitted:?}");
    assert!(fitted.contains(spaceport_truncate::ELLIPSIS), "{fitted:?}");
    // Removing the neighbour leaves the survivor's fan untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}
