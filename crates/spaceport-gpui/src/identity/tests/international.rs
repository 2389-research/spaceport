// ABOUTME: Pins International (PRD §42): the 336 × 96 plate, dye block, rules matrix, bar and folded 28 px tab.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::international;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
pub(super) const TEXT_SIZE: f32 = 12.;

/// Six-tenths of a character's size a character, ignoring bidi isolates, which
/// carry no width in the model's advance.
pub(super) fn advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * at
        * 0.6
}

/// A one-em advance: the widest a glyph can be, whatever the face, so a wide
/// capital or a CJK ideograph fills its size (AX-02).
pub(super) fn wide_advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .count() as f32
        * at
}

/// The room of a pane that leaves `usable` with the preference starting at
/// `density`.
pub(super) fn room(usable: Rect, density: Density) -> Inputs<'static> {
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
pub(super) fn placed(identity: &state::Commit, density: Density) -> measure::Placement {
    place(identity, &room(Rect::new(0., 0., 1200., 720.), density))
        .unwrap_or_else(|| panic!("{density:?} fits a 1200 × 720 pane"))
}

/// The roles of `display.line`, in painting order.
pub(super) fn roles(display: &Display) -> Vec<Role> {
    display.line.iter().map(|part| part.role).collect()
}

/// The text that states `role` in `display`.
pub(super) fn text(display: &Display, role: Role) -> Option<&str> {
    display
        .line
        .iter()
        .find(|part| part.role == role)
        .map(|part| part.text.as_str())
}

/// One owner at treatment 17, with the owner's accepted slot and code.
pub(super) fn international_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(international::TREATMENT).unwrap())
}

/// The plate's material on the pale stock International keeps in both themes
/// (Atlas `volumeInk` `k = 16`: forced pale, with the dark theme's 6.2% paper
/// nudge).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(
        Some(international::stock(
            wash,
            mode,
            crate::caption::dark(theme),
        )),
        field,
        theme,
    )
}

/// The tint hue the wash and block use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    international::hue(tint, theme.primary())
}

/// One plate's geometry as plain bits: the rules matrix's cells in the
/// expanded plate or in the folded tab. Two fixtures that drew the same design
/// would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    let cells = match density {
        Density::Expanded => international::expanded_matrix(form, cut),
        Density::Tab => international::tab_matrix(form, cut),
    };
    for cell in cells {
        for (x, y) in cell {
            values.extend([x.to_bits(), y.to_bits()]);
        }
    }
    values
}

#[test]
fn the_international_sheet_fixture_is_row_one_at_treatment_seventeen() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 17 prints P = 13420 (PRD §11 table, §42), so P = [1, 3, 4, 2,
    // 0] and R = 0 reads F = 1, C = 0, E = 1 with D = 1586889552 (PRD §42).
    let treatment = Treatment::new(17).unwrap();
    assert_eq!(permutation::permutation(treatment), [1, 3, 4, 2, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "13420");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_586_889_552,
            dye: 0,
            form: 1,
            index: 1,
        }
    );
    // F = 1 selects 2 vertical rules ([1,2,4,3,5]) and C = 0 keeps one row of
    // the 55 × 18 matrix: each rule is 66% of its 27.5-unit cell.
    assert_eq!(international::rules(inputs.form), 2);
    let cells = international::expanded_matrix(inputs.form, inputs.cut);
    assert_eq!(cells.len(), 2);
    for (index, cell) in cells.iter().enumerate() {
        let left = international::MATRIX_X + index as f32 * 27.5;
        assert!((cell[0].0 - left).abs() < 1e-4, "{index}: {}", cell[0].0);
        assert_eq!(cell[0].1, international::MATRIX_Y);
        assert!(
            ((cell[1].0 - cell[0].0) - 27.5 * 0.66).abs() < 1e-4,
            "{index}"
        );
        assert_eq!(cell[3].1 - cell[0].1, international::MATRIX_HEIGHT);
    }
}

#[test]
fn the_international_plate_pins_the_336_by_96_plate() {
    let expanded = international::EXPANDED;
    assert_eq!(expanded.width, 336.);
    assert_eq!(expanded.height, 96.);
    assert_eq!((expanded.narrowest, expanded.widest), (336., 336.));
    // Atlas `.folio.t16 { border-radius: 0 }`.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 8.);
    assert_eq!(expanded.inset, international::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(international::V_PAD, 12.);
    assert_eq!(international::CANVAS_WIDTH, 336.);
    assert_eq!(international::CANVAS_HEIGHT, 96.);
    assert_eq!(international::PLATE_WIDTH, 336.);
    assert_eq!(international::PLATE_HEIGHT, 96.);
    // The Atlas draws the oversized host `57px` and the project `15px` on the
    // same `15px` body: 57 / 15 = 3.8 times the body, with the project at 1.0×.
    assert_eq!(international::PROJECT_SCALE, 1.);
    assert!((international::HOST_SCALE - 3.8).abs() < 1e-5);
    assert_eq!(international::host_size(15.), 57.);
    assert_eq!(international::host_size(12.), 45.6);
    // The Atlas ordinal is `53px` on the 15 px body: 53 / 15.
    assert!((international::ORDINAL_SCALE - 53. / 15.).abs() < 1e-5);
    assert!((international::ordinal_size(15.) - 53.).abs() < 1e-4);
}

#[test]
fn the_international_lead_and_trail_pin_the_room() {
    // The host shares the project's 15 px leading origin (PRD §42: "Align the
    // oversized host flush left with the project below").
    assert_eq!(international::TEXT_LEAD, 15.);
    // The 90 px block plus the Atlas's 11 px gap between the host's 224 px
    // maximum and the block leaves 101 px; the host's right edge stands at 235.
    assert_eq!(international::TEXT_TRAIL, 101.);
    let room = international::PLATE_WIDTH - international::TEXT_LEAD - international::TEXT_TRAIL;
    assert_eq!(room, 220.);
    // The Atlas host starts at x = 11 with a 224 px maximum, so its right edge
    // is 235; the app aligns the left at 15 and keeps the same right edge.
    assert_eq!(international::PLATE_WIDTH - international::TEXT_TRAIL, 235.);
    assert_eq!(international::TEXT_LEAD + room, 235.);
    assert_eq!(11. + 224., 235.);
    // The lower row keeps clear of the registration bar at x = 202 minus the
    // 8 px clearance: 179 px.
    assert_eq!(international::lower_room(), 179.);
    assert_eq!(
        international::lower_room(),
        international::BAR_X - international::TEXT_LEAD - international::BAR_GAP
    );
}

/// Checks the expanded matrix for `form` and `cut`: `1 + C` rows per rule,
/// 66% rule width, 2 px row gaps, and every cell inside the top 55 × 18 area.
fn check_expanded_matrix(form: u8, cut: u8) {
    let cells = international::expanded_matrix(form, cut);
    let rules = international::rules(form);
    let rows = usize::from(cut) + 1;
    assert_eq!(cells.len(), rules * rows, "form {form} cut {cut}");
    let cell_width = international::MATRIX_WIDTH / rules as f32;
    let pitch = (international::MATRIX_HEIGHT + international::ROW_GAP) / rows as f32;
    let height = pitch - international::ROW_GAP;
    for (index, cell) in cells.iter().enumerate() {
        let column = index / rows;
        let row = index % rows;
        let left = international::MATRIX_X + column as f32 * cell_width;
        let top = international::MATRIX_Y + row as f32 * pitch;
        assert!((cell[0].0 - left).abs() < 1e-4, "form {form} cut {cut}");
        assert!((cell[0].1 - top).abs() < 1e-4, "form {form} cut {cut}");
        assert!(
            ((cell[1].0 - cell[0].0) - cell_width * international::RULE_SHARE).abs() < 1e-4,
            "form {form} cut {cut}: rule width"
        );
        assert!(
            ((cell[3].1 - cell[0].1) - height).abs() < 1e-4,
            "form {form} cut {cut}: rule height"
        );
        assert!(cell[0].0 >= international::MATRIX_X - 1e-3);
        assert!(cell[1].0 <= international::MATRIX_X + international::MATRIX_WIDTH + 1e-3);
        assert!(cell[0].1 >= international::MATRIX_Y - 1e-3);
        assert!(cell[3].1 <= international::MATRIX_Y + international::MATRIX_HEIGHT + 1e-3);
    }
    for column in 0..rules {
        for row in 0..rows.saturating_sub(1) {
            let upper = cells[column * rows + row];
            let lower = cells[column * rows + row + 1];
            assert!(
                ((lower[0].1 - upper[3].1) - international::ROW_GAP).abs() < 1e-4,
                "form {form} cut {cut}: row gap"
            );
        }
    }
}

#[test]
fn the_dye_block_and_rules_matrix_pin_the_sheet() {
    // The full-height 90 px dye block sits at the trailing edge: 246 + 90 = 336.
    assert_eq!(international::BLOCK_X, 246.);
    assert_eq!(international::BLOCK_WIDTH, 90.);
    assert_eq!(
        international::BLOCK_X + international::BLOCK_WIDTH,
        international::PLATE_WIDTH
    );
    // The matrix is in the block's top 55 × 18 area, 9 units in from its left
    // and 9 down: 246 + 9 = 255.
    assert_eq!(international::BLOCK_X + 9., 255.);
    assert_eq!(international::MATRIX_X, 255.);
    assert_eq!(international::MATRIX_Y, 9.);
    assert_eq!(international::MATRIX_WIDTH, 55.);
    assert_eq!(international::MATRIX_HEIGHT, 18.);
    // F selects [1,2,4,3,5] vertical rules and each is 66% of its cell.
    assert_eq!(international::RULES, [1, 2, 4, 3, 5]);
    assert_eq!(international::RULE_SHARE, 0.66);
    assert_eq!(international::ROW_GAP, 2.);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            check_expanded_matrix(form, cut);
        }
    }
    // The pinned fixture: F = 1, C = 0 is two vertical rules in one row.
    assert_eq!(international::expanded_matrix(1, 0).len(), 2);
    // Past the sheet's five forms the first is read; past its four cuts the
    // first is read.
    assert_eq!(international::clamped_form(5), 0);
    assert_eq!(international::rules(5), 1);
    assert_eq!(international::clamped_cut(4), 0);
    assert_eq!(international::expanded_matrix(0, 4).len(), 1);
}

/// Checks the folded tab's matrix for `form` and `cut`: `1 + C` rows per rule,
/// 66% rule width, 2 px row gaps, and every cell inside the 28 × 28 art box.
fn check_tab_matrix(form: u8, cut: u8) {
    let cells = international::tab_matrix(form, cut);
    let rules = international::rules(form);
    let rows = usize::from(cut) + 1;
    assert_eq!(cells.len(), rules * rows);
    let cell_width = international::TAB_MATRIX_WIDTH / rules as f32;
    let pitch = (international::TAB_MATRIX_HEIGHT + international::ROW_GAP) / rows as f32;
    let height = pitch - international::ROW_GAP;
    for (index, cell) in cells.iter().enumerate() {
        let column = index / rows;
        let row = index % rows;
        assert!(
            (cell[0].0 - (international::TAB_MATRIX_X + column as f32 * cell_width)).abs() < 1e-4
        );
        assert!((cell[0].1 - (international::TAB_MATRIX_Y + row as f32 * pitch)).abs() < 1e-4);
        assert!(((cell[1].0 - cell[0].0) - cell_width * international::RULE_SHARE).abs() < 1e-4);
        assert!(((cell[3].1 - cell[0].1) - height).abs() < 1e-4);
        for (x, y) in cell {
            assert!((0. ..=28.).contains(x), "form {form} cut {cut}: {x}");
            assert!((0. ..=28.).contains(y), "form {form} cut {cut}: {y}");
        }
    }
    for column in 0..rules {
        for row in 0..rows.saturating_sub(1) {
            let upper = cells[column * rows + row];
            let lower = cells[column * rows + row + 1];
            assert!(
                ((lower[0].1 - upper[3].1) - international::ROW_GAP).abs() < 1e-4,
                "form {form} cut {cut}: 2 px row gap"
            );
        }
    }
}

#[test]
fn the_folded_tab_pins_the_28_px_box_and_25_by_22_matrix() {
    let tab = international::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(
        (
            tab.corners_left,
            tab.corners_right,
            tab.corners_bottom_right
        ),
        (6., 6., 6.)
    );
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 28., 7.));
    assert_eq!(
        Style::International.metrics(Density::Tab),
        international::TAB
    );
    // The volume mini canvas's 28 units fill the 28 px art box, one unit per
    // logical pixel.
    assert_eq!(international::TAB_BOX, 28.);
    assert_eq!(international::TAB_BOX, tab.mark);
    // The matrix is the Atlas mini `ruleSet(2, 3, 25, 22, F)`.
    assert_eq!(international::TAB_MATRIX_X, 2.);
    assert_eq!(international::TAB_MATRIX_Y, 3.);
    assert_eq!(international::TAB_MATRIX_WIDTH, 25.);
    assert_eq!(international::TAB_MATRIX_HEIGHT, 22.);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            check_tab_matrix(form, cut);
        }
    }
    // The pinned fixture: F = 1, C = 0 is two rules 8.25 wide and 22 tall.
    let cells = international::tab_matrix(1, 0);
    assert_eq!(cells.len(), 2);
    assert!((cells[0][0].0 - 2.).abs() < 1e-4);
    assert!((cells[1][0].0 - 14.5).abs() < 1e-4);
    assert!((cells[0][1].0 - cells[0][0].0 - 8.25).abs() < 1e-4);
    assert_eq!(cells[0][3].1 - cells[0][0].1, 22.);
}

/// The narrow knockout stays inside the registration bar along its whole
/// 28 px travel.
fn check_knockout_travel() {
    let bar = international::registration_bar(96.);
    for step in 0..=280 {
        let offset = step as f32 / 10.;
        let knock = international::knockout(96., offset);
        assert!(knock[0].0 >= bar[0].0);
        assert!(knock[1].0 <= bar[1].0 + 1e-3);
    }
}

/// The short registration bar is `box(202, 72, 34, 13)` at the 96 px plate,
/// anchored 24 px above the foot.
fn check_registration_bar() {
    let bar = international::registration_bar(96.);
    assert_eq!(bar[0], (202., 72.));
    assert_eq!(bar[1], (236., 72.));
    assert_eq!(bar[2], (236., 85.));
    assert_eq!(bar[3], (202., 85.));
    assert_eq!(bar[0].1, 96. - international::BAR_FROM_BOTTOM);
    assert_eq!(international::BAR_WIDTH, 34.);
    assert_eq!(international::BAR_HEIGHT, 13.);
    // The bar stays inside the plate and clear of the block.
    for (x, y) in bar {
        assert!((0. ..=336.).contains(&x), "{x}");
        assert!((0. ..=96.).contains(&y), "{y}");
    }
    assert!(bar[1].0 <= international::BLOCK_X);
}

/// The narrow knockout is `box(204 + (t * 12 % 28), 72, 3, 13, P)` and stays
/// inside the bar's 28 px span.
fn check_knockout_at_rest() {
    let rest = international::knockout(96., 0.);
    assert_eq!(rest[0], (204., 72.));
    assert_eq!(rest[2], (207., 85.));
    assert_eq!(international::KNOCKOUT_X, 204.);
    assert_eq!(international::KNOCKOUT_WIDTH, 3.);
    assert_eq!(international::KNOCKOUT_SPAN, 28.);
    assert_eq!(international::KNOCKOUT_RATE, 12.);
    let bar = international::registration_bar(96.);
    assert!(
        international::KNOCKOUT_X + international::KNOCKOUT_SPAN + international::KNOCKOUT_WIDTH
            <= bar[1].0
    );
    assert!(rest[0].0 >= bar[0].0);
}

#[test]
fn the_registration_bar_and_knockout_pin_the_geometry() {
    check_registration_bar();
    check_knockout_at_rest();
    check_knockout_travel();
}

#[test]
fn the_knockout_advances_twelve_pixels_a_second_and_wraps_at_twenty_eight() {
    // `t * 12 % 28`: offset 0 at rest, 12 px after one second, 8 after three.
    for (elapsed, want) in [(0f64, 0f32), (1., 12.), (3., 8.)] {
        let got = international::knockout_offset_at(elapsed);
        assert!((got - want).abs() < 1e-4, "{elapsed}s: {got}");
    }
    let wrap = international::knockout_offset_at(28. / 12.);
    assert!(wrap.abs() < 1e-3, "the offset wraps at 28 px: {wrap}");
    assert!((international::knockout_offset_at(100.) - (1200. % 28.) as f32).abs() < 1e-2);
    // A plate that may not animate stands at rest and reads no clock.
    assert_eq!(international::knockout_offset(false), 0.);
    // The identification rules take no clock: F = 3 is three rules and C = 2
    // is three rows, so the matrix is nine cells at every frame.
    assert_eq!(international::expanded_matrix(3, 2).len(), 9);
}

#[test]
fn the_block_darkens_and_holds_its_reversed_type() {
    let theme = Theme::builtin("Catppuccin Latte").expect("the light theme");
    let hue = hue_of(Tint::Theme, &theme);
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(reading.mark, 0xED4816);
    // The Atlas base `a = mix(dye, #e83621, .14)` for fixture 01's dye.
    let base = international::block_base(reading, ColorMode::Full, hue);
    assert_eq!(base, palette::blend(0xED4816, 0xE83621, 0.14));
    assert_eq!(base, 0xEC4518);
    // `a`'s luminance is under the Atlas's .25 threshold, so its own darkening
    // leaves the base; the AX-02 pass darkens the block to hold white reversed
    // type at 4.5:1 and the block itself off the stock at 3:1.
    assert!(spaceport_settings::contrast::luminance(base) <= international::BLOCK_DARKEN_ABOVE);
    assert_eq!(
        international::atlas_block(reading, ColorMode::Full, hue),
        base
    );
    let block = international::block(reading, ColorMode::Full, hue);
    assert_eq!(block.ink, international::WHITE);
    assert_ne!(block.face, base, "the AX-02 pass darkened the block");
    assert!(
        spaceport_settings::contrast::luminance(block.face)
            <= spaceport_settings::contrast::luminance(base)
    );
    assert!(
        spaceport_settings::contrast::ratio(block.ink, block.face) >= palette::TEXT_CONTRAST,
        "the reversed type holds the text floor"
    );
    assert!(
        spaceport_settings::contrast::ratio(block.face, reading.ground)
            >= palette::GRAPHIC_CONTRAST,
        "the block holds the graphic floor off the stock"
    );
    // A dye whose Atlas base is above .25 takes the Atlas's 58% darkening
    // toward the Atlas ink before the AX-02 pass.
    let bright = reading_of(12, ColorMode::Full, Tint::Theme, &theme);
    let bright_base = international::block_base(bright, ColorMode::Full, hue);
    assert!(
        spaceport_settings::contrast::luminance(bright_base) > international::BLOCK_DARKEN_ABOVE
    );
    assert_eq!(
        international::atlas_block(bright, ColorMode::Full, hue),
        palette::blend(bright_base, international::ink(bright), 0.58)
    );
    // The reversed ink polarity: `#121317` above .32 luminance and `#ffffff`
    // at or below it.
    for (backing, want) in [
        (0x000000u32, international::WHITE),
        (0xffffffu32, international::DARK_INK),
        (0x808080u32, international::WHITE),
        (0xC0C0C0u32, international::DARK_INK),
    ] {
        assert_eq!(international::reversed_ink(backing), want, "{backing:06x}");
    }
    // The fallback block a full workspace keeps reads at the text floor.
    let empty = Reading::of(None, Field::Pale, &theme);
    let fallback = international::fallback_block(empty);
    assert!(
        spaceport_settings::contrast::ratio(fallback.ink, fallback.face) >= palette::TEXT_CONTRAST
    );
}

#[test]
fn international_is_style_seventeen_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 17 is International; 16 is Primary's slot (not drawn by this
    // build) and 18 is Broadside's slot (not drawn yet), so both keep Callsign.
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Callsign);
    assert_eq!(Style::of(Treatment::new(18).unwrap()), Style::Callsign);
    assert_eq!(
        Style::International.metrics(Density::Expanded),
        international::EXPANDED
    );
    assert_eq!(Style::International.stub(), 0.);
    assert_eq!(Style::International.project_size(16.), 16. * 1.0);
    assert_eq!(Style::International.lead(), international::TEXT_LEAD);
    assert_eq!(Style::International.trail(), international::TEXT_TRAIL);
    assert_eq!(Style::International.pad(), international::V_PAD);
}

#[test]
fn the_international_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = international_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 336.);
    assert_eq!(expanded.rect.height(), 96.);
    assert_eq!(expanded.mask, international::art_box(expanded.rect));
    assert_eq!(expanded.mask, expanded.rect);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(
        tab.mask,
        international::tab_box(tab.rect, international::TAB)
    );
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!((tab.mask.width() - 28.).abs() < 1e-4);
    assert!((tab.mask.height() - 28.).abs() < 1e-4);
    // The expanded host is the oversized part: its fitted text is shaped at
    // 3.8× the body, and the project keeps its own 1.0× size.
    assert_eq!(
        text(&expanded.display, Role::Host),
        Some("tinyboi"),
        "the short host fits whole"
    );
    assert_eq!(international::host_size(TEXT_SIZE), 45.6);
    assert_eq!(Style::International.project_size(TEXT_SIZE), TEXT_SIZE);
}
