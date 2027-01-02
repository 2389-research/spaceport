// ABOUTME: Pins Bower (Atlas volumeArt ix = 12, PRD §53): the 393 × 116 plate, its tile, label, medallions and folded flower.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::bower;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, commit};
use measure::{Inputs, Rect, place};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::contrast::luminance;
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

/// One identity's placement at `density`, in a pane with room.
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

/// One owner at treatment 28, with the owner's accepted slot and code.
pub(super) fn bower_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(bower::TREATMENT).unwrap())
}

/// The tint hue the plate's study stops use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    bower::hue(tint, theme.primary())
}

/// The plate's material on the Atlas dark study's paper: the `volumeInk` `k =
/// 27` stock, then the reading's floors over it.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(bower::stock(wash, mode)), field, theme)
}

/// Two points within a hair of each other, for trig-sampled polygons.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
}

#[test]
fn the_bower_plate_pins_the_atlas_geometry() {
    let expanded = bower::EXPANDED;
    assert_eq!(expanded.width, 393.);
    assert_eq!(expanded.height, 116.);
    assert_eq!((expanded.narrowest, expanded.widest), (393., 393.));
    // The clipped `.folio.t27` octagon is the plate's own outline, so its
    // corners are square (the Atlas `.folio:not(.mini)` 4 px radius is not
    // applied, as Broadside's `.folio.t17` are not).
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, bower::LINE_GAP);
    assert_eq!(expanded.gap, 7.);
    assert_eq!(expanded.inset, bower::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(bower::V_PAD, 12.);
    assert_eq!(bower::LABEL_V_PAD, 2.);
    assert_eq!(
        (
            bower::PLATE_WIDTH,
            bower::PLATE_HEIGHT,
            bower::CANVAS_WIDTH,
            bower::CANVAS_HEIGHT
        ),
        (393., 116., 393., 116.)
    );
    // The Atlas draws the project at 34 px against the detail's 16 px, 23 px
    // apart on the baseline.
    assert_eq!(bower::PROJECT_SIZE, 34.);
    assert_eq!(bower::DETAIL_SIZE, 16.);
    assert!((bower::PROJECT_SCALE - 2.125).abs() < 1e-6);
    assert_eq!(bower::BASELINE_SPAN, 23.);
    assert_eq!(bower::LINE_GAP, bower::BASELINE_SPAN - bower::DETAIL_SIZE);
    // The one centred column: 225 px centred on x = 196.5, 84 px either side.
    assert_eq!(bower::TEXT_CENTRE_X, 196.5);
    assert_eq!(bower::TEXT_COLUMN_WIDTH, 225.);
    assert_eq!(bower::TEXT_LEAD, 84.);
    assert_eq!(bower::TEXT_TRAIL, 84.);
    assert_eq!(
        bower::TEXT_LEAD + bower::TEXT_COLUMN_WIDTH + bower::TEXT_TRAIL,
        bower::PLATE_WIDTH
    );
    assert_eq!(bower::PROJECT_MAX_WIDTH, 208.);
}

#[test]
fn the_outline_pins_the_t27_clip_path_and_its_three_panels() {
    // `.folio.t27:not(.mini) { clip-path: polygon(0 10%, 10% 10%, 10% 0, 100% 0,
    // 100% 90%, 90% 90%, 90% 100%, 0 100%) }`: 10% of the plate's width and 10%
    // of its height bitten out of the top-left and the bottom-right corners.
    assert_eq!(bower::NOTCH, 0.10);
    let outline = bower::plate_outline(393., 116.);
    let want = [
        (0., 11.6),
        (39.3, 11.6),
        (39.3, 0.),
        (393., 0.),
        (393., 104.4),
        (353.7, 104.4),
        (353.7, 116.),
        (0., 116.),
    ];
    for (got, expected) in outline.iter().zip(want.iter()) {
        assert!(near(*got, *expected), "{got:?} against {expected:?}");
    }
    // The three panels tile the octagon exactly: the left column below the
    // top-left bite, the middle band and the right column above the
    // bottom-right bite.
    let panels = bower::plate_panels(393., 116.);
    let area: f32 = panels
        .iter()
        .map(|panel| (panel[1].0 - panel[0].0) * (panel[2].1 - panel[0].1))
        .sum();
    let octagon = 393. * 116. - 2. * 39.3 * 11.6;
    assert!((area - octagon).abs() < 1e-3, "{area} against {octagon}");
    let inside = |point: (f32, f32)| {
        panels.iter().any(|panel| {
            let (left, top) = (panel[0].0, panel[0].1);
            let (right, bottom) = (panel[2].0, panel[2].1);
            point.0 > left && point.0 < right && point.1 > top && point.1 < bottom
        })
    };
    // The bites are cut: a point in either corner is in no panel, and the rest
    // of the plate is in exactly one.
    assert!(!inside((5., 5.)), "the top-left bite is cut");
    assert!(!inside((380., 110.)), "the bottom-right bite is cut");
    for point in [
        (5., 50.),
        (200., 5.),
        (200., 58.),
        (200., 110.),
        (380., 50.),
    ] {
        assert!(inside(point), "{point:?} is inside the plate");
    }
}

#[test]
fn the_volume_ink_row_pins_the_study_stops() {
    // The Atlas `volumeInk` row for k = 27 is `13382b fff1c5 f39169 81bfa2
    // e9c365`, and `lum(#13382b) < .32` makes the study dark: light = ink and
    // deep = paper in both themes.
    assert_eq!(bower::STUDY_PAPER, 0x13382B);
    assert!(luminance(bower::STUDY_PAPER) < 0.32);
    assert_eq!(bower::STUDY_INK, 0xFFF1C5);
    assert_eq!(bower::STUDY_A, 0xF39169);
    assert_eq!(bower::STUDY_B, 0x81BFA2);
    assert_eq!(bower::STUDY_Y, 0xE9C365);
    assert_eq!(bower::PAPER_DYE_SHARE, 0.28);
    assert_eq!(bower::INK_DYE_SHARE, 0.11);
    assert_eq!(bower::SOFT_SHARE, 0.52);
    assert_eq!(bower::A_SHARE, 0.14);
    assert_eq!(bower::B_SHARE, 0.22);
    assert_eq!(bower::Y_SHARE, 0.45);
    assert_eq!(bower::MODE_STOCK_SHARE, 0.86);
    // `k = 27` is not in the Atlas's dark-theme nudge list [15, 16, 20, 24, 30]:
    // the paper is the same in Full colour whichever theme the window carries.
    assert_eq!(
        bower::paper(0xED4816),
        palette::blend(0x13382B, 0xED4816, 0.28)
    );
}

#[test]
fn the_folded_tab_keeps_the_atlas_mini_box_and_five_px_corners() {
    let tab = bower::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // `t27` is in neither `.folio.mini:is(…)` override list, so the mini tab
    // keeps the Atlas 5 px corners and its 2 px inset gold ring.
    assert_eq!(tab.corners_left, 5.);
    assert_eq!(tab.corners_right, 5.);
    assert_eq!(tab.corners_bottom_right, 5.);
    assert_eq!(bower::TAB_CORNER, 5.);
    assert_eq!(bower::TAB_RING, 2.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Bower.metrics(Density::Tab), bower::TAB);
    // The 28 × 28 mini canvas fills the 26 px art box at 26 / 28 per unit.
    let frame = bower::Frame::tab(tab);
    let unit = 26. / 28.;
    assert!((frame.ux - unit).abs() < 1e-6);
    assert!((frame.uy - unit).abs() < 1e-6);
    assert_eq!(bower::TAB_BOX, 28.);
    let rect = Rect::new(100., 20., 148., 32.);
    let mask = bower::tab_box(rect, tab);
    assert_eq!(
        mask,
        Rect::new(108., 23., 26., 26.),
        "the 26 px flower box leads at the 8 px inset"
    );
}

#[test]
fn the_tile_field_pins_the_atlas_repeat() {
    // Four rows of fifteen columns on a 32 × 34 pitch, alternate rows offset 16,
    // shifted 4·F, the first row at y = 5.
    assert_eq!(
        (
            bower::TILE_ROWS,
            bower::TILE_COLUMNS,
            bower::TILES,
            bower::TILE_FIRST_COLUMN
        ),
        (4, 15, 60, -1)
    );
    assert_eq!(
        (
            bower::TILE_PITCH_X,
            bower::TILE_PITCH_Y,
            bower::TILE_ROW_SHIFT,
            bower::TILE_FORM_SHIFT,
            bower::TILE_TOP
        ),
        (32., 34., 16., 4., 5.)
    );
    assert_eq!(
        (
            bower::TILE_LEAF_ANGLE,
            bower::TILE_LEAF_LENGTH,
            bower::TILE_LEAF_WIDTH,
            bower::TILE_FLOWER_RADIUS,
            bower::TILE_FLOWER_PHASE
        ),
        (0.78, 20., 5., 9., 0.5)
    );
    // Row 0 (no shift) runs x = −32, 0, 32, … 416 at y = 5.
    assert_eq!(
        [bower::tile(0, 0), bower::tile(1, 0), bower::tile(14, 0)],
        [(-32., 5.), (0., 5.), (416., 5.)]
    );
    // Row 1 is shifted 16 and stands at y = 39.
    assert_eq!(
        [bower::tile(15, 0), bower::tile(16, 0)],
        [(-16., 39.), (16., 39.)]
    );
    // Row 2 returns to no shift at y = 73, row 3 shifts at y = 107.
    assert_eq!(
        [bower::tile(30, 0), bower::tile(45, 0), bower::tile(59, 0)],
        [(-32., 73.), (-16., 107.), (432., 107.)]
    );
    // The tile flower turns `.5·F` radians.
    assert_eq!(
        [
            bower::tile_phase(0),
            bower::tile_phase(3),
            bower::tile_phase(9)
        ],
        [0., 1.5, 0.]
    );
}

#[test]
fn the_tile_field_is_a_regular_grid_shifted_four_units_a_form() {
    // `F` shifts the whole field four units sideways.
    for form in 0..5u8 {
        let shift = f32::from(form) * bower::TILE_FORM_SHIFT;
        assert_eq!(bower::tile(1, form), (shift, 5.));
    }
    assert_eq!(bower::tile(1, 8), (0., 5.), "past the table F reads zero");
    // Every row stands 34 from the last and every column 32 from the last, with
    // odd rows offset half a repeat.
    for row in 0..bower::TILE_ROWS {
        for column in 0..bower::TILE_COLUMNS {
            let index = row * bower::TILE_COLUMNS + column;
            let (x, y) = bower::tile(index, 0);
            let want_x = (column as i32 + bower::TILE_FIRST_COLUMN) as f32 * bower::TILE_PITCH_X
                + (row % 2) as f32 * bower::TILE_ROW_SHIFT;
            let want_y = row as f32 * bower::TILE_PITCH_Y + bower::TILE_TOP;
            assert!((x - want_x).abs() < 1e-3, "{index}: {x} against {want_x}");
            assert!((y - want_y).abs() < 1e-3, "{index}: {y} against {want_y}");
        }
    }
}

#[test]
fn the_leaf_pins_the_atlas_cubic_lens() {
    // `leaf(x, y, angle, len, wide, v)`: from (0, 0) to (len, 0) along +x,
    // `wide` either side, sampled LEAF_SAMPLES times per cubic.
    assert_eq!(bower::LEAF_SAMPLES, 12);
    assert_eq!(bower::LEAF_FORWARD, [0.18, -0.8, 0.65, -1.]);
    assert_eq!(bower::LEAF_BACK, [0.55, 1., 0.2, 1.]);
    let leaves = bower::tile_leaves((10., 20.));
    assert_eq!(leaves.len(), 2);
    for leaf in &leaves {
        assert_eq!(leaf.len(), 2 * bower::LEAF_SAMPLES);
        for &(x, y) in leaf {
            let (dx, dy) = (x - 10., y - 20.);
            let reach = (dx * dx + dy * dy).sqrt();
            assert!(reach <= 20. + 1e-3, "a leaf point left its length: {reach}");
        }
    }
    // The two tile leaves straddle the tile's +x axis at ±0.78 radians.
    let upper = leaves[0].iter().map(|&(_, y)| y).fold(20., f32::min);
    let lower = leaves[1].iter().map(|&(_, y)| y).fold(20., f32::max);
    assert!(upper < 20. - 5., "{upper}");
    assert!(lower > 20. + 5., "{lower}");
    // An unrotated leaf starts at its origin and stays inside its own lens.
    let flat = bower::leaf(0., 0., 0., 20., 5.);
    assert!(near(flat[0], (0., 0.)), "{:?}", flat[0]);
    for &(x, y) in &flat {
        assert!((-1e-4..=20. + 1e-4).contains(&x), "{x}");
        assert!((-5. ..=5.).contains(&y), "{y}");
    }
    // A leaf turned a quarter turn stands on its origin's +y axis.
    let turned = bower::leaf(0., 0., std::f32::consts::FRAC_PI_2, 20., 5.);
    assert!(near(turned[0], (0., 0.)));
    for &(x, y) in &turned {
        assert!(x.abs() <= 5. + 1e-3, "{x}");
        assert!((-1e-3..=20.).contains(&y), "{y}");
    }
}

#[test]
fn the_blossom_pins_the_petal_table() {
    // `3 + F` petals, each `r·(.51 − .04·F)` wide, from `phase`.
    assert_eq!(bower::PETAL_BASE, 3);
    assert_eq!(bower::PETAL_SHARE, 0.51);
    assert_eq!(bower::PETAL_STEP, 0.04);
    for form in 0..5u8 {
        assert_eq!(bower::petals_of(form), 3 + usize::from(form));
        let wide = 9. * (0.51 - 0.04 * f32::from(form));
        assert!((bower::petal_wide(9., form) - wide).abs() < 1e-4, "{form}");
        let petals = bower::petals((14., 14.), 9., 0., form);
        assert_eq!(petals.len(), bower::petals_of(form));
        for petal in &petals {
            assert_eq!(petal.len(), 2 * bower::LEAF_SAMPLES);
            for &(x, y) in petal {
                let reach = ((x - 14.).powi(2) + (y - 14.).powi(2)).sqrt();
                assert!(reach <= 9. + 1e-3, "form {form}: {reach}");
            }
        }
        // The first petal reaches out along +x from the centre.
        let reach = petals[0]
            .iter()
            .map(|&(x, _)| x - 14.)
            .fold(0_f32, f32::max);
        assert!(reach >= 0.85 * 9., "form {form}: petal reach {reach}");
    }
    assert_eq!(bower::petals_of(9), 3, "past the table F reads zero");
    assert!((bower::petal_wide(16., 4) - 5.6).abs() < 1e-4);
}

#[test]
fn the_four_cuts_pin_the_centre_and_the_opening() {
    // The centre radii by cut, at the tile's 9 and the medallion's 16.
    assert_eq!(bower::CENTRE_SHARES, [0.22, 0.41, 0.54, 0.6]);
    for (cut, share) in bower::CENTRE_SHARES.iter().enumerate() {
        let cut = cut as u8;
        assert!((bower::centre_radius(9., cut) - 9. * share).abs() < 1e-4);
        assert!((bower::centre_radius(16., cut) - 16. * share).abs() < 1e-4);
        assert_eq!(bower::centre_is_ink(cut), cut == 3);
        // `C = 2` cuts the paper opening: 2.7 in the tile, 4.8 in the medallion.
        assert_eq!(bower::opening_radius(9., cut).is_some(), cut == 2);
    }
    assert_eq!(bower::OPENING_SHARE, 0.3);
    assert!((bower::opening_radius(9., 2).unwrap_or(0.) - 2.7).abs() < 1e-4);
    assert!((bower::opening_radius(16., 2).unwrap_or(0.) - 4.8).abs() < 1e-4);
    assert_eq!(bower::opening_radius(9., 0), None);
    assert_eq!(bower::centre_radius(9., 9), 9. * 0.22);
    assert_eq!(bower::CENTRE_RING, 0.6);
}

#[test]
fn the_label_and_its_borders_pin_the_atlas_boxes() {
    // `box(49, 17, 295, 82, P)`, `stroke(48, 16, 297, 84, Y, 1.25)` and
    // `stroke(53, 21, 287, 74, Y, .6)`.
    assert_eq!(bower::LABEL_BOX, (49., 17., 295., 82.));
    assert_eq!(bower::LABEL_OUTER, (48., 16., 297., 84.));
    assert_eq!(bower::LABEL_OUTER_STROKE, 1.25);
    assert_eq!(bower::LABEL_INNER, (53., 21., 287., 74.));
    assert_eq!(bower::LABEL_INNER_STROKE, 0.6);
    assert_eq!(bower::LABEL_INNER_HEIGHT, 74.);
    assert_eq!(bower::LABEL_CENTRE, (196.5, 58.));
    // The label stands inside the plate and the inner border inside the paper.
    let (x, y, width, height) = bower::LABEL_OUTER;
    assert!(x > 0. && y > 0.);
    assert!(x + width < bower::PLATE_WIDTH && y + height < bower::PLATE_HEIGHT);
    let (x, y, width, height) = bower::LABEL_INNER;
    assert!(x > bower::LABEL_OUTER.0 && y > bower::LABEL_OUTER.1);
    assert!(x + width < bower::LABEL_OUTER.0 + bower::LABEL_OUTER.2);
    assert!(y + height < bower::LABEL_OUTER.1 + bower::LABEL_OUTER.3);
    // The centred column's edges stand inside the inner border's printed room.
    let inner_left = bower::LABEL_INNER.0;
    let inner_right = bower::LABEL_INNER.0 + bower::LABEL_INNER.2;
    assert!(bower::TEXT_LEAD > inner_left + 20., "{}", bower::TEXT_LEAD);
    assert!(bower::PLATE_WIDTH - bower::TEXT_TRAIL < inner_right - 20.);
}

#[test]
fn the_medallions_pin_the_atlas_positions() {
    // `for (x of [51, 342]) { disk(x, 58, 18, P, Y); flower(x, 58, 16,
    // .22·sin(1.4·t)) }`.
    assert_eq!(bower::MEDALLION_XS, [51., 342.]);
    assert_eq!(bower::MEDALLION_Y, 58.);
    assert_eq!(bower::MEDALLION_DISC, 18.);
    assert_eq!(bower::MEDALLION_RING, 1.);
    assert_eq!(bower::MEDALLION_FLOWER, 16.);
    const {
        assert!(bower::MEDALLION_Y - bower::MEDALLION_DISC >= 0.);
        assert!(bower::MEDALLION_Y + bower::MEDALLION_DISC <= bower::PLATE_HEIGHT);
        assert!(bower::MEDALLION_FLOWER < bower::MEDALLION_DISC);
        assert!(bower::MEDALLION_XS[0] - bower::MEDALLION_DISC >= 0.);
        assert!(bower::MEDALLION_XS[1] + bower::MEDALLION_DISC <= bower::PLATE_WIDTH);
        // The medallions clear the centred text column at both ends.
        assert!(
            bower::MEDALLION_XS[0] + bower::MEDALLION_DISC
                < bower::PLATE_WIDTH - bower::TEXT_TRAIL - 14.
        );
        assert!(bower::MEDALLION_XS[1] - bower::MEDALLION_DISC > bower::TEXT_LEAD + 14.);
    };
}

#[test]
fn the_medallions_swing_by_a_fifth_of_a_radian() {
    // The swing: `.22·sin(1.4·t)`, zero at rest and bounded by ±.22.
    assert_eq!(bower::SWING, 0.22);
    assert_eq!(bower::SWING_RATE, 1.4);
    let period = std::f64::consts::TAU / bower::SWING_RATE;
    assert_eq!(bower::swing_at(0.), 0.);
    assert!((bower::swing_at(period / 4.) - 0.22).abs() < 1e-4);
    assert!((bower::swing_at(3. * period / 4.) + 0.22).abs() < 1e-4);
    assert!(bower::swing_at(period).abs() < 1e-4);
    assert!((bower::swing_at(1. + period) - bower::swing_at(1.)).abs() < 1e-4);
    for elapsed in [1_000_003., 86_400. * 30.] {
        let offset = bower::swing_at(elapsed);
        assert!(offset.abs() <= 0.22 + 1e-4, "{elapsed}: {offset}");
    }
    // A plate that may not animate stands at the rest frame, phase zero.
    assert_eq!(bower::swing(false), 0.);
    assert_eq!(bower::swing_elapsed(false, period / 4.), 0.);
    assert!((bower::swing_elapsed(true, period / 4.) - 0.22).abs() < 1e-4);
    assert_eq!(bower::scene_swing(Density::Tab, true), 0.);
    assert_eq!(bower::scene_swing(Density::Expanded, false), 0.);
}

#[test]
fn the_folded_tab_pins_the_mini_case() {
    // The Atlas mini `case 12`: `for (i = 0; i < 3 + id; i++) disk(14 + 9·cos(i·τ/n),
    // 14 + 9·sin(i·τ/n), 4, A)`, the centre `[3, 5, 7, 8][cut]` in `Y` (or `F` at
    // `C = 3`) and the 4-unit paper opening at `C = 2`.
    assert_eq!(bower::TAB_CENTRE, (14., 14.));
    assert_eq!(bower::TAB_ORBIT, 9.);
    assert_eq!(bower::TAB_DISC_RADIUS, 4.);
    assert_eq!(bower::TAB_CENTRE_RADII, [3., 5., 7., 8.]);
    assert_eq!(bower::TAB_OPENING, 4.);
    for form in 0..5u8 {
        let discs = bower::tab_discs(form);
        assert_eq!(discs.len(), 3 + usize::from(form));
        for (index, &(x, y)) in discs.iter().enumerate() {
            let reach = ((x - 14.).powi(2) + (y - 14.).powi(2)).sqrt();
            assert!((reach - 9.).abs() < 1e-3, "form {form}: {reach}");
            // Evenly spaced from angle zero.
            let turn = std::f32::consts::TAU * index as f32 / discs.len() as f32;
            assert!(near((x, y), (14. + 9. * turn.cos(), 14. + 9. * turn.sin())));
            // Every disc stays inside the 28-unit mini canvas.
            assert!(x - 4. >= 0. && x + 4. <= bower::TAB_BOX);
            assert!(y - 4. >= 0. && y + 4. <= bower::TAB_BOX);
        }
    }
    assert!(near(bower::tab_discs(0)[0], (23., 14.)));
    for (cut, radius) in bower::TAB_CENTRE_RADII.iter().enumerate() {
        let cut = cut as u8;
        assert_eq!(bower::tab_centre_radius(cut), *radius);
        assert_eq!(bower::tab_opening(cut), (cut == 2).then_some(4.));
    }
    assert_eq!(bower::tab_centre_radius(9), 3.);
    assert_eq!(bower::tab_opening(9), None);
    // The centre is wider than the flower's outer discs at C = 3 and clear of
    // the art box's edge.
    const { assert!(bower::TAB_CENTRE_RADII[3] + 4. <= bower::TAB_BOX) };
}

#[test]
fn bower_is_style_twenty_eight_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 28 is Bower; 25 stays Phase Portrait, 26 is Herbarium and 27
    // is Breakwater, the sibling before it. 36 is WindowShade (D4's first) and
    // 37 and 38 fall back to Callsign and 39 is Tracker. The issue's sibling
    // list reads "26 → Bower", an off-by-one slip for the treatment beside
    // Bower: `Style::of(26)` is Herbarium.
    assert_eq!(Style::of(Treatment::new(28).unwrap()), Style::Bower);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::new(26).unwrap()), Style::Herbarium);
    assert_eq!(Style::of(Treatment::new(27).unwrap()), Style::Breakwater);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::Bower.metrics(Density::Expanded), bower::EXPANDED);
    assert_eq!(Style::Bower.stub(), 0.);
    assert_eq!(Style::Bower.project_size(16.), 16. * 2.125);
    assert_eq!(Style::Bower.project_size(16.), 34.);
    assert_eq!(Style::Bower.lead(), bower::TEXT_LEAD);
    assert_eq!(Style::Bower.trail(), bower::TEXT_TRAIL);
    assert_eq!(Style::Bower.pad(), bower::V_PAD);
    assert_eq!(measure::expanded_height(Style::Bower, 16.), 116.);
    assert_eq!(measure::expanded_height(Style::Bower, TEXT_SIZE), 116.);
}

#[test]
fn the_bower_placements_pin_the_plate_the_column_and_the_art_box() {
    let identity = bower_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 393.);
    assert_eq!(expanded.rect.height(), 116.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - bower::TEXT_LEAD - bower::TEXT_TRAIL;
    assert!((text_room - 225.).abs() < 0.01, "{text_room}");
    // The mask is the whole plate: the clipped `.folio.t27` outline is the
    // plate's own shape.
    assert_eq!(expanded.mask, bower::art_box(expanded.rect));
    assert_eq!(expanded.mask, expanded.rect);
    // The folded tab keeps the 26 px flower box at the 8 px leading inset, on
    // the physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, bower::tab_box(tab.rect, bower::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!(
        (tab.mask.top - (tab.rect.top + (tab.rect.height() - 26.) / 2.)).abs() < 1e-3,
        "{}",
        tab.mask.top
    );
    assert!((tab.mask.width() - 26.).abs() < 1e-4);
    assert!((tab.mask.height() - 26.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
}

#[test]
fn the_project_is_fitted_to_the_atlas_name_maximum_inside_the_column() {
    let identity = bower_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the Atlas 208 px name maximum"
    );
    let drawn = advance(
        Role::Project,
        expanded.display.project.as_deref().unwrap_or(""),
        bower::PROJECT_SCALE * TEXT_SIZE,
    );
    assert!(drawn <= bower::PROJECT_MAX_WIDTH + 1e-3, "{drawn}");
    // A heading past the name maximum is elided inside the wider column.
    let heading = bower_identity("Sidebar rewrite and review");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(Role::Project, project, bower::PROJECT_SCALE * TEXT_SIZE);
    assert!(
        drawn <= bower::PROJECT_MAX_WIDTH + 1e-3,
        "{drawn} px past {} px",
        bower::PROJECT_MAX_WIDTH
    );
    // The host line is fitted to the column, not the name maximum.
    let long = commit(
        FIRST,
        "agent-tubes",
        &"a-really-long-host-name".repeat(3),
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(bower::TREATMENT).unwrap());
    let fitted = placed(&long, Density::Expanded);
    let host = text(&fitted.display, Role::Host).expect("a host");
    let line: f32 = fitted
        .display
        .line
        .iter()
        .map(|part| advance(part.role, &part.shaped(), TEXT_SIZE))
        .sum::<f32>()
        + bower::EXPANDED.gap * (fitted.display.line.len().saturating_sub(1)) as f32;
    assert!(line <= 225. + 1e-3, "{line} px past the column");
    assert!(
        host.contains(spaceport_truncate::ELLIPSIS),
        "the long host is elided: {host:?}"
    );
    // At 200% text the heading stays inside the column even in the widest face
    // (AX-02).
    let big = TEXT_SIZE * 2.;
    let wide_inputs = Inputs {
        advance: &wide_advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let cjk = bower_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, bower::PROJECT_SCALE * big);
    assert!(
        drawn <= bower::PROJECT_MAX_WIDTH + 1e-3,
        "{project:?} is {drawn} px"
    );
    assert_eq!(
        measure::expanded_height(Style::Bower, big),
        bower::plate_height(big)
    );
}

#[test]
fn bower_grows_its_plate_until_the_inner_border_holds_the_column_at_two_hundred_percent_text() {
    let identity = bower_identity("agent-tubes");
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
    let column = bower::column_height(big);
    let needed =
        (column + 2. * bower::LABEL_V_PAD) * bower::CANVAS_HEIGHT / bower::LABEL_INNER_HEIGHT;
    assert!(
        column > bower::LABEL_INNER_HEIGHT - 2. * bower::LABEL_V_PAD,
        "the column outgrows the standard plate's inner border: {column}"
    );
    assert!(needed > bower::PLATE_HEIGHT, "{needed}");
    assert!(
        (placement.rect.height() - needed).abs() < 0.01,
        "{} against {needed}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), bower::PLATE_WIDTH);
    assert!(
        bower::label_band(placement.rect.height()) >= column - 0.01,
        "the grown plate keeps the column inside its inner border"
    );
    assert_eq!(
        measure::expanded_height(Style::Bower, big),
        needed,
        "the corner band reads the same grown height"
    );
    // The sheet stretches with the plate, so the outline and the label grow too.
    let frame = bower::Frame::expanded(placement.rect);
    assert_eq!(frame.ux, 1.);
    assert!((frame.uy - needed / bower::CANVAS_HEIGHT).abs() < 1e-6);
    assert!(frame.uy > 1.);
    let scaled_label = bower::LABEL_INNER.3 * frame.uy;
    assert!(scaled_label >= column + 2. * bower::LABEL_V_PAD - 0.01);
    // The standard plate keeps its height at the body's own size.
    assert_eq!(
        measure::expanded_height(Style::Bower, bower::DETAIL_SIZE),
        116.
    );
    // The folded tab grows with the body line alone.
    let tab = place(
        &identity,
        &Inputs {
            start: Density::Tab,
            ..inputs
        },
    )
    .expect("the tab still fits");
    assert!(tab.rect.height() > bower::TAB.height);
}

#[test]
fn the_corner_band_covers_the_bower_plate() {
    let style = Style::Bower;
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), bower::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), bower::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - bower::EXPANDED.width,
        0.,
        bower::EXPANDED.width,
        bower::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    let tall = measure::expanded_height(style, 24.);
    assert!(
        tall > bower::EXPANDED.height,
        "the plate grows at 24 px text: {tall}"
    );
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn bower_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = bower_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(
        roles(&expanded.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded.display, Role::Host), Some("tinyboi"));
    assert_eq!(text(&expanded.display, Role::Ordinal), Some("#1"));
    assert_eq!(text(&expanded.display, Role::Code), Some("KJ"));
    assert_eq!(expanded.display.stub, None);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.display.stub, None);
    assert_eq!(text(&tab.display, Role::Ordinal), Some("#1"));
    // The model's ordinal is `#1` where the Atlas prints `num2` (`01`), so the
    // painted badge and its accessible wording agree.
    let mut identity = identity;
    identity.label.tab = Some(7);
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(text(&expanded.display, Role::Ordinal), Some("#7"));
    assert_eq!(DYES[0], 0xED4816);
}
