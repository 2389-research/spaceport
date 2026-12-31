// ABOUTME: Pins Truss's QA-20 contract (PRD §38): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use super::truss::{
    TEXT_SIZE, advance, placed, reading_of, roles, room, shape, text, truss_identity,
};
use crate::identity::truss;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_trusses() {
    let treatment = Treatment::new(truss::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate itself: the four radii sets, the hatching and which plate
        // C fills.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the dye, the accent on each field and the
        // folded tab's contrasting ink.
        let theme = Theme::builtin("Default").expect("the default theme");
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        let field = palette::Field::of(crate::caption::dark(&theme));
        inks.insert((
            reading.ground,
            reading.mark,
            truss::ink(reading, field),
            truss::contrast(reading, field),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a plate");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a diamond stack");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five radius sets and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn truss_grows_its_plate_at_two_hundred_percent_text() {
    // Truss has no fixed band: a plate grown for larger text adds the content
    // height with the anchor's padding, as Callsign does, and the canvas
    // stretches with the plate (PRD §38, AX-02).
    let identity = truss_identity("Sidebar rewrite");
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
    let content = measure::body_height(big * truss::PROJECT_SCALE)
        + measure::body_height(big)
        + truss::EXPANDED.gap;
    let expected = content + 2. * truss::V_PAD;
    assert!(
        expected > truss::EXPANDED.height,
        "the content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), truss::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Truss, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, truss::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > truss::TAB.height);
}

#[test]
fn the_corner_band_covers_the_truss_plate_and_its_assembly() {
    let style = Style::Truss;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        truss::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), truss::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), truss::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - truss::EXPANDED.width,
        0.,
        truss::EXPANDED.width,
        truss::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The widest radius's plate, its wall straps and its vertical extent all
    // sit inside the plate and left of the text lead.
    let ux = truss::PLATE_WIDTH / truss::CANVAS_WIDTH;
    let uy = truss::PLATE_HEIGHT / truss::CANVAS_HEIGHT;
    for form in 0..5u8 {
        let widest = truss::radii(form).iter().copied().fold(0., f32::max);
        let right = (truss::AXIS_X + widest + truss::WALL_HATCH_WIDTH) * ux;
        assert!(right <= truss::TEXT_LEAD, "form {form}: {right}");
        let top = (truss::plate_centre(truss::PLATES - 1, truss::PITCH_BASE)
            - widest * truss::DEPTH_SHARE)
            * uy;
        let bottom = (truss::plate_centre(0, truss::PITCH_BASE)
            + truss::THICKNESS
            + widest * truss::DEPTH_SHARE)
            * uy;
        assert!(top >= 0., "form {form}: {top}");
        assert!(bottom <= truss::PLATE_HEIGHT, "form {form}: {bottom}");
    }
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > truss::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_truss_art_stays_on_the_physical_left_under_rtl() {
    let identity = truss_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The assembly canvas is the plate inside its border in both directions,
    // and the tab's diamond box leads from the physical left.
    assert_eq!(ltr.mask, truss::art_box(ltr.rect));
    assert_eq!(rtl.mask, truss::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + truss::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + truss::TAB.inset);
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_truss_plate_and_words_with_no_assembly() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no plates, hatching or diamonds are drawn (H-06).
    let treatment = Treatment::new(truss::TREATMENT).unwrap();
    let mut identity = truss_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 383.);
    assert_eq!(expanded.rect.height(), 116.);
    // The plate is still measured; only its assembly goes.
    assert_eq!(expanded.mask, truss::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its diamond box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, truss::tab_box(tab.rect, truss::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(truss::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 383.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_truss() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let exploded = callsign.at_treatment(Treatment::new(truss::TREATMENT).unwrap());
    assert_eq!(exploded.owner, callsign.owner);
    assert_eq!(exploded.slot, callsign.slot);
    assert_eq!(exploded.suffix, callsign.suffix);
    assert_eq!(exploded.label, callsign.label);
    assert_eq!(
        exploded.art.treatment,
        Treatment::new(truss::TREATMENT).unwrap()
    );
    let inputs = exploded.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (3, 0, 3, 4_014_870_489)
    );
    assert_eq!(exploded.art.hash, callsign.art.hash);
}

#[test]
fn the_pitch_is_fixed_across_activity() {
    // The plate's geometry, hatching and folded diamonds are the same while
    // the agent works and while it is idle; only a working agent's expanded
    // plate may breathe, and a paused or reduced-motion plate stands at phase
    // zero (PRD §38).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(truss::TREATMENT).unwrap();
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
    assert_eq!(&working.2, &idle.2, "the folded diamonds are fixed");
    // The frozen pitch is the pinned phase zero.
    assert_eq!(truss::pitch(false), truss::PITCH_BASE);
    assert_eq!(truss::pitch_at(0.), truss::PITCH_BASE);
}

#[test]
fn truss_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(truss::TREATMENT).unwrap();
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
    assert_eq!(truss::pitch(paused.animates), truss::PITCH_BASE);
    // A theme change moves the field's colours and never the geometry: the
    // dark theme draws the deep ground and the light one the pale stock while
    // the plate and folded stacks stay the same shapes.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_ne!(
        dark_reading.ground, light_reading.ground,
        "the theme changes the field"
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
    // Removing the neighbour leaves the survivor's assembly untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: per plate the
    // back rim's fill and stroke (2), seventeen vertical hatch straps, the top
    // surface's fill and stroke (2) and five reverse hatch strokes; the folded
    // tab draws four outlined diamonds and the selected layer's bar. A native
    // frame and GPU cost measurement stays owed on #1384.
    assert_eq!(truss::WALL_HATCH_LINES, 17);
    assert_eq!(truss::TOP_HATCH_LINES, 5);
    assert_eq!(truss::MAX_PRIMITIVES, 104);
    assert_eq!(
        truss::MAX_PRIMITIVES,
        4 * (2 + 17 + 2 + 5),
        "four plates of rim, straps, top and reverse hatch"
    );
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = truss::primitive_count(form, cut, Density::Expanded);
            let tab = truss::primitive_count(form, cut, Density::Tab);
            assert_eq!(expanded, 104, "form {form} cut {cut}");
            assert_eq!(tab, 9, "form {form} cut {cut}");
            assert!(expanded <= truss::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= truss::MAX_PRIMITIVES, "{tab}");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, truss::MAX_PRIMITIVES);
}
