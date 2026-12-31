// ABOUTME: Pins Ex Libris's QA-20 contract (PRD §36): the twenty fixtures, the sealed frame, overflow and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use super::exlibris::{
    TEXT_SIZE, advance, exlibris_identity, field, placed, reading_of, roles, room, shape, text,
};
use crate::identity::exlibris;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIXTURES, SCOPE};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_exlibris() {
    let treatment = Treatment::new(exlibris::TREATMENT).unwrap();
    let theme = Theme::builtin("Default").expect("the default theme");
    let mut pairs = std::collections::BTreeSet::new();
    let mut shapes = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The seal itself: every ellipse's radii and rotation, every rosette
        // vertex, the hub and the surround.
        shapes.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The engraved plate's own material: the ground, the dye and the two
        // inks the seal and the frame take.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            exlibris::engraving(reading, field(&theme)),
            exlibris::surround_ink(reading, field(&theme)),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(shapes.len(), 20, "the fixtures repeat a seal");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a seal");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five ray counts and all four surrounds appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn equal_surrounds_with_different_ray_counts_are_different_seals() {
    // The sheet's verification: compare equal surrounds with different ray
    // counts, and equal ray counts with different surrounds.
    for cut in 0..4u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 5, "C = {cut} repeats a seal");
        let folded: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Tab))
            .collect();
        assert_eq!(folded.len(), 5, "folded C = {cut} repeats a seal");
    }
    for form in 0..5u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
            .map(|cut| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 4, "F = {form} repeats a surround");
        // F's ray counts and inner radii are the sheet's, each form its own.
        assert_eq!(
            exlibris::rosette(form, Density::Expanded).len(),
            2 * exlibris::rays(form)
        );
    }
    let rays: std::collections::BTreeSet<usize> = (0..5u8).map(exlibris::rays).collect();
    assert_eq!(rays.len(), 5, "two forms share a ray count");
    let radii: std::collections::BTreeSet<u32> = (0..5u8)
        .map(|form| exlibris::inner_radius(form).to_bits())
        .collect();
    assert_eq!(radii.len(), 5, "two forms share an inner radius");
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the double frame
    // (expanded only), 32 ellipses, one optional surround, the disc's fill and
    // rim, the ground ring, the rosette fill and the hub fill. A native frame
    // and GPU cost measurement stays owed on #1384.
    assert_eq!(exlibris::ELLIPSES, 32);
    assert_eq!(exlibris::MAX_PRIMITIVES, 40);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = exlibris::primitive_count(form, cut, Density::Expanded);
            let tab = exlibris::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= exlibris::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= exlibris::MAX_PRIMITIVES, "{tab}");
            assert_eq!(expanded, tab + 2, "the tab drops the two frame strokes");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, exlibris::MAX_PRIMITIVES);
    // The pinned fixture frame: open C = 0 with the expanded double frame is
    // 39 quads/paths, 37 in the tab; a filled surround adds one.
    assert_eq!(exlibris::primitive_count(2, 0, Density::Expanded), 39);
    assert_eq!(exlibris::primitive_count(2, 0, Density::Tab), 37);
    assert_eq!(exlibris::primitive_count(2, 1, Density::Expanded), 40);
    assert_eq!(exlibris::primitive_count(2, 1, Density::Tab), 38);
}

#[test]
fn exlibris_grows_its_plate_at_two_hundred_percent_text() {
    let identity = exlibris_identity("Sidebar rewrite");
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
    let gap = exlibris::EXPANDED.gap;
    let content =
        measure::body_height(big * exlibris::PROJECT_SCALE) + measure::body_height(big) + gap;
    let expected = content + 2. * exlibris::V_PAD;
    assert!(
        content > exlibris::EXPANDED.height - 2. * exlibris::V_PAD,
        "the content outgrows the standard plate: {content}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), exlibris::EXPANDED.width);
    assert_eq!(placement.mask, exlibris::art_box(placement.rect));
    // The double frame follows the grown plate and stays inside it.
    let outer = exlibris::frame_rect(placement.rect, exlibris::FRAME_OUTER_INSET);
    let inner = exlibris::frame_rect(placement.rect, exlibris::FRAME_INNER_INSET);
    assert!(outer.left > placement.rect.left && outer.right < placement.rect.right);
    assert!(outer.top > placement.rect.top && outer.bottom < placement.rect.bottom);
    assert!(inner.left > outer.left && inner.right < outer.right);
    assert!(inner.height() >= content - 1e-3, "{}", inner.height());
    // The seal stays centred and unstretched: its frame's vertical scale is
    // the standard plate's, the sheet is centred, and the ellipses keep their
    // standard radii.
    let frame = exlibris::Frame::expanded(placement.rect);
    let standard = exlibris::Frame::expanded(Rect::new(0., 0., 344., 100.));
    assert!((frame.uy - standard.uy).abs() < 1e-6);
    let (_, centre) = frame.point(exlibris::SEAL_CENTRE.0, exlibris::SEAL_CENTRE.1);
    assert!(
        (centre - (placement.rect.top + placement.rect.height() / 2.)).abs() < 1e-3,
        "{centre}"
    );
    let (_, top) = frame.point(0., 0.);
    assert!(top >= placement.rect.top - 1e-3);
    let (_, bottom) = frame.point(0., exlibris::CANVAS_HEIGHT);
    assert!(bottom <= placement.rect.bottom + 1e-3);
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > exlibris::TAB.height);
}

#[test]
fn the_corner_band_covers_the_exlibris_plate() {
    let style = Style::ExLibris;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        exlibris::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), exlibris::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), exlibris::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - exlibris::EXPANDED.width,
        0.,
        exlibris::EXPANDED.width,
        exlibris::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The frame sits inside the anchored plate's band.
    let outer = exlibris::frame_rect(anchored, exlibris::FRAME_OUTER_INSET);
    assert!(outer.left >= band.left && outer.right <= band.right);
    assert!(outer.top >= anchored.top && outer.bottom <= anchored.bottom);
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > exlibris::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_exlibris_art_stays_on_the_physical_left_under_rtl() {
    let identity = exlibris_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The seal is the whole plate's canvas and the tab's box leads from the
    // physical left in both directions.
    assert_eq!(ltr.mask.left, ltr.rect.left + 1.);
    assert_eq!(rtl.mask.left, rtl.rect.left + 1.);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + exlibris::TAB.inset);
    // The words mirror with the interface: the tab's host line still states
    // the same facts.
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_empty_workspace_keeps_the_exlibris_plate_and_words_with_no_seal() {
    let treatment = Treatment::new(exlibris::TREATMENT).unwrap();
    let mut identity = exlibris_identity("Sidebar rewrite");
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
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 344.);
    assert_eq!(placed.rect.height(), 100.);
    // The plate is still measured; only its seal and frame go.
    assert_eq!(placed.mask, exlibris::art_box(placed.rect));
    let words = visible_text(&placed);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(exlibris::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 344.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn exlibris_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(exlibris::TREATMENT).unwrap();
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
    // Save, reverse the list and restore: the map comes back as it was written.
    let saved = window.save();
    let reversed: Vec<allocator::SavedRecord> = saved.iter().rev().cloned().collect();
    window
        .restore(&reversed)
        .expect("a saved map restores in any order");
    assert_eq!(window.save(), saved, "the records come back canonical");
    // Reconnect on another boot and let the agent go idle: the art stands and
    // the paused corner animates nothing. A theme is not an input this model
    // holds, so a theme change reaches no parameter here; the colour proofs
    // cover both themes.
    window.connect("boot-2");
    window.agent = Some(AgentStatus::Idle);
    assert_eq!(art(&mut window), before);
    let paused = window.claim();
    assert!(!paused.animates, "an idle agent animates nothing");
    // A rename and a renumbered tab move the words and nothing else.
    window.rename(left, "agent-tubes nightlies");
    window.renumber("t0", 2);
    assert_eq!(art(&mut window), before);
    // Removing the neighbour leaves the survivor's seal untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
}
