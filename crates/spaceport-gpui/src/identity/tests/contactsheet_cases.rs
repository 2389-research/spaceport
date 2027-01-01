// ABOUTME: Pins Contact Sheet's QA-20 contract (PRD §48): the twenty fixtures, growth, overflow, exhaustion and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use super::contactsheet::{
    TEXT_SIZE, advance, contactsheet_identity, placed, reading_of, roles, room, shape, text,
};
use crate::identity::contactsheet;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_contact_sheets() {
    let treatment = Treatment::new(contactsheet::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate itself: the sun, the terrain bands and the trees.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the dark film stock, the ink, the warm
        // accent, the blue companion and the terrain inks.
        let theme = Theme::builtin("Default").expect("the default theme");
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            contactsheet::accent_ink(reading, ColorMode::Full, 0),
            contactsheet::companion_ink(reading, ColorMode::Full, 0),
            contactsheet::terrain_ink(reading, 0, ColorMode::Full, 0),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a landscape");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a landscape");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five sun forms and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn contactsheet_grows_its_plate_at_two_hundred_percent_text() {
    // Contact Sheet has no fixed band: a plate grown for larger text adds the
    // content height with the anchor's padding, as Callsign does, and the
    // canvas centres the film plate inside it (PRD §48, AX-02).
    let identity = contactsheet_identity("Sidebar rewrite");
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
    let content = measure::body_height(big * contactsheet::PROJECT_SCALE)
        + measure::body_height(big)
        + contactsheet::EXPANDED.gap;
    let expected = content + 2. * contactsheet::V_PAD;
    assert!(
        expected > contactsheet::EXPANDED.height,
        "the content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), contactsheet::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::ContactSheet, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, contactsheet::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > contactsheet::TAB.height);
}

#[test]
fn the_corner_band_covers_the_contactsheet_plate_and_its_aperture() {
    let style = Style::ContactSheet;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        contactsheet::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), contactsheet::EXPANDED.width + measure::INSET);
    assert_eq!(
        band.height(),
        contactsheet::EXPANDED.height + measure::INSET
    );
    let anchored = Rect::new(
        band.right - measure::INSET - contactsheet::EXPANDED.width,
        0.,
        contactsheet::EXPANDED.width,
        contactsheet::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The aperture stays left of the text lead, and even the furthest sun
    // centre (F = 4, C = 3) clears the column.
    let aperture_right = contactsheet::APERTURE.0 + contactsheet::APERTURE.2;
    assert!(aperture_right <= contactsheet::TEXT_LEAD);
    for form in 0..5u8 {
        let (x, _) = contactsheet::sun_centre(form, 3);
        assert!(
            x + contactsheet::sun_radius(form, 3) <= contactsheet::TEXT_LEAD,
            "form {form}: the sun crosses the text lead"
        );
    }
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > contactsheet::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_contactsheet_art_stays_on_the_physical_left_under_rtl() {
    let identity = contactsheet_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The film canvas is the plate inside its border in both directions, and
    // the tab's landscape box leads from the physical left.
    assert_eq!(ltr.mask, contactsheet::art_box(ltr.rect));
    assert_eq!(rtl.mask, contactsheet::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + contactsheet::TAB.inset);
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
        rtl_tab.rect.left + contactsheet::TAB.inset
    );
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_contactsheet_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no film stock, aperture or landscape is drawn (H-06).
    let treatment = Treatment::new(contactsheet::TREATMENT).unwrap();
    let mut identity = contactsheet_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 387.);
    assert_eq!(expanded.rect.height(), 109.);
    // The plate is still measured; only its art goes.
    assert_eq!(expanded.mask, contactsheet::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its landscape box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, contactsheet::tab_box(tab.rect, contactsheet::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(contactsheet::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 387.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_contactsheet() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let film = callsign.at_treatment(Treatment::new(contactsheet::TREATMENT).unwrap());
    assert_eq!(film.owner, callsign.owner);
    assert_eq!(film.slot, callsign.slot);
    assert_eq!(film.suffix, callsign.suffix);
    assert_eq!(film.label, callsign.label);
    assert_eq!(
        film.art.treatment,
        Treatment::new(contactsheet::TREATMENT).unwrap()
    );
    let inputs = film.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (2, 0, 2, 2_390_451_419)
    );
    assert_eq!(film.art.hash, callsign.art.hash);
}

#[test]
fn the_glint_and_grain_are_fixed_across_activity() {
    // The film plate's geometry and grain are the same while the agent works
    // and while it is idle; only a working agent's expanded plate may sweep
    // its glint, and a paused plate draws none (PRD §48).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(contactsheet::TREATMENT).unwrap();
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
            contactsheet::grain(inputs.detail),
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
    assert_eq!(&working.1, &idle.1, "the plate's landscape is fixed");
    assert_eq!(&working.2, &idle.2, "the folded landscape is fixed");
    assert_eq!(&working.3, &idle.3, "the grain particles are fixed");
    // A paused frame draws no glint and keeps the sun and foreground scene.
    assert!(contactsheet::glint(false, Density::Expanded).is_none());
    assert!(!contactsheet::grain(idle.0.inputs.expect("a dye").detail).is_empty());
    assert_eq!(contactsheet::sun_radius(2, 0), 9.);
}

#[test]
fn contactsheet_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(contactsheet::TREATMENT).unwrap();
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
    assert!(contactsheet::glint(paused.animates, Density::Expanded).is_none());
    // A theme change moves the words and never the geometry or the dark film
    // stock: both themes keep `#211e20` with 28% of the dye and the same
    // landscape shapes.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the film stock is fixed in both themes"
    );
    assert_eq!(dark_reading.mark, palette::DYES[usize::from(inputs.dye)]);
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
    // Removing the neighbour leaves the survivor's landscape untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}
