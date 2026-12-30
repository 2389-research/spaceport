// ABOUTME: Pins Waybill (PRD §27): the ticket geometry, the die cut, the barcode and the stub.
// ABOUTME: Headless: the placements are the measure step's, so the pins need no window.
use super::*;

use crate::identity::waybill;
use allocator::Owner;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, commit};
use measure::{Inputs, Rect, place, visible_text};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
const TEXT_SIZE: f32 = 12.;

/// Seven-tenths of a character's size a character, ignoring bidi isolates,
/// which carry no width in the model's advance.
fn advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * at
        * 0.6
}

/// The room of a pane that leaves `usable` with the preference starting at
/// `density`.
fn room(usable: Rect, density: Density) -> Inputs<'static> {
    Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: density,
        text_size: TEXT_SIZE,
        usable,
    }
}

/// The placement one identity gets at one density, in a pane with room.
fn placed(identity: &state::Commit, density: Density) -> measure::Placement {
    place(identity, &room(Rect::new(0., 0., 1200., 720.), density))
        .unwrap_or_else(|| panic!("{density:?} fits a 1200 × 720 pane"))
}

/// The roles of `display.line`, in painting order.
fn roles(display: &Display) -> Vec<Role> {
    display.line.iter().map(|part| part.role).collect()
}

/// The text that states `role` in `display`.
fn text(display: &Display, role: Role) -> Option<&str> {
    display
        .line
        .iter()
        .find(|part| part.role == role)
        .map(|part| part.text.as_str())
}

/// The barcode layout the PRD's §27 formula states, computed here rather than
/// from the module, so a wrong constant cannot pass.
fn expected_bars(hash: u32) -> Vec<(f32, f32)> {
    const MODULUS: u64 = 2_147_483_647;
    const SPAN: u64 = 2_147_483_646;
    let mut n = 1 + u64::from(hash) % SPAN;
    let mut bars = Vec::new();
    let mut x = 0_f32;
    loop {
        n = (n * 16_807) % MODULUS;
        let width = 1. + (n % 3) as f32;
        let gap = 1. + ((n >> 3) % 3) as f32;
        let rest = waybill::BARCODE_WIDTH - x;
        if width >= rest {
            if rest >= 1. {
                bars.push((x, rest));
            }
            break;
        }
        bars.push((x, width));
        x += width + gap;
        if x >= waybill::BARCODE_WIDTH {
            break;
        }
    }
    bars
}

/// The Waybill identity of fixture row 01 at treatment 02.
fn waybill_identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(2).unwrap())
}

#[test]
fn the_waybill_sheet_fixture_is_row_one_at_treatment_two() {
    let fixture = &fixtures::FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(fixture.hash, 2_563_757_760);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 02 prints P = [2, 4, 3, 1, 0], so R = 0 reads F = 2, C = 0,
    // E = 2 and D = 3549962658.
    let treatment = Treatment::new(2).unwrap();
    assert_eq!(permutation::permutation(treatment), [2, 4, 3, 1, 0]);
    let inputs = permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 3_549_962_658,
            dye: 0,
            form: 2,
            index: 2,
        }
    );
}

#[test]
fn the_waybill_geometry_pins_the_ticket_and_the_folded_tab() {
    let expanded = waybill::EXPANDED;
    assert_eq!(expanded.width, 376.);
    assert_eq!(expanded.height, 103.);
    assert_eq!((expanded.corners_left, expanded.corners_right), (5., 5.));
    assert_eq!(expanded.corners_bottom_right, 5.);
    assert_eq!(expanded.inset, 17.);
    assert_eq!(expanded.mark, 22.);
    assert_eq!(expanded.mark_gap, 8.);
    assert_eq!(expanded.gap, 9.);
    assert_eq!(expanded.narrowest, 376.);
    assert_eq!(expanded.widest, 376.);
    // The folded tab keeps Callsign's tab with the die cut at 20 px.
    let tab = waybill::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!(tab.narrowest, 112.);
    assert_eq!(tab.widest, 240.);
    assert_eq!(tab.mark, 20.);
    assert_eq!(waybill::STUB, 88.);
    assert_eq!(waybill::BARCODE_WIDTH, 62.);
    assert_eq!(waybill::BARCODE_HEIGHT, 15.);
}

#[test]
fn style_of_maps_two_to_waybill_three_to_orrery_five_to_silk_and_the_rest_to_callsign() {
    // Treatment 02 is Waybill, 03 is Orrery and 05 is Silk; 01, 04 (Sprite's
    // until #1382 lands) and the treatments past the published drawings keep
    // Callsign.
    assert_eq!(
        (
            Style::of(Treatment::new(2).unwrap()),
            Style::of(Treatment::CALLSIGN),
            Style::of(Treatment::new(3).unwrap()),
            Style::of(Treatment::new(4).unwrap()),
            Style::of(Treatment::new(5).unwrap()),
        ),
        (
            Style::Waybill,
            Style::Callsign,
            Style::Orrery,
            Style::Callsign,
            Style::Silk
        )
    );
    assert_eq!(Style::Waybill.metrics(Density::Expanded), waybill::EXPANDED);
    assert_eq!(Style::Waybill.metrics(Density::Tab), waybill::TAB);
    assert_eq!(
        Style::Callsign.metrics(Density::Expanded),
        Density::Expanded.metrics()
    );
}

#[test]
fn the_waybill_placements_pin_the_ticket_the_stub_and_the_symbol_box() {
    let identity = waybill_identity();
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 376.);
    assert_eq!(expanded.rect.height(), 103.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The punched symbol sits inside the main zone, left of the 88 px stub.
    assert_eq!(expanded.mask.width(), 22.);
    assert_eq!(expanded.mask.height(), 22.);
    assert_eq!(expanded.mask.left, expanded.rect.left + 17.);
    assert!(expanded.mask.right <= expanded.rect.right - waybill::STUB);
    assert!(expanded.mask.top >= expanded.rect.top);
    assert!(expanded.mask.bottom <= expanded.rect.bottom);
    // The folded tab keeps the 20 px die cut inside the tab's plate.
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.width(), 20.);
    assert_eq!(tab.mask.height(), 20.);
    assert!(tab.mask.left >= tab.rect.left && tab.mask.right <= tab.rect.right);
    assert!(tab.mask.top >= tab.rect.top && tab.mask.bottom <= tab.rect.bottom);
}

#[test]
fn waybill_moves_the_ordinal_into_the_stub_and_leaves_callsign_alone() {
    let identity = waybill_identity();
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert_eq!(expanded.project.as_deref(), Some("Sidebar rewrite"));
    let stub = expanded
        .stub
        .as_ref()
        .expect("Waybill's expanded plate carries the stub ordinal");
    assert_eq!(stub.role, Role::Ordinal);
    assert_eq!(stub.text, "01", "the ordinal is literal and zero-padded");
    assert_eq!(roles(&expanded), vec![Role::Host, Role::Code]);
    assert_eq!(text(&expanded, Role::Ordinal), None);
    // The folded tab drops the stub and keeps today's `#N` in the line.
    let tab = Display::of(&identity, Density::Tab, false);
    assert!(tab.stub.is_none());
    assert_eq!(
        roles(&tab),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&tab, Role::Ordinal), Some("#1"));
    // Callsign keeps the ordinal in its expanded line and has no stub.
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    let shown = Display::of(&callsign, Density::Expanded, false);
    assert!(shown.stub.is_none());
    assert_eq!(roles(&shown), vec![Role::Host, Role::Ordinal, Role::Code]);
    // The stub ordinal is part of the visible text collision sees.
    let words = visible_text(&placed(&identity, Density::Expanded));
    assert!(words.contains("01"), "{words:?}");
    assert!(words.contains("tinyboi"), "{words:?}");
}

#[test]
fn the_barcode_is_deterministic_spans_62_px_and_follows_the_formula() {
    let fixture = &fixtures::FIXTURES[FIRST];
    let bars = waybill::barcode(fixture.hash);
    assert_eq!(bars, waybill::barcode(fixture.hash));
    assert_ne!(bars, waybill::barcode(fixture.hash.wrapping_add(1)));
    let laid: Vec<(f32, f32)> = bars.iter().map(|bar| (bar.x, bar.width)).collect();
    assert_eq!(laid, expected_bars(fixture.hash));
    // The bars span the 62 px box from its left edge to its right edge.
    assert_eq!(bars[0].x, 0.);
    let last = bars.last().expect("a barcode has bars");
    assert_eq!(last.x + last.width, waybill::BARCODE_WIDTH);
    for (index, bar) in bars.iter().enumerate() {
        assert!(bar.x >= 0. && bar.x + bar.width <= waybill::BARCODE_WIDTH);
        assert!(
            (1. ..=3.).contains(&bar.width),
            "bar {index} width {}",
            bar.width
        );
        if let Some(next) = bars.get(index + 1) {
            let gap = next.x - (bar.x + bar.width);
            assert!((1. ..=3.).contains(&gap), "gap {index} is {gap}");
        }
    }
    // Every fixture's layout stays inside the box; the formula's trailing gap
    // can leave the last bar 1–2 px short of the edge, and at least one
    // fixture does end short, so the bare span is never assumed.
    let mut short = 0;
    for fixture in &fixtures::FIXTURES {
        let laid = waybill::barcode(fixture.hash);
        let last = laid.last().expect("a barcode has bars");
        assert!(last.x + last.width <= waybill::BARCODE_WIDTH);
        if last.x + last.width < waybill::BARCODE_WIDTH {
            short += 1;
        }
    }
    assert!(short > 0, "no fixture barcode ends short of the 62 px box");
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_glyphs_and_barcodes() {
    let treatment = Treatment::new(2).unwrap();
    let mut pairs = std::collections::BTreeSet::new();
    let mut layouts = std::collections::BTreeSet::new();
    for (index, fixture) in fixtures::FIXTURES.iter().enumerate() {
        let inputs =
            permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(index));
        pairs.insert((inputs.form, inputs.cut));
        let layout: Vec<(u32, u32)> = waybill::barcode(fixture.hash)
            .into_iter()
            .map(|bar| (bar.x.to_bits(), bar.width.to_bits()))
            .collect();
        layouts.insert(layout);
    }
    assert_eq!(pairs.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(layouts.len(), 20, "the fixtures repeat a barcode");
    // Every cut and form the atlas draws parses as path data.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let shape = match cut {
                1 => waybill::Shape::Block,
                2 => waybill::Shape::Rails,
                3 => waybill::Shape::Rules,
                _ => waybill::Shape::Form,
            };
            let id = waybill::shape_id(form, cut, shape).expect("a published shape");
            assert!(id > 23, "a Waybill shape may not collide with a sign");
            let data = waybill::path_data(id).expect("the atlas holds the shape");
            assert!(
                outline::Outline::parse(data).is_some(),
                "form {form} cut {cut}"
            );
        }
    }
    assert!(waybill::shape_id(5, 0, waybill::Shape::Form).is_none());
    assert!(waybill::shape_id(0, 4, waybill::Shape::Form).is_none());
}

#[test]
fn at_treatment_keeps_the_owner_and_reinterprets_the_art() {
    let callsign = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    let treatment = Treatment::new(2).unwrap();
    let waybill = callsign.at_treatment(treatment);
    assert_eq!(waybill.owner, callsign.owner);
    assert_eq!(waybill.slot, callsign.slot);
    assert_eq!(waybill.suffix, callsign.suffix);
    assert_eq!(waybill.label, callsign.label);
    assert_eq!(waybill.art.treatment, treatment);
    assert_eq!(waybill.art.hash, callsign.art.hash);
    assert_eq!(waybill.art.inputs.unwrap().detail, 3_549_962_658);
    // The same owner at treatment 03 reads P = [3, 2, 4, 1, 0]: dye 0 is form
    // 3, so the art is recomputed rather than copied.
    let third = callsign.at_treatment(Treatment::new(3).unwrap());
    assert_eq!(third.art.inputs.unwrap().form, 3);
    assert_eq!(third.art.inputs.unwrap().detail, 1_441_777_707);
    // Going back to Callsign restores the commit exactly, and nothing moved.
    assert_eq!(callsign.at_treatment(Treatment::CALLSIGN), callsign);
    assert_eq!(waybill.at_treatment(Treatment::CALLSIGN), callsign);
}

#[test]
fn waybill_colours_hold_their_contrast_in_every_mode_and_field() {
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
    for theme in themes {
        let field = Field::of(luminance(theme.foreground) > luminance(theme.background));
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for dye in 0..20u8 {
                let wash = Wash::of(dye, mode, field, Tint::Theme, theme.primary())
                    .expect("a session dye");
                let reading = Reading::of(Some(wash), field, &theme);
                assert!(
                    ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
                    "{mode:?} dye {dye} {field:?}: text on ground"
                );
                assert!(
                    ratio(reading.text, reading.stock) >= palette::TEXT_CONTRAST,
                    "{mode:?} dye {dye} {field:?}: text on the stub"
                );
                let stub_ink = waybill::stub_ink(reading);
                assert!(
                    ratio(stub_ink, reading.stock) >= palette::TEXT_CONTRAST,
                    "{mode:?} dye {dye} {field:?}: the stub's own ink on its stock"
                );
                assert!(
                    ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{mode:?} dye {dye} {field:?}: mark on ground"
                );
                assert!(
                    ratio(reading.mark, reading.stock) >= palette::GRAPHIC_CONTRAST,
                    "{mode:?} dye {dye} {field:?}: mark on stock"
                );
                if mode == ColorMode::Monochrome {
                    // The mono wash is exact grey (`mono_uses_neutral_values_only`
                    // pins that); the contrast pass re-derives through OKLab, whose
                    // round trip can move one channel by a step on some platforms.
                    // A step of spread is still neutral to the eye.
                    for colour in [reading.ground, reading.stock, reading.mark] {
                        let (red, green, blue) =
                            (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
                        let spread = red.max(green).max(blue) - red.min(green).min(blue);
                        assert!(
                            spread <= 1,
                            "dye {dye}: {colour:06x} carries a hue (channel spread {spread})"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_stub_ordinal_too_wide_for_the_stub_folds_the_ticket_to_its_tab() {
    let treatment = Treatment::new(2).unwrap();
    // A three-digit tab number at 200% text: 3 × 24 × 2 × 0.6 = 86.4 px, past
    // the room the 88 px stub leaves its ordinal.
    let identity =
        commit(FIRST, "Sidebar rewrite", "tinyboi", Some(100), Some("KJ")).at_treatment(treatment);
    let inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: TEXT_SIZE * 2.,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let folded = place(&identity, &inputs).expect("the folded tab still fits");
    assert_eq!(
        folded.display.density,
        Density::Tab,
        "an ordinal that cannot fit the stub refuses the expanded ticket"
    );
    // At the default size the same ticket fits its stub.
    let default = Inputs {
        text_size: TEXT_SIZE,
        ..inputs
    };
    let expanded = place(&identity, &default).expect("the ticket fits at 100%");
    assert_eq!(expanded.display.density, Density::Expanded);
}

#[test]
fn a_waybill_title_takes_the_whole_main_zone_rather_than_the_host_rows_room() {
    let treatment = Treatment::new(2).unwrap();
    // 17 characters at 24 px's 0.6 advance is 244.8 px: inside Waybill's
    // project row (376 − 34 − 88 = 254) but past the 224 px the host row keeps
    // for its symbol and gap.
    let title = "abcdefghijklmnopq";
    assert_eq!(title.chars().count(), 17);
    let identity = commit(FIRST, title, "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.display.project.as_deref(), Some(title));
}

#[test]
fn the_corner_band_grows_with_the_text_and_covers_the_whole_ticket() {
    let style = Style::Waybill;
    let tall = measure::expanded_height(style, 18.);
    assert!(
        tall > waybill::EXPANDED.height,
        "the plate grows at 18 px text: {tall}"
    );
    let mut plate = style.metrics(Density::Expanded);
    plate.height = tall;
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), waybill::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), tall + measure::INSET);
    // A caret at y = 120 meets the grown ticket where the fixed band missed it.
    let obstacle = Rect::new(1120., 120., 8., 20.);
    assert!(measure::overlaps(&band, &obstacle));
    plate.height = waybill::EXPANDED.height;
    let fixed = measure::corner_band(1200., 0., plate);
    assert!(!measure::overlaps(&fixed, &obstacle));
}

#[test]
fn the_stub_ink_reads_on_its_own_stock_when_the_plate_falls_back() {
    // No accepted slot and a dark theme whose selection colour is light: the
    // Reading derives its text against the ground while the stub's stock is
    // `theme.active`.
    let mut theme = Theme::builtin("Default").expect("the default theme");
    theme.active = 0xffffff;
    let reading = Reading::of(None, Field::Deep, &theme);
    let ink = waybill::stub_ink(reading);
    let against = ratio(ink, reading.stock);
    assert!(
        against >= palette::TEXT_CONTRAST,
        "stub ink {ink:06x} on {} is {against:.2}",
        reading.stock
    );
}

#[test]
fn an_empty_workspace_composes_text_with_no_symbol_or_barcode() {
    let treatment = Treatment::new(2).unwrap();
    let mut identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"));
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    assert!(identity.art.inputs.is_none());
    let expanded = Display::of(&identity, Density::Expanded, false);
    assert_eq!(roles(&expanded), vec![Role::Host, Role::Code]);
    assert_eq!(
        expanded.stub.as_ref().map(|part| part.text.as_str()),
        Some("01")
    );
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 376.);
    let words = visible_text(&placed);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("kj"), "{words:?}");
    assert!(words.contains("01"), "{words:?}");
}

#[test]
fn the_waybill_symbol_box_mirrors_under_rtl() {
    let identity = waybill_identity();
    let room = |rtl: bool| Inputs {
        advance: &advance,
        obstacles: &[],
        rtl,
        start: Density::Expanded,
        text_size: TEXT_SIZE,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let ltr = place(&identity, &room(false)).expect("the ticket fits");
    let rtl = place(&identity, &room(true)).expect("the ticket fits");
    // The plate stays at the physical upper right in every locale.
    assert_eq!(ltr.rect, rtl.rect);
    assert_eq!(ltr.mask.left, ltr.rect.left + waybill::EXPANDED.inset);
    assert_eq!(
        rtl.mask.left,
        rtl.rect.right - waybill::STUB - waybill::EXPANDED.inset - waybill::EXPANDED.mark
    );
    assert_eq!(ltr.mask.top, rtl.mask.top);
    assert!(
        rtl.mask.right <= rtl.rect.right - waybill::STUB,
        "the mirrored symbol stays left of the seam"
    );
}

#[test]
fn waybill_grows_its_ticket_at_two_hundred_percent_text() {
    let identity = waybill_identity();
    let big = TEXT_SIZE * 2.;
    let inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let placement = place(&identity, &inputs).expect("the grown ticket still fits");
    let height = measure::body_height(big * waybill::PROJECT_SCALE)
        + measure::body_height(big)
        + waybill::EXPANDED.gap
        + 2. * waybill::EXPANDED.inset;
    assert!(
        (placement.rect.height() - height).abs() < 0.01,
        "{} against {height}",
        placement.rect.height()
    );
    assert!(placement.rect.height() > waybill::EXPANDED.height);
    assert_eq!(placement.rect.width(), waybill::EXPANDED.width);
    // The symbol box and the content still sit inside the grown plate.
    assert_eq!(placement.mask.width(), waybill::EXPANDED.mark);
    assert!(placement.mask.top >= placement.rect.top);
    assert!(placement.mask.bottom <= placement.rect.bottom);
    // The tab grows with the body line too.
    let tab = Inputs {
        start: Density::Tab,
        ..inputs
    };
    let tab = place(&identity, &tab).expect("the tab still fits");
    assert!(tab.rect.height() > waybill::TAB.height);
}

#[test]
fn the_waybill_view_box_maps_its_negative_origin_into_the_mask() {
    // Form 0 (three bars) spans x 0..22 and y 2..20 in the atlas's own
    // coordinates, drawn in a 30-unit box whose corner is (-3, -4).
    let id = waybill::shape_id(0, 0, waybill::Shape::Form).expect("a published shape");
    let data = waybill::path_data(id).expect("the atlas holds the shape");
    let fitted = outline::Outline::parse(data)
        .expect("the form parses")
        .fitted_in(
            Rect::new(10., 20., 30., 30.),
            waybill::VIEW,
            waybill::ORIGIN,
        );
    let mut points = Vec::new();
    for subpath in &fitted.subpaths {
        points.push(subpath.start);
        for segment in &subpath.segments {
            points.push(segment.to());
        }
    }
    let min_x = points.iter().map(|p| p.x).fold(f32::MAX, f32::min);
    let max_x = points.iter().map(|p| p.x).fold(f32::MIN, f32::max);
    let min_y = points.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    let max_y = points.iter().map(|p| p.y).fold(f32::MIN, f32::max);
    // At scale 1 the box's corner (10, 20) sits 3 px right and 4 px down of
    // the mask's left/top, so the bars land at x 13..35 and y 26..44.
    assert!((min_x - 13.).abs() < 1e-3, "min x {min_x}");
    assert!((max_x - 35.).abs() < 1e-3, "max x {max_x}");
    assert!((min_y - 26.).abs() < 1e-3, "min y {min_y}");
    assert!((max_y - 44.).abs() < 1e-3, "max y {max_y}");
    for point in &points {
        assert!((10. ..=40.).contains(&point.x) && (20. ..=50.).contains(&point.y));
    }
}

#[test]
fn a_twenty_first_owner_still_draws_the_literal_ordinal_and_code() {
    let treatment = Treatment::new(2).unwrap();
    let owner = Owner::new(fixtures::SCOPE, "twenty-first-owner");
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
    assert_eq!(
        expanded.stub.as_ref().map(|part| part.text.as_str()),
        Some("07")
    );
    assert_eq!(text(&expanded, Role::Code), Some("ZZ"));
    let placed = placed(&identity, Density::Expanded);
    let words = visible_text(&placed);
    assert!(words.contains("07"), "{words:?}");
    assert!(words.contains("zz"), "{words:?}");
}
