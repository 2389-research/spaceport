// ABOUTME: Pins Workplace's QA-20 contract (Atlas vintageArt i = 6, D4.42): the twenty fixtures, 200% text, overflow, exhaustion and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use super::workplace::{
    TEXT_SIZE, advance, hue_of, placed, reading_of, rest_y, roles, room, shape_at, shape_bounds,
    text, workplace_identity,
};
use crate::identity::workplace;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::contrast::ratio;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_workplaces() {
    let treatment = Treatment::new(workplace::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Theme, &theme);
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        plates.insert(shape_at(
            inputs.form,
            inputs.cut,
            Density::Expanded,
            rest_y(),
        ));
        folded.insert(shape_at(inputs.form, inputs.cut, Density::Tab, rest_y()));
        // The plate's own pigments: the enamel-mapped field, the dye, the two
        // held outline inks, the paper and one index-tab stock.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            workplace::outline_ink(reading, ColorMode::Full, hue),
            workplace::shadow_ink(reading, ColorMode::Full, hue),
            workplace::paint_ink(workplace::PAPER, reading, ColorMode::Full, hue),
            workplace::paint_ink(
                workplace::INDEX[usize::from(inputs.form) % workplace::INDEX.len()],
                reading,
                ColorMode::Full,
                hue,
            ),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a Workplace plate");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a design");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn workplace_grows_its_plate_at_two_hundred_percent_text() {
    let identity = workplace_identity("Sidebar rewrite");
    assert_eq!(
        measure::expanded_height(Style::Workplace, TEXT_SIZE),
        workplace::PLATE_HEIGHT
    );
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
    let expected = workplace::plate_height(big);
    assert!(
        expected > workplace::PLATE_HEIGHT,
        "the 200% content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), workplace::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Workplace, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, workplace::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > workplace::TAB.height);
}

#[test]
fn the_corner_band_covers_the_workplace_plate_and_keeps_the_art_inside() {
    let style = Style::Workplace;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        workplace::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), workplace::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), workplace::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - workplace::EXPANDED.width,
        0.,
        workplace::EXPANDED.width,
        workplace::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // Every icon class and object, the bar, buttons, notebook, paper, index
    // tabs, binding and pointer stay inside the 370 × 118 plate.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for shape in workplace::expanded_shapes(
                form,
                cut,
                workplace::LINE_SIZE,
                workplace::PLATE_WIDTH,
                workplace::PLATE_HEIGHT,
                rest_y(),
            ) {
                let (left, top, right, bottom) = shape_bounds(&shape);
                assert!(
                    left >= 0.
                        && top >= 0.
                        && right <= workplace::PLATE_WIDTH
                        && bottom <= workplace::PLATE_HEIGHT,
                    "form {form} cut {cut} leaves the plate: {left}..{right}, {top}..{bottom}"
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
        tall > workplace::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_workplace_art_stays_on_the_physical_left_under_rtl() {
    let identity = workplace_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    assert_eq!(ltr.mask, workplace::art_box(ltr.rect));
    assert_eq!(rtl.mask, workplace::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + workplace::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + workplace::TAB.inset);
    assert_eq!(rtl_tab.display.line, tab.display.line);
    assert_eq!(
        roles(&rtl.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn an_exhausted_workspace_keeps_the_workplace_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no notebook, icon, binding or pointer is drawn (H-06).
    let treatment = Treatment::new(workplace::TREATMENT).unwrap();
    let mut identity = workplace_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.height(), 118.);
    assert_eq!(expanded.mask, workplace::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, workplace::tab_box(tab.rect, workplace::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(workplace::TREATMENT).unwrap();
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
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_workplace() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let notebook = callsign.at_treatment(Treatment::new(workplace::TREATMENT).unwrap());
    assert_eq!(notebook.owner, callsign.owner);
    assert_eq!(notebook.slot, callsign.slot);
    assert_eq!(notebook.suffix, callsign.suffix);
    assert_eq!(notebook.label, callsign.label);
    assert_eq!(
        notebook.art.treatment,
        Treatment::new(workplace::TREATMENT).unwrap()
    );
    let inputs = notebook.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (2, 0, 2, 4_068_277_231)
    );
    assert_eq!(notebook.art.hash, callsign.art.hash);
}

#[test]
fn the_workplace_pointer_is_fixed_across_activity_and_only_it_moves() {
    // The notebook, controls, index tabs, binding, icon and folded strip are
    // the same while the agent works and while it is idle; only a working
    // agent's expanded plate may run its pointer, and a paused plate stands at
    // the rest frame (D4.42).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(workplace::TREATMENT).unwrap();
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
            shape_at(inputs.form, inputs.cut, Density::Expanded, rest_y()),
            shape_at(inputs.form, inputs.cut, Density::Tab, rest_y()),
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
        "the pinned rest-frame plate geometry is fixed"
    );
    assert_eq!(&working.2, &idle.2, "the folded strip is fixed");
    assert_eq!(workplace::clock(false, Density::Expanded), 0.);
    assert_eq!(workplace::clock(true, Density::Tab), 0.);
    assert_eq!(workplace::triangle_y(0.), 44.);
    // Only the pointer's y changes across frames; every earlier shape and the
    // pointer's violet ink stand still, and the folded tab never reads the
    // clock.
    let inputs = working.0.inputs.expect("the owner holds a dye");
    let rest = shape_at(inputs.form, inputs.cut, Density::Expanded, rest_y());
    let moved = shape_at(
        inputs.form,
        inputs.cut,
        Density::Expanded,
        workplace::triangle_y(std::f64::consts::FRAC_PI_4),
    );
    assert_eq!(rest.len(), moved.len());
    // The pointer is the last shape: three points (six values) and one ink.
    let pointer = 7;
    assert_eq!(
        rest[..rest.len() - pointer],
        moved[..moved.len() - pointer],
        "only the pointer changes across frames"
    );
    assert_ne!(rest, moved, "the pointer bobs");
    assert_eq!(
        rest[rest.len() - 1],
        moved[moved.len() - 1],
        "the pointer keeps its violet ink"
    );
    assert_ne!(
        rest[rest.len() - 6],
        moved[moved.len() - 6],
        "the pointer's leading y moves"
    );
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Tab, rest_y()),
        shape_at(
            inputs.form,
            inputs.cut,
            Density::Tab,
            workplace::triangle_y(std::f64::consts::FRAC_PI_4),
        ),
        "the folded tab never reads the clock"
    );
}

#[test]
fn workplace_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(workplace::TREATMENT).unwrap();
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
    let plate = shape_at(inputs.form, inputs.cut, Density::Expanded, rest_y());
    let folded = shape_at(inputs.form, inputs.cut, Density::Tab, rest_y());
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
    assert_eq!(workplace::clock(paused.animates, Density::Expanded), 0.);
    // A theme change moves the words and never the geometry: the vintage
    // enamel maps the same pale field from the dye in both themes, while each
    // theme's words answer their own foreground.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the vintage enamel field comes from the dye, not the theme"
    );
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the field"
    );
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
    assert_eq!(dark_reading.mark, light_reading.mark);
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Expanded, rest_y()),
        plate
    );
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Tab, rest_y()),
        folded
    );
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
    // Removing the neighbour leaves the survivor's window untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Expanded, rest_y()),
        plate
    );
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Tab, rest_y()),
        folded
    );
}
