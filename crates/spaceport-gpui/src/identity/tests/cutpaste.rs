// ABOUTME: Pins Cut & Paste (Atlas volumeArt ix = 16, PRD §57): the 390 × 108 plate, its clip, grain, band, slips, strip, bursts and underline.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas branch's own.
use super::*;

use crate::identity::cutpaste;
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

/// One owner at treatment 32, with the owner's accepted slot and code.
pub(super) fn cutpaste_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(cutpaste::TREATMENT).unwrap())
}

/// The tint hue the plate's study stops use for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    cutpaste::hue(tint, theme)
}

/// The plate's material on the Atlas light study's paper: the `volumeInk` `k =
/// 31` stock, then the reading's floors over it.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(cutpaste::stock(wash, mode, field)), field, theme)
}

/// Two points within a hair of each other, for trig-sampled polygons.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
}

#[test]
fn the_cutpaste_plate_pins_the_atlas_metrics() {
    let expanded = cutpaste::EXPANDED;
    assert_eq!(expanded.width, 390.);
    assert_eq!(expanded.height, 108.);
    assert_eq!((expanded.narrowest, expanded.widest), (390., 390.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 4.);
    assert_eq!(expanded.inset, cutpaste::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(cutpaste::TEXT_LEAD, 25.);
    assert_eq!(cutpaste::HOST_MAX_WIDTH, 306.);
    assert_eq!(cutpaste::TEXT_TRAIL, 59.);
    assert_eq!(cutpaste::V_PAD, 12.);
    assert_eq!(
        (
            cutpaste::PLATE_WIDTH,
            cutpaste::PLATE_HEIGHT,
            cutpaste::CANVAS_WIDTH,
            cutpaste::CANVAS_HEIGHT
        ),
        (390., 108., 390., 108.)
    );
}

#[test]
fn the_cutpaste_text_sizes_and_slip_bounds_pin_the_atlas() {
    // The Atlas strip is 16 px, the host's letters 45 px and its ordinal 15 px.
    assert_eq!(cutpaste::DETAIL_SIZE, 16.);
    assert_eq!(cutpaste::HOST_SIZE, 45.);
    assert_eq!(cutpaste::ORDINAL_SIZE, 15.);
    assert!((cutpaste::PROJECT_SCALE - 1.).abs() < 1e-6);
    assert!((cutpaste::HOST_SCALE - 2.8125).abs() < 1e-6);
    assert!((cutpaste::ORDINAL_SCALE - 0.9375).abs() < 1e-6);
    // The slip geometry and PRNG bounds.
    assert_eq!(cutpaste::SLIP_MAX_WIDTH, 49.);
    assert_eq!(cutpaste::SLIP_GAP, 1.);
    assert_eq!(cutpaste::SLIP_HEIGHT, 51.);
    assert_eq!(cutpaste::SLIP_TOP, -27.);
    assert_eq!(cutpaste::HOST_Y_BASE, 39.);
    assert_eq!(cutpaste::HOST_Y_SPAN, 6.);
    assert_eq!(cutpaste::HOST_BASELINE, 17.);
    assert_eq!(cutpaste::HOST_ROTATION_SPAN, 0.24);
    assert_eq!(cutpaste::HOST_ROTATION_SWING, 0.12);
    assert_eq!(cutpaste::TEXT_INSET, 5.);
    // The project strip's 172 px room, 26 px in from the plate's edge.
    assert_eq!(cutpaste::STRIP_TEXT_MAX, 172.);
    assert_eq!(cutpaste::STRIP_TEXT_LEAD, 26.);
    assert_eq!(cutpaste::STRIP_TEXT_TRAIL, 192.);
    assert_eq!(cutpaste::ORDINAL_BOX, 26.);
    assert_eq!(cutpaste::ORDINAL_MAX_WIDTH, 26.);
}

#[test]
fn the_outline_pins_the_t31_clip_path_and_its_triangles() {
    // `.folio.t31:not(.mini) { clip-path: polygon(0 5%, 10% 1%, 44% 4%, 58% 0%,
    // 88% 3%, 100% 0, 99% 17%, 100% 53%, 98% 99%, 88% 97%, 67% 100%, 64% 97%,
    // 28% 100%, 10% 96%, 1% 100%, 2% 56%) }`.
    assert_eq!(
        cutpaste::CLIP_PATH,
        [
            (0.00, 0.05),
            (0.10, 0.01),
            (0.44, 0.04),
            (0.58, 0.00),
            (0.88, 0.03),
            (1.00, 0.00),
            (0.99, 0.17),
            (1.00, 0.53),
            (0.98, 0.99),
            (0.88, 0.97),
            (0.67, 1.00),
            (0.64, 0.97),
            (0.28, 1.00),
            (0.10, 0.96),
            (0.01, 1.00),
            (0.02, 0.56),
        ]
    );
    let outline = cutpaste::plate_outline(390., 108.);
    let want = [
        (0., 5.4),
        (39., 1.08),
        (171.6, 4.32),
        (226.2, 0.),
        (343.2, 3.24),
        (390., 0.),
        (386.1, 18.36),
        (390., 57.24),
        (382.2, 106.92),
        (343.2, 104.76),
        (261.3, 108.),
        (249.6, 104.76),
        (109.2, 108.),
        (39., 103.68),
        (3.9, 108.),
        (7.8, 60.48),
    ];
    for (got, expected) in outline.iter().zip(want.iter()) {
        assert!(near(*got, *expected), "{got:?} against {expected:?}");
    }
    // The plate is a simple non-convex torn polygon; its ear-clipped triangles
    // tile exactly its area.
    let mut area = 0.;
    for index in 0..outline.len() {
        let a = outline[index];
        let b = outline[(index + 1) % outline.len()];
        area += a.0 * b.1 - b.0 * a.1;
    }
    let area = area.abs() / 2.;
    assert!((area - 39754.96).abs() < 0.1, "{area}");
    let triangles = cutpaste::plate_triangles(390., 108.);
    assert_eq!(triangles.len(), outline.len() - 2);
    let covered: f32 = triangles
        .iter()
        .map(|triangle| {
            let [(ax, ay), (bx, by), (cx, cy)] = *triangle;
            ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)).abs() / 2.
        })
        .sum();
    assert!((covered - area).abs() < 0.1, "{covered} against {area}");
    for triangle in &triangles {
        let centre = (
            (triangle[0].0 + triangle[1].0 + triangle[2].0) / 3.,
            (triangle[0].1 + triangle[1].1 + triangle[2].1) / 3.,
        );
        assert!(
            cutpaste::inside_outline(centre, &outline),
            "{centre:?} is outside the plate"
        );
    }
    for point in [(200., 54.), (343., 75.), (50., 50.), (280., 30.)] {
        assert!(cutpaste::inside_outline(point, &outline), "{point:?}");
    }
    for point in [(2., 2.), (388., 106.), (197., 0.5)] {
        assert!(!cutpaste::inside_outline(point, &outline), "{point:?}");
    }
    // A subject crossing a convex plate triangle keeps only its inside part.
    let square = [(375., 98.), (390., 98.), (390., 108.), (375., 108.)];
    for triangle in &triangles {
        let kept = cutpaste::clip_convex(&square, triangle);
        assert!(kept.len() <= 4);
    }
    let clipped = cutpaste::clip_convex(&[], &triangles[0]);
    assert!(clipped.is_empty());
}

#[test]
fn the_volume_ink_row_pins_the_study_stops() {
    // The Atlas `volumeInk` row for k = 31 is `eeeada 141414 ffff34 ff4988
    // 48ffbf`, and `lum(#eeeada) > .32` makes `dark` false: the study is light.
    assert_eq!(cutpaste::STUDY_PAPER, 0xEEEADA);
    assert!(luminance(cutpaste::STUDY_PAPER) > 0.32);
    assert!(!cutpaste::study_is_dark());
    assert_eq!(cutpaste::STUDY_INK, 0x141414);
    assert_eq!(cutpaste::STUDY_A, 0xFFFF34);
    assert_eq!(cutpaste::STUDY_B, 0xFF4988);
    assert_eq!(cutpaste::STUDY_Y, 0x48FFBF);
    assert_eq!(cutpaste::PAPER_DYE_SHARE, 0.18);
    assert_eq!(cutpaste::INK_DYE_SHARE, 0.11);
    assert_eq!(cutpaste::SOFT_SHARE, 0.52);
    assert_eq!(cutpaste::A_SHARE, 0.14);
    assert_eq!(cutpaste::B_SHARE, 0.22);
    assert_eq!(cutpaste::Y_SHARE, 0.45);
    assert_eq!(cutpaste::MODE_STOCK_SHARE, 0.86);
    assert!(!cutpaste::THEME_NUDGE_LIST.contains(&31));
    assert_eq!(
        cutpaste::paper(0xED4816),
        palette::blend(cutpaste::STUDY_PAPER, 0xED4816, 0.18)
    );
    assert_eq!(cutpaste::paper(0xED4816), 0xEECDB7);
}

#[test]
fn the_folded_tab_keeps_zero_corners_and_the_mini_box() {
    let tab = cutpaste::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    // `t31` is in `.folio.mini:is(.t15,.t16,.t17,.t18,.t22,.t31,.t33)`, so the
    // folded tab keeps 0 px corners.
    assert_eq!(tab.corners_left, 0.);
    assert_eq!(tab.corners_right, 0.);
    assert_eq!(tab.corners_bottom_right, 0.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::CutPaste.metrics(Density::Tab), tab);
    let frame = cutpaste::Frame::tab(tab);
    let unit = 26. / 28.;
    assert!((frame.ux - unit).abs() < 1e-6);
    assert!((frame.uy - unit).abs() < 1e-6);
    assert_eq!(cutpaste::TAB_BOX, 28.);
    let rect = Rect::new(100., 20., 148., 32.);
    let mask = cutpaste::tab_box(rect, tab);
    assert_eq!(mask, Rect::new(108., 23., 26., 26.));
}

#[test]
fn the_grain_reproduces_the_atlas_park_miller_stream() {
    // Fixture 01's detail seed D = 3451880207.
    let detail = 3_451_880_207;
    let boxes = cutpaste::grain(detail);
    assert_eq!(boxes.len(), cutpaste::GRAINS);
    assert_eq!(cutpaste::GRAINS, 2400);
    // x, y, width, height in that order: four draws per box.
    let first = boxes[0];
    assert!((first.x - 268.7643).abs() < 1e-3, "{}", first.x);
    assert!((first.y - 39.3071).abs() < 1e-3, "{}", first.y);
    assert!((first.w - 1.5822).abs() < 1e-3, "{}", first.w);
    assert!((first.h - 0.7463).abs() < 1e-3, "{}", first.h);
    let last = boxes[boxes.len() - 1];
    assert!((last.x - 171.2169).abs() < 1e-3, "{}", last.x);
    assert!((last.y - 61.4783).abs() < 1e-3, "{}", last.y);
    assert!((last.w - 0.44).abs() < 1e-3, "{}", last.w);
    assert!((last.h - 0.4479).abs() < 1e-3, "{}", last.h);
    assert_eq!(cutpaste::grain(detail), boxes, "the stream is fixed");
    assert_ne!(cutpaste::grain(detail + 1)[0], first);
}

#[test]
fn the_slips_resume_the_stream_and_count_grapheme_clusters() {
    // Slips resume the same stream after the grain's 9600 draws: for the seven
    // cluster "TINYBOI", width = min(49, 306/7) = 43.7143.
    let detail = 3_451_880_207;
    let width = cutpaste::slip_width(7);
    assert!((width - 43.7143).abs() < 1e-4, "{width}");
    assert_eq!(cutpaste::slip_width(1), 49.);
    assert_eq!(cutpaste::slip_width(0), 0.);
    let found = cutpaste::slips(detail, 7);
    assert_eq!(found.len(), 7);
    let want = [
        (46.8571, 42.3473, 0.0412),
        (90.5714, 42.2836, -0.0135),
        (134.2857, 44.4128, 0.0736),
        (178., 41.8079, -0.0682),
        (221.7143, 42.9652, -0.0321),
        (265.4286, 44.5263, -0.1055),
        (309.1429, 44.264, -0.1173),
    ];
    for (slip, (x, y, offset)) in found.iter().zip(want.iter()) {
        assert!((slip.x - x).abs() < 1e-3, "{} against {x}", slip.x);
        assert!((slip.y - y).abs() < 1e-3, "{} against {y}", slip.y);
        assert!((slip.offset - offset).abs() < 1e-4, "{}", slip.offset);
        assert!(slip.y >= 39. && slip.y <= 45.);
        assert!(slip.offset.abs() <= 0.12 + 1e-6);
        assert!(slip.x >= 46. && slip.x <= 310.);
    }
    // Grapheme clusters, not code units, are the unit one slip carries.
    assert_eq!(cutpaste::clusters("TINYBOI").len(), 7);
    assert_eq!(cutpaste::clusters("e\u{301}s").len(), 2);
    assert_eq!(cutpaste::upper("tinyboi"), "TINYBOI");
}

#[test]
fn the_band_and_dots_pin_the_atlas_geometry() {
    assert_eq!(cutpaste::BAND_ORIGIN, (40., 40.));
    assert_eq!(cutpaste::BAND_ANGLE, -0.13);
    assert_eq!(
        cutpaste::BAND_BOX,
        (-50., -17., 400., 45.),
        "the band runs W + 10 units across"
    );
    let band = cutpaste::band_quad();
    let want = [
        (-11.7819, 29.6252),
        (384.8429, -22.2285),
        (390.6764, 22.3918),
        (-5.9483, 74.2454),
    ];
    for (got, expected) in band.iter().zip(want.iter()) {
        assert!(near(*got, *expected), "{got:?} against {expected:?}");
    }
    assert!(band[0].0 < 0. && band[3].0 < 0.);
    assert!(band[2].0 > 390.);
    // dots(-20, -17, W, 42, 3, .65, D+'4c') is 14 rows of 130.
    assert_eq!(cutpaste::DOT_ROWS, 14);
    assert_eq!(cutpaste::DOT_COLUMNS, 130);
    assert_eq!(cutpaste::DOTS, 1820);
    let dots = cutpaste::dots();
    assert_eq!(dots.len(), cutpaste::DOTS);
    assert!(near(dots[0], (17.965, 25.7361)), "{:?}", dots[0]);
    assert!(near(dots[1], (20.9397, 25.3472)), "{:?}", dots[1]);
    assert!(near(dots[dots.len() - 1], (408.2425, 14.0442)));
    for row in 0..cutpaste::DOT_ROWS {
        for column in 0..cutpaste::DOT_COLUMNS {
            let got = dots[row * cutpaste::DOT_COLUMNS + column];
            let shift = if row % 2 == 1 {
                cutpaste::DOT_STEP / 2.
            } else {
                0.
            };
            let local = (
                cutpaste::DOT_ORIGIN_X + column as f32 * cutpaste::DOT_STEP + shift,
                cutpaste::DOT_ORIGIN_Y + row as f32 * cutpaste::DOT_STEP,
            );
            assert!(near(got, cutpaste::band_point(local)));
        }
    }
}

#[test]
fn the_project_strip_pins_the_atlas_geometry() {
    // The project strip: at(108, 86, -.016, box(-91, -13, 188, 26)).
    assert_eq!(cutpaste::STRIP_ORIGIN, (108., 86.));
    assert_eq!(cutpaste::STRIP_ANGLE, -0.016);
    assert_eq!(cutpaste::STRIP_BOX, (-91., -13., 188., 26.));
    let strip = cutpaste::project_strip_quad();
    let want = [
        (16.8037, 74.4576),
        (204.7796, 71.4497),
        (205.1956, 97.4464),
        (17.2196, 100.4543),
    ];
    for (got, expected) in strip.iter().zip(want.iter()) {
        assert!(near(*got, *expected), "{got:?} against {expected:?}");
    }
    let outline = cutpaste::plate_outline(390., 108.);
    for corner in strip {
        assert!(
            cutpaste::inside_outline(corner, &outline),
            "{corner:?} left the torn plate"
        );
    }
}

#[test]
fn the_expanding_burst_pins_the_atlas_tables() {
    assert_eq!(cutpaste::BURST_CENTRE, (343., 75.));
    assert_eq!(cutpaste::BURST_OUTER, 34.);
    assert_eq!(cutpaste::BURST_INNER, [18., 22., 11., 15.]);
    assert_eq!(cutpaste::BURST_FLARE, [3, 5, 8, 4, 11]);
    assert_eq!(cutpaste::BURST_ROTATION, 0.37);
    for form in 0..5u8 {
        let points = cutpaste::expanding_burst(form, 0);
        assert_eq!(points.len(), cutpaste::BURST_FLARE[usize::from(form)] * 2);
        assert_eq!(points.len(), cutpaste::burst_vertices(form));
        for (index, &(x, y)) in points.iter().enumerate() {
            let radius = if index % 2 == 0 {
                cutpaste::BURST_OUTER
            } else {
                cutpaste::BURST_INNER[0]
            };
            let reach = ((x - 343.).powi(2) + (y - 75.).powi(2)).sqrt();
            assert!((reach - radius).abs() < 1e-3, "form {form}: {reach}");
        }
    }
    // Fixture 01: F = 1 (five points), C = 0 (inner 18, rotation 0).
    let fixture = cutpaste::expanding_burst(1, 0);
    assert!(near(fixture[0], (377., 75.)));
    assert!(near(fixture[1], (357.5623, 85.5801)));
    for (cut, inner) in cutpaste::BURST_INNER.iter().enumerate() {
        let cut = cut as u8;
        let points = cutpaste::expanding_burst(0, cut);
        let reach = ((points[1].0 - 343.).powi(2) + (points[1].1 - 75.).powi(2)).sqrt();
        assert!((reach - inner).abs() < 1e-3, "C = {cut}: {reach}");
        let angle = (points[1].1 - 75.).atan2(points[1].0 - 343.);
        let expected = std::f32::consts::PI / 3. + 0.37 * f32::from(cut);
        assert!((angle - expected).abs() < 1e-3, "C = {cut}: {angle}");
    }
    assert_eq!(
        cutpaste::expanding_burst(9, 9),
        cutpaste::expanding_burst(0, 0)
    );
}

#[test]
fn the_folded_tab_burst_pins_the_atlas_tables() {
    // The folded tab: 22-unit square turned .37·C − .2, inner [4, 7, 3, 6],
    // outer 11.
    assert_eq!(cutpaste::TAB_CENTRE, (14., 14.));
    assert_eq!(cutpaste::TAB_SQUARE, 22.);
    assert_eq!(cutpaste::TAB_INNER, [4., 7., 3., 6.]);
    assert_eq!(cutpaste::TAB_BURST_OUTER, 11.);
    assert_eq!(cutpaste::TAB_ANGLE_BASE, -0.2);
    assert_eq!(cutpaste::tab_angle(0), -0.2);
    assert!((cutpaste::tab_angle(3) - (0.37 * 3. - 0.2)).abs() < 1e-6);
    assert_eq!(cutpaste::tab_angle(9), cutpaste::tab_angle(0));
    let square = cutpaste::tab_square(0);
    let want = [
        (1.0339, 5.4046),
        (22.5954, 1.0339),
        (26.9661, 22.5954),
        (5.4046, 26.9661),
    ];
    for (got, expected) in square.iter().zip(want.iter()) {
        assert!(near(*got, *expected), "{got:?} against {expected:?}");
    }
    let burst = cutpaste::tab_burst(1, 0);
    assert_eq!(burst.len(), 10);
    assert!(near(burst[0], (24.7807, 11.8146)));
    assert!(near(burst[1], (17.6387, 15.6614)));
    for form in 0..5u8 {
        for cut in 0..4u8 {
            assert_eq!(
                cutpaste::tab_burst(form, cut).len(),
                cutpaste::BURST_FLARE[usize::from(form)] * 2
            );
        }
    }
}

#[test]
fn the_underline_flexes_at_two_radians_a_second() {
    assert_eq!(cutpaste::UNDERLINE_FROM, (216., 88.));
    assert_eq!(cutpaste::UNDERLINE_Y, 76.);
    assert_eq!(cutpaste::UNDERLINE_REST, 285.);
    assert_eq!(cutpaste::UNDERLINE_SWING, 11.);
    assert_eq!(cutpaste::UNDERLINE_RATE, 2.0);
    assert_eq!(cutpaste::UNDERLINE_STROKE, 6.);
    let period = std::f64::consts::TAU / cutpaste::UNDERLINE_RATE;
    assert_eq!(cutpaste::underline_x_at(0.), 285.);
    assert!((cutpaste::underline_x_at(period / 4.) - 296.).abs() < 1e-4);
    assert!((cutpaste::underline_x_at(3. * period / 4.) - 274.).abs() < 1e-4);
    assert!((cutpaste::underline_x_at(period) - 285.).abs() < 1e-3);
    assert!((cutpaste::underline_x_at(1. + period) - cutpaste::underline_x_at(1.)).abs() < 1e-3);
    for elapsed in [86_400. * 30., 1_000_003.] {
        let x = cutpaste::underline_x_at(elapsed);
        assert!((274. ..=296.).contains(&x), "{elapsed}: {x}");
    }
    assert_eq!(cutpaste::underline_x_elapsed(false, period / 4.), 285.);
    assert!((cutpaste::underline_x_elapsed(true, period / 4.) - 296.).abs() < 1e-4);
    assert_eq!(cutpaste::scene_underline_x(Density::Tab, true), 285.);
    assert_eq!(cutpaste::scene_underline_x(Density::Expanded, false), 285.);
    let points = cutpaste::underline_points(296.);
    assert_eq!(points, [(216., 88.), (296., 76.)]);
}

#[test]
fn cutpaste_is_style_thirty_two_and_pins_the_sibling_fallbacks() {
    // Treatment 32 is Cut & Paste; 29 and 30 are Gold Seam and Fair Isle, 26
    // stays Herbarium, 25 stays Phase Portrait, 36 is WindowShade, 37 and 38
    // keep Callsign and 39 is Tracker.
    // The issue's sibling list reads "26 → Cut & Paste", an off-by-one slip:
    // `Style::of(26)` is Herbarium, the sibling of 32 is 31 (not drawn by this
    // build yet).
    assert_eq!(Style::of(Treatment::new(32).unwrap()), Style::CutPaste);
    assert_eq!(Style::of(Treatment::new(29).unwrap()), Style::GoldSeam);
    assert_eq!(Style::of(Treatment::new(30).unwrap()), Style::FairIsle);
    assert_eq!(Style::of(Treatment::new(26).unwrap()), Style::Herbarium);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::new(27).unwrap()), Style::Breakwater);
    assert_eq!(Style::of(Treatment::new(28).unwrap()), Style::Bower);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(
        Style::of(Treatment::new(37).unwrap()),
        Style::NetworkNeighbor
    );
    assert_eq!(Style::of(Treatment::new(39).unwrap()), Style::Tracker);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
    assert_eq!(
        Style::CutPaste.metrics(Density::Expanded),
        cutpaste::EXPANDED
    );
    assert_eq!(Style::CutPaste.stub(), 0.);
    assert_eq!(Style::CutPaste.project_size(16.), 16.);
    assert_eq!(Style::CutPaste.project_size(TEXT_SIZE), TEXT_SIZE);
    assert_eq!(Style::CutPaste.lead(), cutpaste::TEXT_LEAD);
    assert_eq!(Style::CutPaste.trail(), cutpaste::TEXT_TRAIL);
    assert_eq!(Style::CutPaste.pad(), cutpaste::V_PAD);
    assert_eq!(measure::expanded_height(Style::CutPaste, 16.), 108.);
    assert_eq!(measure::expanded_height(Style::CutPaste, TEXT_SIZE), 108.);
}

#[test]
fn the_cutpaste_placements_pin_the_plate_the_host_band_and_art_box() {
    let identity = cutpaste_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 390.);
    assert_eq!(expanded.rect.height(), 108.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - cutpaste::TEXT_LEAD - cutpaste::TEXT_TRAIL;
    assert!((text_room - 306.).abs() < 0.01, "{text_room}");
    assert_eq!(expanded.mask, cutpaste::art_box(expanded.rect));
    assert_eq!(expanded.mask, expanded.rect);
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, cutpaste::tab_box(tab.rect, cutpaste::TAB));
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
fn the_project_and_host_fit_the_strip_and_the_host_band() {
    let identity = cutpaste_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.display.project.as_deref(), Some("agent-tubes"));
    let drawn = advance(
        Role::Project,
        expanded.display.project.as_deref().unwrap_or(""),
        Style::CutPaste.project_size(TEXT_SIZE),
    );
    assert!(drawn <= cutpaste::STRIP_TEXT_MAX + 1e-3, "{drawn}");
    // The project drops to the strip's 172 px maximum less the code's width and
    // a gap.
    let heading = cutpaste_identity("Sidebar rewrite and review");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(
        Role::Project,
        project,
        Style::CutPaste.project_size(TEXT_SIZE),
    );
    let code = text(&elided.display, Role::Code).expect("a code");
    let reserved = advance(Role::Code, &display::isolate(code), TEXT_SIZE) + cutpaste::EXPANDED.gap;
    assert!(
        drawn + reserved <= cutpaste::STRIP_TEXT_MAX + 1e-3,
        "{drawn} + {reserved}"
    );
    // The host is elided at the painted 45 / 16 scale to the 306 px band.
    let long = commit(
        FIRST,
        "agent-tubes",
        &"a-really-long-host-name".repeat(3),
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(cutpaste::TREATMENT).unwrap());
    let fitted = placed(&long, Density::Expanded);
    let host = text(&fitted.display, Role::Host).expect("a host");
    let drawn = advance(
        Role::Host,
        &display::isolate(host),
        cutpaste::host_size(TEXT_SIZE),
    );
    assert!(drawn <= cutpaste::HOST_MAX_WIDTH + 1e-3, "{drawn}");
    assert!(
        host.contains(spaceport_truncate::ELLIPSIS),
        "the long host is elided: {host:?}"
    );
    // At 200% text a wide CJK heading and host stay inside their rooms.
    let big = TEXT_SIZE * 2.;
    let wide_inputs = Inputs {
        advance: &wide_advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let cjk = cutpaste_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown.display.project.as_deref().expect("a project");
    let drawn = wide_advance(Role::Project, project, Style::CutPaste.project_size(big));
    assert!(drawn <= cutpaste::STRIP_TEXT_MAX + 1e-3, "{drawn}");
    assert_eq!(
        measure::expanded_height(Style::CutPaste, big),
        cutpaste::plate_height(big)
    );
}

#[test]
fn cutpaste_grows_its_plate_until_the_slip_cell_holds_the_host_at_two_hundred_percent_text() {
    let identity = cutpaste_identity("agent-tubes");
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
    let needed = cutpaste::CANVAS_HEIGHT * cutpaste::host_size(big) / cutpaste::SLIP_HEIGHT;
    assert!(needed > cutpaste::PLATE_HEIGHT, "{needed}");
    assert!(
        (placement.rect.height() - needed).abs() < 0.01,
        "{} against {needed}",
        placement.rect.height()
    );
    assert_eq!(placement.rect.width(), cutpaste::PLATE_WIDTH);
    assert_eq!(measure::expanded_height(Style::CutPaste, big), needed);
    // The stretched sheet keeps the strip and ordinal box on the plate.
    let frame = cutpaste::Frame::expanded(placement.rect);
    assert_eq!(frame.ux, 1.);
    assert!((frame.uy - needed / cutpaste::CANVAS_HEIGHT).abs() < 1e-6);
    assert!(frame.uy > 1.);
    let strip = cutpaste::STRIP_BOX.3 * frame.uy;
    assert!(
        strip >= cutpaste::DETAIL_SIZE + 2.,
        "the scaled strip holds the project line: {strip}"
    );
    let ordinal = cutpaste::ordinal_box(placement.rect);
    assert!(ordinal.top >= placement.rect.top && ordinal.bottom <= placement.rect.bottom);
    // The standard plate stays 108 and the folded tab grows with the body.
    assert_eq!(measure::expanded_height(Style::CutPaste, 16.), 108.);
    let tab = place(
        &identity,
        &Inputs {
            start: Density::Tab,
            ..inputs
        },
    )
    .expect("the tab still fits");
    assert!(tab.rect.height() > cutpaste::TAB.height);
}

#[test]
fn the_corner_band_covers_the_cutpaste_plate() {
    let style = Style::CutPaste;
    let plate = style.metrics(Density::Expanded);
    let band = measure::corner_band(1200., 0., plate);
    assert_eq!(band.width(), cutpaste::EXPANDED.width + measure::INSET);
    assert_eq!(band.height(), cutpaste::EXPANDED.height + measure::INSET);
    let anchored = Rect::new(
        band.right - measure::INSET - cutpaste::EXPANDED.width,
        0.,
        cutpaste::EXPANDED.width,
        cutpaste::EXPANDED.height,
    );
    assert_eq!(anchored.right, band.right - measure::INSET);
    let tall = measure::expanded_height(style, 24.);
    assert!(tall > cutpaste::EXPANDED.height, "{tall}");
    let mut grown = plate;
    grown.height = tall;
    let grown_band = measure::corner_band(1200., 0., grown);
    assert_eq!(grown_band.height(), tall + measure::INSET);
}

#[test]
fn cutpaste_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = cutpaste_identity("agent-tubes");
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
    let mut identity = identity;
    identity.label.tab = Some(7);
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(text(&expanded.display, Role::Ordinal), Some("#7"));
    assert_eq!(DYES[0], 0xED4816);
}
