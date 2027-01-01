// ABOUTME: Pins Broadside's QA-20 contract (Atlas volumeArt ix = 2): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use super::broadside::{
    TEXT_SIZE, advance, area, broadside_identity, placed, reading_of, roles, room, shape, text,
};
use crate::identity::broadside;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_broadsides() {
    let treatment = Treatment::new(broadside::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = broadside::hue(Tint::Theme, &theme);
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate itself: the disc, the slab, the band, the title box, the
        // host's origin, the shard count, rotation and quads, and the wedge; and
        // the folded tab's mini canvas shards.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the pale paper, the ink and the dye.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            broadside::ink(reading, ColorMode::Full, hue),
            broadside::dye(reading, ColorMode::Full, hue),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a broadside");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a shard canvas");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five shard counts and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn broadside_grows_its_plate_at_two_hundred_percent_text() {
    // Broadside has no fixed band: a plate grown for larger text adds the
    // content height with the anchor's padding, as Callsign does, reserves the
    // stretched title box's height, and stretches its sheet with the plate
    // (AX-02).
    let identity = broadside_identity("Sidebar rewrite");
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
    let content = measure::body_height(big * broadside::PROJECT_SCALE)
        + measure::body_height(big)
        + broadside::EXPANDED.gap;
    let standard = content + 2. * broadside::V_PAD;
    let expected = standard.max(broadside::tilted_height(big));
    assert!(
        expected > broadside::EXPANDED.height,
        "the stretched title box grows the standard plate: {expected}"
    );
    assert!(
        broadside::tilted_height(big) > broadside::EXPANDED.height,
        "the title box reserves the host's capitals at 200% text"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert!(placement.rect.height() >= standard);
    assert_eq!(placement.rect.width(), broadside::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Broadside, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, broadside::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > broadside::TAB.height);
}

#[test]
fn the_corner_band_covers_the_broadside_plate_and_its_shards() {
    let style = Style::Broadside;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        broadside::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), broadside::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), broadside::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - broadside::EXPANDED.width,
        0.,
        broadside::EXPANDED.width,
        broadside::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The radius-52 disc's box overhangs the leading and top edges of the
    // plate (35 − 52 = −17, 47 − 52 = −5) and the clip cuts it; the shard
    // group's centre is on the plate's right at (362, 46), and every clipped
    // shard stays on the plate.
    let frame = broadside::Frame::expanded(anchored);
    let disc = broadside::disc_box(anchored);
    assert!((disc.left - (anchored.left - 17.)).abs() < 1e-3);
    assert!((disc.top - (anchored.top - 5.)).abs() < 1e-3);
    assert!(disc.right <= anchored.right && disc.bottom <= anchored.bottom);
    let centre = frame.point(broadside::SHARD_CENTRE.0, broadside::SHARD_CENTRE.1);
    assert!(centre.0 > anchored.left && centre.0 < anchored.right);
    assert!(centre.1 > anchored.top && centre.1 < anchored.bottom);
    let outline = broadside::plate_outline(anchored.width(), anchored.height());
    let local = broadside::Frame::expanded(Rect::new(0., 0., anchored.width(), anchored.height()));
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for quad in broadside::shards(form, cut) {
                let placed: Vec<(f32, f32)> =
                    quad.iter().map(|&(x, y)| local.point(x, y)).collect();
                let kept = broadside::clip_convex(&placed, &outline);
                assert!(
                    area(&kept) > 1.,
                    "form {form} cut {cut}: a shard is clipped away"
                );
                for &(x, y) in &kept {
                    assert!((0. ..=anchored.width()).contains(&x));
                    assert!((0. ..=anchored.height()).contains(&y));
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
        tall > broadside::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_broadside_art_stays_on_the_physical_left_under_rtl() {
    let identity = broadside_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The art's canvas is the whole plate in both directions, and the tab's
    // shard box leads from the physical left.
    assert_eq!(ltr.mask, broadside::art_box(ltr.rect));
    assert_eq!(rtl.mask, broadside::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + broadside::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + broadside::TAB.inset);
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_broadside_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no disc, slab, band, title box, shards or wedge are drawn
    // (H-06).
    let treatment = Treatment::new(broadside::TREATMENT).unwrap();
    let mut identity = broadside_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 390.);
    assert_eq!(expanded.rect.height(), 108.);
    // The plate is still measured; only its art goes.
    assert_eq!(expanded.mask, broadside::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The folded tab keeps its shard box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, broadside::tab_box(tab.rect, broadside::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(broadside::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 390.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_broadside() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let poster = callsign.at_treatment(Treatment::new(broadside::TREATMENT).unwrap());
    assert_eq!(poster.owner, callsign.owner);
    assert_eq!(poster.slot, callsign.slot);
    assert_eq!(poster.suffix, callsign.suffix);
    assert_eq!(poster.label, callsign.label);
    assert_eq!(
        poster.art.treatment,
        Treatment::new(broadside::TREATMENT).unwrap()
    );
    let inputs = poster.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (1, 0, 1, 1_393_523_891)
    );
    assert_eq!(poster.art.hash, callsign.art.hash);
}

#[test]
fn the_shards_are_fixed_across_activity() {
    // The plate's geometry, shards and folded shards are the same while the
    // agent works and while it is idle; only a working agent's expanded plate
    // may move its paper wedge, and a paused or reduced-motion plate stands at
    // phase zero.
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(broadside::TREATMENT).unwrap();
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
    // `shape` pins the rest frame (the paper wedge at phase zero); the wedge's
    // phases are pinned in `tests/broadside.rs` and the window's spinning path
    // in `window::tests::identity::motion`.
    assert_eq!(
        &working.1, &idle.1,
        "the rest-frame plate geometry is fixed"
    );
    assert_eq!(&working.2, &idle.2, "the folded shards are fixed");
    assert_eq!(broadside::phase(false), 0.);
    assert_eq!(broadside::phase_at(0.), 0.);
    assert_eq!(broadside::shards(1, 0), broadside::shards(1, 0));
}

#[test]
fn broadside_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(broadside::TREATMENT).unwrap();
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
    assert_eq!(broadside::phase(paused.animates), 0.);
    // A theme change moves the words and never the geometry or the paper: the
    // pale plate and the ink and dye are the same in both themes while the
    // theme's own text colour answers each one.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the pale paper does not follow the theme"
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
        .expect("the renamed plate draws its caption");
    assert!(fitted.starts_with("agent-"), "{fitted:?}");
    assert!(fitted.contains(spaceport_truncate::ELLIPSIS), "{fitted:?}");
    // Removing the neighbour leaves the survivor's shards untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the plate's fill
    // and edge, the disc, the slab, the band and the title box, the host's
    // shaped line, 1 + F shards, the wedge, the ordinal's shaped line and the
    // caption's project and code on the expanded plate; the folded tab draws
    // the mini canvas's shards alone. A native frame and GPU cost measurement
    // stays owed on #1384.
    assert_eq!(broadside::MAX_PRIMITIVES, 16);
    assert_eq!(
        broadside::MAX_PRIMITIVES,
        11 + 5,
        "eleven fixed operations and five shards"
    );
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = broadside::primitive_count(form, cut, Density::Expanded);
            let tab = broadside::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= broadside::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= broadside::MAX_PRIMITIVES, "{tab}");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, broadside::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 1 (two shards), so eleven fixed
    // operations plus the two shards, and the tab's two shards alone.
    assert_eq!(broadside::primitive_count(1, 0, Density::Expanded), 11 + 2);
    assert_eq!(broadside::primitive_count(1, 0, Density::Tab), 2);
}
