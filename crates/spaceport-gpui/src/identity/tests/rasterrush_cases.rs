// ABOUTME: Pins Raster Rush's QA-20 contract (D3.35): the twenty fixtures, 200% text, overflow, exhaustion and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use super::rasterrush::{
    TEXT_SIZE, advance, hue_of, placed, rasterrush_identity, reading_of, roles, room, shape_at,
    text,
};
use crate::identity::rasterrush;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_rasterrushes() {
    let treatment = Treatment::new(rasterrush::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        plates.insert(shape_at(
            inputs.form,
            inputs.cut,
            inputs.detail,
            Density::Expanded,
        ));
        folded.insert(shape_at(
            inputs.form,
            inputs.cut,
            inputs.detail,
            Density::Tab,
        ));
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        let hue = hue_of(Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            rasterrush::light_ink(reading, ColorMode::Full, hue),
            rasterrush::dye_ink(reading, ColorMode::Full, hue),
            rasterrush::companion(reading, ColorMode::Full, hue),
            rasterrush::sun_ink(reading, ColorMode::Full, hue),
            rasterrush::sky_mid(reading, ColorMode::Full, hue),
            rasterrush::grid_ink(reading, ColorMode::Full, hue),
            rasterrush::scroll_ink(reading, ColorMode::Full, hue),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a Raster Rush plate");
    assert_eq!(folded.len(), 20, "the folded suns repeat a design");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn rasterrush_grows_its_plate_at_two_hundred_percent_text() {
    let identity = rasterrush_identity("Sidebar rewrite");
    assert_eq!(
        measure::expanded_height(Style::RasterRush, TEXT_SIZE),
        rasterrush::EXPANDED.height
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
    let expected = rasterrush::plate_height(big);
    assert!(
        expected > rasterrush::EXPANDED.height,
        "the 200% content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), rasterrush::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::RasterRush, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, rasterrush::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > rasterrush::TAB.height);
}

#[test]
fn the_corner_band_covers_the_rasterrush_plate_and_keeps_the_art_inside() {
    let style = Style::RasterRush;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        rasterrush::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), rasterrush::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), rasterrush::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - rasterrush::EXPANDED.width,
        0.,
        rasterrush::EXPANDED.width,
        rasterrush::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The 55 fixed stars stay inside the 404 × 63 sky.
    for star in rasterrush::stars(957_376_538) {
        assert!((0. ..=rasterrush::PLATE_WIDTH).contains(&star.x));
        assert!((0. ..=rasterrush::STAR_Y_MAX).contains(&star.y));
    }
    // The ridge sits inside the plate's height (its last 3 units overhang the
    // trailing edge as the Atlas terrain does, clipped by the canvas).
    for (_, y) in rasterrush::terrain_points(4) {
        assert!((0. ..=rasterrush::PLATE_HEIGHT).contains(&y), "{y}");
    }
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > rasterrush::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_rasterrush_art_stays_on_the_physical_left_under_rtl() {
    let identity = rasterrush_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    assert_eq!(ltr.mask, rasterrush::art_box(ltr.rect));
    assert_eq!(rtl.mask, rasterrush::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + rasterrush::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + rasterrush::TAB.inset);
    assert_eq!(rtl_tab.display.line, tab.display.line);
    assert_eq!(
        roles(&rtl.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn an_exhausted_workspace_keeps_the_rasterrush_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no sunset, sun, stars, ridge, grid or chrome is drawn
    // (H-06).
    let treatment = Treatment::new(rasterrush::TREATMENT).unwrap();
    let mut identity = rasterrush_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 404.);
    assert_eq!(expanded.rect.height(), 117.);
    assert_eq!(expanded.mask, rasterrush::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, rasterrush::tab_box(tab.rect, rasterrush::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(rasterrush::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 404.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_rasterrush() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let rushes = callsign.at_treatment(Treatment::new(rasterrush::TREATMENT).unwrap());
    assert_eq!(rushes.owner, callsign.owner);
    assert_eq!(rushes.slot, callsign.slot);
    assert_eq!(rushes.suffix, callsign.suffix);
    assert_eq!(rushes.label, callsign.label);
    assert_eq!(
        rushes.art.treatment,
        Treatment::new(rasterrush::TREATMENT).unwrap()
    );
    let inputs = rushes.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (4, 0, 4, 957_376_538)
    );
    assert_eq!(rushes.art.hash, callsign.art.hash);
}

#[test]
fn the_scrolling_lines_and_glint_are_fixed_across_activity_and_only_they_move() {
    // The sunset, sun, stars, ridge and grid are the same while the agent works
    // and while it is idle; only a working agent's expanded plate may move its
    // scrolling grid lines and glint, and a paused or reduced-motion plate
    // stands at t = 0 (D3.35).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(rasterrush::TREATMENT).unwrap();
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
            shape_at(inputs.form, inputs.cut, inputs.detail, Density::Expanded),
            shape_at(inputs.form, inputs.cut, inputs.detail, Density::Tab),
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
    assert_eq!(&working.1, &idle.1, "the pinned rest plate is fixed");
    assert_eq!(&working.2, &idle.2, "the folded sun is fixed");
    assert_eq!(rasterrush::clock(false, Density::Expanded), 0.);
    assert_eq!(rasterrush::clock(true, Density::Tab), 0.);
    // Only the scrolling lines and glint read the clock.
    assert_ne!(rasterrush::scroll_lines(0.), rasterrush::scroll_lines(1.));
    assert_ne!(rasterrush::glint_points(0.), rasterrush::glint_points(1.));
    assert_eq!(rasterrush::scroll_lines(0.), rasterrush::scroll_lines(0.));
}

#[test]
fn rasterrush_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(rasterrush::TREATMENT).unwrap();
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
    let plate = shape_at(inputs.form, inputs.cut, inputs.detail, Density::Expanded);
    let folded = shape_at(inputs.form, inputs.cut, inputs.detail, Density::Tab);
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
    assert_eq!(rasterrush::clock(paused.animates, Density::Expanded), 0.);
    // A theme change moves the words and never the geometry or the paper: the
    // dark study is the same in both themes while the theme's own text colour
    // answers each one.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the dark dyed paper does not follow the theme"
    );
    assert_eq!(dark_reading.mark, light_reading.mark);
    let hue = hue_of(Tint::Theme, &dark);
    let light_hue = hue_of(Tint::Theme, &light);
    assert_eq!(
        rasterrush::light_ink(dark_reading, ColorMode::Full, hue),
        rasterrush::light_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_eq!(
        rasterrush::dye_ink(dark_reading, ColorMode::Full, hue),
        rasterrush::dye_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_eq!(
        rasterrush::sun_ink(dark_reading, ColorMode::Full, hue),
        rasterrush::sun_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
    assert_eq!(
        shape_at(inputs.form, inputs.cut, inputs.detail, Density::Expanded),
        plate
    );
    assert_eq!(
        shape_at(inputs.form, inputs.cut, inputs.detail, Density::Tab),
        folded
    );
    // A rename and a renumbered tab move the copy and nothing else.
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
    // Removing the neighbour leaves the survivor's Raster Rush plate untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(
        shape_at(inputs.form, inputs.cut, inputs.detail, Density::Expanded),
        plate
    );
    assert_eq!(
        shape_at(inputs.form, inputs.cut, inputs.detail, Density::Tab),
        folded
    );
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the three sky
    // quads, the 64 sampled sun wedges, 1 + F slits, 55 stars, the ridge, the
    // lower strip, 19 static grid lines, both chrome host passes in 13 bands,
    // the project strip, 8 scrolling lines and the glint. A native frame and
    // GPU cost measurement stays owed on #1384.
    assert_eq!(rasterrush::MAX_PRIMITIVES, 184);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = rasterrush::primitive_count(form, cut, Density::Expanded);
            let tab = rasterrush::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= rasterrush::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= rasterrush::MAX_PRIMITIVES, "{tab}");
            assert_eq!(
                tab,
                rasterrush::TAB_SUN_SAMPLES + rasterrush::slit_count(form) as usize
            );
            most = most.max(expanded);
        }
    }
    assert_eq!(most, rasterrush::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 4, C = 0 paints the full plate and the
    // folded tab's sampled sun with 5 cuts.
    assert_eq!(
        rasterrush::primitive_count(4, 0, Density::Expanded),
        rasterrush::MAX_PRIMITIVES
    );
    assert_eq!(
        rasterrush::primitive_count(4, 0, Density::Tab),
        rasterrush::TAB_SUN_SAMPLES + 5
    );
}
