// ABOUTME: Pins Rose Window (PRD §39): the 370 × 111 stained-glass plate, its sectors, facets, lead lines, bosses and folded rosette.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
use super::*;

use crate::identity::rosewindow;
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

/// One owner at treatment 14, with the owner's accepted slot and code.
pub(super) fn rosewindow_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(rosewindow::TREATMENT).unwrap())
}

/// The plate's material on the deep field Rose Window keeps in either theme
/// (PRD §39; the Atlas `newInk` `dark` for `k = 13` holds in both).
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Deep;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(wash), field, theme)
}

/// One plate's geometry as plain bits: the disc's centre and radius, every
/// sector's main and outer facets, the spoke star, the boss and its opening or
/// ring, and in the folded tab the wider spoke star, the petal silhouette's
/// parity and the redrawn hub. Two fixtures that drew the same rosette would
/// answer the same shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    let mut values = Vec::new();
    values.extend([
        rosewindow::CENTRE.0.to_bits(),
        rosewindow::CENTRE.1.to_bits(),
        rosewindow::DISC_RADIUS.to_bits(),
    ]);
    for index in 0..rosewindow::sectors(form) {
        for half in 0..2 {
            for (x, y) in rosewindow::main_facet(form, index, half) {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            for (x, y) in rosewindow::outer_facet(form, index, half) {
                values.extend([x.to_bits(), y.to_bits()]);
            }
        }
    }
    for (x, y) in rosewindow::spoke_star(form) {
        values.extend([x.to_bits(), y.to_bits()]);
    }
    values.push(rosewindow::boss_radius(cut).to_bits());
    values.push(u32::from(rosewindow::has_opening(cut)));
    values.push(u32::from(rosewindow::has_ring(cut)));
    if density == Density::Tab {
        for (x, y) in rosewindow::tab_spoke_star(form) {
            values.extend([x.to_bits(), y.to_bits()]);
        }
        for (x, y) in rosewindow::petal_silhouette(form) {
            values.extend([x.to_bits(), y.to_bits()]);
        }
        values.push(u32::from(rosewindow::silhouette_filled(cut)));
        match rosewindow::tab_hub(cut) {
            rosewindow::TabHub::None => values.push(0),
            rosewindow::TabHub::Small { radius, stroke } => {
                values.extend([1, radius.to_bits(), stroke.to_bits()])
            }
            rosewindow::TabHub::Broad {
                radius,
                stroke,
                opening,
            } => values.extend([2, radius.to_bits(), stroke.to_bits(), opening.to_bits()]),
            rosewindow::TabHub::Band { radius, stroke } => {
                values.extend([3, radius.to_bits(), stroke.to_bits()])
            }
        }
    }
    values
}

#[test]
fn the_rosewindow_sheet_fixture_is_row_one_at_treatment_fourteen() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 14 prints P = 42310 (PRD §11 table, §39), so P = [4, 2, 3, 1,
    // 0] and R = 0 reads F = 4, C = 0, E = 4 with D = 2663065186 (PRD §39).
    let treatment = Treatment::new(14).unwrap();
    assert_eq!(permutation::permutation(treatment), [4, 2, 3, 1, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "42310");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 2_663_065_186,
            dye: 0,
            form: 4,
            index: 4,
        }
    );
    // F = 4 is six sectors, and C = 0 the 4-unit boss.
    assert_eq!(rosewindow::sectors(inputs.form), 6);
    assert_eq!(rosewindow::boss_radius(inputs.cut), 4.);
    assert!(!rosewindow::has_opening(inputs.cut));
    assert!(!rosewindow::has_ring(inputs.cut));
    assert_eq!(rosewindow::turn_at(0.), 0.);
}

#[test]
fn the_rosewindow_plate_pins_the_370_by_111_plate() {
    let expanded = rosewindow::EXPANDED;
    assert_eq!(expanded.width, 370.);
    assert_eq!(expanded.height, 111.);
    assert_eq!((expanded.narrowest, expanded.widest), (370., 370.));
    // The Atlas `.t13:not(.mini)` border-radius `56px 5px 5px 56px`: a 56 px
    // leading pill and 5 px trailing corners.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (56., 5., 5.)
    );
    assert_eq!(expanded.gap, 10.);
    assert_eq!(expanded.inset, rosewindow::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(rosewindow::V_PAD, 12.);
    assert_eq!(rosewindow::CANVAS_WIDTH, 380.);
    assert_eq!(rosewindow::CANVAS_HEIGHT, 108.);
    assert_eq!(rosewindow::PLATE_WIDTH, 370.);
    assert_eq!(rosewindow::PLATE_HEIGHT, 111.);
    // The Atlas draws the project `8.4cqw` on the 370 px plate (31.08 px)
    // against the host `4.3cqw` (15.91 px), 1.9535 times the body.
    assert_eq!(rosewindow::PROJECT_SCALE, 1.9535);
    assert!((rosewindow::PROJECT_SCALE - 8.4 / 4.3).abs() < 1e-3);
    let host: f32 = 370. * 0.043;
    let project: f32 = 370. * 0.084;
    assert!((host - 15.91).abs() < 1e-3, "{host}");
    assert!((project - 31.08).abs() < 1e-3, "{project}");
    assert!((rosewindow::PROJECT_SCALE - project / host).abs() < 1e-3);
}

#[test]
fn the_rosewindow_lead_and_trail_pin_the_room() {
    // The text column starts at 33% of the plate and keeps 12 px at its
    // trailing edge: 370 − 122.1 − 12 = 235.9 px.
    assert!((rosewindow::TEXT_LEAD - 122.1).abs() < 1e-4);
    assert!((rosewindow::TEXT_LEAD - 370. * 0.33).abs() < 1e-4);
    assert_eq!(rosewindow::TEXT_TRAIL, 12.);
    let room = 370. - rosewindow::TEXT_LEAD - rosewindow::TEXT_TRAIL;
    assert!((room - 235.9).abs() < 1e-3, "{room}");
    assert_eq!(rosewindow::TEXT_TRAIL, rosewindow::V_PAD);
}

#[test]
fn the_folded_tab_centers_the_rosette_in_the_26_px_box() {
    let tab = rosewindow::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::RoseWindow.metrics(Density::Tab), rosewindow::TAB);
    assert_eq!(rosewindow::TAB_BOX, 26.);
    // The Atlas draws the mini canvas `scale(.24, .24); translate(-5, 0)` in
    // its 26 × 26 box: one sheet unit is 0.24 logical pixels, the −5 shift
    // lands scaled, and the disc about (57, 54) lands at (12.48, 12.96) with
    // radius 12 inside the 26 px box.
    assert_eq!(rosewindow::MINI_UNIT, 0.24);
    assert_eq!(rosewindow::MINI_SHIFT, (-5., 0.));
    let frame = rosewindow::Frame::tab(tab);
    assert!((frame.ux - 0.24).abs() < 1e-6);
    assert!((frame.uy - 0.24).abs() < 1e-6);
    assert!((frame.x + 5. * 0.24).abs() < 1e-6);
    assert_eq!(frame.y, 0.);
    let (cx, cy) = frame.point(rosewindow::CENTRE.0, rosewindow::CENTRE.1);
    assert!((cx - 12.48).abs() < 1e-4, "{cx}");
    assert!((cy - 12.96).abs() < 1e-4, "{cy}");
    let radius = rosewindow::DISC_RADIUS * frame.ux;
    assert!((radius - 12.).abs() < 1e-4, "{radius}");
    // The whole disc stays inside the 26 px art box.
    assert!(cx - radius >= 0., "{}", cx - radius);
    assert!(cy - radius >= 0., "{}", cy - radius);
    assert!(cx + radius <= 26., "{}", cx + radius);
    assert!(cy + radius <= 26., "{}", cy + radius);
    // At a grown marking box the mapping scales with it.
    let grown = rosewindow::Frame::tab(display::Metrics { mark: 32., ..tab });
    assert!((grown.ux - 0.24 * 32. / 26.).abs() < 1e-6);
}

#[test]
fn the_sector_table_pins_the_five_forms_and_the_turn() {
    // The sheet's sector counts, verbatim from PRD §39: F sets [5, 8, 4, 13, 6].
    assert_eq!(rosewindow::SECTORS, [5, 8, 4, 13, 6]);
    assert_eq!(rosewindow::MAX_SECTORS, 13);
    assert_eq!(rosewindow::SECTOR_TURN, 0.2);
    for form in 0..5u8 {
        assert_eq!(
            rosewindow::sectors(form),
            rosewindow::SECTORS[usize::from(form)]
        );
    }
    // Past the sheet's five forms the first is read.
    assert_eq!(rosewindow::clamped_form(5), 0);
    assert_eq!(rosewindow::sectors(5), 5);
    assert_eq!(rosewindow::sectors(9), 5);
    // The Atlas `z = j·τ/n + F·0.2`: the sectors turn with F and step by τ/n.
    for form in 0..5u8 {
        let n = rosewindow::sectors(form) as f32;
        let first = rosewindow::sector_angle(form, 0);
        assert!((first - f32::from(form) * 0.2).abs() < 1e-5, "form {form}");
        for index in 0..rosewindow::sectors(form) {
            let angle = rosewindow::sector_angle(form, index);
            assert!(
                (angle - (first + index as f32 * std::f32::consts::TAU / n)).abs() < 1e-4,
                "form {form} sector {index}"
            );
            let mid = rosewindow::mid_angle(form, index, 0);
            let above = rosewindow::mid_angle(form, index, 1);
            assert!((mid - (angle - std::f32::consts::PI / n)).abs() < 1e-4);
            assert!((above - (angle + std::f32::consts::PI / n)).abs() < 1e-4);
        }
    }
    // The sheet's worked examples: fixture 03 is F = 3 with C = 2 (thirteen
    // sectors, the hollow boss) and fixture 05 is F = 1 with C = 3 (eight
    // sectors, the outer band).
    let treatment = Treatment::new(rosewindow::TREATMENT).unwrap();
    let three = permutation::Inputs::of(
        SCOPE,
        FIXTURES[FIRST + 2].id,
        treatment,
        expected(FIRST + 2),
    );
    assert_eq!((three.form, three.cut), (3, 2));
    assert_eq!(rosewindow::sectors(three.form), 13);
    assert!(rosewindow::has_opening(three.cut));
    let five = permutation::Inputs::of(
        SCOPE,
        FIXTURES[FIRST + 4].id,
        treatment,
        expected(FIRST + 4),
    );
    assert_eq!((five.form, five.cut), (1, 3));
    assert_eq!(rosewindow::sectors(five.form), 8);
    assert!(rosewindow::has_ring(five.cut));
}

/// The distance of a sheet point from the rosette's centre.
pub(super) fn radius((x, y): (f32, f32)) -> f32 {
    (x - rosewindow::CENTRE.0).hypot(y - rosewindow::CENTRE.1)
}

#[test]
fn the_disc_and_facets_pin_the_rosette_geometry() {
    // The disc: centre (57, 54), radius 50, rimmed at 1.2 (PRD §39).
    assert_eq!(rosewindow::CENTRE, (57., 54.));
    assert_eq!(rosewindow::DISC_RADIUS, 50.);
    assert_eq!(rosewindow::DISC_STROKE, 1.2);
    assert_eq!(rosewindow::INNER_RADIUS, 8.);
    assert_eq!(rosewindow::MID_RADIUS, 29.);
    assert_eq!(rosewindow::OUTER_RADIUS, 47.);
    assert_eq!(rosewindow::RADIAL_RADIUS, 24.);
    assert_eq!(rosewindow::FACET_STROKE, 1.45);
    assert_eq!(rosewindow::OUTER_STROKE, 1.1);
    // The pinned fixture 01: F = 4 is six sectors turned 0.8 radians.
    let form = 4u8;
    assert_eq!(rosewindow::sectors(form), 6);
    let angle = rosewindow::sector_angle(form, 0);
    assert!((angle - 0.8).abs() < 1e-5, "{angle}");
    // The first sector's lower half: the main facet carries the inner tip at
    // radius 8 on z, the mid peak at radius 29 on the mid angle, the outer tip
    // at radius 47 on z and the collinear radial point at radius 24.
    let mid = rosewindow::mid_angle(form, 0, 0);
    let main = rosewindow::main_facet(form, 0, 0);
    assert!((radius(main[0]) - 8.).abs() < 1e-3);
    assert!((radius(main[1]) - 29.).abs() < 1e-3);
    assert!((radius(main[2]) - 47.).abs() < 1e-3);
    assert!((radius(main[3]) - 24.).abs() < 1e-3);
    assert!((main[0].0 - (57. + angle.cos() * 8.)).abs() < 1e-3);
    assert!((main[1].0 - (57. + mid.cos() * 29.)).abs() < 1e-3);
    // The radial point lies on the edge from the inner to the outer tip.
    let t = (24. - 8.) / (47. - 8.);
    let edge = (
        main[0].0 + (main[2].0 - main[0].0) * t,
        main[0].1 + (main[2].1 - main[0].1) * t,
    );
    assert!((main[3].0 - edge.0).abs() < 1e-3 && (main[3].1 - edge.1).abs() < 1e-3);
    // The outer facet: radii 29, 47 and 47.
    let outer = rosewindow::outer_facet(form, 0, 0);
    assert!((radius(outer[0]) - 29.).abs() < 1e-3);
    assert!((radius(outer[1]) - 47.).abs() < 1e-3);
    assert!((radius(outer[2]) - 47.).abs() < 1e-3);
    // Every facet of every form stays inside the 50-unit disc.
    for point in facets_of_all_forms() {
        assert!(
            radius(point) <= rosewindow::DISC_RADIUS,
            "{point:?} left the disc"
        );
    }
}

/// Every main and outer facet point of all five forms, in draw order.
pub(super) fn facets_of_all_forms() -> Vec<(f32, f32)> {
    let mut points = Vec::new();
    for form in 0..5u8 {
        for index in 0..rosewindow::sectors(form) {
            for half in 0..2 {
                points.extend(rosewindow::main_facet(form, index, half));
                points.extend(rosewindow::outer_facet(form, index, half));
            }
        }
    }
    points
}

#[test]
fn the_spoke_star_pins_its_alternating_radii() {
    // The spoke star: 2n points alternating radius 21 and 10 from angle zero.
    assert_eq!(rosewindow::SPOKES_INNER, 10.);
    assert_eq!(rosewindow::SPOKES_OUTER, 21.);
    assert_eq!(rosewindow::SPOKES_STROKE, 1.4);
    let form = 4u8;
    let n = rosewindow::sectors(form);
    let star = rosewindow::spoke_star(form);
    assert_eq!(star.len(), 2 * n);
    for (step, &point) in star.iter().enumerate() {
        let want = if step % 2 == 0 { 21. } else { 10. };
        assert!((radius(point) - want).abs() < 1e-3, "step {step}");
        let turn = step as f32 * std::f32::consts::PI / n as f32;
        assert!((point.0 - (57. + turn.cos() * want)).abs() < 1e-3);
        assert!((point.1 - (54. + turn.sin() * want)).abs() < 1e-3);
    }
    // The folded tab's spoke star reaches radius 28.
    assert_eq!(rosewindow::SPOKES_OUTER_TAB, 28.);
    let tab_star = rosewindow::tab_spoke_star(form);
    assert_eq!(tab_star.len(), 2 * n);
    assert!((radius(tab_star[0]) - 28.).abs() < 1e-3);
    assert!((radius(tab_star[1]) - 10.).abs() < 1e-3);
}

#[test]
fn the_bosses_pin_the_four_cuts() {
    // C selects the boss from [4, 14, 17, 6]; the third has a 9-unit opening
    // and the fourth a ring of radius 41 (PRD §39).
    assert_eq!(rosewindow::BOSS_RADII, [4., 14., 17., 6.]);
    for cut in 0..4u8 {
        assert_eq!(
            rosewindow::boss_radius(cut),
            rosewindow::BOSS_RADII[usize::from(cut)]
        );
    }
    assert_eq!(rosewindow::HOLLOW_RADIUS, 9.);
    assert_eq!(rosewindow::BAND_RADIUS, 41.);
    assert_eq!(rosewindow::BAND_STROKE, 6.);
    assert!(!rosewindow::has_opening(0) && !rosewindow::has_opening(1));
    assert!(rosewindow::has_opening(2));
    assert!(!rosewindow::has_opening(3));
    assert!(!rosewindow::has_ring(0) && !rosewindow::has_ring(1));
    assert!(!rosewindow::has_ring(2));
    assert!(rosewindow::has_ring(3));
    // The ring clears the disc: 41 + 6/2 = 44 < 50.
    let reach = rosewindow::BAND_RADIUS + rosewindow::BAND_STROKE / 2.;
    assert!(reach < rosewindow::DISC_RADIUS, "{reach}");
    // Past the sheet's four cuts the first is read.
    assert_eq!(rosewindow::clamped_cut(4), 0);
    assert_eq!(rosewindow::boss_radius(5), 4.);
    assert!(!rosewindow::has_opening(4));
    assert!(!rosewindow::has_ring(4));
    // The circle polygons sample 64 points about the centre.
    let disc = rosewindow::circle(rosewindow::DISC_RADIUS);
    assert_eq!(disc.len(), rosewindow::CIRCLE_SAMPLES);
    for (x, y) in &disc {
        assert!(((x - 57.).hypot(y - 54.) - 50.).abs() < 1e-3);
    }
}

#[test]
fn the_folded_silhouette_alternates_by_cut_parity_and_redraws_the_hub() {
    // The petal silhouette: radii 14 and 38 at −1.57 radians, 2n points, its
    // fill alternating polarity by C parity (PRD §39).
    assert_eq!(rosewindow::SILHOUETTE_INNER, 14.);
    assert_eq!(rosewindow::SILHOUETTE_OUTER, 38.);
    assert_eq!(rosewindow::SILHOUETTE_PHASE, -1.57);
    assert_eq!(rosewindow::SILHOUETTE_STROKE, 3.);
    for form in 0..5u8 {
        let n = rosewindow::sectors(form);
        let silhouette = rosewindow::petal_silhouette(form);
        assert_eq!(silhouette.len(), 2 * n);
        for (step, &(x, y)) in silhouette.iter().enumerate() {
            let want = if step % 2 == 0 { 38. } else { 14. };
            let radius = (x - 57.).hypot(y - 54.);
            assert!((radius - want).abs() < 1e-3, "form {form} step {step}");
        }
    }
    let filled: Vec<bool> = (0..4u8).map(rosewindow::silhouette_filled).collect();
    assert_eq!(filled, vec![false, true, false, true]);
    // The hub redrawn above the petals: C = 0 none, C = 1 the 15-unit dark
    // boss rimmed 2, C = 2 the 19-unit highlight boss rimmed 3 around a 9-unit
    // opening that reverses the expanded hollow centre, C = 3 the 44-unit
    // highlight ring stroked 8.
    assert_eq!(rosewindow::TAB_SMALL_RADIUS, 15.);
    assert_eq!(rosewindow::TAB_SMALL_STROKE, 2.);
    assert_eq!(rosewindow::TAB_BROAD_RADIUS, 19.);
    assert_eq!(rosewindow::TAB_BROAD_STROKE, 3.);
    assert_eq!(rosewindow::TAB_BROAD_OPENING, 9.);
    assert_eq!(rosewindow::TAB_BAND_RADIUS, 44.);
    assert_eq!(rosewindow::TAB_BAND_STROKE, 8.);
    assert_eq!(rosewindow::tab_hub(0), rosewindow::TabHub::None);
    assert_eq!(
        rosewindow::tab_hub(1),
        rosewindow::TabHub::Small {
            radius: 15.,
            stroke: 2.
        }
    );
    assert_eq!(
        rosewindow::tab_hub(2),
        rosewindow::TabHub::Broad {
            radius: 19.,
            stroke: 3.,
            opening: 9.
        }
    );
    assert_eq!(
        rosewindow::tab_hub(3),
        rosewindow::TabHub::Band {
            radius: 44.,
            stroke: 8.
        }
    );
    // The broad hub's opening is the same 9-unit opening the expanded C = 2
    // boss carries, with the polarity reversed in the painter.
    match rosewindow::tab_hub(2) {
        rosewindow::TabHub::Broad { opening, .. } => {
            assert_eq!(opening, rosewindow::HOLLOW_RADIUS)
        }
        other => panic!("C = 2 draws the broad hub, not {other:?}"),
    }
    // Past the sheet's four cuts no hub is redrawn.
    assert_eq!(rosewindow::tab_hub(4), rosewindow::TabHub::None);
}

#[test]
fn the_facet_brightness_varies_gently_while_the_leadwork_stays_fixed() {
    // PRD §39: "Vary facet brightness gently while the leadwork stays fixed".
    // The blend is the Atlas `0.55 + 0.42·sin(0.7·t + z)`, between 0.13 and
    // 0.97, at 0.7 radians a second.
    assert_eq!(rosewindow::FACET_BASE, 0.55);
    assert_eq!(rosewindow::FACET_SWING, 0.42);
    assert_eq!(rosewindow::FACET_RATE, 0.7);
    assert_eq!(rosewindow::turn_at(0.), 0.);
    assert_eq!(rosewindow::turn(false), 0.);
    for form in 0..5u8 {
        for index in 0..rosewindow::sectors(form) {
            let angle = rosewindow::sector_angle(form, index);
            assert!(
                (rosewindow::facet_blend(0., angle) - (0.55 + 0.42 * angle.sin())).abs() < 1e-4
            );
            for step in 0..=400 {
                let elapsed = 20. * step as f64 / 400.;
                let blend = rosewindow::facet_blend(rosewindow::turn_at(elapsed), angle);
                assert!(
                    (0.13 - 1e-4..=0.97 + 1e-4).contains(&blend),
                    "{elapsed}: {blend}"
                );
            }
        }
    }
    // The whole range is swept over one period of 0.7 radians a second, and a
    // window open for weeks stays inside it: the phase is reduced in f64.
    let period = std::f64::consts::TAU / rosewindow::FACET_RATE;
    let mut lowest = f32::INFINITY;
    let mut highest = f32::NEG_INFINITY;
    for step in 0..=200 {
        let elapsed = period * step as f64 / 200.;
        let blend = rosewindow::facet_blend(rosewindow::turn_at(elapsed), 0.);
        lowest = lowest.min(blend);
        highest = highest.max(blend);
    }
    assert!((lowest - 0.13).abs() < 1e-3, "{lowest}");
    assert!((highest - 0.97).abs() < 1e-3, "{highest}");
    for elapsed in [1_000_003., 86_400. * 30.] {
        let blend = rosewindow::facet_blend(rosewindow::turn_at(elapsed), 0.);
        assert!((0.13 - 1e-4..=0.97 + 1e-4).contains(&blend), "{blend}");
    }
    // The geometry and lead lines never read the clock: the drawn plan's
    // polygons, leads and fixed inks are the same at every turn, while the
    // companion facets' fills differ.
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    let resting = expanded_plan(reading, ColorMode::Full, 4, 0, 0.);
    let moved = expanded_plan(reading, ColorMode::Full, 4, 0, rosewindow::turn_at(1.5));
    assert_eq!(resting.len(), moved.len());
    let mut moved_fills = 0;
    for (before, after) in resting.iter().zip(moved.iter()) {
        assert_eq!(before.0, after.0, "the leadwork moved with the clock");
        if before.1 != after.1 {
            moved_fills += 1;
        }
    }
    // Only the companion facets breathe: one per sector, with the outer
    // facets, the spoke star and the boss fixed.
    assert_eq!(moved_fills, rosewindow::sectors(4));
    // The lead lines are the plate's ground and are opaque: the plan's lead
    // entries never change, and the ground is a solid colour.
    let angle = rosewindow::sector_angle(4, 0);
    assert_ne!(
        rosewindow::companion(reading, 0., angle),
        rosewindow::companion(reading, rosewindow::turn_at(1.5), angle),
        "the companion facet breathes"
    );
    assert_eq!(rosewindow::FACET_STROKE, 1.45);
    assert_eq!(rosewindow::OUTER_STROKE, 1.1);
    assert_eq!(reading.ground >> 24, 0, "the lead line's ground is opaque");
}

/// One plate's drawn plan at `turn`, as plain data: each facet's polygon and
/// fill, then the spoke star's fill and the boss's fill, each with its own
/// polygon. The lead lines and the fixed inks carry no turn, so two plans at
/// different turns differ only where the companion facets breathe.
pub(super) fn expanded_plan(
    reading: Reading,
    mode: ColorMode,
    form: u8,
    cut: u8,
    turn: f64,
) -> Vec<(Vec<u32>, u32)> {
    let bits = |points: Vec<(f32, f32)>| -> Vec<u32> {
        points
            .into_iter()
            .flat_map(|(x, y)| [x.to_bits(), y.to_bits()])
            .collect()
    };
    let mut plan = Vec::new();
    for index in 0..rosewindow::sectors(form) {
        let angle = rosewindow::sector_angle(form, index);
        for half in 0..2 {
            let fill = if half == 1 {
                rosewindow::companion(reading, turn, angle)
            } else {
                rosewindow::hot(reading, mode)
            };
            plan.push((
                bits(rosewindow::main_facet(form, index, half).to_vec()),
                fill,
            ));
            let layer = if half == 1 {
                rosewindow::light(reading)
            } else {
                reading.mark
            };
            plan.push((
                bits(rosewindow::outer_facet(form, index, half).to_vec()),
                layer,
            ));
        }
    }
    plan.push((
        bits(rosewindow::spoke_star(form)),
        rosewindow::light(reading),
    ));
    plan.push((
        bits(rosewindow::circle(rosewindow::boss_radius(cut))),
        rosewindow::deep(reading),
    ));
    plan
}

#[test]
fn rosewindow_is_style_fourteen_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 14 is Rose Window, and the treatments this test names beside
    // it are their own: 13 is Truss, 12 is Gridline, 11 is Ex Libris, 10 is
    // Waterfall, 15 is Cassette and 16 is past the drawings this build paints.
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(13).unwrap()), Style::Truss);
    assert_eq!(Style::of(Treatment::new(12).unwrap()), Style::Gridline);
    assert_eq!(Style::of(Treatment::new(11).unwrap()), Style::ExLibris);
    assert_eq!(Style::of(Treatment::new(10).unwrap()), Style::Waterfall);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Callsign);
    assert_eq!(
        Style::RoseWindow.metrics(Density::Expanded),
        rosewindow::EXPANDED
    );
    assert_eq!(Style::RoseWindow.stub(), 0.);
    assert_eq!(Style::RoseWindow.project_size(16.), 16. * 1.9535);
    assert_eq!(Style::RoseWindow.lead(), rosewindow::TEXT_LEAD);
    assert_eq!(Style::RoseWindow.trail(), rosewindow::TEXT_TRAIL);
    assert_eq!(Style::RoseWindow.pad(), rosewindow::V_PAD);
}

#[test]
fn the_rosewindow_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = rosewindow_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 370.);
    assert_eq!(expanded.rect.height(), 111.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - rosewindow::TEXT_LEAD - rosewindow::TEXT_TRAIL;
    assert!((text_room - 235.9).abs() < 0.01, "{text_room}");
    // The mask is the whole plate inside its 1 px border: the rosette's canvas
    // covers the plate.
    assert_eq!(expanded.mask, rosewindow::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + rosewindow::BORDER);
    assert_eq!(expanded.mask.width(), 370. - 2. * rosewindow::BORDER);
    // The folded tab keeps the 26 px rosette box at the leading inset, on the
    // physical left whatever the locale.
    let tab = placed(&identity, Density::Tab);
    assert!(tab.rect.height() >= 32., "{}", tab.rect.height());
    assert!(tab.rect.width() >= 148. && tab.rect.width() <= 240.);
    assert_eq!(tab.mask, rosewindow::tab_box(tab.rect, rosewindow::TAB));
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
    let identity = rosewindow_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - rosewindow::TEXT_LEAD - rosewindow::TEXT_TRAIL;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the room the lead leaves"
    );
    // A longer heading is elided in the middle, whole graphemes kept, and
    // never crosses the trailing margin.
    let heading = rosewindow_identity("Sidebar rewrite and review");
    let elided = placed(&heading, Density::Expanded);
    let project = elided.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    assert!(
        advance(
            Role::Project,
            project,
            rosewindow::PROJECT_SCALE * TEXT_SIZE
        ) <= text_room + 1e-3
    );
    let long = rosewindow_identity(&"nightly verification run ".repeat(6));
    let fitted = placed(&long, Density::Expanded);
    let project = fitted.display.project.as_deref().expect("a project line");
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(
        Role::Project,
        project,
        rosewindow::PROJECT_SCALE * TEXT_SIZE,
    );
    assert!(drawn <= text_room + 1e-3, "{drawn} px past {text_room} px");
    // At 200% text the heading stays inside the grown plate's room too, even
    // in the widest face: a one-em CJK run is elided to the same room.
    let big = TEXT_SIZE * 2.;
    let wide_inputs = Inputs {
        advance: &wide_advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let cjk = rosewindow_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, rosewindow::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
    // The grown plate keeps its words: the model's two lines and padding fit
    // the grown height, and the grown height is the standard content height.
    let content = measure::body_height(rosewindow::PROJECT_SCALE * big)
        + measure::body_height(big)
        + rosewindow::EXPANDED.gap;
    assert!(
        grown.rect.height() >= content + 2. * rosewindow::V_PAD - 1e-3,
        "the grown plate {} is under {}",
        grown.rect.height(),
        content + 2. * rosewindow::V_PAD
    );
    assert!(grown.rect.height() > rosewindow::EXPANDED.height);
}

#[test]
fn rosewindow_states_callsigns_list_with_no_stub_at_either_size() {
    let identity = rosewindow_identity("Sidebar rewrite");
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
fn equal_cuts_and_forms_are_different_rosewindows() {
    // Equal cuts with different forms draw different sector counts and facets,
    // and equal forms with different cuts draw a different boss, opening or
    // ring, silhouette polarity and folded hub.
    for cut in 0..4u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 5, "C = {cut} repeats a rosette");
        let folded: std::collections::BTreeSet<Vec<u32>> = (0..5u8)
            .map(|form| shape(form, cut, Density::Tab))
            .collect();
        assert_eq!(folded.len(), 5, "folded C = {cut} repeats a rosette");
    }
    for form in 0..5u8 {
        let shapes: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
            .map(|cut| shape(form, cut, Density::Expanded))
            .collect();
        assert_eq!(shapes.len(), 4, "F = {form} repeats a boss");
        let folded: std::collections::BTreeSet<Vec<u32>> =
            (0..4u8).map(|cut| shape(form, cut, Density::Tab)).collect();
        assert_eq!(folded.len(), 4, "folded F = {form} repeats a hub");
    }
}
