// ABOUTME: Pins Fair Isle's QA-20 contract (D3.30): the twenty fixtures, 200% text, overflow, exhaustion and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use super::fairisle::{
    TEXT_SIZE, advance, fairisle_identity, hue_of, placed, reading_of, roles, room, shape_at, text,
};
use crate::identity::fairisle;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_fairisles() {
    let treatment = Treatment::new(fairisle::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate's whole knitted field: every stitch's centre and colour,
        // and the bright stitch at rest.
        plates.insert(shape_at(inputs.form, inputs.cut, Density::Expanded, 0));
        folded.insert(shape_at(inputs.form, inputs.cut, Density::Tab, 0));
        // The plate's own pigments: the dark dyed paper, the dye, the held
        // light ink, the held accent star and the deep paper.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        let hue = hue_of(Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            fairisle::light_ink(reading, ColorMode::Full, hue),
            fairisle::star_ink(reading, ColorMode::Full, hue),
            fairisle::deep(reading),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a knitted plate");
    assert_eq!(folded.len(), 20, "the folded stars repeat a design");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn fairisle_grows_its_plate_at_two_hundred_percent_text() {
    let identity = fairisle_identity("Sidebar rewrite");
    assert_eq!(
        measure::expanded_height(Style::FairIsle, TEXT_SIZE),
        fairisle::EXPANDED.height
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
    let content = measure::body_height(big * fairisle::PROJECT_SCALE)
        + measure::body_height(big)
        + fairisle::EXPANDED.gap;
    let expected = content + 2. * fairisle::V_PAD;
    assert!(
        expected > fairisle::EXPANDED.height,
        "the 200% content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), fairisle::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::FairIsle, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, fairisle::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > fairisle::TAB.height);
}

#[test]
fn the_corner_band_covers_the_fairisle_plate_and_keeps_the_field_inside() {
    let style = Style::FairIsle;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        fairisle::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), fairisle::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), fairisle::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - fairisle::EXPANDED.width,
        0.,
        fairisle::EXPANDED.width,
        fairisle::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // Every stitch and both its arms stay inside the 374 × 108 plate.
    for column in 0..fairisle::STITCH_COLUMNS {
        for row in 0..fairisle::STITCH_ROWS {
            let (x, y) = fairisle::stitch_centre(column, row);
            for ((from_x, from_y), (to_x, to_y)) in fairisle::stitch_strokes((x, y)) {
                for (px, py) in [(from_x, from_y), (to_x, to_y)] {
                    assert!(
                        (0. ..=fairisle::PLATE_WIDTH).contains(&px)
                            && (0. ..=fairisle::PLATE_HEIGHT).contains(&py),
                        "({column}, {row}): the stitch leaves the plate at ({px}, {py})"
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
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > fairisle::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_fairisle_art_stays_on_the_physical_left_under_rtl() {
    let identity = fairisle_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The knitted canvas is the plate inside its border in both directions,
    // and the tab's 26 px art box leads from the physical left.
    assert_eq!(ltr.mask, fairisle::art_box(ltr.rect));
    assert_eq!(rtl.mask, fairisle::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + fairisle::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + fairisle::TAB.inset);
    assert_eq!(rtl_tab.display.line, tab.display.line);
    assert_eq!(
        roles(&rtl.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn an_exhausted_workspace_keeps_the_fairisle_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no stitch field or star is drawn (H-06).
    let treatment = Treatment::new(fairisle::TREATMENT).unwrap();
    let mut identity = fairisle_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.height(), 108.);
    assert_eq!(expanded.mask, fairisle::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, fairisle::tab_box(tab.rect, fairisle::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(fairisle::TREATMENT).unwrap();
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
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_fairisle() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let knitted = callsign.at_treatment(Treatment::new(fairisle::TREATMENT).unwrap());
    assert_eq!(knitted.owner, callsign.owner);
    assert_eq!(knitted.slot, callsign.slot);
    assert_eq!(knitted.suffix, callsign.suffix);
    assert_eq!(knitted.label, callsign.label);
    assert_eq!(
        knitted.art.treatment,
        Treatment::new(fairisle::TREATMENT).unwrap()
    );
    let inputs = knitted.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (3, 0, 3, 2_561_906_289)
    );
    assert_eq!(knitted.art.hash, callsign.art.hash);
}

#[test]
fn the_bright_stitch_is_fixed_across_activity_and_only_it_moves() {
    // The stitch field, the border and the folded star are the same while the
    // agent works and while it is idle; only a working agent's expanded plate
    // may walk its bright stitch, and a paused or reduced-motion plate stands
    // at column zero (D3.30).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(fairisle::TREATMENT).unwrap();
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
            shape_at(inputs.form, inputs.cut, Density::Expanded, 0),
            shape_at(inputs.form, inputs.cut, Density::Tab, 0),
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
        "the pinned column-zero plate geometry is fixed"
    );
    assert_eq!(&working.2, &idle.2, "the folded star is fixed");
    assert_eq!(fairisle::column(false, Density::Expanded), 0);
    assert_eq!(fairisle::column(true, Density::Tab), 0);
    assert_eq!(fairisle::column_at(0.), 0);
    // The field's stitches are a column-independent prefix of the plate
    // signature; only the bright stitch changes with the column. The folded
    // tab never reads the clock.
    let static_prefix = 2 + fairisle::STITCH_COLUMNS * fairisle::STITCH_ROWS * 3;
    let rest = shape_at(3, 0, Density::Expanded, 0);
    let moved = shape_at(3, 0, Density::Expanded, 1);
    assert_eq!(
        rest[..static_prefix],
        moved[..static_prefix],
        "the stitch field, border and motif stay in place"
    );
    assert_ne!(rest, moved, "the bright stitch walks the top band");
    assert_eq!(
        shape_at(3, 3, Density::Tab, 0),
        shape_at(3, 3, Density::Tab, 1),
        "the folded star never reads the clock"
    );
}

#[test]
fn fairisle_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(fairisle::TREATMENT).unwrap();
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
    let plate = shape_at(inputs.form, inputs.cut, Density::Expanded, 0);
    let folded = shape_at(inputs.form, inputs.cut, Density::Tab, 0);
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
    assert_eq!(fairisle::column(paused.animates, Density::Expanded), 0);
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
        fairisle::light_ink(dark_reading, ColorMode::Full, hue),
        fairisle::light_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_eq!(
        fairisle::star_ink(dark_reading, ColorMode::Full, hue),
        fairisle::star_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_eq!(fairisle::deep(dark_reading), fairisle::deep(light_reading));
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Expanded, 0),
        plate
    );
    assert_eq!(shape_at(inputs.form, inputs.cut, Density::Tab, 0), folded);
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
    // Removing the neighbour leaves the survivor's knitted plate untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Expanded, 0),
        plate
    );
    assert_eq!(shape_at(inputs.form, inputs.cut, Density::Tab, 0), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the 62 × 18
    // stitches at two strokes each plus the bright stitch's two strokes, and
    // the folded tab's burst, accent disc and (for C = 3) core disc. A native
    // frame and GPU cost measurement stays owed on #1384.
    let field = fairisle::STITCH_COLUMNS * fairisle::STITCH_ROWS;
    assert_eq!(field, 1116);
    let expected = field * fairisle::STITCH_STROKES + fairisle::STITCH_STROKES;
    assert_eq!(fairisle::MAX_PRIMITIVES, expected);
    assert_eq!(fairisle::MAX_PRIMITIVES, 2234);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = fairisle::primitive_count(form, cut, Density::Expanded);
            let tab = fairisle::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= fairisle::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= fairisle::MAX_PRIMITIVES, "{tab}");
            assert_eq!(expanded, fairisle::MAX_PRIMITIVES);
            assert_eq!(tab, 2 + usize::from(cut == fairisle::MINI_CORE_CUT));
            most = most.max(expanded);
        }
    }
    assert_eq!(most, fairisle::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 3, C = 0 paints the full field and the
    // folded star's burst and disc, with no core.
    assert_eq!(fairisle::primitive_count(3, 0, Density::Expanded), 2234);
    assert_eq!(fairisle::primitive_count(3, 0, Density::Tab), 2);
    assert_eq!(fairisle::primitive_count(3, 3, Density::Tab), 3);
}
