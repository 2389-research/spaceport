// ABOUTME: Pins Cassette's QA-20 contract (PRD §40): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use super::cassette::{
    TEXT_SIZE, advance, cassette_identity, placed, reading_of, roles, room, shape, text,
};
use crate::identity::cassette;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_cassettes() {
    let treatment = Treatment::new(cassette::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate itself: the tooth counts, hubs, rims, bars and lamp lit.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the pale stock, the dye, the second ink,
        // the deep and light inks.
        let theme = Theme::builtin("Default").expect("the default theme");
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            reading.contour,
            cassette::deep(reading),
            cassette::light(reading),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a reel pair");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a reel");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five tooth counts and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn cassette_grows_its_plate_at_two_hundred_percent_text() {
    // Cassette has no fixed band: a plate grown for larger text adds the
    // content height with the anchor's padding, as Callsign does, and the
    // canvas stretches with the plate (PRD §40, AX-02).
    let identity = cassette_identity("Sidebar rewrite");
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
    let content = measure::body_height(big * cassette::PROJECT_SCALE)
        + measure::body_height(big)
        + cassette::EXPANDED.gap;
    let expected = content + 2. * cassette::V_PAD;
    assert!(
        expected > cassette::EXPANDED.height,
        "the content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), cassette::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Cassette, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, cassette::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > cassette::TAB.height);
}

#[test]
fn the_corner_band_covers_the_cassette_plate_and_its_reels() {
    let style = Style::Cassette;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        cassette::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), cassette::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), cassette::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - cassette::EXPANDED.width,
        0.,
        cassette::EXPANDED.width,
        cassette::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The reels' outer discs sit inside the window strip and the plate's
    // height, whichever form and cut.
    let ux = cassette::PLATE_WIDTH / cassette::CANVAS_WIDTH;
    let uy = cassette::PLATE_HEIGHT / cassette::CANVAS_HEIGHT;
    for form in 0..5u8 {
        for index in 0..2 {
            let (x, y) = cassette::reel_centre(index);
            let outer = cassette::REEL_OUTER;
            assert!(
                ((x - outer) * ux) >= cassette::TEXT_LEAD,
                "form {form}: reel {index}"
            );
            assert!(((x + outer) * ux) <= cassette::PLATE_WIDTH, "form {form}");
            assert!(((y - outer) * uy) >= 0., "form {form}");
            assert!(((y + outer) * uy) <= cassette::PLATE_HEIGHT, "form {form}");
        }
    }
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > cassette::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_cassette_art_stays_on_the_physical_left_under_rtl() {
    let identity = cassette_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The reels' canvas is the plate inside its border in both directions, and
    // the tab's reel box leads from the physical left.
    assert_eq!(ltr.mask, cassette::art_box(ltr.rect));
    assert_eq!(rtl.mask, cassette::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + cassette::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + cassette::TAB.inset);
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_cassette_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no reels, stripes or lamps are drawn (H-06).
    let treatment = Treatment::new(cassette::TREATMENT).unwrap();
    let mut identity = cassette_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.height(), 114.);
    // The plate is still measured; only its reels go.
    assert_eq!(expanded.mask, cassette::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its reel box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, cassette::tab_box(tab.rect, cassette::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(cassette::TREATMENT).unwrap();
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
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_cassette() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let tape = callsign.at_treatment(Treatment::new(cassette::TREATMENT).unwrap());
    assert_eq!(tape.owner, callsign.owner);
    assert_eq!(tape.slot, callsign.slot);
    assert_eq!(tape.suffix, callsign.suffix);
    assert_eq!(tape.label, callsign.label);
    assert_eq!(
        tape.art.treatment,
        Treatment::new(cassette::TREATMENT).unwrap()
    );
    let inputs = tape.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (2, 0, 2, 3_035_419_152)
    );
    assert_eq!(tape.art.hash, callsign.art.hash);
}

#[test]
fn the_teeth_are_fixed_across_activity() {
    // The plate's geometry, hubs and folded reel are the same while the agent
    // works and while it is idle; only a working agent's expanded plate may
    // turn its teeth, and a paused or reduced-motion plate stands at phase
    // zero (PRD §40).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(cassette::TREATMENT).unwrap();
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
    assert_eq!(
        &working.1, &idle.1,
        "the pinned phase-zero plate geometry is fixed"
    );
    assert_eq!(&working.2, &idle.2, "the folded reel is fixed");
    // The frozen teeth stand at the rest frame.
    assert_eq!(cassette::phase(false), 0.);
    assert_eq!(cassette::phase_at(0.), 0.);
}

#[test]
fn cassette_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(cassette::TREATMENT).unwrap();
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
    assert_eq!(cassette::phase(paused.animates), 0.);
    // A theme change moves the words and never the geometry or the stock: the
    // pale plate and the dye's inks are the same in both themes while the
    // theme's own text colour answers each one.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the pale stock does not follow the theme"
    );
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
    // Removing the neighbour leaves the survivor's reels untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the window strip,
    // two stripes, two windows and nine lamps, plus per reel the outer disc's
    // fill and stroke (2), the face, the hub hole, up to eight teeth, the
    // reinforced rim, the hub and either the hub rim or the bar. A native frame
    // and GPU cost measurement stays owed on #1384.
    assert_eq!(cassette::LAMPS, 9);
    assert_eq!(cassette::MAX_PRIMITIVES, 44);
    assert_eq!(
        cassette::MAX_PRIMITIVES,
        1 + 2 + 2 + 9 + 2 * (2 + 1 + 1 + 8 + 1 + 1 + 1),
        "the sheet's strip, stripes, windows, lamps and two reels"
    );
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = cassette::primitive_count(form, cut, Density::Expanded);
            let tab = cassette::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= cassette::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= cassette::MAX_PRIMITIVES, "{tab}");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, cassette::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 2 (four teeth, no rim), C = 0 (no rim
    // or bar): 14 fixed operations plus two reels of nine each.
    assert_eq!(
        cassette::primitive_count(2, 0, Density::Expanded),
        14 + 2 * (2 + 1 + 1 + 4 + 1)
    );
    assert_eq!(cassette::primitive_count(2, 0, Density::Tab), 3 + 4);
}
