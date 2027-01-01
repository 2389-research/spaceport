// ABOUTME: Pins Afterimage's QA-20 contract (PRD §45): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use super::afterimage::{
    TEXT_SIZE, advance, afterimage_identity, placed, reading_of, roles, room, shape, text,
};
use crate::identity::afterimage;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_afterimages() {
    let treatment = Treatment::new(afterimage::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate's full checker geometry: the tile, the warp and every cell.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the lightly dyed paper, the dye, the second
        // ink and the Atlas check ink.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            reading.contour,
            afterimage::check_ink(reading, ColorMode::Full, 0),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a checker field");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a checker");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five tile sizes and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn afterimage_grows_its_plate_when_the_text_outgrows_the_nameplate() {
    // The 108 px plate holds the 40/14 host and the 14 px lower line at 100%
    // text; from 200% they outgrow it, so the plate grows with the content and
    // its padding, and the pill grows with it so the words never leave the
    // paper (PRD §45, AX-02).
    let identity = afterimage_identity("Sidebar rewrite");
    let standard = TEXT_SIZE;
    assert_eq!(
        measure::expanded_height(Style::Afterimage, standard),
        afterimage::EXPANDED.height
    );
    let double = TEXT_SIZE * 2.;
    let double_content =
        afterimage::host_size(double) + afterimage::PROJECT_SCALE * double + afterimage::LINE_GAP;
    let double_expected = double_content + 2. * afterimage::V_PAD;
    assert!(
        double_expected > afterimage::EXPANDED.height,
        "the 200% content outgrows the standard plate: {double_expected}"
    );
    assert_eq!(
        measure::expanded_height(Style::Afterimage, double),
        double_expected
    );
    let big = TEXT_SIZE * 3.;
    let inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let placement = place(&identity, &inputs).expect("the grown plate still fits");
    let content =
        afterimage::host_size(big) + afterimage::PROJECT_SCALE * big + afterimage::LINE_GAP;
    let expected = content + 2. * afterimage::V_PAD;
    assert!(
        expected > afterimage::EXPANDED.height,
        "the content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), afterimage::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Afterimage, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, afterimage::art_box(placement.rect));
    let nameplate = afterimage::nameplate_box(placement.rect);
    assert!(
        nameplate.height() >= content - 1e-3,
        "the grown nameplate {} is under the words {content}",
        nameplate.height()
    );
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > afterimage::TAB.height);
}

#[test]
fn the_corner_band_covers_the_afterimage_plate_and_its_nameplate() {
    let style = Style::Afterimage;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        afterimage::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), afterimage::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), afterimage::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - afterimage::EXPANDED.width,
        0.,
        afterimage::EXPANDED.width,
        afterimage::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The nameplate lies inside the plate and the checker field covers it.
    let nameplate = afterimage::nameplate_box(anchored);
    assert!(nameplate.left >= anchored.left && nameplate.right <= anchored.right);
    assert!(nameplate.top >= anchored.top && nameplate.bottom <= anchored.bottom);
    assert_eq!(
        (
            nameplate.width(),
            nameplate.height(),
            nameplate.left - anchored.left,
            nameplate.top - anchored.top
        ),
        (240., 84., 14., 12.)
    );
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for polygon in afterimage::plate_checks(form, cut, 0.) {
                for &(x, y) in &polygon {
                    assert!(
                        (0. ..=379.).contains(&x) && (0. ..=108.).contains(&y),
                        "form {form} cut {cut}: ({x}, {y}) left the plate"
                    );
                }
            }
            for check in afterimage::tab_checks(form, cut) {
                for &(x, y) in &check.corners {
                    let low = -1e-3;
                    let high = afterimage::TAB_BOX + 1e-3;
                    assert!(
                        (low..=high).contains(&x) && (low..=high).contains(&y),
                        "form {form} cut {cut}: ({x}, {y}) left the folded box"
                    );
                }
            }
        }
    }
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 36.);
    assert!(
        tall > afterimage::EXPANDED.height,
        "the plate grows at 36 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_afterimage_art_stays_on_the_physical_left_under_rtl() {
    let identity = afterimage_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The checker field is the plate inside its border in both directions, and
    // the tab's checker box leads from the physical left.
    assert_eq!(ltr.mask, afterimage::art_box(ltr.rect));
    assert_eq!(rtl.mask, afterimage::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + afterimage::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + afterimage::TAB.inset);
    // The centred words stay centred on the plate in both directions: the tab
    // line still states the same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
    assert_eq!(
        roles(&rtl.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn an_exhausted_workspace_keeps_the_afterimage_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no checker checks are drawn (H-06).
    let treatment = Treatment::new(afterimage::TREATMENT).unwrap();
    let mut identity = afterimage_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 379.);
    assert_eq!(expanded.rect.height(), 108.);
    // The plate is still measured; only its checks go.
    assert_eq!(expanded.mask, afterimage::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its checker box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, afterimage::tab_box(tab.rect, afterimage::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(afterimage::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 379.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_afterimage() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let field = callsign.at_treatment(Treatment::new(afterimage::TREATMENT).unwrap());
    assert_eq!(field.owner, callsign.owner);
    assert_eq!(field.slot, callsign.slot);
    assert_eq!(field.suffix, callsign.suffix);
    assert_eq!(field.label, callsign.label);
    assert_eq!(
        field.art.treatment,
        Treatment::new(afterimage::TREATMENT).unwrap()
    );
    let inputs = field.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (3, 0, 3, 1_313_472_163)
    );
    assert_eq!(field.art.hash, callsign.art.hash);
}

#[test]
fn the_checker_is_fixed_across_activity() {
    // The field's geometry and the folded checker are the same while the agent
    // works and while it is idle; only a working agent's expanded plate may
    // advance its phase, and a paused or reduced-motion plate stands at phase
    // zero (PRD §45).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(afterimage::TREATMENT).unwrap();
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
    assert_eq!(&working.2, &idle.2, "the folded checker is fixed");
    // The frozen field stands at the rest frame.
    assert_eq!(afterimage::phase(false), 0.);
    assert_eq!(afterimage::phase_at(0.), 0.);
}

#[test]
fn afterimage_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(afterimage::TREATMENT).unwrap();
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
    assert_eq!(afterimage::phase(paused.animates), 0.);
    // A theme change moves the words and never the geometry or the paper: the
    // lightly dyed paper and the Atlas checks are the same in both themes while
    // the theme's own text colour answers each one.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the lightly dyed paper does not follow the theme"
    );
    assert_eq!(dark_reading.mark, light_reading.mark);
    assert_eq!(
        afterimage::check_ink(dark_reading, ColorMode::Full, 0),
        afterimage::check_ink(light_reading, ColorMode::Full, 0)
    );
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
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
    // Removing the neighbour leaves the survivor's checker untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: every dark check
    // the plate clip keeps plus the opaque nameplate on the expanded plate, and
    // the folded tab's clipped dark checks. The bound counts every dark cell of
    // the Atlas loop's grid for F = 4 (376 of the 47 × 16 cells, i = −2..44 and
    // j = −2..13) plus the one pill. A native frame and GPU cost measurement
    // stays owed on #1384.
    assert_eq!(afterimage::MAX_PRIMITIVES, 377);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = afterimage::primitive_count(form, cut, Density::Expanded);
            let tab = afterimage::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= afterimage::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= afterimage::MAX_PRIMITIVES, "{tab}");
            assert!(expanded >= 1, "the pill is one operation");
            most = most.max(expanded);
        }
    }
    assert_eq!(
        most, 280,
        "the rest frame's most expensive plate is F = 4, C = 3"
    );
    // Even at a moving phase the painted checks stay inside the proven bound.
    for phase in [0.7, 1.4, 2.1, 2.8, 3.5, 4.2, 5.0] {
        for form in 0..5u8 {
            for cut in 0..4u8 {
                let painted = afterimage::plate_checks(form, cut, phase).len() + 1;
                assert!(
                    painted <= afterimage::MAX_PRIMITIVES,
                    "phase {phase} form {form} cut {cut}: {painted}"
                );
            }
        }
    }
    // The pinned fixture 01 frame: F = 3 (12 px tiles, reversed vertical
    // displacement), C = 0 (10 px sine, no shear), 160 dark checks plus the
    // pill; its folded tab's five-per-side checker keeps 13 dark checks.
    assert_eq!(
        afterimage::primitive_count(3, 0, Density::Expanded),
        160 + 1
    );
    assert_eq!(afterimage::primitive_count(3, 0, Density::Tab), 13);
    // Every folded checker is at most the 18 dark cells of the six-per-side
    // checker F = 4 draws.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let tab = afterimage::primitive_count(form, cut, Density::Tab);
            assert!(tab <= 18, "form {form} cut {cut}: {tab}");
        }
    }
}
