// ABOUTME: Pins Breakwater's QA-20 contract (PRD §52): the twenty fixtures, 200% text, overflow, exhaustion and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the woodblock's own.
use super::*;

use super::breakwater::{
    TEXT_SIZE, advance, breakwater_identity, placed, reading_of, roles, room, shape_at, text,
};
use crate::identity::breakwater;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_breakwaters() {
    let treatment = Treatment::new(breakwater::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate's full geometry: the sun, crests, arcs and foreground sea.
        plates.insert(shape_at(inputs.form, inputs.cut, Density::Expanded, 0.));
        folded.insert(shape_at(inputs.form, inputs.cut, Density::Tab, 0.));
        // The plate's own pigments: the lightly dyed paper, the dye, the deep
        // ink, the held sun and the companion sea.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        let hue = super::breakwater::hue_of(Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            breakwater::deep_ink(reading, ColorMode::Full, hue),
            breakwater::sun_ink(reading, ColorMode::Full, hue),
            breakwater::sea_ink(reading, ColorMode::Full, hue),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a woodblock plate");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a design");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn breakwater_grows_its_plate_at_two_hundred_percent_text() {
    let identity = breakwater_identity("Sidebar rewrite");
    assert_eq!(
        measure::expanded_height(Style::Breakwater, TEXT_SIZE),
        breakwater::EXPANDED.height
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
    let content = measure::body_height(big * breakwater::PROJECT_SCALE)
        + measure::body_height(big)
        + breakwater::EXPANDED.gap;
    let expected = content + 2. * breakwater::V_PAD;
    assert!(
        expected > breakwater::EXPANDED.height,
        "the 200% content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), breakwater::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Breakwater, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, breakwater::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > breakwater::TAB.height);
}

#[test]
fn the_corner_band_covers_the_breakwater_plate_and_keeps_the_sun_inside() {
    let style = Style::Breakwater;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        breakwater::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), breakwater::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), breakwater::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - breakwater::EXPANDED.width,
        0.,
        breakwater::EXPANDED.width,
        breakwater::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // Every sun disc stays inside the 392 × 116 plate.
    for form in 0..5u8 {
        let (x, y) = breakwater::sun_centre(form);
        let radius = breakwater::sun_radius(form);
        assert!(
            x - radius >= 0.
                && x + radius <= breakwater::PLATE_WIDTH
                && y - radius >= 0.
                && y + radius <= breakwater::PLATE_HEIGHT,
            "form {form}: the sun leaves the plate"
        );
    }
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > breakwater::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_breakwater_art_stays_on_the_physical_left_under_rtl() {
    let identity = breakwater_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The woodblock canvas is the plate inside its border in both directions,
    // and the tab's 26 px art box leads from the physical left.
    assert_eq!(ltr.mask, breakwater::art_box(ltr.rect));
    assert_eq!(rtl.mask, breakwater::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + breakwater::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + breakwater::TAB.inset);
    assert_eq!(rtl_tab.display.line, tab.display.line);
    assert_eq!(
        roles(&rtl.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn an_exhausted_workspace_keeps_the_breakwater_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no sun, crests or sea are drawn (H-06).
    let treatment = Treatment::new(breakwater::TREATMENT).unwrap();
    let mut identity = breakwater_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 392.);
    assert_eq!(expanded.rect.height(), 116.);
    assert_eq!(expanded.mask, breakwater::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, breakwater::tab_box(tab.rect, breakwater::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(breakwater::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 392.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_breakwater() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let woodblock = callsign.at_treatment(Treatment::new(breakwater::TREATMENT).unwrap());
    assert_eq!(woodblock.owner, callsign.owner);
    assert_eq!(woodblock.slot, callsign.slot);
    assert_eq!(woodblock.suffix, callsign.suffix);
    assert_eq!(woodblock.label, callsign.label);
    assert_eq!(
        woodblock.art.treatment,
        Treatment::new(breakwater::TREATMENT).unwrap()
    );
    let inputs = woodblock.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (4, 0, 4, 3_929_868_148)
    );
    assert_eq!(woodblock.art.hash, callsign.art.hash);
}

#[test]
fn the_foreground_sea_is_fixed_across_activity_and_only_it_moves() {
    // The sun, the six crests and the folded tab are the same while the agent
    // works and while it is idle; only a working agent's expanded plate may
    // slide its foreground sea, and a paused or reduced-motion plate stands at
    // phase zero (PRD §52).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(breakwater::TREATMENT).unwrap();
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
        "the pinned phase-zero plate geometry is fixed"
    );
    assert_eq!(&working.2, &idle.2, "the folded tab is fixed");
    assert_eq!(breakwater::phase(false, Density::Expanded), 0.);
    assert_eq!(breakwater::phase(true, Density::Tab), 0.);
    assert_eq!(breakwater::phase_at(0.), 0.);
    // The sun and the six crests are a phase-independent prefix of the plate
    // signature; only the two foreground rows change with phase. The folded
    // tab never reads the clock.
    let static_prefix = 2 + 3 + breakwater::CRESTS * 2 + 3 * breakwater::ARC_COUNT;
    let rest = shape_at(4, 0, Density::Expanded, 0.);
    let moved = shape_at(4, 0, Density::Expanded, 1.2);
    assert_eq!(
        rest[..static_prefix],
        moved[..static_prefix],
        "the sun and main crests stay in place"
    );
    assert_ne!(rest, moved, "the foreground sea slides");
    assert_eq!(
        shape_at(4, 3, Density::Tab, 0.),
        shape_at(4, 3, Density::Tab, 1.2),
        "the folded tab never reads the clock"
    );
}

#[test]
fn breakwater_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(breakwater::TREATMENT).unwrap();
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
    assert_eq!(breakwater::phase(paused.animates, Density::Expanded), 0.);
    // A theme change moves the words and never the geometry or the paper: the
    // light study is the same in both themes while the theme's own text colour
    // answers each one.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the lightly dyed paper does not follow the theme"
    );
    assert_eq!(dark_reading.mark, light_reading.mark);
    let hue = super::breakwater::hue_of(Tint::Theme, &dark);
    let light_hue = super::breakwater::hue_of(Tint::Theme, &light);
    assert_eq!(
        breakwater::deep_ink(dark_reading, ColorMode::Full, hue),
        breakwater::deep_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_eq!(
        breakwater::sun_ink(dark_reading, ColorMode::Full, hue),
        breakwater::sun_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_eq!(
        breakwater::sea_ink(dark_reading, ColorMode::Full, hue),
        breakwater::sea_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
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
    // Removing the neighbour leaves the survivor's woodblock untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Expanded, 0.),
        plate
    );
    assert_eq!(shape_at(inputs.form, inputs.cut, Density::Tab, 0.), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the sun, six
    // crests (a disc and four arcs each) and two rows of twelve foreground
    // waves (a disc and four arcs each), and the folded tab's sun and 1 + C
    // lines. A native frame and GPU cost measurement stays owed on #1384.
    let expected = 1
        + breakwater::CRESTS * (1 + breakwater::ARC_COUNT)
        + breakwater::SEA_ROWS * breakwater::SEA_COUNT * (1 + breakwater::ARC_COUNT);
    assert_eq!(breakwater::MAX_PRIMITIVES, expected);
    assert_eq!(breakwater::MAX_PRIMITIVES, 151);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = breakwater::primitive_count(form, cut, Density::Expanded);
            let tab = breakwater::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= breakwater::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= breakwater::MAX_PRIMITIVES, "{tab}");
            assert_eq!(expanded, breakwater::MAX_PRIMITIVES);
            assert_eq!(tab, 2 + usize::from(cut));
            most = most.max(expanded);
        }
    }
    assert_eq!(most, breakwater::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 4, C = 0 paints the full plate and its
    // folded tab's sun and one line.
    assert_eq!(breakwater::primitive_count(4, 0, Density::Expanded), 151);
    assert_eq!(breakwater::primitive_count(4, 0, Density::Tab), 2);
    assert_eq!(breakwater::primitive_count(4, 3, Density::Tab), 5);
}
