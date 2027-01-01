// ABOUTME: Pins Photon's QA-20 contract (Atlas vintageArt i = 7, D4.43): the twenty fixtures, 200% text, overflow, exhaustion and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use super::photon::{
    TEXT_SIZE, advance, hue_of, photon_identity, placed, reading_of, roles, room, shape_at, text,
};
use crate::identity::photon;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::contrast::ratio;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The bounding box of one shape, `(left, top, right, bottom)`, including its
/// stroke width.
fn shape_bounds(shape: &photon::Shape) -> (f32, f32, f32, f32) {
    match shape {
        photon::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        photon::Shape::RoundRect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
    }
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_photons() {
    let treatment = Treatment::new(photon::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Theme, &theme);
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        plates.insert(shape_at(inputs.form, inputs.cut, Density::Expanded, 0.));
        folded.insert(shape_at(inputs.form, inputs.cut, Density::Tab, 0.));
        // The plate's own pigments: the enamel-mapped field, the dye, the
        // header stops, the blue, the tag bar and the folded grid's dark
        // ground.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            photon::header_stops(reading, ColorMode::Full, hue),
            photon::paint_ink(photon::BLUE, reading, ColorMode::Full, hue),
            photon::tag_color(inputs.form),
            photon::paint_ink(photon::DARK, reading, ColorMode::Full, hue),
        ));
        assert!(!photon::wiring(usize::from(inputs.index)).is_empty());
        assert!(!photon::cell_active(usize::from(inputs.index), 9));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a Photon plate");
    assert_eq!(folded.len(), 20, "the folded grids repeat a design");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye and map");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
    let distinct_maps: std::collections::BTreeSet<&str> = photon::WIRING.iter().copied().collect();
    assert_eq!(distinct_maps.len(), 20);
}

#[test]
fn photon_grows_its_plate_at_two_hundred_percent_text() {
    let identity = photon_identity("Sidebar rewrite");
    assert_eq!(
        measure::expanded_height(Style::Photon, TEXT_SIZE),
        photon::PLATE_HEIGHT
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
    let expected = photon::plate_height(big);
    assert!(
        expected > photon::PLATE_HEIGHT,
        "the 200% content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), photon::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Photon, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, photon::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > photon::TAB.height);
}

#[test]
fn the_corner_band_covers_the_photon_plate_and_keeps_every_shape_inside() {
    let style = Style::Photon;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        photon::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), photon::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), photon::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - photon::EXPANDED.width,
        0.,
        photon::EXPANDED.width,
        photon::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // Every form, cut and bar clock stays inside the 374 × 106 plate.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for elapsed in [0., 0.6, 1.3] {
                let mut shapes = photon::expanded_plate_shapes(
                    photon::LINE_SIZE,
                    photon::PLATE_WIDTH,
                    photon::PLATE_HEIGHT,
                );
                shapes.extend(photon::expanded_shapes(
                    form,
                    cut,
                    photon::LINE_SIZE,
                    photon::PLATE_WIDTH,
                    photon::PLATE_HEIGHT,
                    elapsed,
                ));
                for shape in shapes {
                    let (left, top, right, bottom) = shape_bounds(&shape);
                    assert!(
                        left >= 0.
                            && top >= 0.
                            && right <= photon::PLATE_WIDTH
                            && bottom <= photon::PLATE_HEIGHT,
                        "form {form} cut {cut} leaves the plate: {left}..{right}, {top}..{bottom}"
                    );
                }
            }
            for shape in photon::tab_shapes(photon::TAB.width, photon::TAB.height)
                .into_iter()
                .chain(photon::tab_grid_shapes(form, cut))
            {
                let (left, top, right, bottom) = shape_bounds(&shape);
                assert!(
                    left >= 0.
                        && top >= 0.
                        && right <= photon::TAB.width
                        && bottom <= photon::TAB.height,
                    "tab form {form} cut {cut} leaves the tab: {left}..{right}, {top}..{bottom}"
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
        tall > photon::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_photon_art_stays_on_the_physical_left_under_rtl() {
    let identity = photon_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    assert_eq!(ltr.mask, photon::art_box(ltr.rect));
    assert_eq!(rtl.mask, photon::art_box(rtl.rect));
    assert_eq!(rtl.mask, rtl.rect);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + photon::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + photon::TAB.inset);
    assert_eq!(rtl_tab.display.line, tab.display.line);
    assert_eq!(
        roles(&rtl.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn an_exhausted_workspace_keeps_the_photon_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate layer
    // and its words stay, and no map, meter or grid is drawn (H-06).
    let treatment = Treatment::new(photon::TREATMENT).unwrap();
    let mut identity = photon_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 374.);
    assert_eq!(expanded.rect.height(), 106.);
    assert_eq!(expanded.mask, photon::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, photon::tab_box(tab.rect, photon::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(photon::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 374.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_photon() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let photon_id = callsign.at_treatment(Treatment::new(photon::TREATMENT).unwrap());
    assert_eq!(photon_id.owner, callsign.owner);
    assert_eq!(photon_id.slot, callsign.slot);
    assert_eq!(photon_id.suffix, callsign.suffix);
    assert_eq!(photon_id.label, callsign.label);
    assert_eq!(
        photon_id.art.treatment,
        Treatment::new(photon::TREATMENT).unwrap()
    );
    let inputs = photon_id.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (3, 0, 3, 983_937_545)
    );
    assert_eq!(photon_id.art.hash, callsign.art.hash);
}

#[test]
fn the_meter_and_map_are_fixed_across_activity_and_only_bars_move() {
    // The plate, map, controls and folded grid are the same while the agent
    // works and while it is idle; only a working agent's expanded meter may
    // run its clock, and a paused plate stands at the rest frame (D4.43).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(photon::TREATMENT).unwrap();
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
            shape_at(inputs.form, inputs.cut, Density::Expanded, 0.),
            shape_at(inputs.form, inputs.cut, Density::Tab, 0.),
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
    assert_eq!(&working.2, &idle.2, "the folded grid is fixed");
    assert_eq!(photon::clock(false, Density::Expanded), 0.);
    assert_eq!(photon::clock(true, Density::Tab), 0.);
    // Only the eight bar heights change with the clock; the rest of the
    // plate is identical, and the folded tab never reads the clock.
    let inputs = working.0.inputs.expect("the owner holds a dye");
    let rest = shape_at(inputs.form, inputs.cut, Density::Expanded, 0.);
    let later = shape_at(inputs.form, inputs.cut, Density::Expanded, 0.7);
    assert_ne!(rest, later, "the meter bars move with the clock");
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Tab, 0.),
        shape_at(inputs.form, inputs.cut, Density::Tab, 0.7),
        "the folded tab never reads the clock"
    );
}

#[test]
fn photon_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(photon::TREATMENT).unwrap();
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
    let plate = shape_at(inputs.form, inputs.cut, Density::Expanded, 0.);
    let folded = shape_at(inputs.form, inputs.cut, Density::Tab, 0.);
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
    assert_eq!(photon::clock(paused.animates, Density::Expanded), 0.);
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
        shape_at(inputs.form, inputs.cut, Density::Expanded, 0.),
        plate
    );
    assert_eq!(shape_at(inputs.form, inputs.cut, Density::Tab, 0.), folded);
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
    // Removing the neighbour leaves the survivor's plate untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Expanded, 0.),
        plate
    );
    assert_eq!(shape_at(inputs.form, inputs.cut, Density::Tab, 0.), folded);
}
