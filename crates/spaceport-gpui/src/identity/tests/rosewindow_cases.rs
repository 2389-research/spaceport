// ABOUTME: Pins Rose Window's QA-20 contract (PRD §39): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use super::rosewindow::{
    TEXT_SIZE, advance, expanded_plan, placed, reading_of, roles, room, rosewindow_identity, shape,
    text,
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
    let mut expanded = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate itself: the sector count, the facets, the spoke star and
        // C's boss, opening or ring, and the folded silhouette and hub.
        expanded.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the dye, the dark ink, the highlight, the
        // companion ink and the hot facet over the deep ground.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            rosewindow::deep(reading),
            rosewindow::light(reading),
            rosewindow::soft(reading),
            rosewindow::hot(reading, ColorMode::Full),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(expanded.len(), 20, "the fixtures repeat a rosette");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a rosette");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five sector counts and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
    // The pinned fixture 01: R = 0, F = 4 (six sectors), C = 0 (the 4-unit
    // boss), E = 4, D = 2663065186, dye #ED4816.
    let first = permutation::Inputs::of(SCOPE, FIXTURES[FIRST].id, treatment, expected(FIRST));
    assert_eq!(
        (first.dye, first.form, first.cut, first.index, first.detail),
        (0, 4, 0, 4, 2_663_065_186)
    );
    assert_eq!(rosewindow::sectors(first.form), 6);
    assert_eq!(rosewindow::boss_radius(first.cut), 4.);
}

#[test]
fn rosewindow_grows_its_plate_at_two_hundred_percent_text() {
    // Rose Window has no fixed band: a plate grown for larger text adds the
    // content height with the anchor's padding, as Callsign and Truss do, and
    // the rosette's canvas stretches with the plate (PRD §39, AX-02).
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
    // The 50-unit disc sits inside the plate's border and left of the text
    // lead, at every text size: the sheet's canvas stretches over the plate.
    let frame = rosewindow::Frame::expanded(rosewindow::art_box(anchored));
    let left = frame.x + (rosewindow::CENTRE.0 - rosewindow::DISC_RADIUS) * frame.ux;
    let right = frame.x + (rosewindow::CENTRE.0 + rosewindow::DISC_RADIUS) * frame.ux;
    let top = frame.y + (rosewindow::CENTRE.1 - rosewindow::DISC_RADIUS) * frame.uy;
    let bottom = frame.y + (rosewindow::CENTRE.1 + rosewindow::DISC_RADIUS) * frame.uy;
    assert!(left >= anchored.left + rosewindow::BORDER - 1e-3, "{left}");
    assert!(
        right <= anchored.left + rosewindow::TEXT_LEAD - 1e-3,
        "{right}"
    );
    assert!(top >= anchored.top + rosewindow::BORDER - 1e-3, "{top}");
    assert!(
        bottom <= anchored.bottom - rosewindow::BORDER + 1e-3,
        "{bottom}"
    );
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
    // The grown plate stretches the canvas with it, so the rosette keeps its
    // bounds inside the border and left of the lead.
    let frame = rosewindow::Frame::expanded(rosewindow::art_box(Rect::new(
        anchored.left,
        anchored.top,
        rosewindow::EXPANDED.width,
        tall,
    )));
    let right = frame.x + (rosewindow::CENTRE.0 + rosewindow::DISC_RADIUS) * frame.ux;
    assert!(
        right <= anchored.left + rosewindow::TEXT_LEAD - 1e-3,
        "{right}"
    );
    let bottom = frame.y + (rosewindow::CENTRE.1 + rosewindow::DISC_RADIUS) * frame.uy;
    assert!(bottom <= tall - rosewindow::BORDER + 1e-3, "{bottom}");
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
    // and the tab's 26 px rosette box leads from the physical left.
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
fn an_exhausted_workspace_keeps_the_rosewindow_plate_and_words_with_no_rosette() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no disc, facets, spokes or boss are drawn (H-06).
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
fn the_facet_brightness_is_fixed_across_activity() {
    // The plate's geometry, lead lines and folded rosette are the same while
    // the agent works and while it is idle; only a working agent's expanded
    // plate may breathe, and a paused or reduced-motion plate stands at phase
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
    // The frozen phase is the pinned phase zero: the companion facets rest at
    // the Atlas's t = 0 brightness.
    assert_eq!(rosewindow::turn(false), 0.);
    assert_eq!(rosewindow::turn_at(0.), 0.);
    let theme = Theme::builtin("Default").expect("the default theme");
    let inputs = working.0.inputs.expect("a dye");
    let reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let angle = rosewindow::sector_angle(inputs.form, 0);
    assert_eq!(
        rosewindow::companion(reading, rosewindow::turn(false), angle),
        rosewindow::companion(reading, 0., angle)
    );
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
    assert_eq!(rosewindow::turn(paused.animates), 0.);
    // A theme change moves only the words' inks and never the geometry: the
    // plate is forced deep in both themes, so the session's own pigments and
    // the drawn plan are the same while the words come from each theme.
    check_theme_keeps_the_pigments(inputs.form, inputs.cut, inputs.dye);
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

/// A theme change moves only the words' inks: Rose Window's plate is forced
/// deep in both themes, so the session's own pigments and the drawn plan are
/// the same while the words come from each theme.
fn check_theme_keeps_the_pigments(form: u8, cut: u8, dye: u8) {
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    assert_ne!(crate::caption::dark(&dark), crate::caption::dark(&light));
    let dark_reading = reading_of(dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "Rose Window keeps its deep ground in either theme"
    );
    assert_eq!(dark_reading.mark, light_reading.mark);
    assert_eq!(
        rosewindow::deep(dark_reading),
        rosewindow::deep(light_reading)
    );
    assert_eq!(
        rosewindow::light(dark_reading),
        rosewindow::light(light_reading)
    );
    assert_eq!(
        rosewindow::soft(dark_reading),
        rosewindow::soft(light_reading)
    );
    assert_eq!(
        rosewindow::hot(dark_reading, ColorMode::Full),
        rosewindow::hot(light_reading, ColorMode::Full)
    );
    assert_eq!(
        expanded_plan(dark_reading, ColorMode::Full, form, cut, 0.),
        expanded_plan(light_reading, ColorMode::Full, form, cut, 0.),
        "the theme changes no facet or lead"
    );
}

#[test]
fn reordering_the_list_keeps_each_owners_rosewindow() {
    // The sidebar's order never enters the hash: resolving the same two owners
    // in the other order gives each one its own rose window, unchanged.
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let treatment = Treatment::new(rosewindow::TREATMENT).unwrap();
    let listed = window.all();
    let forward = window.resolve(&listed);
    let reversed = window.resolve(&[right, left]);
    let mut seen = std::collections::BTreeSet::new();
    for owner in [window.owner(left), window.owner(right)] {
        let before = forward
            .iter()
            .find(|commit| commit.owner == owner)
            .expect("the owner is listed in the first order")
            .clone()
            .at_treatment(treatment);
        let after = reversed
            .iter()
            .find(|commit| commit.owner == owner)
            .expect("the owner is listed in the reversed order")
            .clone()
            .at_treatment(treatment);
        assert_eq!(before.art, after.art, "the order changed the art");
        assert_eq!(before.slot, after.slot);
        assert_eq!(before.suffix, after.suffix);
        let inputs = before.art.inputs.expect("the owner holds a dye");
        seen.insert(shape(inputs.form, inputs.cut, Density::Expanded));
    }
    assert_eq!(seen.len(), 2, "the two owners draw different rosettes");
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the disc's fill
    // and rim (2), each sector's two halves of filled and ledged main and
    // outer facets (8 per sector), the spoke star's fill and edge (2), the boss
    // fill (1), C = 2's opening or C = 3's ring (1), and in the folded tab the
    // petal silhouette's fill and stroke (2) and C's redrawn hub (at most 3).
    // A native frame and GPU cost measurement stays owed on #1384.
    assert_eq!(rosewindow::MAX_SECTORS, 13);
    assert_eq!(rosewindow::MAX_PRIMITIVES, 115);
    assert_eq!(
        rosewindow::MAX_PRIMITIVES,
        2 + 8 * rosewindow::MAX_SECTORS + 2 + 1 + 1 + 2 + 3,
        "disc, sectors, spoke star, boss, opening or ring, silhouette and hub"
    );
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let n = rosewindow::sectors(form);
            let extra = usize::from(rosewindow::has_opening(cut) || rosewindow::has_ring(cut));
            let expanded = rosewindow::primitive_count(form, cut, Density::Expanded);
            let tab = rosewindow::primitive_count(form, cut, Density::Tab);
            assert_eq!(expanded, 2 + 8 * n + 2 + 1 + extra, "form {form} cut {cut}");
            let hub = match rosewindow::tab_hub(cut) {
                rosewindow::TabHub::None => 0,
                rosewindow::TabHub::Small { .. } => 2,
                rosewindow::TabHub::Broad { .. } => 3,
                rosewindow::TabHub::Band { .. } => 1,
            };
            assert_eq!(tab, expanded + 2 + hub, "form {form} cut {cut}");
            assert!(expanded <= rosewindow::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= rosewindow::MAX_PRIMITIVES, "{tab}");
            most = most.max(expanded).max(tab);
        }
    }
    assert_eq!(most, rosewindow::MAX_PRIMITIVES);
}
