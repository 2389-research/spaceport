// ABOUTME: Pins Palace's QA-20 contract (D3.33): the twenty fixtures, 200% text, overflow, exhaustion and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use super::palace::{
    TEXT_SIZE, advance, hue_of, palace_identity, placed, reading_of, roles, room, shape_at, text,
};
use crate::identity::palace;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// Whether `(x, y)` lies inside the stepped `.folio.t32` outline, by the
/// ray-casting rule, so the plate's concave corners are tested honestly.
fn inside_outline(x: f32, y: f32) -> bool {
    let outline = palace::plate_outline(palace::PLATE_WIDTH, palace::PLATE_HEIGHT);
    let mut inside = false;
    for index in 0..outline.len() {
        let (x1, y1) = outline[index];
        let (x2, y2) = outline[(index + 1) % outline.len()];
        if (y1 > y) != (y2 > y) {
            let crossing = x1 + (y - y1) * (x2 - x1) / (y2 - y1);
            if x < crossing {
                inside = !inside;
            }
        }
    }
    inside
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_palaces() {
    let treatment = Treatment::new(palace::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate's whole marquee at rest: the `1 + C` frames, the ten fan
        // bars and the 58 bulbs.
        plates.insert(shape_at(inputs.form, inputs.cut, Density::Expanded, 0));
        folded.insert(shape_at(inputs.form, inputs.cut, Density::Tab, 0));
        // The plate's own pigments: the dark dyed paper, the dye, the marquee's
        // held `col`, the folded tab's held accent and the deep paper.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        let hue = hue_of(Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            palace::marquee_ink(reading, ColorMode::Full, hue),
            palace::mini_ink(reading, ColorMode::Full, hue),
            palace::deep(reading),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a marquee plate");
    assert_eq!(folded.len(), 20, "the folded fans repeat a design");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
}

#[test]
fn palace_grows_its_plate_at_two_hundred_percent_text() {
    let identity = palace_identity("Sidebar rewrite");
    assert_eq!(
        measure::expanded_height(Style::Palace, TEXT_SIZE),
        palace::EXPANDED.height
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
    let content = palace::host_size(big) + big * palace::PROJECT_SCALE + palace::EXPANDED.gap;
    let expected = content + 2. * palace::V_PAD;
    assert!(
        expected > palace::EXPANDED.height,
        "the 200% content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), palace::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::Palace, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, palace::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > palace::TAB.height);
}

#[test]
fn the_corner_band_covers_the_palace_plate_and_keeps_the_art_inside() {
    let style = Style::Palace;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        palace::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), palace::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), palace::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - palace::EXPANDED.width,
        0.,
        palace::EXPANDED.width,
        palace::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // Every frame, every fan bar and both rows of bulbs stay inside the stepped
    // plate for every form and cut.
    for cut in 0..4u8 {
        for n in 0..palace::marquee_frame_count(cut) {
            for (px_, py_) in palace::marquee_frame(n) {
                assert!(
                    inside_outline(px_, py_),
                    "frame {n} leaves the plate at ({px_}, {py_})"
                );
            }
        }
    }
    for form in 0..5u8 {
        for bar in palace::fan_bars(form) {
            for (px_, py_) in bar {
                assert!(
                    inside_outline(px_, py_),
                    "form {form} fan leaves the plate at ({px_}, {py_})"
                );
            }
        }
        for j in 0..palace::BULB_COUNT {
            for row in 0..palace::BULB_ROWS.len() {
                let (x, y) = palace::bulb_centre(j, row);
                for (dx, dy) in [(-2.25, 0.), (2.25, 0.), (0., -2.25), (0., 2.25)] {
                    assert!(
                        inside_outline(x + dx, y + dy),
                        "form {form} bulb {j} row {row} leaves the plate"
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
        tall > palace::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_palace_art_stays_on_the_physical_left_under_rtl() {
    let identity = palace_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The stepped plate is the whole plate in both directions, and the tab's
    // 26 px art box leads from the physical left.
    assert_eq!(ltr.mask, palace::art_box(ltr.rect));
    assert_eq!(rtl.mask, palace::art_box(rtl.rect));
    assert_eq!(rtl.mask, rtl.rect);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + palace::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + palace::TAB.inset);
    assert_eq!(rtl_tab.display.line, tab.display.line);
    assert_eq!(
        roles(&rtl.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn an_exhausted_workspace_keeps_the_palace_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the stepped plate
    // and its words stay, and no marquee or folded fan is drawn (H-06).
    let treatment = Treatment::new(palace::TREATMENT).unwrap();
    let mut identity = palace_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.height(), 117.);
    assert_eq!(expanded.mask, palace::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, palace::tab_box(tab.rect, palace::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(palace::TREATMENT).unwrap();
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
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_palace() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let marquee = callsign.at_treatment(Treatment::new(palace::TREATMENT).unwrap());
    assert_eq!(marquee.owner, callsign.owner);
    assert_eq!(marquee.slot, callsign.slot);
    assert_eq!(marquee.suffix, callsign.suffix);
    assert_eq!(marquee.label, callsign.label);
    assert_eq!(
        marquee.art.treatment,
        Treatment::new(palace::TREATMENT).unwrap()
    );
    let inputs = marquee.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (1, 0, 1, 1_326_715_232)
    );
    assert_eq!(marquee.art.hash, callsign.art.hash);
}

#[test]
fn the_bulb_chase_is_fixed_across_activity_and_only_it_moves() {
    // The marquee frames, the fan bars and the folded tab are the same while
    // the agent works and while it is idle; only a working agent's expanded
    // plate may run its chase, and a paused or reduced-motion plate stands at
    // step zero (D3.33).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(palace::TREATMENT).unwrap();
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
        "the pinned step-zero plate geometry is fixed"
    );
    assert_eq!(&working.2, &idle.2, "the folded fan is fixed");
    assert_eq!(palace::step(false, Density::Expanded), 0);
    assert_eq!(palace::step(true, Density::Tab), 0);
    assert_eq!(palace::step_at(0.), 0);
    // The frames and fan bars are a step-independent prefix of the plate
    // signature; only the bulbs change with the step. The folded tab never
    // reads the clock.
    let inputs = working.0.inputs.expect("the owner holds a dye");
    let static_prefix = 2
        + usize::from(palace::marquee_frame_count(inputs.cut)) * (13 * 2 + 1)
        + palace::fan_bars(inputs.form).len() * (4 * 2);
    let rest = shape_at(inputs.form, inputs.cut, Density::Expanded, 0);
    let moved = shape_at(inputs.form, inputs.cut, Density::Expanded, 1);
    assert_eq!(
        rest[..static_prefix],
        moved[..static_prefix],
        "the frames and the fan bars stay in place"
    );
    assert_ne!(rest, moved, "the bulbs chase along both rows");
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Tab, 0),
        shape_at(inputs.form, inputs.cut, Density::Tab, 1),
        "the folded fan never reads the clock"
    );
}

#[test]
fn palace_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(palace::TREATMENT).unwrap();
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
    assert_eq!(palace::step(paused.animates, Density::Expanded), 0);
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
        palace::marquee_ink(dark_reading, ColorMode::Full, hue),
        palace::marquee_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_eq!(
        palace::mini_ink(dark_reading, ColorMode::Full, hue),
        palace::mini_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_eq!(palace::deep(dark_reading), palace::deep(light_reading));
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
    // Removing the neighbour leaves the survivor's marquee untouched.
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
    // The bounded proxy this host can count without a clock: the plate's fill
    // and edge, `1 + C` frames, the ten fan bars and the 58 bulbs, and the
    // folded tab's five bars, `C` crossbands and inset outline. A native frame
    // and GPU cost measurement stays owed on #1384.
    let bulbs = palace::BULB_COUNT * palace::BULB_ROWS.len();
    let bars = palace::FAN_XS.len() * palace::FAN_BARS as usize;
    assert_eq!(bulbs, 58);
    assert_eq!(bars, 10);
    assert_eq!(palace::MAX_PRIMITIVES, 74);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = palace::primitive_count(form, cut, Density::Expanded);
            let tab = palace::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= palace::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= palace::MAX_PRIMITIVES, "{tab}");
            assert_eq!(expanded, 71 + usize::from(cut));
            assert_eq!(tab, palace::MINI_BAR_COUNT + usize::from(cut) + 1);
            most = most.max(expanded);
        }
    }
    assert_eq!(most, palace::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 1, C = 0 paints one frame, the ten bars,
    // the 58 bulbs, the plate's fill and edge, and the folded bar fan and its
    // outline with no crossband.
    assert_eq!(palace::primitive_count(1, 0, Density::Expanded), 71);
    assert_eq!(palace::primitive_count(1, 0, Density::Tab), 6);
    assert_eq!(palace::primitive_count(1, 3, Density::Tab), 9);
}
