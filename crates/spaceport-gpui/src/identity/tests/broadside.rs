// ABOUTME: Pins Broadside (Atlas volumeArt ix = 2, k = 17): the clipped 390 × 108 plate, disc, slab, band, title box, shards, wedge and inks.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::broadside;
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

/// One owner at treatment 18, with the owner's accepted slot and code.
pub(super) fn broadside_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(broadside::TREATMENT).unwrap())
}

/// The plate's material on the always-pale volume paper.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(broadside::stock(wash, mode)), field, theme)
}

/// A polygon's area.
pub(super) fn area(points: &[(f32, f32)]) -> f32 {
    let mut sum = 0.;
    for index in 0..points.len() {
        let (x1, y1) = points[index];
        let (x2, y2) = points[(index + 1) % points.len()];
        sum += x1 * y2 - x2 * y1;
    }
    (sum * 0.5).abs()
}

/// Points pushed into a shape signature, bit for bit.
fn push_points(values: &mut Vec<u32>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        values.extend([x.to_bits(), y.to_bits()]);
    }
}

/// One plate's geometry as plain bits at the sheet's rest frame: the disc, the
/// ink slab, the dye band, the title box, the host's baseline origin, the shard
/// count, rotation and quads, the wedge at `phase` in the expanded plate, or the
/// folded mini canvas's shards. Two fixtures that drew the same broadside would
/// answer the same shape.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, phase: f32) -> Vec<u32> {
    let mut values = Vec::new();
    match density {
        Density::Expanded => {
            push_points(&mut values, &broadside::disc());
            push_points(&mut values, &broadside::SLAB);
            push_points(&mut values, &broadside::BAND);
            push_points(&mut values, &broadside::title_box());
            push_points(&mut values, &[broadside::host_origin()]);
            values.push(broadside::shard_count(form) as u32);
            values.push(broadside::shard_angle(form, cut).to_bits());
            for quad in broadside::shards(form, cut) {
                push_points(&mut values, &quad);
            }
            push_points(&mut values, &broadside::wedge(phase));
        }
        Density::Tab => {
            values.push(broadside::shard_count(form) as u32);
            values.push(broadside::shard_angle(form, cut).to_bits());
            for quad in broadside::tab_shards(form, cut) {
                push_points(&mut values, &quad);
            }
        }
    }
    values
}

/// The same signature at the rest frame, `phase` zero.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    shape_at(form, cut, density, 0.)
}

#[test]
fn the_broadside_sheet_fixture_is_row_one_at_treatment_eighteen() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 18 prints P = 14320, so P = [1, 4, 3, 2, 0] and R = 0 reads
    // F = 1, C = 0, E = 1 with D = 1393523891.
    let treatment = Treatment::new(18).unwrap();
    assert_eq!(permutation::permutation(treatment), [1, 4, 3, 2, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "14320");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_393_523_891,
            dye: 0,
            form: 1,
            index: 1,
        }
    );
    // F = 1 creates two parallel shards at the -0.8 radian base angle, and
    // C = 0 adds no rotation.
    assert_eq!(broadside::shard_count(inputs.form), 2);
    assert_eq!(broadside::shard_angle(inputs.form, inputs.cut), -0.8);
    assert_eq!(broadside::phase_at(0.), 0.);
}

#[test]
fn the_plate_pins_the_atlas_branch() {
    let expanded = broadside::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (390., 108.));
    assert_eq!((expanded.narrowest, expanded.widest), (390., 390.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, broadside::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(broadside::CANVAS_WIDTH, 390.);
    assert_eq!(broadside::CANVAS_HEIGHT, 108.);
    assert_eq!(broadside::PLATE_WIDTH, 390.);
    assert_eq!(broadside::PLATE_HEIGHT, 108.);
    // The Atlas's 50 px host and 47 px ordinal against its 14 px caption.
    assert_eq!(broadside::PROJECT_SCALE, 1.0);
    assert_eq!(broadside::HOST_SCALE, 50. / 14.);
    assert_eq!(broadside::ORDINAL_SCALE, 47. / 14.);
    assert_eq!(broadside::TEXT_LEAD, 243.);
    assert_eq!(broadside::TEXT_TRAIL, 12.);
    assert_eq!(broadside::V_PAD, 12.);
}

#[test]
fn the_plate_clips_its_top_left_corner() {
    // The `.folio.t17:not(.mini)` clip-path: the top-left corner cut from 9% of
    // the height down the leading edge to 91% of the width along the top.
    assert_eq!(broadside::LEADING_CUT, 0.09);
    assert_eq!(broadside::TOP_CUT, 0.91);
    let outline = broadside::plate_outline(390., 108.);
    assert_eq!(outline.len(), 5);
    assert!(outline[0].0.abs() < 1e-6 && (outline[0].1 - 9.72).abs() < 1e-4);
    assert!((outline[1].0 - 354.9).abs() < 1e-3 && outline[1].1.abs() < 1e-6);
    assert_eq!(outline[2], (390., 0.));
    assert_eq!(outline[3], (390., 108.));
    assert_eq!(outline[4], (0., 108.));
    // At the sheet's body size the plate is its standard 108 px height.
    assert_eq!(
        measure::expanded_height(Style::Broadside, TEXT_SIZE),
        broadside::EXPANDED.height
    );
    assert!(broadside::tilted_height(TEXT_SIZE) <= broadside::EXPANDED.height);
}

#[test]
fn the_disc_slab_and_band_pin_the_atlas_art() {
    // disk(35, 47, 52, A).
    assert_eq!(broadside::DISC_CENTRE, (35., 47.));
    assert_eq!(broadside::DISC_RADIUS, 52.);
    assert_eq!(broadside::disc().len(), broadside::CIRCLE_SAMPLES);
    for &(x, y) in &broadside::disc() {
        let radius = ((x - 35.).powi(2) + (y - 47.).powi(2)).sqrt();
        assert!((radius - 52.).abs() < 1e-3, "{radius}");
        // The disc overhangs the leading and top edges and the clip-path cuts
        // it: 35 − 52 = −17 and 47 − 52 = −5.
        assert!((-17. - 1e-3..=87. + 1e-3).contains(&x));
        assert!((-5. - 1e-3..=99. + 1e-3).contains(&y));
    }
    // poly([[56,35],[258,4],[348,80],[57,63]], F) and
    // poly([[0,90],[380,0],[390,24],[0,102]], A).
    assert_eq!(
        broadside::SLAB,
        [(56., 35.), (258., 4.), (348., 80.), (57., 63.)]
    );
    assert_eq!(
        broadside::BAND,
        [(0., 90.), (380., 0.), (390., 24.), (0., 102.)]
    );
    assert_eq!(
        broadside::SLAB.iter().map(|&(_, y)| y).fold(0., f32::max),
        broadside::SLAB_FOOT
    );
}

#[test]
fn the_title_box_and_host_pin_the_tilt() {
    // at(104, 84, -.172, () => { box(-6, -51, 244, 51, F); type(h, 0, -6, 50,
    // 'Os', P, 219) }).
    assert_eq!(broadside::TITLE_ORIGIN, (104., 84.));
    assert_eq!(broadside::TITLE_TILT, -0.172);
    assert_eq!(broadside::TITLE_BOX, (-6., -51., 244., 51.));
    assert_eq!(broadside::HOST_BASELINE, (0., -6.));
    assert_eq!(broadside::TITLE_MAX_WIDTH, 219.);
    assert_eq!(broadside::TITLE_HEADROOM, 45.);
    let box_ = broadside::title_box();
    let (x, y, width, height) = broadside::TITLE_BOX;
    let local = [
        (x, y),
        (x + width, y),
        (x + width, y + height),
        (x, y + height),
    ];
    for (corner, base) in box_.iter().zip(local) {
        let want = broadside::rotate(
            (
                broadside::TITLE_ORIGIN.0 + base.0,
                broadside::TITLE_ORIGIN.1 + base.1,
            ),
            broadside::TITLE_ORIGIN,
            broadside::TITLE_TILT,
        );
        assert!((corner.0 - want.0).abs() < 1e-4 && (corner.1 - want.1).abs() < 1e-4);
    }
    // The box's top-right corner reaches above the plate, where the plate's
    // clip and the badge's overflow cut it; the box is clipped to the plate.
    assert!(box_[1].1 < 0.);
    let outline = broadside::plate_outline(390., 108.);
    let kept = broadside::clip_convex(&box_, &outline);
    assert!(area(&kept) > 1.);
    // The host's baseline runs at -0.172 radians from (0, -6) in the box's
    // frame, inside the box's local room, and the run's 219-unit maximum stays
    // inside the box and on the plate.
    let origin = broadside::host_origin();
    let want = broadside::rotate(
        (104., 84. - 6.),
        broadside::TITLE_ORIGIN,
        broadside::TITLE_TILT,
    );
    assert!((origin.0 - want.0).abs() < 1e-4 && (origin.1 - want.1).abs() < 1e-4);
    let along = broadside::host_point(100.);
    let tilt = (along.1 - origin.1).atan2(along.0 - origin.0);
    assert!((tilt - broadside::TITLE_TILT).abs() < 1e-5);
    let end = broadside::host_point(broadside::TITLE_MAX_WIDTH);
    assert!(
        end.0 < 390. && end.1 > 0.,
        "the host's maximum run reaches {end:?}"
    );
    assert!(
        broadside::HOST_BASELINE.1.abs() + broadside::host_size(14.) * broadside::HOST_CAP
            <= broadside::TITLE_HEADROOM + 1e-4,
        "the 50 px host's capitals fit the box's headroom"
    );
    // At the standard sheet the host's shape size is the Atlas's 50 px against
    // its 14 px body, and the ordinal's 47 px.
    assert_eq!(broadside::host_size(14.), 50.);
    assert_eq!(broadside::ordinal_size(14.), 47.);
    assert_eq!(broadside::host_size(TEXT_SIZE), TEXT_SIZE * 50. / 14.);
}

#[test]
fn the_paper_and_mixes_take_the_volume_ink() {
    // volumeInk k = 17: paper #f3e8c8 (luminance .63, so dark is false and the
    // plate is pale), ink #1a1916, a #cd2a17, and no dark-theme nudge.
    assert_eq!(broadside::PAPER, 0xF3E8C8);
    assert_eq!(broadside::INK, 0x1A1916);
    assert_eq!(broadside::A_STOP, 0xCD2A17);
    assert_eq!(broadside::PAPER_DYE_SHARE, 0.18);
    assert_eq!(broadside::INK_DYE_SHARE, 0.11);
    assert_eq!(broadside::A_SHARE, 0.14);
    assert_eq!(broadside::MODE_STOCK_SHARE, 0.86);
    let dark = Theme::builtin("Default").expect("the dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = broadside::stock(wash, ColorMode::Full);
        assert_eq!(
            stocked.ground,
            palette::blend(broadside::PAPER, wash.mark, 0.18)
        );
        assert_eq!(stocked.stock, stocked.ground);
    }
    // k = 17 is not in the Atlas's theme-nudge list: the paper is the same in
    // both themes.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(dark_reading.ground, light_reading.ground);
    assert_eq!(dark_reading.mark, light_reading.mark);
    assert_ne!(dark_reading.text, light_reading.text);
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = broadside::stock(wash, mode);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    }
    // Fixture 01 in Full colour: dye #ED4816, the Atlas mixes on the reading's
    // dye.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    let hue = broadside::hue(Tint::Theme, &light);
    assert_eq!(broadside::ink(reading, ColorMode::Full, hue), 0x311E16);
    assert_eq!(broadside::dye(reading, ColorMode::Full, hue), 0xE94416);
    assert_eq!(
        broadside::ink(reading, ColorMode::Full, hue),
        palette::blend(broadside::INK, reading.mark, 0.11)
    );
    assert_eq!(
        broadside::dye(reading, ColorMode::Full, hue),
        palette::blend(reading.mark, broadside::A_STOP, 0.14)
    );
}

#[test]
fn the_text_inks_take_the_atlas_poles_and_the_reading() {
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    let hue = broadside::hue(Tint::Theme, &light);
    // The Atlas `safe`: dark above .32 luminance, white at or below it.
    assert_eq!(broadside::safe_ink(0xF3E8C8), broadside::DARK_INK);
    assert_eq!(broadside::safe_ink(0x1A1916), broadside::WHITE);
    assert_eq!(broadside::DARK_INK, 0x121317);
    // The text inks: the paper over the ink box, the ink over the paper, and
    // the safe pole over the disc.
    assert_eq!(
        broadside::host_ink(true, reading, ColorMode::Full, hue),
        reading.ground
    );
    assert_eq!(
        broadside::host_ink(false, reading, ColorMode::Full, hue),
        reading.text
    );
    assert_eq!(
        broadside::caption_ink(reading, ColorMode::Full, hue),
        broadside::ink(reading, ColorMode::Full, hue)
    );
    assert_eq!(
        broadside::ordinal_ink(false, reading, ColorMode::Full, hue),
        reading.text
    );
}

/// The Atlas stops map into each colour mode: unchanged in Full, a neutral
/// value in Mono (VS-06) and the tint's ramp in Tinted.
#[test]
fn the_atlas_stops_map_into_each_colour_mode() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = broadside::hue(Tint::Theme, &theme);
    let spread = |colour: u32| {
        let (r, g, b) = ((colour >> 16) & 255, (colour >> 8) & 255, colour & 255);
        r.max(g).max(b) - r.min(g).min(b)
    };
    for colour in [broadside::PAPER, broadside::INK, broadside::A_STOP] {
        let mono = broadside::mode_stop(colour, ColorMode::Monochrome, hue);
        assert!(spread(mono) <= 1, "{colour:06x} in Mono is {mono:06x}");
        assert_eq!(mono, palette::neutral(colour));
        assert_eq!(
            broadside::mode_stop(colour, ColorMode::Tinted, hue),
            palette::tinted(colour, hue)
        );
    }
    assert_eq!(
        broadside::mode_stop(0x123456, ColorMode::Full, hue),
        0x123456
    );
    // Every ink the plate derives in Mono is a neutral value.
    let wash = Wash::of(
        0,
        ColorMode::Monochrome,
        Field::Pale,
        Tint::Theme,
        theme.primary(),
    )
    .expect("a wash");
    let reading = Reading::of(
        Some(broadside::stock(wash, ColorMode::Monochrome)),
        Field::Pale,
        &theme,
    );
    for colour in [
        broadside::ink(reading, ColorMode::Monochrome, hue),
        broadside::dye(reading, ColorMode::Monochrome, hue),
        broadside::caption_ink(reading, ColorMode::Monochrome, hue),
    ] {
        assert!(spread(colour) <= 1, "a Mono ink kept a hue: {colour:06x}");
    }
}

#[test]
fn the_ordinal_fits_the_disc_and_the_atlas_maximum() {
    assert_eq!(broadside::ORDINAL_WIDTH_SHARE, 0.72);
    assert_eq!(broadside::ORDINAL_HEIGHT_SHARE, 0.5);
    assert_eq!(broadside::ORDINAL_MAX_WIDTH, 70.);
    // An ordinal at the Atlas's 47 px scale: 56 px wide for `#1` is scaled into
    // the disc's shares, so the reversed ink never leaves the circle (AX-02).
    let fitted = broadside::ordinal_scale(56., 34., 52., 52.);
    assert!(fitted < 1., "{fitted}");
    assert!(56. * fitted <= 52. * broadside::ORDINAL_WIDTH_SHARE + 1e-3);
    assert!(34. * fitted <= 52. * broadside::ORDINAL_HEIGHT_SHARE + 1e-3);
    // A short run in a roomy box is not grown, and the Atlas's 70-unit maximum
    // holds even where the box is wide.
    assert_eq!(broadside::ordinal_scale(20., 12., 52., 52.), 1.);
    let wide = broadside::ordinal_scale(140., 20., 400., 400.);
    assert!((wide - 0.5).abs() < 1e-4, "{wide}");
    // Degenerate input never divides by zero.
    assert_eq!(broadside::ordinal_scale(0., 0., 52., 52.), 1.);
    // The disc's box on the placed plate is the Atlas's radius-52 circle (104
    // across) centred on the painted disc's frame, overhanging the leading edge
    // by 52 − 35 = 17 px and the top edge by 52 − 47 = 5 px before the clip.
    let identity = broadside_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    let frame = broadside::Frame::expanded(expanded.rect);
    let box_ = broadside::disc_box(expanded.rect);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert!((box_.width() - 104.).abs() < 1e-3);
    assert!((box_.height() - 104.).abs() < 1e-3);
    let (cx, cy) = frame.point(broadside::DISC_CENTRE.0, broadside::DISC_CENTRE.1);
    assert!(((box_.left + box_.width() / 2.) - cx).abs() < 1e-4);
    assert!(((box_.top + box_.height() / 2.) - cy).abs() < 1e-4);
    assert!((box_.left - (expanded.rect.left - 17.)).abs() < 1e-3);
    assert!((box_.top - (expanded.rect.top - 5.)).abs() < 1e-3);
    assert!(box_.right <= expanded.rect.right && box_.bottom <= expanded.rect.bottom);
}

#[test]
fn the_shards_pin_the_atlas_group_and_all_four_single_shard_angles() {
    assert_eq!(broadside::SHARD_ANGLES, [0., -0.8, 0.7, -0.36, 1.43]);
    assert_eq!(broadside::SHARD_CUT_ROTATION, 0.73);
    assert_eq!(broadside::SHARD_CENTRE, (362., 46.));
    assert_eq!(broadside::SHARD_RADIUS, 18.);
    assert_eq!(broadside::SHARD_TOP, 0.35);
    assert_eq!(broadside::SHARD_FOOT_RIGHT, 1.22);
    assert_eq!(broadside::SHARD_FOOT_LEFT, 1.12);
    for form in 0..5u8 {
        assert_eq!(broadside::shard_count(form), 1 + usize::from(form));
        for cut in 0..4u8 {
            let expected = broadside::SHARD_ANGLES[usize::from(form)] + 0.73 * f32::from(cut);
            assert!((broadside::shard_angle(form, cut) - expected).abs() < 1e-6);
        }
    }
    // Past the sheet's five forms and four cuts the first is read.
    assert_eq!(broadside::clamped_form(5), 0);
    assert_eq!(broadside::shard_count(9), 1);
    assert_eq!(broadside::clamped_cut(4), 0);
    assert_eq!(broadside::shard_angle(9, 4), 0.);
    // "Check all four single-shard angles": F = 0 is one shard, and C's four
    // cuts give four distinct angles and four distinct drawn quads.
    let angles: Vec<f32> = (0..4u8).map(|cut| broadside::shard_angle(0, cut)).collect();
    assert_eq!(angles.len(), 4);
    for (index, angle) in angles.iter().enumerate() {
        assert!((angle - 0.73 * index as f32).abs() < 1e-6);
        for other in &angles[index + 1..] {
            assert!((angle - other).abs() > 1e-3);
        }
    }
    let quads: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
        .map(|cut| {
            let shard = broadside::shards(0, cut);
            assert_eq!(shard.len(), 1);
            let mut bits = Vec::new();
            push_points(&mut bits, &shard[0]);
            bits
        })
        .collect();
    assert_eq!(quads.len(), 4, "two cuts repeat a single shard");
}

#[test]
fn the_shard_quads_are_parallel_and_clipped_to_the_plate() {
    // Each shard's unrotated quad is the Atlas's: `[-r, off]` to
    // `[r, off - .35r]` across its top, `[r, off + 1.22r/(id+1)]` and
    // `[-r, off + 1.12r/(id+1)]` along its foot, at `off = i·2r/(id+1) - r`.
    for form in 0..5u8 {
        let quads = broadside::shard_quads(form, 18.);
        assert_eq!(quads.len(), broadside::shard_count(form));
        let count = broadside::shard_count(form) as f32;
        for (index, quad) in quads.iter().enumerate() {
            let off = index as f32 * 2. * 18. / count - 18.;
            assert!((quad[0].0 + 18.).abs() < 1e-4 && (quad[0].1 - off).abs() < 1e-4);
            assert!((quad[1].0 - 18.).abs() < 1e-4);
            assert!((quad[1].1 - (off - 18. * 0.35)).abs() < 1e-4);
            assert!((quad[2].0 - 18.).abs() < 1e-4);
            assert!((quad[2].1 - (off + 18. * 1.22 / count)).abs() < 1e-4);
            assert!((quad[3].0 + 18.).abs() < 1e-4);
            assert!((quad[3].1 - (off + 18. * 1.12 / count)).abs() < 1e-4);
        }
        // The shards keep a visible gap between their parallel feet.
        for pair in quads.windows(2) {
            let gap = pair[1][0].1 - pair[0][3].1;
            assert!(gap > 0., "form {form}: two shards touch ({gap})");
        }
    }
    // Each group turns about its centre by the cut rotation.
    for cut in 0..4u8 {
        let angle = broadside::shard_angle(2, cut);
        let local = broadside::shard_quads(2, 18.);
        for (before, after) in local.iter().zip(broadside::shards(2, cut)) {
            for (point, drawn) in before.iter().zip(after) {
                let turned = broadside::rotate(*point, (0., 0.), angle);
                assert!((drawn.0 - (362. + turned.0)).abs() < 1e-3);
                assert!((drawn.1 - (46. + turned.1)).abs() < 1e-3);
            }
        }
    }
    // Every shard is clipped to the plate, so no cut ever paints past it.
    let outline = broadside::plate_outline(390., 108.);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for quad in broadside::shards(form, cut) {
                let kept = broadside::clip_convex(&quad, &outline);
                assert!(area(&kept) > 1., "form {form} cut {cut}: a shard is lost");
            }
        }
    }
}

#[test]
fn the_folded_tab_keeps_the_shard_box_and_the_mini_canvas_shard() {
    let tab = broadside::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // The Atlas `t17` folded tab has 0 px corners.
    assert_eq!(tab.corners_left, 0.);
    assert_eq!(tab.corners_right, 0.);
    assert_eq!(tab.corners_bottom_right, 0.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Broadside.metrics(Density::Tab), broadside::TAB);
    // The Atlas's mini canvas is 28 × 28, drawn into the tab's 26 px art box:
    // `shard(14, 14, 10, A)`.
    assert_eq!(broadside::TAB_BOX, 28.);
    assert_eq!(broadside::TAB_SHARD_CENTRE, (14., 14.));
    assert_eq!(broadside::TAB_SHARD_RADIUS, 10.);
    let frame = broadside::Frame::tab(tab);
    assert_eq!((frame.ux, frame.uy), (26. / 28., 26. / 28.));
    assert_eq!(frame.point(14., 14.), (13., 13.));
    let mini = [(0., 0.), (28., 0.), (28., 28.), (0., 28.)];
    let mut clipped = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let shards = broadside::tab_shards(form, cut);
            assert_eq!(shards.len(), broadside::shard_count(form));
            for quad in &shards {
                let kept = broadside::clip_convex(quad, &mini);
                assert!(
                    area(&kept) > 1.,
                    "form {form} cut {cut}: a tab shard is lost"
                );
                for &(x, y) in &kept {
                    assert!(
                        (-1e-3..=28. + 1e-3).contains(&x) && (-1e-3..=28. + 1e-3).contains(&y),
                        "({x}, {y}) left the mini canvas"
                    );
                }
                if area(quad) - area(&kept) > 1e-3 {
                    clipped += 1;
                }
            }
        }
    }
    // Some cuts reach past the mini canvas, as the Atlas's canvas clips them.
    assert!(clipped > 0, "no tab shard is clipped");
}

#[test]
fn the_wedge_pins_the_atlas_motion() {
    assert_eq!(broadside::WEDGE_LEAD, (53., 34.));
    assert_eq!(broadside::WEDGE_APEX_X, 168.);
    assert_eq!(broadside::WEDGE_APEX_DROP, 17.);
    assert_eq!(broadside::WEDGE_TRAIL_X, 140.);
    assert_eq!(broadside::WEDGE_MID, 12.);
    assert_eq!(broadside::WEDGE_SWING, 7.);
    assert_eq!(broadside::WEDGE_RATE, 1.2);
    // At rest y = 12; the extremes are 5 and 19.
    assert_eq!(broadside::wedge(0.), [(53., 34.), (168., -5.), (140., 12.)]);
    let high = broadside::wedge(std::f32::consts::FRAC_PI_2);
    assert_eq!(high[1], (168., 2.));
    assert_eq!(high[2], (140., 19.));
    let low = broadside::wedge(-std::f32::consts::FRAC_PI_2);
    assert_eq!(low[1], (168., -12.));
    assert_eq!(low[2], (140., 5.));
    // The phase advances 1.2 radians a second and is frozen at zero where the
    // plate may not animate.
    assert_eq!(broadside::phase(false), 0.);
    assert_eq!(broadside::phase_at(0.), 0.);
    assert!((broadside::phase_at(1.) - 1.2).abs() < 1e-5);
    let period = std::f64::consts::TAU / 1.2;
    assert!(broadside::phase_at(period).abs() < 1e-4);
    for elapsed in [1_000_003., 86_400. * 30.] {
        let phase = broadside::phase_at(elapsed);
        assert!(
            (0. ..std::f32::consts::TAU).contains(&phase),
            "{elapsed}: {phase}"
        );
    }
    let running = broadside::phase(true);
    assert!((0. ..std::f32::consts::TAU).contains(&running), "{running}");
    // Only the wedge reads the clock: the wedge moves with the phase and the
    // shards never do.
    assert_ne!(
        shape_at(1, 0, Density::Expanded, 0.),
        shape_at(1, 0, Density::Expanded, std::f32::consts::FRAC_PI_2)
    );
    assert_eq!(
        shape_at(1, 0, Density::Tab, 0.),
        shape_at(1, 0, Density::Tab, std::f32::consts::FRAC_PI_2),
        "the folded shards never read the clock"
    );
    for form in 0..5u8 {
        for cut in 0..4u8 {
            assert_eq!(broadside::shards(form, cut), broadside::shards(form, cut));
        }
    }
}

#[test]
fn broadside_is_style_eighteen_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 18 is Broadside; 15 is Cassette, 14 is Rose Window, 16 is
    // Primary, 22 is Flyback, 23 is Contact Sheet, 24 is Patchbay and 25 is
    // Phase Portrait; 30 is Fair Isle since D3.30 and 40 is Pinstripe.
    assert_eq!(Style::of(Treatment::new(18).unwrap()), Style::Broadside);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::new(30).unwrap()), Style::FairIsle);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(Style::of(Treatment::new(41).unwrap()), Style::Professional);
    assert_eq!(
        Style::Broadside.metrics(Density::Expanded),
        broadside::EXPANDED
    );
    assert_eq!(Style::Broadside.stub(), 0.);
    assert_eq!(Style::Broadside.project_size(16.), 16.);
    assert_eq!(Style::Broadside.lead(), broadside::TEXT_LEAD);
    assert_eq!(Style::Broadside.trail(), broadside::TEXT_TRAIL);
    assert_eq!(Style::Broadside.pad(), broadside::V_PAD);
}

#[test]
fn the_broadside_placements_pin_the_plate_the_caption_room_and_the_tab_box() {
    let identity = broadside_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 390.);
    assert_eq!(expanded.rect.height(), 108.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The caption's room: the Atlas's 243 px lead to the 12 px trailing margin.
    assert_eq!(
        expanded.rect.width() - broadside::TEXT_LEAD - broadside::TEXT_TRAIL,
        135.
    );
    // The whole plate is the art's mask: the treatment draws its own clipped
    // outline.
    assert_eq!(expanded.mask, broadside::art_box(expanded.rect));
    assert_eq!(expanded.mask, expanded.rect);
    // The folded tab keeps the 26 px shard box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32.);
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, broadside::tab_box(tab.rect, broadside::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 8.);
    assert!((tab.mask.width() - 26.).abs() < 1e-4);
    assert!((tab.mask.height() - 26.).abs() < 1e-4);
    assert_eq!(
        roles(&tab.display),
        vec![Role::Initials, Role::Host, Role::Ordinal, Role::Code]
    );
    // `upper` sets the title and the caption in the Atlas's uppercase.
    assert_eq!(broadside::upper("Sidebar rewrite"), "SIDEBAR REWRITE");
    assert_eq!(broadside::upper("tinyboi"), "TINYBOI");
}

#[test]
fn the_project_fits_the_caption_room() {
    let identity = broadside_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - broadside::TEXT_LEAD - broadside::TEXT_TRAIL;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole caption fits the room the Atlas's 243 px lead leaves"
    );
    assert_eq!(text(&expanded.display, Role::Host), Some("tinyboi"));
    let heading = broadside_identity("Sidebar rewrite and review");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(
        advance(Role::Project, project, broadside::PROJECT_SCALE * TEXT_SIZE) <= text_room + 1e-3
    );
    let long = broadside_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    let drawn = advance(Role::Project, project, broadside::PROJECT_SCALE * TEXT_SIZE);
    assert!(drawn <= text_room + 1e-3, "{drawn} px past {text_room} px");
}

#[test]
fn the_host_fits_the_title_box() {
    // The host is fitted to the Atlas's 219-unit title-box maximum, not to the
    // 135 px caption room, so the oversized line is elided to the box rather
    // than vanishing (AX-02).
    let text_room = 390. - broadside::TEXT_LEAD - broadside::TEXT_TRAIL;
    let big = TEXT_SIZE * 2.;
    let wide_inputs = Inputs {
        advance: &wide_advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let cjk = commit(
        FIRST,
        &"端末のアイデンティティを書き直す".repeat(2),
        "tinyboi",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(broadside::TREATMENT).unwrap());
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, broadside::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    let host = text(&grown.display, Role::Host).expect("the host survives the fit");
    assert!(
        wide_advance(Role::Host, host, big) <= broadside::TITLE_MAX_WIDTH,
        "{host:?} outgrew the title box"
    );
    let drawn: f32 = grown
        .display
        .line
        .iter()
        .map(|part| wide_advance(part.role, &part.shaped(), big))
        .sum::<f32>()
        + broadside::EXPANDED.gap * grown.display.line.len().saturating_sub(1) as f32;
    assert!(
        drawn <= broadside::TITLE_MAX_WIDTH + 1e-3,
        "the wide line is {drawn} px against the 219 px title box"
    );
    // A long host at 200% text is elided to the title-box room, and the whole
    // display line fits that room.
    let long = commit(
        FIRST,
        "Sidebar rewrite",
        &"tinyboi-indigo-host".repeat(3),
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(broadside::TREATMENT).unwrap());
    let elided = place(
        &long,
        &Inputs {
            advance: &advance,
            obstacles: &[],
            rtl: false,
            start: Density::Expanded,
            text_size: big,
            usable: Rect::new(0., 0., 1200., 720.),
        },
    )
    .expect("the grown plate still fits");
    let host = text(&elided.display, Role::Host).expect("the host survives elision");
    assert!(host.contains(spaceport_truncate::ELLIPSIS), "{host:?}");
    assert!(advance(Role::Host, host, big) <= broadside::TITLE_MAX_WIDTH);
    let drawn: f32 = elided
        .display
        .line
        .iter()
        .map(|part| advance(part.role, &part.shaped(), big))
        .sum::<f32>()
        + broadside::EXPANDED.gap * elided.display.line.len().saturating_sub(1) as f32;
    assert!(
        drawn <= broadside::TITLE_MAX_WIDTH + 1e-3,
        "the elided line is {drawn} px against the 219 px title box"
    );
    assert_eq!(grown.rect.width(), 390.);
    let content = measure::body_height(broadside::PROJECT_SCALE * big)
        + measure::body_height(big)
        + broadside::EXPANDED.gap;
    assert!(
        grown.rect.height() >= content + 2. * broadside::V_PAD - 1e-3,
        "the grown plate {} is under {}",
        grown.rect.height(),
        content + 2. * broadside::V_PAD
    );
    assert!(
        (grown.rect.height() - measure::expanded_height(Style::Broadside, big)).abs() < 1e-2,
        "the grown plate reserves the stretched title box's height"
    );
    assert!(grown.rect.height() > broadside::EXPANDED.height);
}

#[test]
fn the_grown_plate_stretches_the_sheet_to_hold_the_host_and_the_caption() {
    // At 200% text the plate reserves the stretched title box's height, so the
    // host's capitals fit inside the ink box and the caption stands below the
    // ink slab and inside the foot (AX-02).
    let big = TEXT_SIZE * 2.;
    let height = measure::expanded_height(Style::Broadside, big);
    assert!(height > broadside::EXPANDED.height);
    assert!((height - broadside::tilted_height(big)).abs() < 1e-3);
    assert_eq!(broadside::tilted_height(TEXT_SIZE), broadside::PLATE_HEIGHT);
    let frame = broadside::Frame::expanded(Rect::new(0., 0., 390., height));
    assert_eq!(frame.ux, 1.);
    // The ink box's 45-unit headroom stretched with the sheet holds the host's
    // capitals.
    let headroom = broadside::TITLE_HEADROOM * frame.uy;
    assert!(
        headroom + 1e-3 >= broadside::host_size(big) * broadside::HOST_CAP,
        "the stretched box gives {headroom} against {}",
        broadside::host_size(big) * broadside::HOST_CAP
    );
    // The caption's line box stands below the slab's lowest point and inside the
    // plate's foot.
    let top = broadside::caption_top(height, big);
    let baseline = broadside::caption_baseline(height);
    assert!(
        top >= broadside::SLAB_FOOT * height / broadside::PLATE_HEIGHT - 1e-3,
        "the caption at {top} reaches the ink slab"
    );
    assert!(
        baseline + big * broadside::CAPTION_DESCENT <= height + 1e-3,
        "the caption at {baseline} leaves the grown plate"
    );
    // The ordinal still fits the stretched disc.
    let disc = broadside::disc_box(Rect::new(0., 0., 390., height));
    assert!((disc.width() - 104.).abs() < 1e-3);
    assert!((disc.height() - 104. * height / 108.).abs() < 1e-3);
    let scale = broadside::ordinal_scale(
        broadside::ordinal_size(big) * 1.2,
        broadside::ordinal_size(big),
        disc.width(),
        disc.height(),
    );
    assert!(scale < 1.);
}

#[test]
fn broadside_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = broadside_identity("Sidebar rewrite");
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
}

#[test]
fn equal_cuts_and_forms_are_different_broadsides() {
    // Equal cuts with different forms draw different shard counts and base
    // angles, and equal forms with different cuts turn the group further.
    for cut in 0..4u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 5, "C = {cut} repeats a broadside");
        let folded: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Tab))
            .collect();
        assert_eq!(folded.len(), 5, "folded C = {cut} repeats a broadside");
    }
    for form in 0..5u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
            .map(|cut| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 4, "F = {form} repeats a broadside");
        let folded: std::collections::BTreeSet<Vec<u32>> =
            (0..4u8).map(|cut| shape(form, cut, Density::Tab)).collect();
        assert_eq!(folded.len(), 4, "folded F = {form} repeats a broadside");
    }
}
