// ABOUTME: Pins Ready's QA-20 contract (Atlas vintageArt i = 10, D5.46): the twenty fixtures, 200% text, overflow, exhaustion and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use super::ready::{
    HOST, ORDINAL, PROJECT, TEXT_SIZE, advance, hue_of, placed, reading_of, ready_identity, roles,
    room, shape_at, shape_bounds, text,
};
use crate::identity::ready;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::contrast::ratio;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_ready_plates() {
    let treatment = Treatment::new(ready::TREATMENT).unwrap();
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
        // The plate's own pigments: the enamel-mapped screen and phosphor, the
        // shared word inks and the held bright surround and pet.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.text,
            reading.muted,
            ready::phosphor_ink(reading, ColorMode::Full, hue),
            ready::paint_ink(ready::PHOSPHOR, reading, ColorMode::Full, hue),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a Ready plate");
    assert_eq!(folded.len(), 20, "the folded strips repeat a design");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn ready_grows_its_plate_at_two_hundred_percent_text() {
    let identity = ready_identity(PROJECT);
    assert_eq!(
        measure::expanded_height(Style::Ready, TEXT_SIZE),
        ready::PLATE_HEIGHT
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
    let expected = ready::plate_height(big);
    assert!(
        expected > ready::PLATE_HEIGHT,
        "the 200% content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), ready::EXPANDED.width);
    assert_eq!(measure::expanded_height(Style::Ready, big), expected);
    assert_eq!(placement.mask, ready::art_box(placement.rect));
    assert_eq!(
        ready::screen_height(big),
        ready::plate_height(big) - ready::SCREEN_TOP - ready::SCREEN_BOTTOM
    );
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > ready::TAB.height);
}

#[test]
fn the_corner_band_covers_the_ready_plate_and_keeps_the_art_inside() {
    let style = Style::Ready;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        ready::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), ready::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), ready::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - ready::EXPANDED.width,
        0.,
        ready::EXPANDED.width,
        ready::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // Every pet mask, the screen, the cursor and every word stay inside the
    // 355 × 110 plate at every instant of the clock.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for elapsed in [0., 0.1, 0.58, 1.6] {
                for shape in ready::expanded_shapes(
                    form,
                    cut,
                    (PROJECT, HOST, ORDINAL),
                    ready::LINE_SIZE,
                    ready::PLATE_WIDTH,
                    ready::PLATE_HEIGHT,
                    elapsed,
                ) {
                    let (left, top, right, bottom) = shape_bounds(&shape);
                    assert!(
                        left >= 0.
                            && top >= 0.
                            && right <= ready::PLATE_WIDTH
                            && bottom <= ready::PLATE_HEIGHT,
                        "form {form} cut {cut} leaves the plate: {left}..{right}, {top}..{bottom}"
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
    let tall = measure::expanded_height(style, 28.);
    assert!(
        tall > ready::EXPANDED.height,
        "the plate grows at 28 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_ready_art_stays_on_the_physical_left_under_rtl() {
    let identity = ready_identity(PROJECT);
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    assert_eq!(ltr.mask, ready::art_box(ltr.rect));
    assert_eq!(rtl.mask, ready::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + ready::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + ready::TAB.inset);
    assert_eq!(rtl_tab.display.line, tab.display.line);
    assert_eq!(
        roles(&rtl.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn an_exhausted_workspace_keeps_the_ready_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no surround, screen, pet or cursor is drawn (H-06).
    let treatment = Treatment::new(ready::TREATMENT).unwrap();
    let mut identity = ready_identity(PROJECT);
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
    assert_eq!(expanded.rect.width(), 355.);
    assert_eq!(expanded.rect.height(), 110.);
    assert_eq!(expanded.mask, ready::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, ready::tab_box(tab.rect, ready::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(ready::TREATMENT).unwrap();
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
    let expanded_placed = placed(&identity, Density::Expanded);
    assert_eq!(expanded_placed.rect.width(), 355.);
    let words = visible_text(&expanded_placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_ready() {
    let callsign = commit(FIRST, PROJECT, "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let drawn = callsign.at_treatment(Treatment::new(ready::TREATMENT).unwrap());
    assert_eq!(drawn.owner, callsign.owner);
    assert_eq!(drawn.slot, callsign.slot);
    assert_eq!(drawn.suffix, callsign.suffix);
    assert_eq!(drawn.label, callsign.label);
    assert_eq!(
        drawn.art.treatment,
        Treatment::new(ready::TREATMENT).unwrap()
    );
    let inputs = drawn.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (1, 0, 1, 3_750_142_791)
    );
    assert_eq!(drawn.art.hash, callsign.art.hash);
}

#[test]
fn the_block_cursor_is_fixed_across_activity_and_only_it_moves() {
    // The surround, screen, pet and words are the same while the agent works
    // and while it is idle; only a working agent's expanded plate may run its
    // cursor, and a paused plate stands at the rest frame (D5.46).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(ready::TREATMENT).unwrap();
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
    assert_eq!(&working.2, &idle.2, "the folded strip is fixed");
    assert_eq!(ready::clock(false, Density::Expanded), 0.);
    assert_eq!(ready::clock(true, Density::Tab), 0.);
    // Only the cursor moves with the clock: every other shape is the same at a
    // hidden instant and at rest, and the folded tab never reads it.
    let inputs = working.0.inputs.expect("the owner holds a dye");
    let rest = shape_at(inputs.form, inputs.cut, Density::Expanded, 0.);
    let moved = shape_at(inputs.form, inputs.cut, Density::Expanded, 0.6);
    assert_eq!(rest.len(), moved.len() + 5, "one rectangle's five values");
    assert_ne!(rest, moved, "the cursor reads differently as time moves");
    let before = ready::expanded_shapes(
        inputs.form,
        inputs.cut,
        (PROJECT, HOST, ORDINAL),
        ready::LINE_SIZE,
        ready::PLATE_WIDTH,
        ready::PLATE_HEIGHT,
        0.,
    );
    let after = ready::expanded_shapes(
        inputs.form,
        inputs.cut,
        (PROJECT, HOST, ORDINAL),
        ready::LINE_SIZE,
        ready::PLATE_WIDTH,
        ready::PLATE_HEIGHT,
        1.2,
    );
    for shape in &after {
        assert!(
            before.contains(shape),
            "a non-cursor shape moved with the clock: {shape:?}"
        );
    }
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Tab, 0.),
        shape_at(inputs.form, inputs.cut, Density::Tab, 1.2),
        "the folded tab never reads the clock"
    );
}

#[test]
fn ready_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(ready::TREATMENT).unwrap();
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
    assert_eq!(ready::clock(paused.animates, Density::Expanded), 0.);
    // A theme change moves the words and never the geometry: the vintage enamel
    // maps the same dark screen from the dye in both themes, while each theme's
    // words answer their own foreground.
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
        "the dark theme's words read on the screen"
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
    let renamed_placed = placed(&renamed, Density::Expanded);
    assert_eq!(text(&renamed_placed.display, Role::Ordinal), Some("#2"));
    let fitted = renamed_placed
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

#[test]
fn a_long_supported_title_elides_to_the_bitmap_room_and_an_unsupported_one_falls_back() {
    // A 15-character ASCII title fits the 187-unit bitmap project room; one
    // more character elides with the middle mark, which is not in the pixel
    // table, and the run draws natively as a whole.
    let identity = ready_identity("MMMMMMMMMMMMMMM");
    let fits = placed(&identity, Density::Expanded);
    assert_eq!(fits.display.project.as_deref(), Some("MMMMMMMMMMMMMMM"));
    let long = ready_identity("FFFFFFFFFFFFFFFF");
    let elided = placed(&long, Density::Expanded);
    let fitted = elided
        .display
        .project
        .as_deref()
        .expect("the long title keeps an elided project");
    assert!(fitted.contains(spaceport_truncate::ELLIPSIS), "{fitted:?}");
    assert!(!ready::title_bitmap_supports(fitted));
    // A CJK title is not in the pixel table and shapes natively in the title
    // column.
    let wide = ready_identity("端末のアイデンティティを書き直す");
    let cjk = placed(&wide, Density::Expanded);
    let fitted = cjk
        .display
        .project
        .as_deref()
        .expect("the CJK title keeps its project");
    assert!(!ready::title_bitmap_supports(fitted));
    // The bitmap title run omits an unsupported title and keeps the pet,
    // screen and other words.
    let shapes = ready::expanded_shapes(
        1,
        0,
        ("端末", HOST, ORDINAL),
        ready::LINE_SIZE,
        ready::PLATE_WIDTH,
        ready::PLATE_HEIGHT,
        0.,
    );
    assert!(shapes.len() < shape_at(1, 0, Density::Expanded, 0.).len());
    assert!(
        ready::title_shapes("端末", TEXT_SIZE, 0., 0.).is_empty(),
        "an unsupported title draws no pixel glyphs"
    );
    assert!(ready::host_shapes("café", TEXT_SIZE, 0., 0.).is_empty());
    assert!(!ready::host_shapes(HOST, TEXT_SIZE, 0., 0.).is_empty());
}

#[test]
fn a_ready_host_that_crosses_the_tab_lead_elides_before_x_239() {
    // The Atlas sets no host maximum; the app fits the host to the 174 units
    // between its lead at x = 65 and the TAB lead at x = 239.
    let long = "a-very-long-host-name-that-crosses-the-tab-line";
    let identity = commit(FIRST, PROJECT, long, Some(1), Some("KJ"))
        .at_treatment(Treatment::new(ready::TREATMENT).unwrap());
    let long_placed = placed(&identity, Density::Expanded);
    let part = long_placed
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Host)
        .expect("the host is drawn");
    let width = ready::host_bitmap_advance(&part.text, TEXT_SIZE)
        .unwrap_or_else(|| advance(Role::Host, &part.shaped(), ready::host_size(TEXT_SIZE)));
    assert!(width <= ready::HOST_MAX_WIDTH + 0.5, "{width} > 174");
    // The fixture's own 7-character host fits as pixels.
    let fixture = ready_identity(PROJECT);
    let fixture_placed = placed(&fixture, Density::Expanded);
    let host = fixture_placed
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Host)
        .expect("the host is drawn");
    assert!(ready::host_bitmap_supports(&host.text));
    assert_eq!(
        ready::host_bitmap_advance(&host.text, TEXT_SIZE),
        Some(133.)
    );
}
