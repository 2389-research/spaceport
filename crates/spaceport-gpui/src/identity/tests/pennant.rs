// ABOUTME: Pins Pennant (PRD §31): the notched plate, the flag cloth, its charge and division, and the sheen.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::pennant;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, commit};
use measure::{Inputs, Rect, place, visible_text};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::contrast::ratio;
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

/// One owner at treatment 06, with the owner's accepted slot and code.
fn pennant_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ")).at_treatment(Treatment::new(6).unwrap())
}

/// The plate's material on the theme's own field, as Callsign reads it.
fn reading_of(dye: u8, mode: ColorMode, theme: &Theme) -> Reading {
    let field = Field::of(crate::caption::dark(theme));
    let wash = Wash::of(dye, mode, field, Tint::Theme, theme.primary()).expect("a dye");
    Reading::of(Some(wash), field, theme)
}

/// The bounding box of a shape, in the sheet's canvas.
fn bounds(points: &[(f32, f32)]) -> (f32, f32, f32, f32) {
    let left = points.iter().map(|p| p.0).fold(f32::MAX, f32::min);
    let right = points.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let top = points.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let bottom = points.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    (left, top, right, bottom)
}

/// Whether `points` stays inside the plate's notched shape in the sheet's
/// canvas, every vertex on the quiet side of the notch.
fn on_plate(points: &[(f32, f32)]) -> bool {
    points
        .iter()
        .all(|&(x, y)| pennant::inside_plate(x, y, pennant::CANVAS_WIDTH, pennant::CANVAS_HEIGHT))
}

/// Whether `(x, y)` is inside the closed polygon `points`, by ray casting.
fn inside_polygon(points: &[(f32, f32)], (x, y): (f32, f32)) -> bool {
    let mut inside = false;
    for (index, &(x0, y0)) in points.iter().enumerate() {
        let (x1, y1) = points[(index + 1) % points.len()];
        if (y0 > y) != (y1 > y) && x < (x1 - x0) * (y - y0) / (y1 - y0) + x0 {
            inside = !inside;
        }
    }
    inside
}

/// Whether every point along every edge of `points` is inside the notched
/// plate: a vertex check alone misses an edge that crosses the cut.
fn edges_inside(points: &[(f32, f32)]) -> bool {
    points.iter().enumerate().all(|(index, &from)| {
        let to = points[(index + 1) % points.len()];
        (0..=16).all(|step| {
            let t = step as f32 / 16.;
            pennant::inside_plate(
                from.0 + (to.0 - from.0) * t,
                from.1 + (to.1 - from.1) * t,
                pennant::CANVAS_WIDTH,
                pennant::CANVAS_HEIGHT,
            )
        })
    })
}

#[test]
fn the_pennant_sheet_fixture_is_row_one_at_treatment_six() {
    let fixture = &fixtures::FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 06 prints P = 14320 (PRD §11 table, §31), so P = [1, 4, 3, 2,
    // 0] and R = 0 reads F = 1, C = 0, E = 1 with D = 1071942042 (PRD §31).
    let treatment = Treatment::new(6).unwrap();
    assert_eq!(permutation::permutation(treatment), [1, 4, 3, 2, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "14320");
    let inputs = permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 1_071_942_042,
            dye: 0,
            form: 1,
            index: 1,
        }
    );
}

#[test]
fn the_pennant_plate_pins_the_340_by_89_notched_plate() {
    let expanded = pennant::EXPANDED;
    assert_eq!(expanded.width, 340.);
    assert_eq!(expanded.height, 89.);
    assert_eq!(expanded.narrowest, 340.);
    assert_eq!(expanded.widest, 340.);
    // The sheet's plate is square-cornered; the flag tail is a notch in the
    // left edge, drawn from the plate's own outline (see `plate_points`).
    assert_eq!(expanded.corners_left, 0.);
    assert_eq!(expanded.corners_right, 0.);
    assert_eq!(expanded.corners_bottom_right, 0.);
    assert_eq!(expanded.gap, 6.);
    assert_eq!(expanded.inset, pennant::TEXT_LEAD);
    assert_eq!(pennant::TEXT_LEAD, 115.6);
    assert_eq!(pennant::TEXT_TRAIL, 12.);
    assert_eq!(pennant::V_PAD, 12.);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(pennant::CANVAS_WIDTH, 380.);
    assert_eq!(pennant::CANVAS_HEIGHT, 108.);
    assert_eq!(pennant::PLATE_WIDTH, 340.);
    assert_eq!(pennant::PLATE_HEIGHT, 89.);
    assert_eq!(pennant::PROJECT_SCALE, 2.0173);
}

#[test]
fn pennant_is_style_six_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 06 is Pennant, and the treatments this test names beside it
    // are their own.
    assert_eq!(Style::of(Treatment::new(6).unwrap()), Style::Pennant);
    assert_eq!(Style::of(Treatment::new(5).unwrap()), Style::Silk);
    assert_eq!(Style::Pennant.metrics(Density::Expanded), pennant::EXPANDED);
    assert_eq!(Style::Pennant.stub(), 0.);
    assert_eq!(Style::Pennant.project_size(16.), 16. * 2.0173);
    assert_eq!(Style::Pennant.lead(), pennant::TEXT_LEAD);
    assert_eq!(Style::Pennant.trail(), pennant::TEXT_TRAIL);
    assert_eq!(Style::Pennant.pad(), pennant::V_PAD);
}

#[test]
fn the_folded_tab_keeps_the_sheet_corners_and_the_twenty_six_px_flag_box() {
    let tab = pennant::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 8.));
    assert_eq!(Style::Pennant.metrics(Density::Tab), pennant::TAB);
    // The sheet scales the flag field alone to 26 px: the 26 × 26 mini canvas
    // with the same .246 / .24 scale.
    let frame = pennant::Frame::tab(tab);
    assert_eq!(frame.ux, 0.246);
    assert_eq!(frame.uy, 0.24);
    let (x, y) = frame.point(pennant::FIELD_WIDTH, pennant::FIELD_HEIGHT);
    assert!((x - 27.306).abs() < 0.01, "{x}");
    assert!((y - 25.92).abs() < 0.01, "{y}");
    assert!((pennant::TAB_SCALE_X - 0.246).abs() < 1e-6);
    assert!((pennant::TAB_SCALE_Y - 0.24).abs() < 1e-6);
}

#[test]
fn the_field_lands_on_the_plate_frame_where_the_sheet_stretches_it() {
    // The sheet's 380 × 108 canvas is stretched over the 340 × 89 plate: one
    // sheet unit across is 340/380 px and one down is 89/108.
    let area = Rect::new(0., 0., 340., 89.);
    let frame = pennant::Frame::expanded(area);
    assert!((frame.ux - 340. / 380.).abs() < 1e-6);
    assert!((frame.uy - 89. / 108.).abs() < 1e-6);
    let (x, y) = frame.point(pennant::FIELD_WIDTH, pennant::FIELD_HEIGHT);
    assert!((x - 99.32).abs() < 0.01, "{x}");
    assert!((y - 89.0).abs() < 0.01, "{y}");
    let (seam, _) = frame.point(pennant::SEAM_LEFT, 0.);
    assert!((seam - 93.05).abs() < 0.02, "{seam}");
    let (strip, _) = frame.point(
        pennant::SEAM_LEFT + pennant::SEAM_WIDTH + pennant::STRIP_WIDTH,
        0.,
    );
    assert!((strip - 102.89).abs() < 0.02, "{strip}");
    // The text column starts 12.7 px beyond the strip.
    assert!((pennant::TEXT_LEAD - strip - 12.7).abs() < 0.05);
    // A plate grown for larger text keeps the sheet's vertical scale, so the
    // flag does not stretch with it.
    let tall = pennant::Frame::expanded(Rect::new(0., 0., 340., 120.));
    assert!((tall.uy - 89. / 108.).abs() < 1e-6);
}

#[test]
fn the_flag_pieces_pin_the_cloth_the_checks_the_seam_and_the_strip() {
    let pieces = pennant::pieces(1, 0);
    // Fixture 01: the cloth first, then the 4 × 4 checks of F = 1, the dark
    // seam and the second-ink strip; C = 0 adds no division.
    let cloth = pieces.first().expect("the cloth leads");
    assert_eq!(cloth.wear, pennant::Wear::Cloth);
    let (left, top, right, bottom) = bounds(&cloth.points);
    assert!(left >= 0., "{left}");
    assert_eq!(top, 0.);
    assert_eq!(bottom, 108.);
    // The seam closes the cloth at 111 sheet units.
    assert!((right - pennant::FIELD_WIDTH).abs() < 1e-3, "{right}");
    let checks: Vec<&pennant::Piece> = pieces
        .iter()
        .filter(|piece| piece.wear == pennant::Wear::Light)
        .collect();
    // Eight checks, and the two the flag tail cuts are drawn as two pieces
    // each: the plate's outline splits what crosses it.
    assert!(checks.len() >= 8, "a 4 × 4 board has eight light checks");
    assert_eq!(pennant::charge(1).len(), 8);
    let strip = pieces.last().expect("the strip closes");
    assert_eq!(strip.wear, pennant::Wear::Second);
    let (strip_left, _, strip_right, _) = bounds(&strip.points);
    assert!((strip_left - 111.).abs() < 1e-3, "{strip_left}");
    assert!((strip_right - 115.).abs() < 1e-3, "{strip_right}");
    let seams: Vec<&pennant::Piece> = pieces
        .iter()
        .filter(|piece| piece.wear == pennant::Wear::Deep)
        .collect();
    assert_eq!(seams.len(), 1, "C = 0 draws only the seam in the dark ink");
    let (seam_left, _, seam_right, _) = bounds(&seams[0].points);
    assert!((seam_left - pennant::SEAM_LEFT).abs() < 1e-3, "{seam_left}");
    assert!(
        (seam_right - pennant::FIELD_WIDTH).abs() < 1e-3,
        "{seam_right}"
    );
    // Cut to the plate's notched shape, every piece stays inside it — every
    // vertex and every point along every edge, not the vertices alone.
    for piece in &pennant::pieces(1, 0) {
        let parts =
            pennant::cut_plate(&piece.points, pennant::CANVAS_WIDTH, pennant::CANVAS_HEIGHT);
        assert!(!parts.is_empty(), "{piece:?}");
        for part in &parts {
            assert!(on_plate(part), "{part:?}");
            assert!(edges_inside(part), "{part:?} crosses the notch");
        }
    }
}

#[test]
fn each_form_selects_its_own_charge() {
    // F = 0: the chevron with its eye.
    let chevron = pennant::charge(0);
    assert_eq!(chevron.len(), 2);
    assert_eq!(chevron[0].0, pennant::Wear::Light);
    assert_eq!(chevron[0].1, pennant::CHEVRON.to_vec());
    assert_eq!(chevron[1].0, pennant::Wear::Deep);
    // F = 1: the eight light checks.
    assert_eq!(pennant::charge(1).len(), 8);
    assert!(
        pennant::charge(1)
            .iter()
            .all(|(wear, _)| *wear == pennant::Wear::Light)
    );
    // F = 2: the roundel, its dark disk and the dye eye.
    let roundel = pennant::charge(2);
    assert_eq!(roundel.len(), 3);
    assert_eq!(roundel[0].0, pennant::Wear::Light);
    assert_eq!(roundel[1].0, pennant::Wear::Deep);
    assert_eq!(roundel[2].0, pennant::Wear::Cloth);
    // F = 3: the four horizontal stripes, 12 units tall on a 28-unit pitch.
    let stripes = pennant::charge(3);
    assert_eq!(stripes.len(), 4);
    for (row, (_, points)) in stripes.iter().enumerate() {
        let (left, top, right, bottom) = bounds(points);
        assert_eq!(left, 0.);
        assert_eq!(right, pennant::STRIPE_SPAN);
        assert!((top - row as f32 * pennant::STRIPE_PITCH).abs() < 1e-4);
        assert!((bottom - top - pennant::STRIPE_HEIGHT).abs() < 1e-4);
    }
    // F = 4: the five-point star, ten points alternating outer and inner.
    let star = pennant::charge(4);
    assert_eq!(star.len(), 1);
    assert_eq!(star[0].1.len(), 10);
    // Past the sheet's five forms the first is read.
    assert_eq!(pennant::clamped_form(5), 0);
    assert_eq!(pennant::charge(5), pennant::charge(0));
}

#[test]
fn each_cut_selects_its_own_division() {
    assert!(pennant::division(0).is_empty());
    // C = 1: the 24-unit hoist.
    let hoist = pennant::division(1);
    assert_eq!(hoist.len(), 1);
    let (left, top, right, bottom) = bounds(&hoist[0].1);
    assert_eq!((left, top), (0., 0.));
    assert_eq!(right, pennant::HOIST);
    assert_eq!(bottom, pennant::FIELD_HEIGHT);
    // C = 2: two 17-unit horizontal borders, top and bottom.
    let borders = pennant::division(2);
    assert_eq!(borders.len(), 2);
    assert_eq!(
        bounds(&borders[0].1),
        (0., 0., pennant::SEAM_LEFT, pennant::BORDER_BAND)
    );
    assert_eq!(
        bounds(&borders[1].1),
        (
            0.,
            pennant::FIELD_HEIGHT - pennant::BORDER_BAND,
            pennant::SEAM_LEFT,
            pennant::FIELD_HEIGHT
        )
    );
    // C = 3: the diagonal sash.
    assert_eq!(pennant::division(3)[0].1, pennant::SASH.to_vec());
    // Past the sheet's four cuts the first is read.
    assert_eq!(pennant::clamped_cut(4), 0);
    assert!(pennant::division(4).is_empty());
}

#[test]
fn the_cut_keeps_the_notch_out_of_every_shape_it_cuts() {
    // The bug the reviewers caught: a clip that interpolates across the notch's
    // kink painted the removed flag tail. No cut piece may cover a point in
    // the notch, and the cloth past it must be covered.
    let cloth = pennant::pieces(1, 0)
        .into_iter()
        .next()
        .expect("the cloth leads")
        .points;
    let parts = pennant::cut_plate(&cloth, pennant::CANVAS_WIDTH, pennant::CANVAS_HEIGHT);
    let covered = |point: (f32, f32)| parts.iter().any(|part| inside_polygon(part, point));
    for notch in [
        (0.5, 54.),
        (4., 54.),
        (9.5, 54.),
        (18.5, 54.),
        (2., 30.),
        (1., 80.),
    ] {
        assert!(!covered(notch), "the notch at {notch:?} was painted");
    }
    assert!(covered((20., 54.)), "the cloth past the notch went missing");
    assert!(covered((30., 0.)), "the cloth's top row went missing");
    assert!(covered((30., 100.)), "the cloth's bottom rows went missing");
    // A plate grown for larger text cuts against its own taller notch: at its
    // mid height the notch is 5% of the width, and the flag's cloth (which
    // keeps the sheet's 89 px height) still stops inside it.
    let tall = pennant::cut_plate(&cloth, 340., 133.);
    assert!(!tall.iter().any(|part| inside_polygon(part, (3., 66.5))));
    assert!(tall.iter().any(|part| inside_polygon(part, (20., 66.5))));
}

#[test]
fn the_plate_outline_has_the_flag_tail_cut_into_its_left_edge() {
    // The sheet's own 380 x 108 canvas, and a plate grown for larger text: the
    // notch is 5% of the width, deepest at that plate's mid height.
    let plate = pennant::plate_outline(380., 108.);
    assert_eq!(plate.len(), 5);
    assert_eq!(plate[4], (19., 54.));
    let grown = pennant::plate_outline(340., 133.);
    assert_eq!(grown.len(), 5);
    assert!((grown[4].0 - 17.).abs() < 1e-4);
    assert!((grown[4].1 - 66.5).abs() < 1e-4);
    assert_eq!(grown[2], (340., 133.));
    // Twenty sheet units in are on the plate at every height; four are not,
    // at mid height.
    assert!(pennant::inside_plate(20., 0., 380., 108.));
    assert!(pennant::inside_plate(20., 54., 380., 108.));
    assert!(!pennant::inside_plate(4., 54., 380., 108.));
    // The tail is deepest at mid height and reaches zero at the edges.
    assert!(pennant::inside_plate(1., 0., 380., 108.));
    assert!(pennant::inside_plate(1., 108., 380., 108.));
    assert!(!pennant::inside_plate(-1., 0., 380., 108.));
    assert!(!pennant::inside_plate(4., 54., 380., 108.));
    assert!(!pennant::inside_plate(30., 109., 380., 108.));
    assert!(!pennant::inside_plate(381., 54., 380., 108.));
}

#[test]
fn the_sheen_crosses_the_cloth_only_and_stands_at_phase_zero_without_motion() {
    let sheen = pennant::sheen(0.);
    assert_eq!(sheen.len(), pennant::SHEEN_BANDS);
    // The sheet's gradient runs x 12..96 over the cloth, never past the seam.
    assert_eq!(sheen[0].x0, pennant::SHEEN_LEFT);
    assert_eq!(sheen.last().expect("bands").x1, pennant::SHEEN_RIGHT);
    const { assert!(pennant::SHEEN_RIGHT <= pennant::SEAM_LEFT) };
    // At phase zero `0.5 + 0.25 sin(phase)` is half-way, so the brightest band
    // sits at the run's middle.
    let brightest = sheen.iter().max_by_key(|band| band.alpha).expect("a band");
    let middle = (brightest.x0 + brightest.x1) / 2.;
    assert!((middle - 54.).abs() <= 3.1, "{middle}");
    // The run's ends are almost invisible (`#0001` and `#0002` in the sheet);
    // each band is sampled at its own middle, so the edge bands read a little
    // above one.
    assert!(sheen.first().expect("bands").alpha <= 8);
    assert!(sheen.last().expect("bands").alpha <= 8);
    assert!(brightest.alpha >= 60, "{}", brightest.alpha);
    // At a quarter turn the brightest stop is three quarters along the run.
    let quarter = pennant::sheen(std::f32::consts::FRAC_PI_2);
    let brightest = quarter
        .iter()
        .max_by_key(|band| band.alpha)
        .expect("a band");
    let middle = (brightest.x0 + brightest.x1) / 2.;
    assert!((middle - 75.).abs() <= 3.1, "{middle}");
    // The phase advances at 1.55 rad/s and freezes at zero when the plate may
    // not move.
    assert_eq!(pennant::phase_at(0.), 0.);
    assert!((pennant::phase_at(1.) - pennant::SHEEN_RATE).abs() < 1e-5);
    assert!(
        (0. ..std::f32::consts::TAU).contains(&pennant::phase_at(1000.)),
        "the phase wraps into one turn"
    );
    assert_eq!(pennant::phase(false), 0.);
}

#[test]
fn the_pennant_inks_are_the_dyes_own_mixes_and_the_second_ink() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, &theme);
    assert_eq!(pennant::ink(pennant::Wear::Cloth, reading), reading.mark);
    assert_eq!(
        pennant::ink(pennant::Wear::Light, reading),
        palette::blend(reading.mark, 0xffffff, pennant::CLOTH_LIGHT)
    );
    assert_eq!(
        pennant::ink(pennant::Wear::Deep, reading),
        palette::blend(reading.mark, 0x000000, pennant::CLOTH_DEEP)
    );
    assert_eq!(
        pennant::ink(pennant::Wear::Second, reading),
        reading.contour
    );
    assert_eq!(pennant::CLOTH_LIGHT, 0.77);
    assert_eq!(pennant::CLOTH_DEEP, 0.68);
    // The cloth and its two inks stay distinct on every dye, in both themes
    // and every colour mode, and the cloth itself holds the graphic contrast
    // floor over the plate it is drawn on (AX-02).
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
    for theme in themes {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for dye in 0..20u8 {
                let reading = reading_of(dye, mode, &theme);
                let label = format!("{mode:?} dye {dye}");
                let cloth = pennant::ink(pennant::Wear::Cloth, reading);
                let light = pennant::ink(pennant::Wear::Light, reading);
                let deep = pennant::ink(pennant::Wear::Deep, reading);
                assert_ne!(light, deep, "{label}: the two cloth inks are one");
                assert_ne!(light, cloth, "{label}: the pale ink is the dye");
                assert_ne!(deep, cloth, "{label}: the dark ink is the dye");
                assert!(
                    ratio(cloth, reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{label}: the cloth on the plate is {:.2}:1",
                    ratio(cloth, reading.ground)
                );
                // The pale ink is lighter than the dye and the dark ink darker:
                // luminance order, not just difference.
                let luma = |colour: u32| -> f32 {
                    let channel = |shift: u32| ((colour >> shift) & 255) as f32 / 255.;
                    channel(16) + channel(8) + channel(0)
                };
                assert!(
                    luma(light) > luma(cloth) && luma(deep) < luma(cloth),
                    "{label}: cloth {cloth:06x}, light {light:06x}, deep {deep:06x}"
                );
            }
        }
    }
}

#[test]
fn the_pennant_placements_pin_the_plate_the_lead_and_the_flag_box() {
    let identity = pennant_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 340.);
    assert_eq!(expanded.rect.height(), 89.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    // The words have 212.4 px beside the 115.6 px lead and the 12 px trail.
    assert!(
        (expanded.rect.width() - pennant::TEXT_LEAD - pennant::TEXT_TRAIL - 212.4).abs() < 0.05
    );
    // The mask is the plate's own canvas, inside its 1 px border.
    assert_eq!(expanded.mask, pennant::flag_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + 1.);
    assert_eq!(expanded.mask.top, expanded.rect.top + 1.);
    assert_eq!((expanded.mask.width(), expanded.mask.height()), (338., 87.));
    // The folded tab keeps the 26 px flag box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    // The tab's 8 px inset on both sides makes it grow slightly above 32 px
    // for its 12 px text, as Sprite's does.
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, pennant::tab_flag_box(tab.rect, pennant::TAB));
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
fn pennant_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = pennant_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(
        roles(&expanded.display),
        vec![Role::Host, Role::Ordinal, Role::Code]
    );
    assert_eq!(text(&expanded.display, Role::Host), Some("tinyboi"));
    assert_eq!(text(&expanded.display, Role::Code), Some("KJ"));
    assert_eq!(expanded.display.stub, None);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.display.stub, None);
}

#[test]
fn twenty_fixtures_draw_twenty_distinct_pennants() {
    let treatment = Treatment::new(6).unwrap();
    let mut shapes = std::collections::BTreeSet::new();
    let mut flags = std::collections::BTreeSet::new();
    let mut inks = std::collections::BTreeSet::new();
    let theme = Theme::builtin("Default").expect("the default theme");
    for (index, fixture) in fixtures::FIXTURES.iter().enumerate() {
        let inputs =
            permutation::Inputs::of(fixtures::SCOPE, fixture.id, treatment, expected(index));
        shapes.insert((inputs.form, inputs.cut));
        let drawn = pennant::pieces(inputs.form, inputs.cut);
        let signature: Vec<u32> = drawn
            .iter()
            .flat_map(|piece| {
                let mut points = vec![piece.wear as u32];
                for (x, y) in &piece.points {
                    points.push(x.to_bits());
                    points.push(y.to_bits());
                }
                points
            })
            .collect();
        flags.insert(signature);
        let reading = reading_of(fixture.dye, ColorMode::Full, &theme);
        inks.insert((
            pennant::ink(pennant::Wear::Cloth, reading),
            pennant::ink(pennant::Wear::Light, reading),
            pennant::ink(pennant::Wear::Deep, reading),
        ));
    }
    assert_eq!(shapes.len(), 20, "the fixtures repeat an (F, C) pair");
    assert_eq!(flags.len(), 20, "the fixtures repeat a flag");
    assert_eq!(inks.len(), 20, "the fixtures repeat a dye");
}

#[test]
fn the_pennant_art_stays_on_the_physical_left_under_rtl() {
    let identity = pennant_identity("Sidebar rewrite");
    let ltr = placed(&identity, Density::Expanded);
    let rtl_inputs = Inputs {
        rtl: true,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let rtl = place(&identity, &rtl_inputs).expect("fits");
    // The flag canvas is the whole plate inside its border: its left edge is
    // the plate's left edge in both directions (PRD §31: never mirror the
    // flag with the locale).
    assert_eq!(ltr.mask.left, ltr.rect.left + 1.);
    assert_eq!(rtl.mask.left, rtl.rect.left + 1.);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask.left, tab.rect.left + pennant::TAB.inset);
}

#[test]
fn pennant_grows_its_plate_at_two_hundred_percent_text() {
    let identity = pennant_identity("Sidebar rewrite");
    let small = placed(&identity, Density::Expanded);
    let inputs = Inputs {
        text_size: TEXT_SIZE * 2.,
        ..room(Rect::new(0., 0., 1200., 720.), Density::Expanded)
    };
    let big = place(&identity, &inputs).expect("the plate fits a 1200 × 720 pane at 200% text");
    assert_eq!(big.rect.width(), 340.);
    assert!(big.rect.height() >= 89.);
    // A plate that grew keeps the sheet's flag and its own text lead.
    assert_eq!(big.mask, pennant::flag_box(big.rect));
    assert_eq!(big.rect.left, small.rect.left);
}

#[test]
fn an_empty_workspace_keeps_the_pennant_plate_and_words_with_no_flag() {
    // A full workspace answers no slot: the plate and its words stay, and the
    // flag's scene has no form to draw.
    let treatment = Treatment::new(6).unwrap();
    let mut identity = pennant_identity("Sidebar rewrite");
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
    assert_eq!(placed.rect.width(), 340.);
    assert_eq!(placed.rect.height(), 89.);
    // The canvas is still measured; only its flag goes.
    assert_eq!(placed.mask, pennant::flag_box(placed.rect));
    let words = visible_text(&placed);
    assert!(words.contains("tinyboi"), "{words:?}");
    assert!(words.contains("#1"), "{words:?}");
}
