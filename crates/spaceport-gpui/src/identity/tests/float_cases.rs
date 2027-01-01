// ABOUTME: Pins Float's QA-20 contract (PRD §56): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas volume study's own.
use super::*;

use super::float::{
    TEXT_SIZE, advance, float_identity, hue_of, placed, reading_of, roles, room, shape, text,
};
use crate::identity::float;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use palette::DYES;
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_floats() {
    let treatment = Treatment::new(float::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Theme, &theme);
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the pale stock, the dye, the second ink
        // and the study's deep, accent and companion stops.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            reading.contour,
            float::deep_ink(reading, ColorMode::Full, hue),
            float::accent_fill(reading, ColorMode::Full, hue),
            float::companion_fill(reading, ColorMode::Full, hue),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a dimple arrangement");
    assert_eq!(folded.len(), 20, "the folded tabs repeat an arrangement");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five dimple arrangements and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn float_grows_its_plate_at_two_hundred_percent_text() {
    // Float has no fixed band: a plate grown for larger text adds the content
    // height with the anchor's padding, as Phase Portrait does, and the canvas
    // keeps its own scale inside the grown plate (PRD §56, AX-02).
    let identity = float_identity("Sidebar rewrite");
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
    let content = measure::body_height(big * float::PROJECT_SCALE)
        + measure::body_height(big)
        + float::EXPANDED.gap;
    let expected = content + 2. * float::V_PAD;
    assert!(
        expected > float::EXPANDED.height,
        "the content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), float::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Float, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, float::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > float::TAB.height);
}

#[test]
fn the_corner_band_covers_the_float_plate_and_its_lens() {
    let style = Style::Float;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        float::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), float::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), float::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - float::EXPANDED.width,
        0.,
        float::EXPANDED.width,
        float::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The 40-unit lens and every glint stay inside the 346 × 92 plate.
    assert!(float::LENS_CENTRE.0 - float::LENS_OUTER_RADIUS >= 0.);
    assert!(float::LENS_CENTRE.0 + float::LENS_OUTER_RADIUS <= float::PLATE_WIDTH);
    assert!(float::LENS_CENTRE.1 - float::LENS_OUTER_RADIUS >= 0.);
    assert!(float::LENS_CENTRE.1 + float::LENS_OUTER_RADIUS <= float::PLATE_HEIGHT);
    for cut in 0..4u8 {
        let (x, y) = float::glint_centre(cut);
        assert!((0. ..=float::PLATE_WIDTH).contains(&x), "cut {cut}");
        assert!((0. ..=float::PLATE_HEIGHT).contains(&y), "cut {cut}");
        let (tx, ty) = float::tab_glint_centre(cut);
        assert!((0. ..=28.).contains(&tx), "tab cut {cut}");
        assert!((0. ..=28.).contains(&ty), "tab cut {cut}");
    }
    // Every dimple stays inside the plate's field, and the folded tab's inside
    // its 28-unit mini canvas.
    for form in 0..5u8 {
        for dimple in float::expanded_dimples(form) {
            assert!(
                dimple.centre.0 - dimple.radius >= 0.
                    && dimple.centre.0 + dimple.radius <= float::PLATE_WIDTH
            );
            assert!(
                dimple.centre.1 - dimple.radius >= 0.
                    && dimple.centre.1 + dimple.radius <= float::PLATE_HEIGHT
            );
        }
        for dimple in float::tab_dimples(form) {
            assert!(
                dimple.centre.0 - dimple.radius >= 0. && dimple.centre.0 + dimple.radius <= 28.
            );
            assert!(
                dimple.centre.1 - dimple.radius >= 0. && dimple.centre.1 + dimple.radius <= 28.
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
        tall > float::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_float_art_stays_on_the_physical_left_under_rtl() {
    let identity = float_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The plate's canvas is the plate inside its border in both directions, and
    // the tab's lens box leads from the physical left.
    assert_eq!(ltr.mask, float::art_box(ltr.rect));
    assert_eq!(rtl.mask, float::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + float::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + float::TAB.inset);
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_float_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no glass, dimple or bubble is drawn (H-06).
    let treatment = Treatment::new(float::TREATMENT).unwrap();
    let mut identity = float_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 346.);
    assert_eq!(expanded.rect.height(), 92.);
    // The plate is still measured; only its art goes.
    assert_eq!(expanded.mask, float::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its lens box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, float::tab_box(tab.rect, float::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(float::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 346.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_float() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let float = callsign.at_treatment(Treatment::new(float::TREATMENT).unwrap());
    assert_eq!(float.owner, callsign.owner);
    assert_eq!(float.slot, callsign.slot);
    assert_eq!(float.suffix, callsign.suffix);
    assert_eq!(float.label, callsign.label);
    assert_eq!(
        float.art.treatment,
        Treatment::new(float::TREATMENT).unwrap()
    );
    let inputs = float.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (1, 0, 1, 3_643_628_804)
    );
    assert_eq!(float.art.hash, callsign.art.hash);
}

#[test]
fn the_dimples_and_lens_are_fixed_across_activity() {
    // The plate's geometry, its dimples and its rims are the same while the
    // agent works and while it is idle; only a working agent's expanded plate
    // raises the bubbles, and its rest frame is the pinned t = 0 frame (PRD
    // §56).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(float::TREATMENT).unwrap();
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
    assert_eq!(&working.1, &idle.1, "the pinned dimples are fixed");
    assert_eq!(&working.2, &idle.2, "the folded dimples are fixed");
    // The bubbles stand at their rest frame where they may not move.
    assert_eq!(float::rise(false, Density::Expanded), 0.);
    assert_eq!(
        float::bubbles_at(float::rise(false, Density::Expanded)),
        float::bubbles_at(0.)
    );
}

#[test]
fn float_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(float::TREATMENT).unwrap();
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
    assert_eq!(float::rise(paused.animates, Density::Expanded), 0.);
    // A theme change moves the words and the 6.2% paper nudge, never the
    // geometry: k = 30 is in the Atlas nudge list, so the dark theme's paper is
    // blend(mix(#e6f4ff, dye, .18), black, .062) while the light theme's is the
    // undimmed paper.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dye = DYES[usize::from(inputs.dye)];
    assert_eq!(
        float::paper(dye, false),
        palette::blend(float::STUDY_PAPER, dye, 0.18)
    );
    assert_eq!(
        float::paper(dye, true),
        palette::blend(float::paper(dye, false), 0x000000, 0.062)
    );
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_ne!(
        dark_reading.ground, light_reading.ground,
        "the k = 30 theme nudge moves the paper"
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
    // Removing the neighbour leaves the survivor's dimples untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}
