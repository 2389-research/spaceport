// ABOUTME: Pins Confetti's QA-20 contract (PRD §44, Atlas ix = 3): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use super::confetti::{
    TEXT_SIZE, advance, confetti_identity, hue_of, placed, reading_of, roles, room, shape, text,
};
use crate::identity::confetti;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_confettis() {
    let treatment = Treatment::new(confetti::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = hue_of(Tint::Theme, &theme);
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate itself: the dots, the lines, the label, the far end, `C`'s
        // backing and `F`'s motif.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the paper, the ink, the accent, the
        // companion and the yellow.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            confetti::ink(reading, ColorMode::Full, hue),
            confetti::accent(reading, ColorMode::Full, hue),
            confetti::companion(reading, ColorMode::Full, hue),
            confetti::third(reading, ColorMode::Full, hue),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a plate");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a motif");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five motifs and all four backings appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
    // The pinned fixture-01 row: R = 0, F = 1, C = 0, E = 1, D = 375863394.
    let first = permutation::Inputs::of(SCOPE, FIXTURES[FIRST].id, treatment, expected(FIRST));
    assert_eq!(
        (first.dye, first.form, first.cut, first.index, first.detail),
        (0, 1, 0, 1, 375_863_394)
    );
    // Fixture 20 is the burst over the ink disc (`C = 3`).
    let last = permutation::Inputs::of(SCOPE, FIXTURES[19].id, treatment, expected(19));
    assert_eq!((last.form, last.cut), (1, 3));
}

#[test]
fn confetti_grows_its_plate_at_two_hundred_percent_text() {
    // The standard 105 px plate holds the 41.25 px column inside its scaled
    // 70-unit label face; at 200% the face can no longer hold the column and
    // the tilt's rise, so the plate grows (PRD §44, AX-02).
    let identity = confetti_identity("agent-tubes");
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
    let expected = confetti::plate_height(big);
    assert!(
        expected > confetti::EXPANDED.height,
        "the column outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), confetti::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Confetti, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, confetti::art_box(placement.rect));
    assert!(
        confetti::label_band(placement.rect.height()) >= confetti::column_height(big) - 1e-3,
        "the grown plate keeps the whole column inside the tilted face"
    );
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > confetti::TAB.height);
}

#[test]
fn the_confetti_lead_and_trail_pin_the_centred_text_column() {
    // One column: the Atlas project maximum 219 px centred at x = 178, leaving
    // 68.5 px lead and 78.5 px trail on the 366 px plate.
    assert_eq!(confetti::TEXT_CENTRE_X, 178.);
    assert_eq!(confetti::TEXT_COLUMN_WIDTH, 219.);
    assert_eq!(confetti::TEXT_LEAD, 68.5);
    assert_eq!(confetti::TEXT_TRAIL, 78.5);
    assert_eq!(
        confetti::TEXT_LEAD + confetti::TEXT_COLUMN_WIDTH + confetti::TEXT_TRAIL,
        confetti::PLATE_WIDTH
    );
    // The 219 px column sits 4.5 px inside the 228-unit label face each side.
    assert_eq!(confetti::LABEL_FACE_WIDTH, 228.);
    assert_eq!(
        (confetti::LABEL_FACE_WIDTH - confetti::TEXT_COLUMN_WIDTH) / 2.,
        4.5
    );
    // The word column is the 1.9375× project line, the gap and the 12 px body.
    let column = confetti::column_height(TEXT_SIZE);
    assert!((column - 41.25).abs() < 1e-4, "{column}");
    // The standard 105 px plate holds it inside the tilted face's band (the
    // rotated 228 × 70 face leaves 62.37 canvas units across the 219 px
    // column); the plate grows only when the face no longer holds the column
    // with the 2 px pad (AX-02).
    assert_eq!(confetti::expanded_height(column), 105.);
    assert!(
        confetti::label_band(105.) >= column - 1e-3,
        "{}",
        confetti::label_band(105.)
    );
    let big = TEXT_SIZE * 2.;
    let grown_column = confetti::column_height(big);
    let grown = confetti::expanded_height(grown_column);
    assert!(grown > 105., "{grown}");
    assert!(
        (confetti::label_band(grown) - grown_column).abs() < 1e-3,
        "{} against {grown_column}",
        confetti::label_band(grown)
    );
    // The tilted face's band across the 219 px column is 62.37 canvas units
    // ((70 − 219·sin|tilt|) / cos|tilt|), so the plate grows for any column
    // past 58.37 px, including the largest configured text size (48 px).
    let band = confetti::label_band_canvas();
    assert!((band - 62.37).abs() < 0.01, "{band}");
    let largest = confetti::column_height(48.);
    let tallest = confetti::expanded_height(largest);
    assert!(tallest > 105., "{tallest}");
    assert!(
        (confetti::label_band(tallest) - largest).abs() < 1e-3,
        "{} against {largest}",
        confetti::label_band(tallest)
    );
    assert!((219. * 0.035_f32.sin() - 7.664).abs() < 0.01);
}

#[test]
fn the_corner_band_covers_the_confetti_plate_and_its_motif() {
    let style = Style::Confetti;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        confetti::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), confetti::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), confetti::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - confetti::EXPANDED.width,
        0.,
        confetti::EXPANDED.width,
        confetti::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The rail, the motif and its backing and the far end sit inside the plate
    // for every form and cut, at either end of the bounce.
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = hue_of(Tint::Theme, &theme);
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let centre = confetti::motif_centre(Density::Expanded);
            let radius = confetti::motif_radius(Density::Expanded);
            let disc = confetti::backing_disc_radius(Density::Expanded);
            for bounce in [-confetti::BOUNCE, 0., confetti::BOUNCE] {
                let centre_y = centre.1 + bounce;
                assert!(
                    centre_y - disc >= 0. && centre_y + disc <= confetti::PLATE_HEIGHT,
                    "form {form} cut {cut}: the backing leaves the plate at {centre_y}"
                );
                for outline in confetti::rim_outline(
                    form,
                    (centre.0, centre_y),
                    radius,
                    confetti::rim_width(Density::Expanded),
                ) {
                    for (x, y) in outline {
                        assert!((0. ..=confetti::PLATE_WIDTH).contains(&x));
                        assert!((0. ..=confetti::PLATE_HEIGHT).contains(&y));
                    }
                }
            }
            let ground = confetti::backing_ink(cut, reading, ColorMode::Full, hue).is_some();
            assert_eq!(ground, confetti::clamped_cut(cut) > 0);
        }
    }
    // The rim kept for the burst and nested squares on an ink backing stays
    // inside the 1.2r disc at either end of the bounce.
    for form in [1u8, 2] {
        for cut in [2u8, 3] {
            let centre = confetti::motif_centre(Density::Expanded);
            for bounce in [-confetti::BOUNCE, 0., confetti::BOUNCE] {
                let centre_y = centre.1 + bounce;
                for outline in confetti::rim_outline(
                    form,
                    (centre.0, centre_y),
                    confetti::motif_radius(Density::Expanded),
                    confetti::rim_width(Density::Expanded),
                ) {
                    for (x, y) in outline {
                        let distance = ((x - centre.0).powi(2) + (y - centre_y).powi(2)).sqrt();
                        assert!(
                            distance <= confetti::backing_disc_radius(Density::Expanded) + 1e-3,
                            "form {form} cut {cut}: rim {distance}"
                        );
                    }
                }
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
        tall > confetti::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_confetti_art_stays_on_the_physical_left_under_rtl() {
    let identity = confetti_identity("agent-tubes");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The art canvas is the plate inside its border in both directions, and the
    // tab's art box leads from the physical left.
    assert_eq!(ltr.mask, confetti::art_box(ltr.rect));
    assert_eq!(rtl.mask, confetti::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + confetti::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + confetti::TAB.inset);
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_confetti_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no dots, label, motif or far end are drawn (H-06).
    let treatment = Treatment::new(confetti::TREATMENT).unwrap();
    let mut identity = confetti_identity("agent-tubes");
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
    assert_eq!(expanded.rect.width(), 366.);
    assert_eq!(expanded.rect.height(), 105.);
    // The plate is still measured; only its art goes.
    assert_eq!(expanded.mask, confetti::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its motif box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, confetti::tab_box(tab.rect, confetti::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(confetti::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 366.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_confetti() {
    let callsign = commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let confetti = callsign.at_treatment(Treatment::new(confetti::TREATMENT).unwrap());
    assert_eq!(confetti.owner, callsign.owner);
    assert_eq!(confetti.slot, callsign.slot);
    assert_eq!(confetti.suffix, callsign.suffix);
    assert_eq!(confetti.label, callsign.label);
    assert_eq!(
        confetti.art.treatment,
        Treatment::new(confetti::TREATMENT).unwrap()
    );
    let inputs = confetti.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (1, 0, 1, 375_863_394)
    );
    assert_eq!(confetti.art.hash, callsign.art.hash);
}

#[test]
fn the_motif_is_fixed_across_activity() {
    // The plate's geometry, backing and folded motif are the same while the
    // agent works and while it is idle; only a working agent's expanded plate
    // may bounce its motif, and a paused or reduced-motion plate stands at the
    // midpoint y = 39 (PRD §44).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(confetti::TREATMENT).unwrap();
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
        "the rest-frame plate geometry is fixed"
    );
    assert_eq!(&working.2, &idle.2, "the folded motif is fixed");
    // The frozen motif stands at the midpoint y = 39.
    assert_eq!(confetti::bounce(false), 0.);
    assert_eq!(confetti::bounce_at(0.), 0.);
    assert_eq!(confetti::MOTIF_Y + confetti::bounce(false), 39.);
}

#[test]
fn confetti_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(confetti::TREATMENT).unwrap();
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
    assert_eq!(confetti::bounce(paused.animates), 0.);
    // A theme change moves the words and never the geometry or the paper: the
    // Atlas paper and stops are the same in both themes while the theme's own
    // text colour answers each one.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the paper field does not follow the theme"
    );
    assert_eq!(
        dark_reading.stock, light_reading.stock,
        "the paper label does not follow the theme"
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
    // Removing the neighbour leaves the survivor's motif untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the field, the
    // rail, 77 dots, the cropped disc, six lines, three label slabs and the
    // zigzag, plus `C`'s backing, a possible rim (clipped to three bars for
    // `C = 2`) and the motif. A native frame and GPU cost measurement stays
    // owed on #1384.
    assert_eq!(confetti::DOTS, 77);
    assert_eq!(
        confetti::MAX_PRIMITIVES,
        confetti::DOTS + 1 + 1 + 1 + confetti::STROKE_LINES + 3 + 1 + 3 + 3 + 2
    );
    assert_eq!(confetti::MAX_PRIMITIVES, 98);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = confetti::primitive_count(form, cut, Density::Expanded);
            let tab = confetti::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= confetti::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= confetti::MAX_PRIMITIVES, "{tab}");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, confetti::MAX_PRIMITIVES);
    // The widest frame is the nested squares over `C = 2`'s three clipped bars.
    assert_eq!(
        confetti::primitive_count(2, 2, Density::Expanded),
        confetti::MAX_PRIMITIVES
    );
    // The pinned fixture 01 frame: F = 1 (the burst: one fill), C = 0 (plain
    // ground, no rim): the base and the burst.
    let base = confetti::DOTS + 1 + 1 + 1 + confetti::STROKE_LINES + 3 + 1;
    assert_eq!(confetti::primitive_count(1, 0, Density::Expanded), base + 1);
    assert_eq!(confetti::primitive_count(1, 0, Density::Tab), 1);
    // Fixture 20's folded tab: the ink disc, the clipped rim and the burst.
    assert_eq!(confetti::primitive_count(1, 3, Density::Tab), 1 + 1 + 1);
}
