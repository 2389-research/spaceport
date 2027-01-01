// ABOUTME: Pins Gridline (PRD §37): the 367 × 92 racing plate, its sheared panel, livery, stripe, ticks and folded grid.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::gridline;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
pub(super) const TEXT_SIZE: f32 = 12.;

/// Seven-tenths of a character's size a character, ignoring bidi isolates,
/// which carry no width in the model's advance.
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

/// One owner at treatment 12, with the owner's accepted slot and code.
pub(super) fn gridline_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(gridline::TREATMENT).unwrap())
}

/// The plate's material on the pale stock Gridline keeps in both themes (Atlas
/// `newInk` `k = 11`: forced pale).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(gridline::stock(wash, mode, field)), field, theme)
}

/// One plate's geometry as plain bits: the livery strokes, the bars, the
/// racing stripe's tracks, the ticks and (in the expanded plate) the slanted
/// number panel, or (in the folded tab) the racing panel and its open grid.
/// Two fixtures that drew the same design would answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    for index in gridline::livery(form) {
        values.push(index as u32);
        for (x, y) in gridline::livery_stroke(index) {
            values.extend([x.to_bits(), y.to_bits()]);
        }
    }
    for corners in gridline::bar_rects(form) {
        for (x, y) in corners {
            values.extend([x.to_bits(), y.to_bits()]);
        }
    }
    match density {
        Density::Expanded => {
            for (x, y) in gridline::number_panel(gridline::PLATE_WIDTH, gridline::PLATE_HEIGHT) {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            for track in gridline::stripe_tracks(cut) {
                for (x, y) in track {
                    values.extend([x.to_bits(), y.to_bits()]);
                }
            }
            for index in 0..gridline::TICKS {
                let (x, y, width, height) = gridline::tick_rect(index);
                values.extend([
                    x.to_bits(),
                    y.to_bits(),
                    width.to_bits(),
                    height.to_bits(),
                    u32::from(index == usize::from(form)),
                ]);
            }
        }
        Density::Tab => {
            for (x, y) in gridline::tab_panel() {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            for cell in gridline::tab_grid(form, cut) {
                for (x, y) in cell {
                    values.extend([x.to_bits(), y.to_bits()]);
                }
            }
        }
    }
    values
}

/// A numeral's shaped metrics at `size`: `per_char` of the size a character,
/// with an ascent of 0.8 and a descent of 0.2 of the size.
pub(super) fn numeral_metrics(text: &str, size: f32, per_char: f32) -> (f32, f32, f32) {
    (
        text.chars().count() as f32 * size * per_char,
        size * 0.8,
        size * 0.2,
    )
}

#[test]
fn the_gridline_sheet_fixture_is_row_one_at_treatment_twelve() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 12 prints P = 31240 (PRD §11 table, §37), so P = [3, 1, 2, 4,
    // 0] and R = 0 reads F = 3, C = 0, E = 3 with D = 3244371306 (PRD §37).
    let treatment = Treatment::new(12).unwrap();
    assert_eq!(permutation::permutation(treatment), [3, 1, 2, 4, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "31240");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 3_244_371_306,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    // F = 3 is five vertical bars and the 15 livery bits (strokes 0, 1, 2 and
    // 3), with C = 0's single racing-stripe track.
    assert_eq!(gridline::bars(inputs.form), 5);
    assert_eq!(gridline::livery_bits(inputs.form), 15);
    assert_eq!(gridline::livery(inputs.form), vec![0, 1, 2, 3]);
    assert_eq!(gridline::stripe_tracks(inputs.cut).len(), 1);
    // The pinned frame's ordinal: the tab's number padded to two digits at the
    // sheared anchor (55 − 0.23·72 + 10, 72) = (48.44, 72).
    assert_eq!(gridline::numeral(1), "01");
    let (anchor_x, anchor_y) = gridline::ordinal_anchor();
    assert!((anchor_x - 48.44).abs() < 1e-4, "{anchor_x}");
    assert_eq!(anchor_y, 72.);
    assert!((anchor_x - (55. - 0.23 * 72. + 10.)).abs() < 1e-4);
}

#[test]
fn the_gridline_plate_pins_the_367_by_92_plate() {
    let expanded = gridline::EXPANDED;
    assert_eq!(expanded.width, 367.);
    assert_eq!(expanded.height, 92.);
    assert_eq!((expanded.narrowest, expanded.widest), (367., 367.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 7.);
    assert_eq!(expanded.inset, gridline::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(gridline::V_PAD, 12.);
    assert_eq!(gridline::CANVAS_WIDTH, 380.);
    assert_eq!(gridline::CANVAS_HEIGHT, 108.);
    assert_eq!(gridline::PLATE_WIDTH, 367.);
    assert_eq!(gridline::PLATE_HEIGHT, 92.);
    // The Atlas draws the project `10.65cqw` on the 367 px plate (39.0855 px)
    // against the host `4.65cqw` (17.0655 px), 2.2903 times the body.
    assert_eq!(gridline::PROJECT_SCALE, 2.2903);
    assert!((gridline::PROJECT_SCALE - 10.65 / 4.65).abs() < 1e-3);
    let host: f32 = 367. * 0.0465;
    let project: f32 = 367. * 0.1065;
    assert!((host - 17.0655).abs() < 1e-3, "{host}");
    assert!((project - 39.0855).abs() < 1e-3, "{project}");
    assert!((gridline::PROJECT_SCALE - project / host).abs() < 1e-3);
}

#[test]
fn the_gridline_lead_and_trail_pin_the_room() {
    // The text column starts at 35% of the plate and keeps 12 px at its
    // trailing edge.
    assert!((gridline::TEXT_LEAD - 128.45).abs() < 1e-4);
    assert!((gridline::TEXT_LEAD - 367. * 0.35).abs() < 1e-4);
    assert_eq!(gridline::TEXT_TRAIL, 12.);
    assert!(
        (367. - gridline::TEXT_LEAD - gridline::TEXT_TRAIL - 226.55).abs() < 1e-3,
        "the room the words keep"
    );
}

#[test]
fn the_plate_cut_and_number_panel_pin_the_sheet() {
    // The plate's leading edge is cut 7% of its width, 25.69 px.
    assert_eq!(gridline::LEADING_CUT, 0.07);
    let outline = gridline::plate_outline(367., 92.);
    assert_eq!(outline.len(), 4);
    assert!((outline[0].0 - 25.69).abs() < 1e-4, "{}", outline[0].0);
    assert_eq!(outline[0].1, 0.);
    assert_eq!(outline[1], (367., 0.));
    assert_eq!(outline[2], (367., 92.));
    assert_eq!(outline[3], (0., 92.));
    // The slanted number panel: its leading edge on the plate's cut and its
    // trailing edge from the sheet's 106th unit at the top to its 77th at the
    // bottom.
    let panel = gridline::number_panel(367., 92.);
    let ux = 367. / 380.;
    assert!((panel[0].0 - 25.69).abs() < 1e-4);
    assert!((panel[1].0 - 106. * ux).abs() < 1e-3, "{}", panel[1].0);
    assert!((panel[2].0 - 77. * ux).abs() < 1e-3, "{}", panel[2].0);
    assert_eq!(panel[2].1, 92.);
    assert_eq!(panel[3], (0., 92.));
    assert_eq!(gridline::panel_left(0.), 25.);
    assert_eq!(gridline::panel_left(108.), 0.);
    assert_eq!(gridline::panel_right(0.), 106.);
    assert_eq!(gridline::panel_right(108.), 77.);
}

#[test]
fn the_racing_stripe_band_pins_the_lower_edge() {
    // The racing stripe's band: 10 sheet units from y 98 to the canvas bottom,
    // 8.5185 px on the 92 px plate, leaving 83.4815 px above it.
    assert_eq!(gridline::STRIPE_TOP, 98.);
    assert_eq!(gridline::STRIPE_BAND, 10.);
    assert!((gridline::stripe_height(92.) - 8.5185).abs() < 1e-4);
    assert!((gridline::stripe_height(92.) - 10. * 92. / 108.).abs() < 1e-4);
    assert!((gridline::title_height(92.) - 83.4815).abs() < 1e-4);
    assert!(
        (gridline::stripe_height(92.) + gridline::title_height(92.) - 92.).abs() < 1e-4,
        "the stripe and the title area fill the plate"
    );
}

#[test]
fn gridline_is_style_twelve_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 12 is Gridline, and the treatments this test names beside it
    // are their own: 11 is Ex Libris, 10 is Waterfall, 13 is Truss, 14 is Rose
    // Window, 15 is Cassette, 16 is Primary, 20 is Afterimage, 22 is Flyback,
    // 23 is Contact Sheet, 24 is Patchbay, and 17–19 and 21 are not drawn yet.
    assert_eq!(Style::of(Treatment::new(12).unwrap()), Style::Gridline);
    assert_eq!(Style::of(Treatment::new(11).unwrap()), Style::ExLibris);
    assert_eq!(Style::of(Treatment::new(10).unwrap()), Style::Waterfall);
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(17).unwrap()), Style::International);
    assert_eq!(Style::of(Treatment::new(20).unwrap()), Style::Afterimage);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(
        Style::Gridline.metrics(Density::Expanded),
        gridline::EXPANDED
    );
    assert_eq!(Style::Gridline.stub(), 0.);
    assert_eq!(Style::Gridline.project_size(16.), 16. * 2.2903);
    assert_eq!(Style::Gridline.lead(), gridline::TEXT_LEAD);
    assert_eq!(Style::Gridline.trail(), gridline::TEXT_TRAIL);
    assert_eq!(Style::Gridline.pad(), gridline::V_PAD);
}

#[test]
fn the_folded_tab_keeps_the_grid_box_and_scale() {
    let tab = gridline::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Gridline.metrics(Density::Tab), gridline::TAB);
    // The sheet's 26 × 26 mini canvas fills the 26 px art box, so one mini
    // unit is one logical pixel.
    let frame = gridline::Frame::tab(tab);
    assert_eq!(frame.ux, 1.);
    assert_eq!(frame.uy, 1.);
    assert_eq!(gridline::TAB_BOX, 26.);
    // The shear of the mini canvas is −0.19 with a +4 translation: the racing
    // panel's corners are (5, 0), (26, 0), (21.25, 25) and (0.25, 25) in the
    // 26-unit box.
    assert_eq!(gridline::TAB_SHEAR, -0.19);
    assert_eq!(gridline::TAB_SHIFT, 4.);
    let panel = gridline::tab_panel();
    assert_eq!(panel[0], (5., 0.));
    assert!((panel[1].0 - 26.).abs() < 1e-4 && panel[1].1 == 0.);
    assert!((panel[2].0 - 21.25).abs() < 1e-4 && panel[2].1 == 25.);
    assert!((panel[3].0 - 0.25).abs() < 1e-4 && panel[3].1 == 25.);
}

#[test]
fn the_folded_grid_stays_inside_the_twenty_six_px_box() {
    // The racing panel itself fills the box's edges: (5, 0) to (0.25, 25).
    for (x, y) in gridline::tab_panel() {
        assert!((0. ..=26.).contains(&x), "{x}");
        assert!((0. ..=26.).contains(&y), "{y}");
    }
    // The open grid of the folded tab stays inside the 26 × 26 box for every
    // form and cut.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let cells = gridline::tab_grid(form, cut);
            assert_eq!(cells.len(), gridline::bars(form) * (1 + usize::from(cut)));
            for cell in cells {
                for (x, y) in cell {
                    assert!((0. ..=26.).contains(&x), "form {form} cut {cut}: {x}");
                    assert!((0. ..=26.).contains(&y), "form {form} cut {cut}: {y}");
                }
            }
        }
    }
}

#[test]
fn the_folded_tab_draws_the_bars_by_tracks_open_grid() {
    // Form 3 is five bars; cut 0 is one row of the 22-unit band. Each cell is
    // 60% of a 4-unit pitch wide and 20.2 units tall, sheared by −0.19.
    let cells = gridline::tab_grid(3, 0);
    assert_eq!(cells.len(), 5);
    let pitch = gridline::TAB_GRID_PITCH / 5.;
    assert_eq!(pitch, 4.);
    for (j, cell) in cells.iter().enumerate() {
        let (x, y) = cell[0];
        let want_x = 2. + j as f32 * pitch;
        let want_y = 2.;
        assert!((x - (want_x - 0.19 * want_y + 4.)).abs() < 1e-4, "{j}: {x}");
        assert_eq!(y, want_y);
        let (right, bottom) = cell[2];
        assert!(
            (right - (want_x + pitch * 0.6 - 0.19 * 22.2 + 4.)).abs() < 1e-4,
            "{j}: {right}"
        );
        assert!((bottom - (2. + 22. - 1.8)).abs() < 1e-4, "{j}: {bottom}");
    }
    // Cut 1 splits the band into two rows with the wider 3.5-unit gap; cut 0
    // and cut 2 use the 1.8-unit gap.
    let two = gridline::tab_grid(0, 1);
    assert_eq!(two.len(), 2);
    let row = gridline::TAB_GRID_SPAN / 2.;
    assert!((two[0][2].1 - (2. + row - gridline::TAB_GRID_GAP_TWO)).abs() < 1e-4);
    assert!((two[1][0].1 - (2. + row)).abs() < 1e-4);
    let three = gridline::tab_grid(0, 2);
    assert_eq!(three.len(), 3);
    let row = gridline::TAB_GRID_SPAN / 3.;
    assert!((three[0][2].1 - (2. + row - gridline::TAB_GRID_GAP)).abs() < 1e-4);
}

#[test]
fn the_livery_bits_and_bars_pin_the_five_forms() {
    // The sheet's bar counts and livery bits, verbatim from PRD §37.
    assert_eq!(gridline::BARS, [1, 3, 2, 5, 4]);
    assert_eq!(gridline::LIVERY_BITS, [1, 5, 7, 15, 21]);
    assert_eq!(gridline::livery(0), vec![0]);
    assert_eq!(gridline::livery(1), vec![0, 2]);
    assert_eq!(gridline::livery(2), vec![0, 1, 2]);
    assert_eq!(gridline::livery(3), vec![0, 1, 2, 3]);
    assert_eq!(gridline::livery(4), vec![0, 2, 4]);
    // Past the sheet's five forms the first is read; past its four cuts the
    // first is read.
    assert_eq!(gridline::clamped_form(5), 0);
    assert_eq!(gridline::bars(5), 1);
    assert_eq!(gridline::clamped_cut(4), 0);
    assert_eq!(gridline::stripe_tracks(4).len(), 1);
}

#[test]
fn the_livery_strokes_and_their_inks_pin_the_sheet() {
    // Every livery stroke is 5 units wide at the top, its bottom 28 units left,
    // and stays inside the 380 × 108 canvas.
    for index in 0..gridline::LIVERY_STROKES {
        let stroke = gridline::livery_stroke(index);
        let top = stroke[0];
        assert_eq!(top.1, 0.);
        assert!((top.0 - (112. + index as f32 * 7.)).abs() < 1e-4);
        assert!((stroke[1].0 - (top.0 + 5.)).abs() < 1e-4);
        assert_eq!(stroke[2].1, 108.);
        assert!((stroke[2].0 - (top.0 + 5. - 28.)).abs() < 1e-4);
        assert!((stroke[3].0 - (top.0 - 28.)).abs() < 1e-4);
        for (x, y) in stroke {
            assert!((0. ..=380.).contains(&x), "{index}: {x}");
            assert!((0. ..=108.).contains(&y), "{index}: {y}");
        }
    }
    // The second stroke is the hot one: the reading's second ink, the rest the
    // reading's dye.
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(gridline::LIVERY_HOT, 1);
    assert_eq!(gridline::livery_ink(1, reading), reading.contour);
    for index in [0, 2, 3, 4] {
        assert_eq!(gridline::livery_ink(index, reading), reading.mark);
    }
}

#[test]
fn equal_cuts_and_forms_are_different_plates() {
    // Equal cuts with different forms draw different livery and bars, and equal
    // forms with different cuts draw different stripes.
    for cut in 0..4u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 5, "C = {cut} repeats a plate");
        let folded: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Tab))
            .collect();
        assert_eq!(folded.len(), 5, "folded C = {cut} repeats a grid");
    }
    for form in 0..5u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
            .map(|cut| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 4, "F = {form} repeats a stripe");
        let folded: std::collections::BTreeSet<Vec<u32>> =
            (0..4u8).map(|cut| shape(form, cut, Density::Tab)).collect();
        assert_eq!(folded.len(), 4, "folded F = {form} repeats a stripe");
    }
}

#[test]
fn the_number_panel_shear_and_bars_pin_the_plate() {
    assert_eq!(gridline::ORDINAL_SHEAR, -0.23);
    assert_eq!(gridline::ORDINAL_SHIFT, 10.);
    assert_eq!(gridline::ORDINAL_AT, (55., 72.));
    assert_eq!(gridline::ORDINAL_SHEET_SIZE, 67.);
    // The shear maps (x, y) to (x − 0.23·y + 10, y).
    assert_eq!(
        gridline::shear_point(22., 80., gridline::ORDINAL_SHEAR, gridline::ORDINAL_SHIFT),
        (13.6, 80.)
    );
    assert_eq!(
        gridline::shear_point(22., 95., gridline::ORDINAL_SHEAR, gridline::ORDINAL_SHIFT),
        (10.15, 95.)
    );
    let (sheared_x, sheared_y) =
        gridline::shear_point(55., 72., gridline::ORDINAL_SHEAR, gridline::ORDINAL_SHIFT);
    assert!((sheared_x - 48.44).abs() < 1e-4, "{sheared_x}");
    assert_eq!(sheared_y, 72.);
    // The vertical bars: 8 × 15 at y 80 from x 22 on a 12-unit pitch, each
    // sheared with the ordinal. Form 3 is five bars.
    let bars = gridline::bar_rects(3);
    assert_eq!(bars.len(), 5);
    for (j, bar) in bars.iter().enumerate() {
        let x = 22. + j as f32 * 12.;
        let top = 80. * -0.23 + 10.;
        assert!((bar[0].0 - (x + top)).abs() < 1e-4, "{j}: {:?}", bar[0]);
        assert_eq!(bar[0].1, 80.);
        assert!((bar[1].0 - (x + 8. + top)).abs() < 1e-4);
        assert_eq!(bar[2].1, 95.);
        assert!((bar[3].0 - (x + 95. * -0.23 + 10.)).abs() < 1e-4);
        for (bx, by) in bar {
            assert!(*bx >= gridline::panel_left(*by), "{j}: {bx}");
            assert!(*bx <= gridline::panel_right(*by), "{j}: {bx}");
            assert!((0. ..=108.).contains(by));
        }
        // Each bar's top edge is above its bottom edge, sheared left.
        assert!(bar[0].0 > bar[3].0);
    }
}

/// Asserts the numeral's upright box at `scale` lies inside the sheared panel.
fn check_numeral_box(text: &str, width: f32, ascent: f32, descent: f32, scale: f32) {
    let (ux, uy) = (367. / 380., 92. / 108.);
    for (x, y) in gridline::numeral_box(width, ascent, descent, scale, ux, uy) {
        assert!(
            x >= gridline::panel_left(y) - 1e-3,
            "{text}: left {x} against {}",
            gridline::panel_left(y)
        );
        assert!(
            x <= gridline::panel_right(y) + 1e-3,
            "{text}: right {x} against {}",
            gridline::panel_right(y)
        );
        assert!((0. ..=108.).contains(&y), "{text}: {y}");
    }
}

#[test]
fn the_numeral_fits_the_sheared_panel() {
    // The numeral's natural size is the sheet's 67 units on the 92 px plate,
    // 57.0741 px.
    let size = gridline::numeral_size(92. / 108.);
    assert!((size - 57.0741).abs() < 1e-3, "{size}");
    assert!(
        (gridline::numeral_size(92. / 108.) - 67. * 92. / 108.).abs() < 1e-4,
        "the numeral's natural size is the sheet's 67 units"
    );
    let (ux, uy) = (367. / 380., 92. / 108.);
    // With a 0.6 em digit at the natural size, with a wide one-em digit, and
    // for a longer tab number, the fitted upright box stays inside the sheared
    // panel.
    for (text, per_char) in [("01", 0.6), ("01", 1.0), ("12345", 0.6)] {
        let (width, ascent, descent) = numeral_metrics(text, size, per_char);
        let scale = gridline::numeral_fit(width, ascent, descent, ux, uy);
        assert!(scale > 0. && scale <= 1., "{text}: {scale}");
        let fitted = size * scale;
        assert!(fitted >= gridline::MIN_NUMERAL_SIZE, "{text}: {fitted}");
        check_numeral_box(text, width, ascent, descent, scale);
    }
    // A wide glyph shrinks the numeral rather than clipping it (AX-02).
    let (width, ascent, descent) = numeral_metrics("01", size, 0.6);
    let narrow = gridline::numeral_fit(width, ascent, descent, ux, uy);
    let (wide, _, _) = numeral_metrics("01", size, 1.0);
    let wide_scale = gridline::numeral_fit(wide, ascent, descent, ux, uy);
    assert!(wide_scale < narrow, "{wide_scale} against {narrow}");
    check_numeral_box("01", wide, ascent, descent, wide_scale);
    // A twenty-digit number fits under the minimum numeral size, so the panel
    // prints no numeral and the label's ordinal carries the number (AX-02).
    let long = "12345678901234567890";
    let (width, ascent, descent) = numeral_metrics(long, size, 0.6);
    let scale = gridline::numeral_fit(width, ascent, descent, ux, uy);
    assert!(
        size * scale < gridline::MIN_NUMERAL_SIZE,
        "{}",
        size * scale
    );
}

#[test]
fn the_slanted_lines_and_livery_stay_visible_at_one_times() {
    let (ux, uy) = (367. / 380., 92. / 108.);
    // The plate outline is stroked at one logical pixel.
    assert_eq!(gridline::BORDER, 1.);
    // Every livery stroke is 5 sheet units wide (4.83 px across on the plate)
    // and its bottom edge sits 28 sheet units (27.04 px) left of its top.
    let stroke = gridline::livery_stroke(0);
    let width = (stroke[1].0 - stroke[0].0) * ux;
    assert!((width - 4.83).abs() < 0.01, "{width}");
    assert!(width >= 3.);
    let slant = (stroke[0].0 - stroke[3].0) * ux;
    assert!((slant - 28. * ux).abs() < 0.01, "{slant}");
    assert!(slant > 25.);
    // Each bar is 8 units wide (7.73 px across) and sheared 3.33 px left across
    // its 15-unit height.
    let bar = gridline::bar_rects(0)[0];
    let bar_width = (bar[1].0 - bar[0].0) * ux;
    assert!((bar_width - 8. * ux).abs() < 0.01, "{bar_width}");
    let bar_slant = (bar[0].0 - bar[3].0) * ux;
    assert!((bar_slant - 0.23 * 15. * ux).abs() < 0.01, "{bar_slant}");
    assert!(bar_slant > 3.);
    // The racing stripe's tracks are at least one logical pixel tall and its
    // 1.3-unit gaps stay visible across all four cuts.
    let track = gridline::stripe_tracks(0)[0];
    let height = (track[2].1 - track[0].1) * uy;
    assert!((height - (10. - 1.3) * uy).abs() < 0.01, "{height}");
    assert!(height >= 1.);
    let gap = gridline::STRIPE_GAP * uy;
    assert!((gap - 1.1074).abs() < 0.01, "{gap}");
    assert!(gap >= 1.);
    for cut in 0..4u8 {
        for track in gridline::stripe_tracks(cut) {
            let tall = (track[2].1 - track[0].1) * uy;
            assert!(tall >= 1., "cut {cut}: {tall}");
        }
    }
    // The slanted number panel's trailing edge moves 28.01 px left across the
    // plate; the folded panel and grid carry the −0.19 shear.
    let panel = gridline::number_panel(367., 92.);
    let slant = panel[1].0 - panel[2].0;
    assert!((slant - 29. * ux).abs() < 0.01, "{slant}");
    assert!(slant > 25.);
    let folded = gridline::tab_panel();
    let tab_slant = folded[1].0 - folded[2].0;
    assert!((tab_slant - 0.19 * 25.).abs() < 0.01, "{tab_slant}");
    assert!(tab_slant > 4.);
    let cell = gridline::tab_grid(3, 0)[0];
    let cell_slant = cell[0].0 - cell[3].0;
    assert!((cell_slant - 0.19 * (cell[2].1 - cell[0].1)).abs() < 1e-3);
    assert!(cell_slant > 3.);
}

#[test]
fn the_racing_stripe_splits_into_one_plus_c_tracks() {
    for cut in 0..4u8 {
        let tracks = gridline::stripe_tracks(cut);
        assert_eq!(tracks.len(), 1 + usize::from(cut));
        let height = 10. / tracks.len() as f32;
        for (q, track) in tracks.iter().enumerate() {
            let top = 98. + q as f32 * height;
            assert_eq!(track[0], (104., top));
            assert_eq!(track[1], (380., top));
            assert!((track[2].1 - (top + height - 1.3)).abs() < 1e-4);
            assert_eq!(track[3].0, 104.);
            assert_eq!(track[0].0, 104.);
            assert_eq!(track[1].0, 380.);
            for (x, y) in track {
                assert!((0. ..=380.).contains(x), "cut {cut}: {x}");
                assert!((98. ..=108.).contains(y), "cut {cut}: {y}");
            }
        }
        // The last track keeps the 1.3-unit gap above the canvas bottom.
        let last = tracks.last().expect("a track");
        assert!((108. - last[2].1 - 1.3).abs() < 1e-4);
    }
}

#[test]
fn the_ticks_pin_the_five_position_marks() {
    assert_eq!(gridline::TICKS, 5);
    for index in 0..gridline::TICKS {
        let (x, y, width, height) = gridline::tick_rect(index);
        assert_eq!(x, 310. + 9. * index as f32);
        assert_eq!((y, width, height), (98., 5., 10.));
        assert!(x + width <= gridline::CANVAS_WIDTH);
    }
    // The F-th tick is the Atlas's white; the other four take the dark ink.
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(gridline::TICK_WHITE, 0xffffff);
    for form in 0..5u8 {
        for index in 0..gridline::TICKS {
            let ink = gridline::tick(index, form, reading);
            if index == usize::from(form) {
                assert_eq!(ink, gridline::TICK_WHITE, "form {form} tick {index}");
            } else {
                assert_eq!(ink, gridline::deep(reading), "form {form} tick {index}");
            }
        }
    }
}

#[test]
fn the_gridline_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = gridline_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 367.);
    assert_eq!(expanded.rect.height(), 92.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - gridline::TEXT_LEAD - gridline::TEXT_TRAIL;
    assert!((text_room - 226.55).abs() < 0.01, "{text_room}");
    // The mask is the whole plate: the treatment draws its own cut outline.
    assert_eq!(expanded.mask, gridline::art_box(expanded.rect));
    assert_eq!(expanded.mask, expanded.rect);
    // The folded tab keeps the 26 px grid box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, gridline::tab_box(tab.rect, gridline::TAB));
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
fn the_project_is_fitted_to_the_room_the_lead_leaves() {
    let identity = gridline_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - gridline::TEXT_LEAD - gridline::TEXT_TRAIL;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the room the lead leaves"
    );
    // A longer heading is elided in the middle, whole graphemes kept, and never
    // crosses the trailing margin.
    let heading = gridline_identity("Sidebar rewrite");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(
        advance(Role::Project, project, gridline::PROJECT_SCALE * TEXT_SIZE) <= text_room + 1e-3
    );
    let long = gridline_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(Role::Project, project, gridline::PROJECT_SCALE * TEXT_SIZE);
    assert!(drawn <= text_room + 1e-3, "{drawn} px past {text_room} px");
    // At 200% text the heading stays inside the grown plate's room too, even in
    // the widest face: a one-em CJK run is elided to the same room.
    let big = TEXT_SIZE * 2.;
    let wide_inputs = Inputs {
        advance: &wide_advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let cjk = gridline_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, gridline::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    // The grown plate keeps its words above the racing stripe: the model's
    // content fits the title area with its padding.
    let content = measure::body_height(gridline::PROJECT_SCALE * big)
        + measure::body_height(big)
        + gridline::EXPANDED.gap;
    let title = gridline::title_height(grown.rect.height());
    assert!(
        title >= content + 2. * gridline::V_PAD - 1e-3,
        "the title {title} is under {}",
        content + 2. * gridline::V_PAD
    );
    assert!(grown.rect.height() > gridline::EXPANDED.height);
}

#[test]
fn gridline_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = gridline_identity("Sidebar rewrite");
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
