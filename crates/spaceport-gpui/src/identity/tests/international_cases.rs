// ABOUTME: Pins International's QA-20 contract (PRD §42): the twenty fixtures, overflow, exhausted capacity and continuity.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use super::international::{
    TEXT_SIZE, advance, hue_of, international_identity, placed, reading_of, roles, room, shape,
    text, wide_advance,
};
use crate::identity::international;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use harness::Harness;
use measure::{Inputs, Rect, place, visible_text};
use palette::{Field, Reading, Wash};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

#[test]
fn twenty_fixtures_draw_twenty_distinct_internationals() {
    let treatment = Treatment::new(international::TREATMENT).unwrap();
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = hue_of(Tint::Theme, &theme);
    let mut pairs = std::collections::BTreeSet::new();
    let mut plates = std::collections::BTreeSet::new();
    let mut folded = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        // The plate's own geometry: the rules matrix.
        plates.insert(shape(inputs.form, inputs.cut, Density::Expanded));
        folded.insert(shape(inputs.form, inputs.cut, Density::Tab));
        // The plate's own pigments: the pale stock, the dye, the second ink,
        // the Atlas ink, the dye block and its reversed ink.
        let reading = reading_of(fixture.dye, ColorMode::Full, Tint::Theme, &theme);
        let block = international::block(reading, ColorMode::Full, hue);
        inks.insert((
            reading.ground,
            reading.mark,
            reading.contour,
            international::ink(reading),
            block.face,
            block.ink,
        ));
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(plates.len(), 20, "the fixtures repeat the rules matrix");
    assert_eq!(folded.len(), 20, "the folded tabs repeat the matrix");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
    // All five rule counts and all four cuts appear.
    let forms: std::collections::BTreeSet<u8> = pairs.iter().map(|&(form, _)| form).collect();
    let cuts: std::collections::BTreeSet<u8> = pairs.iter().map(|&(_, cut)| cut).collect();
    assert_eq!(forms, (0..5u8).collect());
    assert_eq!(cuts, (0..4u8).collect());
    // The pinned fixture 01: R = 0, F = 1, C = 0, E = 1, D = 1586889552.
    let fixture = &FIXTURES[FIRST];
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        (
            inputs.dye,
            inputs.form,
            inputs.cut,
            inputs.index,
            inputs.detail
        ),
        (0, 1, 0, 1, 1_586_889_552)
    );
    assert_eq!(fixture.dye, 0);
    // The pinned fixture's rules: F = 1 is 2 rules, C = 0 is one row.
    assert_eq!(international::rules(inputs.form), 2);
    assert_eq!(
        international::expanded_matrix(inputs.form, inputs.cut).len(),
        2
    );
    assert_eq!(international::tab_matrix(inputs.form, inputs.cut).len(), 2);
}

#[test]
fn international_grows_its_plate_at_two_hundred_percent_text() {
    // The 336 × 96 plate grows at 200% text to keep the oversized host, the
    // project and the vertical padding inside (AX-02). Both lines are drawn at
    // 1.0 line height, so the grown height is their sizes plus the 8 px gap
    // and the 12 px padding.
    let identity = international_identity("Sidebar rewrite");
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
    let content = international::host_size(big)
        + Style::International.project_size(big)
        + international::EXPANDED.gap;
    let expected = content + 2. * international::V_PAD;
    assert!(
        expected > international::EXPANDED.height,
        "the content outgrows the standard plate: {expected}"
    );
    assert!(
        (placement.rect.height() - expected).abs() < 0.01,
        "{} against {expected}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), 336.);
    assert_eq!(
        measure::expanded_height(Style::International, big),
        expected,
        "the corner band reads the same grown height"
    );
    assert_eq!(placement.mask, international::art_box(placement.rect));
    assert_eq!(placement.mask, placement.rect);
    // The folded tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > international::TAB.height);
}

#[test]
fn the_corner_band_covers_the_international_plate_and_its_block() {
    let style = Style::International;
    assert_eq!(
        measure::expanded_height(style, TEXT_SIZE),
        international::EXPANDED.height
    );
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), 336. + measure::INSET);
    assert_eq!(band.height(), 96. + measure::INSET);
    let anchored = Rect::new(band.right - measure::INSET - 336., 0., 336., 96.);
    assert_eq!(anchored.right, band.right - measure::INSET);
    // The block fills the right 90 px of the plate, the matrix sits inside its
    // top 55 × 18 area, the ordinal's 74 px maximum width is inside it, and the
    // registration bar stands left of the block and inside the plate.
    let half = international::ORDINAL_MAX_WIDTH / 2.;
    for (contains, inside) in [
        (
            international::BLOCK_X + international::BLOCK_WIDTH,
            international::PLATE_WIDTH,
        ),
        (
            international::MATRIX_X + international::MATRIX_WIDTH,
            international::BLOCK_X + international::BLOCK_WIDTH,
        ),
        (
            international::MATRIX_Y + international::MATRIX_HEIGHT,
            international::PLATE_HEIGHT,
        ),
        (
            international::ORDINAL_CENTER_X + half,
            international::BLOCK_X + international::BLOCK_WIDTH,
        ),
    ] {
        assert!(contains <= inside, "{contains} <= {inside}");
    }
    for (edge, bound) in [
        (international::MATRIX_X, international::BLOCK_X),
        (
            international::ORDINAL_CENTER_X - half,
            international::BLOCK_X,
        ),
    ] {
        assert!(edge >= bound, "{edge} >= {bound}");
    }
    let bar = international::registration_bar(international::PLATE_HEIGHT);
    for (x, y) in bar {
        assert!((0. ..=336.).contains(&x), "{x}");
        assert!((0. ..=96.).contains(&y), "{y}");
    }
    assert!(
        bar[1].0 <= international::BLOCK_X,
        "the bar keeps clear of the block"
    );
    let obstacle = Rect::new(anchored.left + 2., anchored.top + 2., 16., 16.);
    assert!(
        measure::overlaps(&band, &obstacle),
        "a control over the plate meets the band"
    );
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > international::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
    // The grown plate's bar and ordinal stay inside their bands.
    let grown_bar = international::registration_bar(tall);
    assert_eq!(grown_bar[0].1, tall - international::BAR_FROM_BOTTOM);
    assert!(grown_bar[2].1 <= tall);
    assert!(international::ordinal_baseline(tall) < tall);
}

#[test]
fn the_international_art_stays_on_the_physical_left_under_rtl() {
    let identity = international_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The plate is the whole canvas in both directions, and the folded tab's
    // 28 px matrix box leads from the physical left.
    assert_eq!(ltr.mask, international::art_box(ltr.rect));
    assert_eq!(rtl.mask, international::art_box(rtl.rect));
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + international::TAB.inset);
    let rtl_tab = place(
        &identity,
        &Inputs {
            rtl: true,
            ..room(Rect::new(0., 0., 1200., 720.), Density::Tab)
        },
    )
    .expect("fits");
    assert_eq!(
        rtl_tab.mask.left,
        rtl_tab.rect.left + international::TAB.inset
    );
    // The words state the same facts in either direction.
    assert_eq!(rtl_tab.display.line, tab.display.line);
}

#[test]
fn an_exhausted_workspace_keeps_the_international_plate_and_words_with_no_art() {
    // A workspace that holds every slot has no accepted dye: the plate, the
    // fallback dye block, the ordinal and the words stay, and the rules matrix,
    // the registration bar and the knockout are not drawn (H-06).
    let treatment = Treatment::new(international::TREATMENT).unwrap();
    let mut identity = international_identity("Sidebar rewrite");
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
    assert_eq!(expanded.rect.width(), 336.);
    assert_eq!(expanded.rect.height(), 96.);
    assert_eq!(expanded.mask, international::art_box(expanded.rect));
    let words = visible_text(&expanded);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    // The fallback block keeps the ordinal readable at the text floor.
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = Reading::of(None, Field::Pale, &theme);
    let block = international::fallback_block(reading);
    assert!(spaceport_settings::contrast::ratio(block.ink, block.face) >= palette::TEXT_CONTRAST);
    // The folded tab keeps its 28 px box and its words too.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(
        tab.mask,
        international::tab_box(tab.rect, international::TAB)
    );
    let words = visible_text(&tab);
    assert!(words.contains("#1"), "{words:?}");
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(international::TREATMENT).unwrap();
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
    assert_eq!(placed.rect.width(), 336.);
    let words = visible_text(&placed);
    assert!(words.contains("#7"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
    // A wide ordinal scales to the Atlas's 74 px maximum rather than clipping.
    assert_eq!(international::ordinal_fit(37.), 1.);
    assert!((international::ordinal_fit(148.) - 0.5).abs() < 1e-5);
    assert!((148. * international::ordinal_fit(148.) - 74.).abs() < 1e-4);
}

#[test]
fn the_rules_matrix_is_fixed_across_activity() {
    // The rules matrix, the block and the folded tab are the same while the
    // agent works and while it is idle: `shape` takes no clock and no state.
    // Only a working agent's expanded plate may move its knockout, and a
    // paused or reduced-motion plate stands at offset zero (PRD §42).
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(international::TREATMENT).unwrap();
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
    assert_eq!(&working.1, &idle.1, "the rules matrix is static");
    assert_eq!(&working.2, &idle.2, "the folded matrix is static");
    assert_eq!(international::knockout_offset(false), 0.);
}

#[test]
fn international_continuity_keeps_the_owners_art_across_the_window() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let owner = window.owner(left);
    let treatment = Treatment::new(international::TREATMENT).unwrap();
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
    assert_eq!(international::knockout_offset(paused.animates), 0.);
    // A theme change moves the words and the 6.2% paper nudge, never the
    // geometry: the light and dark stocks differ by that nudge while the dye
    // and the rules stay the plate's own. Dye 7 keeps enough contrast that the
    // contrast pass leaves both stocks alone.
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let dark_reading = reading_of(7, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(7, ColorMode::Full, Tint::Theme, &light);
    let light_wash = Wash::of(
        7,
        ColorMode::Full,
        Field::Pale,
        Tint::Theme,
        light.primary(),
    )
    .expect("a dye");
    let light_stock = international::stock(light_wash, ColorMode::Full, false).ground;
    let dark_stock = international::stock(light_wash, ColorMode::Full, true).ground;
    assert_eq!(light_reading.ground, light_stock);
    assert_eq!(dark_reading.ground, dark_stock);
    assert_ne!(
        dark_stock, light_stock,
        "the dark theme nudges the paper 6.2% toward black"
    );
    assert_eq!(
        dark_stock,
        palette::blend(light_stock, 0x000000, international::THEME_NUDGE)
    );
    assert_eq!(dark_reading.mark, light_reading.mark);
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
    // A rename and a renumbered tab move the copy and the ordinal and nothing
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
    let placed = placed(&renamed, Density::Expanded);
    assert_eq!(text(&placed.display, Role::Ordinal), Some("#2"));
    assert_eq!(
        text(&placed.display, Role::Code),
        before.2.as_deref(),
        "the owner's code survives the rename"
    );
    let fitted = placed
        .display
        .project
        .as_deref()
        .expect("the renamed plate draws its project");
    assert!(fitted.starts_with("agent-"), "{fitted:?}");
    // Removing the neighbour leaves the survivor's plate untouched.
    assert!(window.remove(right));
    assert_eq!(art(&mut window), before);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Expanded), plate);
    assert_eq!(shape(inputs.form, inputs.cut, Density::Tab), folded);
}

#[test]
fn the_primitive_count_is_bounded() {
    // The bounded proxy this host can count without a clock: the expanded plate
    // counts its own fill and edge (2), the dye block (1), the matrix rules
    // (up to 5 × 4), the ordinal's shaped line (1), the registration bar (1)
    // and the knockout (1); the folded tab counts its matrix rules. A native
    // frame and GPU cost measurement stays owed on #1384.
    assert_eq!(international::MAX_PRIMITIVES, 26);
    assert_eq!(
        international::MAX_PRIMITIVES,
        2 + 1 + 5 * 4 + 1 + 1 + 1,
        "fill, edge, block, 20 rules, ordinal, bar and knockout"
    );
    let mut most = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let expanded = international::primitive_count(form, cut, Density::Expanded);
            let tab = international::primitive_count(form, cut, Density::Tab);
            assert!(expanded <= international::MAX_PRIMITIVES, "{expanded}");
            assert!(tab <= international::MAX_PRIMITIVES, "{tab}");
            most = most.max(expanded);
        }
    }
    assert_eq!(most, international::MAX_PRIMITIVES);
    // The pinned fixture 01 frame: F = 1 is 2 rules, C = 0 is one row: 6 fixed
    // operations plus 2 rules in the expanded plate and 2 in the tab.
    assert_eq!(
        international::primitive_count(1, 0, Density::Expanded),
        6 + 2
    );
    assert_eq!(international::primitive_count(1, 0, Density::Tab), 2);
}

#[test]
fn a_wide_host_is_elided_into_the_room_rather_than_clipped() {
    // A one-em CJK host at 200% text is measured with the widest advance a
    // glyph can take and elided in the middle by the shared elide: it stays
    // inside the 220 px host room rather than clipping or dropping the badge
    // to its tab (AX-02).
    let big = TEXT_SIZE * 2.;
    let identity = commit(
        FIRST,
        "Sidebar rewrite",
        "端末のアイデンティティ",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(international::TREATMENT).unwrap());
    let inputs = Inputs {
        advance: &wide_advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let placed = place(&identity, &inputs).expect("the grown plate still fits");
    assert_eq!(placed.display.density, Density::Expanded);
    let host = text(&placed.display, Role::Host).expect("the host is drawn");
    assert!(host.contains(spaceport_truncate::ELLIPSIS), "{host:?}");
    let room = 336. - international::TEXT_LEAD - international::TEXT_TRAIL;
    let width = wide_advance(
        Role::Host,
        &display::isolate(host),
        international::host_size(big),
    );
    assert!(width <= room + 1e-3, "{width} against {room}");
    assert_eq!(placed.rect.width(), 336.);
    assert_eq!(
        placed.rect.height(),
        international::host_size(big)
            + Style::International.project_size(big)
            + international::EXPANDED.gap
            + 2. * international::V_PAD
    );
}
