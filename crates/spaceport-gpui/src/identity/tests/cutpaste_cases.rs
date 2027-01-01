// ABOUTME: Pins Cut & Paste's QA-20 contract (Atlas volumeArt ix = 16, PRD §57): twenty fixtures, overflow, capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use super::cutpaste::{TEXT_SIZE, advance, cutpaste_identity, placed, reading_of, roles, text};
use crate::identity::cutpaste;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use palette::DYES;
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// Push the burst's points into a shape signature.
fn push_burst(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    values.push(points.len() as u32);
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits: the form and cut, the grain's first and
/// last boxes, the slips, the band, the strip and the two bursts. Two fixtures
/// that drew the same design would answer the same shape.
fn shape(detail: u32, form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values: Vec<u32> = Vec::new();
    values.extend([u32::from(form), u32::from(cut), detail]);
    match density {
        Density::Expanded => {
            let boxes = cutpaste::grain(detail);
            for box_ in [boxes[0], boxes[boxes.len() - 1]] {
                values.extend([
                    box_.x.to_bits(),
                    box_.y.to_bits(),
                    box_.w.to_bits(),
                    box_.h.to_bits(),
                ]);
            }
            for slip in cutpaste::slips(detail, 7) {
                values.extend([slip.x.to_bits(), slip.y.to_bits(), slip.offset.to_bits()]);
            }
            for &(x, y) in &cutpaste::band_quad() {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            for &(x, y) in &cutpaste::project_strip_quad() {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            push_burst(&mut values, &cutpaste::expanding_burst(form, cut));
            values.push(cutpaste::underline_x_at(0.).to_bits());
        }
        Density::Tab => {
            for &(x, y) in &cutpaste::tab_square(cut) {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            push_burst(&mut values, &cutpaste::tab_burst(form, cut));
        }
    }
    values
}

/// One plate's painted inks for `reading` at `cut`: the paper, the dye, the
/// deep shape, the accent, the burst and the held text inks.
fn inks(reading: palette::Reading, cut: u8) -> (u32, u32, u32, u32, u32) {
    let _ = cut;
    let mode = ColorMode::Full;
    let hue = 0;
    let deep = cutpaste::deep_fill(reading, mode, hue);
    let accent = cutpaste::accent_fill(reading, mode, hue);
    (
        reading.ground,
        reading.mark,
        deep,
        accent,
        cutpaste::burst_fill(reading, mode, hue),
    )
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_cutpastes() {
    let treatment = Treatment::new(cutpaste::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut painted = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        plates.insert(shape(
            inputs.detail,
            inputs.form,
            inputs.cut,
            Density::Expanded,
        ));
        folded.insert(shape(inputs.detail, inputs.form, inputs.cut, Density::Tab));
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        painted.insert(inks(reading, inputs.cut));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a plate");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a square");
    assert_eq!(painted.len(), 20, "the fixtures repeat a dye");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn cutpaste_pins_the_fixture_01_frame() {
    // Fixture 01: R = 0, F = 1, C = 0, E = 1, D = 3451880207, dye #ED4816.
    let identity = cutpaste_identity("Sidebar rewrite");
    let inputs = identity.art.inputs.expect("fixture 01 holds a slot");
    assert_eq!(
        (
            inputs.dye,
            inputs.form,
            inputs.cut,
            inputs.index,
            inputs.detail
        ),
        (0, 1, 0, 1, 3_451_880_207)
    );
    assert_eq!(DYES[0], 0xED4816);
    // F = 1 draws the five-point burst, outer 34, inner 18 and no rotation.
    assert_eq!(cutpaste::BURST_FLARE[usize::from(inputs.form)], 5);
    assert_eq!(cutpaste::burst_vertices(inputs.form), 10);
    assert_eq!(cutpaste::BURST_INNER[usize::from(inputs.cut)], 18.);
    assert_eq!(cutpaste::tab_angle(inputs.cut), -0.2);
    assert_eq!(cutpaste::TAB_INNER[usize::from(inputs.cut)], 4.);
    // The plate measures 390 × 108 with its strip, host band and ordinal.
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 390.);
    assert_eq!(expanded.rect.height(), 108.);
    assert!(text(&expanded.display, Role::Host).is_some());
    assert!(text(&expanded.display, Role::Ordinal).is_some());
    assert!(text(&expanded.display, Role::Code).is_some());
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
}

#[test]
fn an_exhausted_workspace_keeps_the_cutpaste_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no grain, band, slip, strip or burst is drawn (H-06).
    let treatment = Treatment::new(cutpaste::TREATMENT).unwrap();
    let mut identity = cutpaste_identity("Sidebar rewrite");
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
    assert_eq!(expanded.mask, cutpaste::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, cutpaste::tab_box(tab.rect, cutpaste::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(cutpaste::TREATMENT).unwrap();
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
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_cutpaste() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let cut = callsign.at_treatment(Treatment::new(cutpaste::TREATMENT).unwrap());
    assert_eq!(cut.owner, callsign.owner);
    assert_eq!(cut.slot, callsign.slot);
    assert_eq!(cut.suffix, callsign.suffix);
    assert_eq!(cut.label, callsign.label);
    assert_eq!(
        cut.art.treatment,
        Treatment::new(cutpaste::TREATMENT).unwrap()
    );
    let inputs = cut.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (1, 0, 1, 3_451_880_207)
    );
    assert_eq!(cut.art.hash, callsign.art.hash);
}

#[test]
fn the_grain_slips_and_burst_are_fixed_across_activity() {
    // The grain, slips, strip and burst are the hash's; only a working agent's
    // expanded plate may flex the underline, and a paused or reduced-motion
    // plate stands at the rest frame (PRD §57).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(cutpaste::TREATMENT).unwrap();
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
            shape(inputs.detail, inputs.form, inputs.cut, Density::Expanded),
            shape(inputs.detail, inputs.form, inputs.cut, Density::Tab),
            (inputs.form, inputs.cut),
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
        "the forms are the hash's, not activity's"
    );
    assert_eq!(&working.1, &idle.1, "the grain and slips do not reshuffle");
    assert_eq!(&working.2, &idle.2, "the folded square is fixed");
    // The paused underline stands at the Atlas rest frame, x = 285.
    assert_eq!(cutpaste::underline_x(false), 285.);
    assert_eq!(cutpaste::underline_x_elapsed(false, 0.5), 285.);
    assert_eq!(cutpaste::scene_underline_x(Density::Tab, true), 285.);
}

/// A theme change moves the words and nothing of the plate: `k = 31` is not in
/// the Atlas's nudge list, so the torn paper stands in both themes.
fn check_cutpaste_theme(dye: u8) {
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(dye, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(dye, ColorMode::Full, Tint::Theme, &light);
    for (name, reading) in [("dark", dark_reading), ("light", light_reading)] {
        assert_eq!(reading.mark, DYES[usize::from(dye)]);
        assert!(
            luminance(reading.ground) > 0.32,
            "{name}: the study's paper is light"
        );
        assert!(
            ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: the dye reads on the light paper"
        );
    }
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "no theme nudge moves Cut & Paste's paper"
    );
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
}

#[test]
fn cutpaste_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(cutpaste::TREATMENT).unwrap();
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
    let plate = shape(inputs.detail, inputs.form, inputs.cut, Density::Expanded);
    let folded = shape(inputs.detail, inputs.form, inputs.cut, Density::Tab);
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
    assert_eq!(
        cutpaste::scene_underline_x(Density::Expanded, paused.animates),
        285.
    );
    check_cutpaste_theme(inputs.dye);
    assert_eq!(
        shape(inputs.detail, inputs.form, inputs.cut, Density::Expanded),
        plate
    );
    assert_eq!(
        shape(inputs.detail, inputs.form, inputs.cut, Density::Tab),
        folded
    );
    // A rename and a renumbered tab move the copy and nothing else.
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
    assert!(
        advance(
            Role::Project,
            fitted,
            Style::CutPaste.project_size(TEXT_SIZE)
        ) <= cutpaste::STRIP_TEXT_MAX + 1e-3,
        "{fitted:?} left the strip"
    );
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(
        shape(inputs.detail, inputs.form, inputs.cut, Density::Expanded),
        plate
    );
    assert_eq!(
        shape(inputs.detail, inputs.form, inputs.cut, Density::Tab),
        folded
    );
}

#[test]
fn the_art_stays_on_the_physical_left_under_rtl() {
    let identity = cutpaste_identity("agent-tubes");
    let rtl_inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: true,
        start: Density::Expanded,
        text_size: TEXT_SIZE,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    assert_eq!(rtl.mask, cutpaste::art_box(rtl.rect));
    assert_eq!(rtl.rect.width(), 390.);
    let rtl_tab = place(
        &identity,
        &Inputs {
            start: Density::Tab,
            ..rtl_inputs
        },
    )
    .expect("the tab fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + cutpaste::TAB.inset);
    let ltr = placed(&identity, Density::Tab);
    assert_eq!(rtl_tab.display.line, ltr.display.line);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the plate and its
    // edge, the 2400 grain boxes, the band and its 1820 halftone dots, the
    // strip box, the burst and the underline. A native frame and GPU cost
    // measurement stays owed on #1384.
    assert_eq!(cutpaste::GRAINS, 2400);
    assert_eq!(cutpaste::DOTS, 1820);
    assert_eq!(cutpaste::MAX_PRIMITIVES, 2 + 2400 + 1 + 1820 + 1 + 1 + 1);
    assert_eq!(cutpaste::MAX_PRIMITIVES, 4226);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = cutpaste::primitive_count(form, cut, Density::Expanded);
            let tab = cutpaste::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= cutpaste::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= cutpaste::MAX_PRIMITIVES, "{tab}");
            assert_eq!(expanded, cutpaste::MAX_PRIMITIVES);
            assert_eq!(tab, 2);
        }
    }
}
