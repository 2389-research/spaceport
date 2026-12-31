// ABOUTME: Pins Rose Window's QA-20 contract (PRD §39): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use super::rosewindow::{
    TEXT_SIZE, advance, placed, reading_of, roles, room, rosewindow_identity, shape, text,
};
use crate::identity::rosewindow;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_rosewindows() {
    let treatment = Treatment::new(rosewindow::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            reading.contour,
            rosewindow::light(reading),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a rosette pair");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a rosette");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn rosewindow_grows_its_plate_at_two_hundred_percent_text() {
    // Rose Window has no fixed band: a plate grown for larger text adds the
    // content height with the anchor's padding, and the canvas stretches with
    // the plate (PRD §39, AX-02).
    let identity = rosewindow_identity("Sidebar rewrite");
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
    let content = measure::body_height(big * rosewindow::PROJECT_SCALE)
        + measure::body_height(big)
        + rosewindow::EXPANDED.gap;
    let expected = content + 2. * rosewindow::V_PAD;
    assert!(
        expected > rosewindow::EXPANDED.height,
        "the content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), rosewindow::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::RoseWindow, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, rosewindow::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > rosewindow::TAB.height);
}

#[test]
fn the_corner_band_covers_the_rosewindow_plate_and_its_rosette() {
    let style = Style::RoseWindow;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        rosewindow::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), rosewindow::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), rosewindow::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - rosewindow::EXPANDED.width,
        0.,
        rosewindow::EXPANDED.width,
        rosewindow::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The rosette's disc sits inside the plate's 56 px nose and clear of the
    // text column's 33% lead.
    let ux = rosewindow::PLATE_WIDTH / rosewindow::CANVAS_WIDTH;
    let uy = rosewindow::PLATE_HEIGHT / rosewindow::CANVAS_HEIGHT;
    let right = (rosewindow::CENTRE.0 + rosewindow::DISC_RADIUS) * ux;
    assert!(right <= rosewindow::TEXT_LEAD, "{right}");
    let top = (rosewindow::CENTRE.1 - rosewindow::DISC_RADIUS) * uy;
    let bottom = (rosewindow::CENTRE.1 + rosewindow::DISC_RADIUS) * uy;
    assert!(top >= 0., "{top}");
    assert!(bottom <= rosewindow::PLATE_HEIGHT, "{bottom}");
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > rosewindow::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_rosewindow_art_stays_on_the_physical_left_under_rtl() {
    let identity = rosewindow_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The rosette's canvas is the plate inside its border in both directions,
    // and the tab's rosette box leads from the physical left.
    assert_eq!(ltr.mask, rosewindow::art_box(ltr.rect));
    assert_eq!(rtl.mask, rosewindow::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + rosewindow::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + rosewindow::TAB.inset);
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_rosewindow_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no rosette is drawn (H-06).
    let treatment = Treatment::new(rosewindow::TREATMENT).unwrap();
    let mut identity = rosewindow_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 370.);
    assert_eq!(expanded.rect.height(), 111.);
    // The plate is still measured; only its rosette goes.
    assert_eq!(expanded.mask, rosewindow::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its rosette box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, rosewindow::tab_box(tab.rect, rosewindow::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(rosewindow::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 370.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_rosewindow() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let glass = callsign.at_treatment(Treatment::new(rosewindow::TREATMENT).unwrap());
    assert_eq!(glass.owner, callsign.owner);
    assert_eq!(glass.slot, callsign.slot);
    assert_eq!(glass.suffix, callsign.suffix);
    assert_eq!(glass.label, callsign.label);
    assert_eq!(
        glass.art.treatment,
        Treatment::new(rosewindow::TREATMENT).unwrap()
    );
    let inputs = glass.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (4, 0, 4, 2_663_065_186)
    );
    assert_eq!(glass.art.hash, callsign.art.hash);
}

#[test]
fn the_rosette_is_fixed_across_activity() {
    // The plate's geometry, sectors, spokes and boss are the same while the
    // agent works and while it is idle; only a working agent's expanded plate
    // may fade its facets, and a paused or reduced-motion plate stands at phase
    // zero (PRD §39).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(rosewindow::TREATMENT).unwrap();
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
    assert_eq!(&working.2, &idle.2, "the folded rosette is fixed");
    assert_eq!(rosewindow::phase(false), 0.);
    assert_eq!(rosewindow::phase_at(0.), 0.);
}

#[test]
fn rosewindow_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(rosewindow::TREATMENT).unwrap();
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
    assert_eq!(rosewindow::phase(paused.animates), 0.);
    // A theme change moves the words and never the geometry or the glass: the
    // deep ground and the dye's inks are the same in both themes while the
    // theme's own text answers each one.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the deep glass does not follow the theme"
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
    // Removing the neighbour leaves the survivor's rosette untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the disc's fill and
    // rim (2), eight lead-lined fills per sector (a quad and a triangle each, two
    // sectors halves), the spokes' fill and stroke (2), the boss (1) and its
    // opening or band (1); the folded tab adds its own spokes (2) and its cut's
    // discs. A native frame and GPU cost measurement stays owed on #1384.
    assert_eq!(rosewindow::SECTORS, [5, 8, 4, 13, 6]);
    assert_eq!(rosewindow::MAX_PRIMITIVES, 115);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = rosewindow::primitive_count(form, cut, Density::Expanded);
            let tab = rosewindow::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= rosewindow::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= rosewindow::MAX_PRIMITIVES, "{tab}");
            most = most.max(tab);
        }
    }
    assert_eq!(most, rosewindow::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 4 (six sectors), C = 0 (a 4-unit boss
    // with no opening or band): 5 fixed operations plus eight per sector.
    assert_eq!(
        rosewindow::primitive_count(4, 0, Density::Expanded),
        5 + 8 * 6
    );
    assert_eq!(
        rosewindow::primitive_count(4, 0, Density::Tab),
        5 + 8 * 6 + 2
    );
}
