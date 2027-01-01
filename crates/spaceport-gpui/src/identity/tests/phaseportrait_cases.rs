// ABOUTME: Pins Phase Portrait's QA-20 contract (PRD §50): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas volume study's own.
use super::*;

use super::phaseportrait::{
    TEXT_SIZE, advance, phaseportrait_identity, placed, reading_of, roles, room, shape, text,
};
use crate::identity::phaseportrait;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use palette::DYES;
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_phaseportraits() {
    let treatment = Treatment::new(phaseportrait::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = phaseportrait::hue(Tint::Theme, &theme);
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate itself: the frequency pair's 401-point curve and the
        // amplitudes and phase the cut sets.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the dark stock, the dye, the second ink
        // and the study's ink and dyed accent.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            reading.contour,
            phaseportrait::ink(reading, ColorMode::Full, hue),
            phaseportrait::dye_ink(reading, ColorMode::Full, hue),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a curve");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a curve");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five frequency pairs and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn phaseportrait_grows_its_plate_at_two_hundred_percent_text() {
    // Phase Portrait has no fixed band: a plate grown for larger text adds the
    // content height with the anchor's padding, as Flyback does, and the canvas
    // keeps its own scale inside the grown plate (PRD §50, AX-02).
    let identity = phaseportrait_identity("Sidebar rewrite");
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
    let content = measure::body_height(big * phaseportrait::PROJECT_SCALE)
        + measure::body_height(big)
        + phaseportrait::EXPANDED.gap;
    let expected = content + 2. * phaseportrait::V_PAD;
    assert!(
        expected > phaseportrait::EXPANDED.height,
        "the content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), phaseportrait::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::PhasePortrait, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, phaseportrait::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > phaseportrait::TAB.height);
}

#[test]
fn the_corner_band_covers_the_phaseportrait_plate_and_its_scope() {
    let style = Style::PhasePortrait;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        phaseportrait::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), phaseportrait::EXPANDED.width + measure::INSET);
    assert_eq!(
        band.height(),
        phaseportrait::EXPANDED.height + measure::INSET
    );
    let anchored = Rect::new(
        band.right - measure::INSET - phaseportrait::EXPANDED.width,
        0.,
        phaseportrait::EXPANDED.width,
        phaseportrait::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The scope sits inside the plate and clear of the text column.
    let ux = phaseportrait::PLATE_WIDTH / phaseportrait::CANVAS_WIDTH;
    let uy = phaseportrait::PLATE_HEIGHT / phaseportrait::CANVAS_HEIGHT;
    let right = (phaseportrait::SCOPE.0 + phaseportrait::SCOPE.2) * ux;
    assert!(right <= phaseportrait::TEXT_LEAD, "{right}");
    let top = phaseportrait::SCOPE.1 * uy;
    let bottom = (phaseportrait::SCOPE.1 + phaseportrait::SCOPE.3) * uy;
    assert!(top >= 0., "{top}");
    assert!(bottom <= phaseportrait::PLATE_HEIGHT, "{bottom}");
    // Every curve point and every moving disc stays inside the scope.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for (x, y) in phaseportrait::curve(form, cut) {
                assert!((8. ..=127.).contains(&x), "form {form} cut {cut}: x {x}");
                assert!((7. ..=101.).contains(&y), "form {form} cut {cut}: y {y}");
                let margin = phaseportrait::HEAD_RADIUS;
                assert!(
                    x - margin >= phaseportrait::SCOPE.0,
                    "form {form} cut {cut}"
                );
                assert!(
                    x + margin <= phaseportrait::SCOPE.0 + phaseportrait::SCOPE.2,
                    "form {form} cut {cut}"
                );
                assert!(
                    y - margin >= phaseportrait::SCOPE.1,
                    "form {form} cut {cut}"
                );
                assert!(
                    y + margin <= phaseportrait::SCOPE.1 + phaseportrait::SCOPE.3,
                    "form {form} cut {cut}"
                );
            }
        }
    }
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > phaseportrait::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_phaseportrait_art_stays_on_the_physical_left_under_rtl() {
    let identity = phaseportrait_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The scope's canvas is the plate inside its border in both directions,
    // and the tab's scope box leads from the physical left.
    assert_eq!(ltr.mask, phaseportrait::art_box(ltr.rect));
    assert_eq!(rtl.mask, phaseportrait::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + phaseportrait::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(
        rtl_tab.mask.left,
        rtl_tab.rect.left + phaseportrait::TAB.inset
    );
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_phaseportrait_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no scope, graticule or curve is drawn (H-06).
    let treatment = Treatment::new(phaseportrait::TREATMENT).unwrap();
    let mut identity = phaseportrait_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 386.);
    assert_eq!(expanded.rect.height(), 108.);
    // The plate is still measured; only its scope goes.
    assert_eq!(expanded.mask, phaseportrait::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its scope box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(
        tab.mask,
        phaseportrait::tab_box(tab.rect, phaseportrait::TAB)
    );
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(phaseportrait::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 386.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_phaseportrait() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let portrait = callsign.at_treatment(Treatment::new(phaseportrait::TREATMENT).unwrap());
    assert_eq!(portrait.owner, callsign.owner);
    assert_eq!(portrait.slot, callsign.slot);
    assert_eq!(portrait.suffix, callsign.suffix);
    assert_eq!(portrait.label, callsign.label);
    assert_eq!(
        portrait.art.treatment,
        Treatment::new(phaseportrait::TREATMENT).unwrap()
    );
    let inputs = portrait.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (3, 0, 3, 2_323_569_432)
    );
    assert_eq!(portrait.art.hash, callsign.art.hash);
}

#[test]
fn the_scope_and_curve_are_fixed_across_activity() {
    // The plate's geometry, curve and folded rim are the same while the agent
    // works and while it is idle; only a working agent's expanded plate moves
    // the bright point, and its rest frame is the pinned phase-zero frame
    // (PRD §50).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(phaseportrait::TREATMENT).unwrap();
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
    assert_eq!(&working.1, &idle.1, "the pinned rest-frame curve is fixed");
    assert_eq!(&working.2, &idle.2, "the folded curve is fixed");
    // The moving point stands at phase zero where it may not move.
    assert_eq!(phaseportrait::phase(false, Density::Expanded), 0.);
    assert_eq!(phaseportrait::phase_at(0.), 0.);
}

#[test]
fn phaseportrait_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(phaseportrait::TREATMENT).unwrap();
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
    assert_eq!(phaseportrait::phase(paused.animates, Density::Expanded), 0.);
    // A theme change moves the stock's nudge and the words, and never the
    // geometry: the dark theme mixes the study's paper 6.2% toward white while
    // the dye's inks stay put and each theme's text answers its own theme.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dye = DYES[usize::from(inputs.dye)];
    assert_eq!(
        phaseportrait::paper(dye, true),
        palette::blend(phaseportrait::paper(dye, false), 0xffffff, 0.062)
    );
    assert_ne!(
        phaseportrait::paper(dye, true),
        phaseportrait::paper(dye, false),
        "the k = 24 theme nudge applies"
    );
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(dark_reading.mark, light_reading.mark);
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
    // Removing the neighbour leaves the survivor's scope untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}
