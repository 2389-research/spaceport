// ABOUTME: Pins Two Pass's QA-20 contract (PRD §59): the twenty fixtures, 200% text, overflow, exhaustion, motion and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use super::twopass::{
    TEXT_SIZE, advance, hue_of, placed, reading_of, roles, room, shape_at, text, twopass_identity,
};
use crate::identity::twopass;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_twopasses() {
    let treatment = Treatment::new(twopass::TREATMENT).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate's whole geometry: the dyed disc, the halftone screen and the
        // knockout stripes at rest.
        plates.insert(shape_at(inputs.form, inputs.cut, Density::Expanded, 0.));
        // The folded tab's two offset discs and paper lines.
        folded.insert(shape_at(inputs.form, inputs.cut, Density::Tab, 0.));
        // The plate's own pigments: the lightly dyed paper, the dye, the held
        // disc and the held halftone screen.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        let hue = hue_of(Tint::Theme, &theme);
        inks.insert((
            reading.ground,
            reading.mark,
            twopass::disc_ink(reading, ColorMode::Full, hue),
            twopass::screen_ink(reading, ColorMode::Full, hue),
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat a two-ink plate");
    assert_eq!(folded.len(), 20, "the folded tabs repeat a design");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
    // F rotates the screens and C sets both stripe pitches: the 20 (F, C)
    // pairs draw 20 distinct plates and 20 distinct folded tabs.
    let mut designs = std::collections::BTreeSet::new();
    let mut tabs = std::collections::BTreeSet::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            designs.insert(shape_at(form, cut, Density::Expanded, 0.));
            tabs.insert(shape_at(form, cut, Density::Tab, 0.));
        }
    }
    assert_eq!(designs.len(), 20);
    assert_eq!(tabs.len(), 20);
}

#[test]
fn twopass_grows_its_plate_at_two_hundred_percent_text() {
    let identity = twopass_identity("Sidebar rewrite");
    assert_eq!(
        measure::expanded_height(Style::TwoPass, TEXT_SIZE),
        twopass::EXPANDED.height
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
    let content = measure::body_height(big * twopass::PROJECT_SCALE)
        + measure::body_height(big)
        + twopass::EXPANDED.gap;
    let expected = content + 2. * twopass::V_PAD;
    assert!(
        expected > twopass::EXPANDED.height,
        "the 200% content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), twopass::EXPANDED.width);
    assert_eq!(
        measure::expanded_height(Style::TwoPass, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, twopass::art_box(placement.rect));
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > twopass::TAB.height);
}

#[test]
fn the_corner_band_covers_the_twopass_plate_and_keeps_the_inks_inside() {
    let style = Style::TwoPass;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        twopass::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), twopass::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), twopass::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - twopass::EXPANDED.width,
        0.,
        twopass::EXPANDED.width,
        twopass::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The solid disc stays inside the 375 × 106 plate.
    let (cx, cy) = twopass::DISC_CENTRE;
    let radius = twopass::DISC_RADIUS;
    assert!(
        cx - radius >= 0.
            && cx + radius <= twopass::PLATE_WIDTH
            && cy - radius >= 0.
            && cy + radius <= twopass::PLATE_HEIGHT,
        "the dyed disc leaves the plate"
    );
    // The stripes' 46-unit circle clears the plate's edges across the full ±6
    // swing, and every halftone dot stays inside its 52-unit screen.
    for phase in [
        -std::f32::consts::FRAC_PI_2,
        0.,
        std::f32::consts::FRAC_PI_2,
    ] {
        let x = twopass::stripe_x(phase);
        let radius = twopass::STRIPE_RADIUS;
        assert!(
            x - radius >= 0.
                && x + radius <= twopass::PLATE_WIDTH
                && twopass::STRIPE_Y - radius >= 0.
                && twopass::STRIPE_Y + radius <= twopass::PLATE_HEIGHT,
            "the 46-unit circle leaves the plate at phase {phase}"
        );
    }
    for form in 0..5u8 {
        for dot in twopass::screen_dots(form) {
            let reach = (dot.centre.0 - twopass::SCREEN_CENTRE.0)
                .hypot(dot.centre.1 - twopass::SCREEN_CENTRE.1);
            assert!(
                reach < twopass::SCREEN_RADIUS,
                "form {form}: dot at {reach}"
            );
        }
    }
    // Pillarboxed by the mask, like every canvas: the halftone's edge dots are
    // clipped by the art box inside the 1 px border, never painted over it.
    assert_eq!(twopass::art_box(anchored).left, anchored.left + 1.);
    assert_eq!(
        twopass::art_box(anchored).width(),
        twopass::PLATE_WIDTH - 2.
    );
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > twopass::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn the_twopass_art_stays_on_the_physical_left_under_rtl() {
    let identity = twopass_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The two-ink canvas is the plate inside its border in both directions,
    // and the tab's 26 px art box leads from the physical left.
    assert_eq!(ltr.mask, twopass::art_box(ltr.rect));
    assert_eq!(rtl.mask, twopass::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + twopass::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(rtl_tab.mask.left, rtl_tab.rect.left + twopass::TAB.inset);
    assert_eq!(rtl_tab.display.line, tab.display.line);
    assert_eq!(
        roles(&rtl.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn an_exhausted_workspace_keeps_the_twopass_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate and its
    // words stay, and no disc, screen or stripe is drawn (H-06).
    let treatment = Treatment::new(twopass::TREATMENT).unwrap();
    let mut identity = twopass_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 375.);
    assert_eq!(expanded.rect.height(), 106.);
    assert_eq!(expanded.mask, twopass::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, twopass::tab_box(tab.rect, twopass::TAB));
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(twopass::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 375.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art_for_twopass() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    assert_eq!(callsign.art.treatment, Treatment::CALLSIGN);
    let poster = callsign.at_treatment(Treatment::new(twopass::TREATMENT).unwrap());
    assert_eq!(poster.owner, callsign.owner);
    assert_eq!(poster.slot, callsign.slot);
    assert_eq!(poster.suffix, callsign.suffix);
    assert_eq!(poster.label, callsign.label);
    assert_eq!(
        poster.art.treatment,
        Treatment::new(twopass::TREATMENT).unwrap()
    );
    let inputs = poster.art.inputs.expect("the fixture holds a slot");
    assert_eq!(
        (inputs.form, inputs.cut, inputs.index, inputs.detail),
        (4, 0, 4, 1_006_236_775)
    );
    assert_eq!(poster.art.hash, callsign.art.hash);
}

#[test]
fn the_knockout_stripes_are_fixed_across_activity_and_only_they_move() {
    // The dyed disc, the halftone screen and the folded tab are the same while
    // the agent works and while it is idle; only a working agent's expanded
    // plate may swing its knockout stripes, and a paused or reduced-motion
    // plate stands at phase zero, its screens at rest (PRD §59).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(twopass::TREATMENT).unwrap();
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
    assert_eq!(twopass::phase(false, Density::Expanded), 0.);
    assert_eq!(twopass::phase(true, Density::Tab), 0.);
    assert_eq!(twopass::phase_at(0.), 0.);
    assert_eq!(twopass::stripe_x(0.), 53.);
    // The dyed disc and the halftone dots are a phase-independent prefix of
    // the plate signature; only the knockout stripes change with phase. The
    // folded tab never reads the clock.
    let static_prefix = 2 + 3 + twopass::SCREEN_DOT_COUNT * 3;
    let rest = shape_at(4, 0, Density::Expanded, 0.);
    let moved = shape_at(4, 0, Density::Expanded, 1.2);
    assert_eq!(
        rest[..static_prefix],
        moved[..static_prefix],
        "the dyed disc and the halftone screen stay in place"
    );
    assert_ne!(rest, moved, "the knockout stripes swing");
    assert_eq!(
        shape_at(4, 3, Density::Tab, 0.),
        shape_at(4, 3, Density::Tab, 1.2),
        "the folded tab never reads the clock"
    );
}

#[test]
fn twopass_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(twopass::TREATMENT).unwrap();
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
    assert_eq!(twopass::phase(paused.animates, Density::Expanded), 0.);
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
    let hue = hue_of(Tint::Theme, &dark);
    let light_hue = hue_of(Tint::Theme, &light);
    assert_eq!(
        twopass::disc_ink(dark_reading, ColorMode::Full, hue),
        twopass::disc_ink(light_reading, ColorMode::Full, light_hue)
    );
    assert_eq!(
        twopass::screen_ink(dark_reading, ColorMode::Full, hue),
        twopass::screen_ink(light_reading, ColorMode::Full, light_hue)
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
    // Removing the neighbour leaves the survivor's two-ink plate untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(
        shape_at(inputs.form, inputs.cut, Density::Expanded, 0.),
        plate
    );
    assert_eq!(shape_at(inputs.form, inputs.cut, Density::Tab, 0.), folded);
}

#[test]
fn the_narrowest_stripe_pitch_keeps_a_visible_gap_at_fractional_scales() {
    // The narrowest expanded pitch is 4 with 1.7-unit lines; the narrowest tab
    // pitch is 3 with 1.4-unit lines scaled into the 26 px art box
    // (26 / 28). Every gap stays at least one pixel and no line thins below a
    // pixel at the fractional display scales a window may take (1×, 1.25×,
    // 1.5×, 1.75×, 2×).
    let narrow_expanded = (0..4u8).map(twopass::stripe_pitch).fold(f32::MAX, f32::min);
    let narrow_tab = (0..4u8).map(twopass::tab_pitch).fold(f32::MAX, f32::min);
    assert_eq!(narrow_expanded, 4.);
    assert_eq!(narrow_tab, 3.);
    let tab_scale = 26. / 28.;
    for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
        let pitch = narrow_expanded * scale;
        let width = twopass::STRIPE_WIDTH * scale;
        assert!(
            pitch - width >= 1.,
            "expanded scale {scale}: pitch {pitch} line {width}"
        );
        assert!(width >= 1., "expanded scale {scale}: line {width}");
        let pitch = narrow_tab * tab_scale * scale;
        let width = twopass::TAB_LINE_WIDTH * tab_scale * scale;
        assert!(
            pitch - width >= 1.,
            "tab scale {scale}: pitch {pitch} line {width}"
        );
        assert!(width >= 1., "tab scale {scale}: line {width}");
    }
    // The halftone's smallest dot stays at least 2 px across at 1× and scales
    // with the canvas; its largest dot never reaches a full period, so the
    // screen stays a dotted field and never fills solid.
    let min_radius: f32 = 4. * (0.27 + 0.24 * (4. / 52. / 2.));
    let max_radius: f32 = 4. * (0.27 + 0.24 * (100. / 52. / 2.));
    assert!((2. * min_radius - 2.233846).abs() < 1e-4);
    assert!(2. * max_radius <= twopass::SCREEN_PERIOD + 0.01);
    for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
        assert!(2. * min_radius * scale >= 2.);
    }
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the dyed disc,
    // the 517 halftone dots and the cut's knockout stripes, and the folded
    // tab's two discs and its cut's lines. A native frame and GPU cost
    // measurement stays owed on #1384.
    assert_eq!(twopass::SCREEN_DOT_COUNT, 517);
    assert_eq!(twopass::screen_dots(0).len(), 517);
    assert_eq!(twopass::STRIPE_COUNT_MAX, 22);
    assert_eq!(twopass::stripe_offsets(3).len(), 22);
    let expected = 1 + twopass::SCREEN_DOT_COUNT + twopass::STRIPE_COUNT_MAX;
    assert_eq!(twopass::MAX_PRIMITIVES, expected);
    assert_eq!(twopass::MAX_PRIMITIVES, 540);
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = twopass::primitive_count(form, cut, Density::Expanded);
            let tab = twopass::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= twopass::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= twopass::MAX_PRIMITIVES, "{tab}");
            assert_eq!(expanded, 1 + 517 + twopass::stripe_offsets(cut).len());
            assert_eq!(tab, 2 + twopass::tab_offsets(cut).len());
            most = most.max(expanded);
        }
    }
    assert_eq!(most, twopass::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 4, C = 0 paints the dyed disc, 517 dots
    // and 17 stripes; its folded tab paints two discs and five lines. C = 3
    // paints the narrowest pitches: 22 stripes and seven lines.
    assert_eq!(twopass::primitive_count(4, 0, Density::Expanded), 535);
    assert_eq!(twopass::primitive_count(4, 0, Density::Tab), 7);
    assert_eq!(twopass::primitive_count(4, 3, Density::Expanded), 540);
    assert_eq!(twopass::primitive_count(4, 3, Density::Tab), 9);
}
