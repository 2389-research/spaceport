// ABOUTME: Pins Interchange's QA-20 contract (Atlas volumeArt ix = 5, PRD §46): twenty fixtures, overflow, capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the canvas's own.
use super::*;

use super::interchange::{
    TEXT_SIZE, advance, interchange_identity, placed, reading_of, roles, room, shape, text,
};
use crate::identity::interchange;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use palette::DYES;
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_interchanges() {
    let treatment = Treatment::new(interchange::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate itself: the arrow's rotation, the route's detour and split,
        // the stops, the housing and the paper ring.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the dark paper, the accent the route and
        // the sign take, the light ink the stops take, the marker's third ink,
        // the arrow's and the ordinal's inks.
        let theme = Theme::builtin("Default").expect("the default theme");
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        let hue = interchange::hue(Tint::Theme, &theme);
        let accent = interchange::route_stroke(reading, ColorMode::Full, hue);
        inks.insert((
            reading.ground,
            accent,
            interchange::stop_fill(reading, ColorMode::Full, hue),
            interchange::marker_fill(reading, ColorMode::Full, hue),
            interchange::arrow_ink(reading, ColorMode::Full, hue, accent),
            interchange::ordinal_ink(reading, ColorMode::Full, hue, accent),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a plate");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a sign");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five forms and all four housings appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn interchange_grows_its_plate_above_the_route_band_at_two_hundred_percent_text() {
    // Interchange's route takes a band at the plate's foot: a plate grown for
    // larger text adds the content height with the anchor's padding and the
    // band, so the words never cross the line (Atlas `volumeArt` `ix = 5`,
    // AX-02).
    let identity = interchange_identity("Sidebar rewrite");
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
    let content =
        interchange::host_size(big) + interchange::PROJECT_SCALE * big + interchange::EXPANDED.gap;
    let expected = content + 2. * interchange::V_PAD + interchange::ART_BAND;
    assert!(
        content > interchange::EXPANDED.height - interchange::ART_BAND,
        "the content outgrows the standard plate's words band: {content}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), interchange::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Interchange, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert!(
        placement.rect.height() - interchange::ART_BAND >= content + 2. * interchange::V_PAD - 0.01
    );
    assert_eq!(placement.mask, interchange::art_box(placement.rect));
    // The folded tab draws no route, so it grows with the body line alone.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > interchange::TAB.height);
}

#[test]
fn the_corner_band_covers_the_interchange_plate_and_its_route() {
    let style = Style::Interchange;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        interchange::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), interchange::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), interchange::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - interchange::EXPANDED.width,
        0.,
        interchange::EXPANDED.width,
        interchange::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The canvas is the plate's own 399 × 101, one unit per plate pixel: the
    // sign, its housing and the route sit inside the plate, whichever form and
    // cut.
    assert_eq!(interchange::CANVAS_WIDTH, interchange::PLATE_WIDTH);
    assert_eq!(interchange::CANVAS_HEIGHT, interchange::PLATE_HEIGHT);
    let (sx, sy) = interchange::SIGN_CENTRE;
    let radius = interchange::SIGN_RADIUS;
    assert!(sx - radius >= 0., "the sign leaves the plate's edge");
    assert!(sx + radius <= interchange::PLATE_WIDTH);
    assert!(sy - radius >= 0. && sy + radius <= interchange::PLATE_HEIGHT);
    for form in 0..5u8 {
        for &(x, y) in &interchange::route(form) {
            assert!((0. ..=interchange::PLATE_WIDTH).contains(&x), "{x}");
            let reach = interchange::ROUTE_STROKE / 2.;
            assert!(
                y - reach >= 0. && y + reach <= interchange::PLATE_HEIGHT,
                "{y}"
            );
        }
        // The route's own band is the plate's foot, below the words.
        let top = interchange::PLATE_HEIGHT - interchange::ROUTE_TOP;
        assert!((top - interchange::ART_BAND).abs() < 1e-3, "{top}");
    }
    assert_eq!(interchange::ROUTE_TOP, 67.);
    assert_eq!(interchange::ART_BAND, 34.);
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > interchange::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_interchange_art_stays_on_the_physical_left_under_rtl() {
    let identity = interchange_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The wayfinding canvas is the plate inside its border in both directions,
    // and the tab's sign box leads from the physical left.
    assert_eq!(ltr.mask, interchange::art_box(ltr.rect));
    assert_eq!(rtl.mask, interchange::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + interchange::TAB.inset);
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
        rtl_tab.rect.left + interchange::TAB.inset
    );
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_interchange_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no sign, route or marker is drawn (H-06).
    let treatment = Treatment::new(interchange::TREATMENT).unwrap();
    let mut identity = interchange_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 399.);
    assert_eq!(expanded.rect.height(), 101.);
    // The plate is still measured; only its art goes.
    assert_eq!(expanded.mask, interchange::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its sign box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, interchange::tab_box(tab.rect, interchange::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(interchange::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 399.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_interchange() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let wayside = callsign.at_treatment(Treatment::new(interchange::TREATMENT).unwrap());
    assert_eq!(wayside.owner, callsign.owner);
    assert_eq!(wayside.slot, callsign.slot);
    assert_eq!(wayside.suffix, callsign.suffix);
    assert_eq!(wayside.label, callsign.label);
    assert_eq!(
        wayside.art.treatment,
        Treatment::new(interchange::TREATMENT).unwrap()
    );
    let inputs = wayside.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (4, 0, 4, 2_896_630_838)
    );
    assert_eq!(wayside.art.hash, callsign.art.hash);
}

#[test]
fn the_arrow_and_the_route_are_fixed_across_activity() {
    // The arrow's rotation, the sign's housing and the route's stops are the
    // same while the agent works and while it is idle; only a working agent's
    // expanded plate may move the marker along the route, and a paused or
    // reduced-motion plate stands at the Atlas's rest frame (PRD §46).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(interchange::TREATMENT).unwrap();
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
            (
                interchange::arrow_angle(inputs.form),
                interchange::detour(inputs.form),
            ),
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
    assert_eq!(
        &working.3, &idle.3,
        "the arrow and the detour are the hash's, not the activity's"
    );
    assert_eq!(&working.1, &idle.1, "the route's plate does not move");
    assert_eq!(&working.2, &idle.2, "the folded sign is fixed");
    // The paused marker stands at the Atlas's rest frame.
    for form in 0..5u8 {
        assert_eq!(interchange::marker(form, false), Some((0., 86.)));
        assert_eq!(interchange::marker_at(form, 0.), Some((0., 86.)));
    }
}

#[test]
fn interchange_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(interchange::TREATMENT).unwrap();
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
    for form in 0..5u8 {
        assert_eq!(interchange::marker(form, paused.animates), Some((0., 86.)));
    }
    // A theme change moves the words and, through the Atlas's 6.2% paper nudge,
    // the stock; it never moves the dye, the geometry or the drawing. The plate
    // stands on its dark study in both themes.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    for (name, reading) in [("dark", dark_reading), ("light", light_reading)] {
        assert_eq!(reading.mark, DYES[usize::from(inputs.dye)]);
        assert!(
            ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: the dye reads on the dark study"
        );
        assert!(
            luminance(reading.ground) < 0.32,
            "{name}: the study's paper is dark"
        );
    }
    assert_ne!(
        dark_reading.ground, light_reading.ground,
        "the dark theme's 6.2% paper nudge answers its theme"
    );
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
    assert_eq!(
        fitted, "agent-tubes nightlies",
        "the renamed project fits whole"
    );
    // Removing the neighbour leaves the survivor's sign, route and marker
    // untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the route's
    // stroke, the six stops' fills and rings, the marker's fill and ring, the
    // sign's housing, the C = 3 paper ring and the arrow's filled polygon. A
    // native frame and GPU cost measurement stays owed on #1384.
    assert_eq!(interchange::STOPS, 6);
    assert_eq!(interchange::MAX_PRIMITIVES, 18);
    assert_eq!(
        interchange::MAX_PRIMITIVES,
        1 + 2 * 6 + 2 + 1 + 1 + 1,
        "the route, the ringed stops, the ringed marker, the housing, the ring and the arrow"
    );
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = interchange::primitive_count(form, cut, Density::Expanded);
            let tab = interchange::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= interchange::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= interchange::MAX_PRIMITIVES, "{tab}");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, interchange::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 4 (the north-east arrow at the 74-unit
    // detour) and C = 0 (the disc with no ring): the route, six ringed stops,
    // the ringed marker, one housing and the arrow.
    assert_eq!(
        interchange::primitive_count(4, 0, Density::Expanded),
        1 + 2 * 6 + 2 + 1 + 1
    );
    assert_eq!(interchange::primitive_count(4, 0, Density::Tab), 1 + 1);
    assert_eq!(interchange::primitive_count(4, 3, Density::Tab), 1 + 1 + 1);
}
