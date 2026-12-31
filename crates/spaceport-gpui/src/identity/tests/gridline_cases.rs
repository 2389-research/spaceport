// ABOUTME: Pins Gridline's QA-20 contract (PRD §37): the twenty fixtures, the sheared panel, overflow and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use super::gridline::{
    TEXT_SIZE, advance, gridline_identity, placed, reading_of, roles, room, shape, text,
};
use crate::identity::gridline;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_gridlines() {
    let treatment = Treatment::new(gridline::TREATMENT).unwrap();
    let theme = Theme::builtin("Default").expect("the default theme");
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate itself: the livery, the bars, the panel, the stripe's
        // tracks and the ticks.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own material: the stock, the dye, the dark and lit inks
        // and the hot second ink.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            gridline::deep(reading),
            gridline::light(reading),
            reading.contour,
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a plate");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a grid");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five bar counts, all five livery masks and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the plate's own
    // fill and outline (2), the number panel, the livery strokes, the vertical
    // bars, the numeral's shaped line, the racing-stripe tracks and the five
    // ticks. A native frame and GPU cost measurement stays owed on #1384.
    assert_eq!(gridline::TICKS, 5);
    assert_eq!(gridline::MAX_PRIMITIVES, 22);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = gridline::primitive_count(form, cut, Density::Expanded);
            let tab = gridline::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= gridline::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= gridline::MAX_PRIMITIVES, "{tab}");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, gridline::MAX_PRIMITIVES);
    // The pinned fixture frame: F = 3 is 4 livery strokes and 5 bars, C = 0 is
    // one racing-stripe track: 19 operations on the plate and 6 cells in the
    // tab. F = 3 with C = 3 is the most any plate paints.
    assert_eq!(gridline::primitive_count(3, 0, Density::Expanded), 19);
    assert_eq!(gridline::primitive_count(3, 0, Density::Tab), 6);
    assert_eq!(gridline::primitive_count(3, 3, Density::Expanded), 22);
    assert_eq!(gridline::primitive_count(3, 3, Density::Tab), 21);
}

#[test]
fn gridline_grows_its_plate_at_two_hundred_percent_text() {
    let identity = gridline_identity("Sidebar rewrite");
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
    let gap = gridline::EXPANDED.gap;
    let content =
        measure::body_height(big * gridline::PROJECT_SCALE) + measure::body_height(big) + gap;
    let title = gridline::title_height(gridline::EXPANDED.height);
    assert!(
        content > title,
        "the content outgrows the standard title area: {content} against {title}"
    );
    let expected =
        (content + 2. * gridline::V_PAD) * gridline::CANVAS_HEIGHT / gridline::STRIPE_TOP;
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), gridline::EXPANDED.width);
    // The grown plate keeps the racing stripe's share of the canvas below the
    // words and gives the words at least their content above it (AX-02).
    let grown_title = gridline::title_height(placement.rect.height());
    assert!(
        grown_title >= content,
        "the title {grown_title} is under {content}"
    );
    assert!(
        (grown_title - (content + 2. * gridline::V_PAD)).abs() < 0.01,
        "the grown title keeps the padding: {grown_title}"
    );
    assert_eq!(placement.mask, gridline::art_box(placement.rect));
    assert_eq!(placement.mask, placement.rect);
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > gridline::TAB.height);
}

#[test]
fn the_corner_band_covers_the_gridline_plate_and_its_stripe() {
    let style = Style::Gridline;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        gridline::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), gridline::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), gridline::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - gridline::EXPANDED.width,
        0.,
        gridline::EXPANDED.width,
        gridline::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The last livery stroke, the last tick and the stripe's right end all sit
    // inside the plate.
    for index in 0..gridline::LIVERY_STROKES {
        for (x, _) in gridline::livery_stroke(index) {
            assert!(x * 367. / 380. <= gridline::PLATE_WIDTH);
        }
    }
    let (tick_x, ..) = gridline::tick_rect(gridline::TICKS - 1);
    assert!(tick_x + gridline::TICK_WIDTH <= gridline::CANVAS_WIDTH);
    assert_eq!(
        gridline::STRIPE_X + gridline::STRIPE_WIDTH,
        gridline::CANVAS_WIDTH
    );
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > gridline::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_gridline_art_stays_on_the_physical_left_under_rtl() {
    let identity = gridline_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The racing plate is the whole plate and its tab box leads from the
    // physical left in both directions.
    assert_eq!(ltr.mask, ltr.rect);
    assert_eq!(rtl.mask, rtl.rect);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + gridline::TAB.inset);
    // The words mirror with the interface: the tab's host line still states the
    // same facts.
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_empty_workspace_keeps_the_gridline_plate_and_words_with_no_panel() {
    let treatment = Treatment::new(gridline::TREATMENT).unwrap();
    let mut identity = gridline_identity("Sidebar rewrite");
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
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 367.);
    assert_eq!(placed.rect.height(), 92.);
    // The plate is still measured; only its panel, livery and stripe go.
    assert_eq!(placed.mask, gridline::art_box(placed.rect));
    let words = visible_text(&placed);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(gridline::TREATMENT).unwrap();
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
    // The number panel's numeral is the two-digit tab number; the label's
    // ordinal keeps its own literal.
    assert_eq!(gridline::numeral(7), "07");
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 367.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_gridline() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let racing = callsign.at_treatment(Treatment::new(gridline::TREATMENT).unwrap());
    assert_eq!(racing.owner, callsign.owner);
    assert_eq!(racing.slot, callsign.slot);
    assert_eq!(racing.suffix, callsign.suffix);
    assert_eq!(racing.label, callsign.label);
    assert_eq!(
        racing.art.treatment,
        Treatment::new(gridline::TREATMENT).unwrap()
    );
    let inputs = racing.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (3, 0, 3, 3_244_371_306)
    );
    assert_eq!(racing.art.hash, callsign.art.hash);
}

#[test]
fn the_livery_is_fixed_across_activity_and_the_clock() {
    // The livery, panel, bars and stripe are the same while the agent works and
    // while it is idle: `shape` takes no clock and no state.
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(gridline::TREATMENT).unwrap();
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
    assert_eq!(&working.0, &idle.0, "activity never redraws the livery");
    assert_eq!(&working.1, &idle.1, "the plate's geometry is fixed");
    assert_eq!(&working.2, &idle.2, "the folded grid is fixed");
}

#[test]
fn gridline_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(gridline::TREATMENT).unwrap();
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
    // Save, reverse the list and restore: the map comes back as it was written.
    let saved = window.save();
    let reversed: Vec<allocator::SavedRecord> = saved.iter().rev().cloned().collect();
    window
        .restore(&reversed)
        .expect("a saved map restores in any order");
    assert_eq!(window.save(), saved, "the records come back canonical");
    // Reconnect on another boot and let the agent go idle: the art stands and
    // the paused corner animates nothing. A theme is not an input this model
    // holds, so a theme change reaches no parameter here; the colour proofs
    // cover both themes.
    window.connect("boot-2");
    window.agent = Some(AgentStatus::Idle);
    assert_eq!(art(&mut window), before);
    let paused = window.claim();
    assert!(!paused.animates, "an idle agent animates nothing");
    // A rename and a renumbered tab move the copy and the numeral and nothing
    // else: the art, slot, code and owner are the fixture's own.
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
    assert_eq!(gridline::numeral(2), "02");
    let placed = placed(&renamed, Density::Expanded);
    assert_eq!(text(&placed.display, Role::Ordinal), Some("#2"));
    let fitted = placed
        .display
        .project
        .as_deref()
        .expect("the renamed plate draws its project");
    assert!(fitted.starts_with("agent-"), "{fitted:?}");
    assert!(fitted.contains(spaceport_truncate::ELLIPSIS), "{fitted:?}");
    assert_ne!(fitted, "Sidebar rewrite");
    // Removing the neighbour leaves the survivor's livery untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
}
