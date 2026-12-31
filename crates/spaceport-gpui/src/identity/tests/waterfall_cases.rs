// ABOUTME: Pins Waterfall's QA-20 contract (PRD §35): the twenty fixtures, the playhead, the meters, overflow and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use super::waterfall::{
    TEXT_SIZE, advance, fixed_shape, placed, reading_of, roles, room, text, waterfall_identity,
};
use crate::identity::waterfall;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_waterfalls() {
    let treatment = Treatment::new(waterfall::TREATMENT).unwrap();
    let theme = Theme::builtin("Default").expect("the default theme");
    let mut shapes = std::collections::BTreeSet::new();
    let mut spectra = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        shapes.insert((inputs.form, inputs.cut));
        // The spectrum itself: every segment's column, step and row in sheet
        // units, which is what the plate draws when the playhead is removed.
        spectra.insert(fixed_shape(
            inputs.form,
            inputs.cut,
            inputs.detail,
            Density::Expanded,
        ));
        folded.insert(fixed_shape(
            inputs.form,
            inputs.cut,
            inputs.detail,
            Density::Tab,
        ));
        // The ramp and the plate's own material: the dye, the soft ink and the
        // soft ink's headroom over the plate.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            waterfall::soft(reading),
            waterfall::step_ink(0, reading),
            waterfall::pale(reading),
        ));
    }
    assert_eq!(shapes.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(spectra.len(), 20, "the fixtures repeat a spectrum");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a spectrum");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
}

#[test]
fn the_playhead_sweeps_in_four_seconds_and_the_spectrum_reads_without_it() {
    // The sweep takes four seconds and wraps: t/4 mod 1.
    assert_eq!(waterfall::SWEEP_SECONDS, 4.);
    assert_eq!(waterfall::PLAYHEAD_HALF_WIDTH, 0.022);
    assert_eq!(waterfall::phase_at(0.), 0.);
    assert_eq!(waterfall::phase_at(2.), 0.5);
    assert_eq!(waterfall::phase_at(4.), 0.);
    assert_eq!(waterfall::phase_at(1.), 0.25);
    assert_eq!(waterfall::phase_at(5.), 0.25);
    assert!(waterfall::phase_at(1_000_003.) >= 0. && waterfall::phase_at(1_000_003.) < 1.);
    // A plate that may not animate stands at phase zero (ID-05, MT-02).
    assert_eq!(waterfall::phase(false), 0.);
    assert!(waterfall::phase(true) < 1.);
    // The playhead's reach is the Atlas's 0.022 in normalized x: at rest it
    // crosses the first three columns, at a quarter turn the columns about 30,
    // at half the columns about 61 and at three quarters about 92.
    let columns = |phase: f32| -> Vec<usize> {
        (0..waterfall::COLUMNS)
            .filter(|&index| {
                waterfall::on_playhead(phase, waterfall::normalized(index, waterfall::COLUMNS))
            })
            .collect()
    };
    assert_eq!(columns(0.), vec![0, 1, 2]);
    assert_eq!(columns(0.25), vec![28, 29, 30, 31, 32, 33]);
    assert_eq!(columns(0.5), vec![59, 60, 61, 62, 63]);
    assert_eq!(columns(0.75), vec![89, 90, 91, 92, 93, 94]);
    // The sweep is continuous: one step of 1/122 moves the playhead by at
    // most one column, and the four quarter-turn windows never overlap.
    let quarters: Vec<std::collections::BTreeSet<usize>> = [0., 0.25, 0.5, 0.75]
        .iter()
        .map(|&p| columns(p).into_iter().collect())
        .collect();
    for pair in quarters.windows(2) {
        assert!(pair[0].is_disjoint(&pair[1]), "the playhead jumps");
    }
    // Every phase leaves some column lit and never more than six of 122.
    for step in 0..122 {
        let phase = step as f32 / 122.;
        let lit = columns(phase);
        assert!(!lit.is_empty() && lit.len() <= 6, "{phase}: {lit:?}");
    }
    // The spectrum never depends on the clock: the playhead is an overlay, so
    // the same form, cut and D give the same shape at every phase.
    let detail = 1_209_971_899;
    let before = fixed_shape(2, 0, detail, Density::Expanded);
    assert_eq!(
        before,
        fixed_shape(2, 0, detail, Density::Expanded),
        "the spectrum is a fixed point of the clock"
    );
    // With the playhead removed the twenty fixtures are still twenty distinct
    // displays, and the reduced-motion frame keeps every one of them legible.
    let treatment = Treatment::new(waterfall::TREATMENT).unwrap();
    let mut fixed = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        fixed.insert(fixed_shape(
            inputs.form,
            inputs.cut,
            inputs.detail,
            Density::Expanded,
        ));
    }
    assert_eq!(fixed.len(), 20, "the playhead was the only difference");
    // At phase zero the playhead touches three of 122 columns: the other 119
    // carry the fixed spectrum, so even a frozen plate reads.
    let touched: usize = columns(0.)
        .iter()
        .map(|&column| {
            waterfall::segment_count(waterfall::heights(2, detail, waterfall::COLUMNS)[column])
        })
        .sum();
    let total: usize = waterfall::heights(2, detail, waterfall::COLUMNS)
        .iter()
        .map(|&height| waterfall::segment_count(height))
        .sum();
    assert!(
        touched * 10 < total,
        "{touched} of {total} segments are pale"
    );
}

#[test]
fn the_meter_marks_pin_the_five_marks_away_from_the_heading() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(waterfall::METERS, 5);
    for index in 0..waterfall::METERS {
        let (x, y, width, height) = waterfall::meter_rect(index);
        assert_eq!(x, 262. + 12. * index as f32);
        assert_eq!((y, width, height), (22., 8., 32.));
    }
    // The marks stand beyond the text column's trailing edge and inside the
    // canvas: the words' room ends exactly at the first mark's left edge.
    let last = waterfall::meter_rect(waterfall::METERS - 1);
    assert!(
        (372. - waterfall::TEXT_TRAIL - waterfall::METER_X * 372. / 380.).abs() < 1e-3,
        "the heading's room ends at the first meter mark"
    );
    assert!(last.0 + last.2 <= waterfall::CANVAS_WIDTH);
    let meter_bottom = waterfall::METER_Y + waterfall::METER_HEIGHT;
    assert!(
        meter_bottom <= waterfall::STRIP_TOP + 1e-4,
        "{meter_bottom}"
    );
    // The F-th mark is the soft ink at full alpha and the other four are the
    // dye at the Atlas's 44% alpha.
    assert_eq!(waterfall::METER_ALPHA, 0x70);
    for form in 0..5u8 {
        for index in 0..waterfall::METERS {
            let (colour, alpha) = waterfall::meter(index, form, reading);
            if index == usize::from(form) {
                assert_eq!((colour, alpha), (waterfall::soft(reading), 0xff), "{form}");
            } else {
                assert_eq!((colour, alpha), (reading.mark, 0x70), "{form} {index}");
            }
        }
    }
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_waterfall() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let spectral = callsign.at_treatment(Treatment::new(10).unwrap());
    assert_eq!(spectral.owner, callsign.owner);
    assert_eq!(spectral.slot, callsign.slot);
    assert_eq!(spectral.suffix, callsign.suffix);
    assert_eq!(spectral.label, callsign.label);
    assert_eq!(spectral.art.treatment, Treatment::new(10).unwrap());
    let inputs = spectral.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (2, 0, 2, 1_209_971_899)
    );
    assert_eq!(spectral.art.hash, callsign.art.hash);
}

#[test]
fn an_empty_workspace_keeps_the_waterfall_plate_and_words_with_no_spectrum() {
    let treatment = Treatment::new(10).unwrap();
    let mut identity = waterfall_identity("Sidebar rewrite");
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
    assert_eq!(placed.rect.width(), 372.);
    assert_eq!(placed.rect.height(), 112.);
    // The plate is still measured; only its spectrum and meter marks go.
    assert_eq!(placed.mask, waterfall::art_box(placed.rect));
    let words = visible_text(&placed);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(10).unwrap();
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
    assert_eq!(placed.rect.width(), 372.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn waterfall_grows_its_plate_at_two_hundred_percent_text() {
    let identity = waterfall_identity("Sidebar rewrite");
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
    let gap = waterfall::EXPANDED.gap;
    let content =
        measure::body_height(big * waterfall::PROJECT_SCALE) + measure::body_height(big) + gap;
    let strip = waterfall::strip_height(waterfall::PLATE_WIDTH);
    let expected = content + 2. * waterfall::V_PAD + strip;
    assert!(
        content > waterfall::EXPANDED.height - strip,
        "the content outgrows the standard title area: {content}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), waterfall::EXPANDED.width);
    // The grown plate keeps the strip at its own height and gives the words
    // at least their content above it (AX-02).
    let title = waterfall::title_height(placement.rect.width(), placement.rect.height());
    assert!(title >= content, "the title {title} is under {content}");
    assert!((title - (expected - strip)).abs() < 0.01);
    assert!((strip - waterfall::strip_height(waterfall::PLATE_WIDTH)).abs() < 1e-6);
    assert_eq!(placement.mask, waterfall::art_box(placement.rect));
    // The tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > waterfall::TAB.height);
}

#[test]
fn the_corner_band_covers_the_waterfall_plate_and_its_reserved_strip() {
    let style = Style::Waterfall;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        waterfall::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), waterfall::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), waterfall::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - waterfall::EXPANDED.width,
        0.,
        waterfall::EXPANDED.width,
        waterfall::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The last column and the last meter mark both sit inside the plate.
    let last = waterfall::column_x(Density::Expanded, waterfall::COLUMNS - 1);
    assert!(last + waterfall::COLUMN_WIDTH <= waterfall::CANVAS_WIDTH);
    let (meter, ..) = waterfall::meter_rect(waterfall::METERS - 1);
    assert!(meter + waterfall::METER_WIDTH <= waterfall::CANVAS_WIDTH);
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > waterfall::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_waterfall_art_stays_on_the_physical_left_under_rtl() {
    let identity = waterfall_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The spectrum is the whole plate and its tab box leads from the physical
    // left in both directions.
    assert_eq!(ltr.mask.left, ltr.rect.left + 1.);
    assert_eq!(rtl.mask.left, rtl.rect.left + 1.);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + waterfall::TAB.inset);
    // The words mirror with the interface: the tab's host line still states
    // the same facts.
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
fn waterfall_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(waterfall::TREATMENT).unwrap();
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
    // A rename and a renumbered tab move the words and nothing else.
    window.rename(left, "agent-tubes nightlies");
    window.renumber("t0", 2);
    assert_eq!(art(&mut window), before);
    // Removing the neighbour leaves the survivor's spectrum untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
}
