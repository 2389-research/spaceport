// ABOUTME: Pins Broadside (PRD §43): the 390 × 108 plate, its disc, corridor wedges, shards, tilt and motion.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the sheet's own.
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

/// The plate's material on the always-pale printed stock.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    let field = Field::Pale;
    let wash = Wash::of(dye, mode, field, tint, theme.primary()).expect("a dye");
    Reading::of(Some(broadside::stock(wash, mode)), field, theme)
}

/// The standard 390 × 108 plate, in its own coordinates.
pub(super) fn plate() -> Rect {
    Rect::new(0., 0., broadside::PLATE_WIDTH, broadside::PLATE_HEIGHT)
}

/// A rectangle's four corners, clockwise from the upper left.
pub(super) fn rect_points(rect: Rect) -> [(f32, f32); 4] {
    [
        (rect.left, rect.top),
        (rect.right, rect.top),
        (rect.right, rect.bottom),
        (rect.left, rect.bottom),
    ]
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
/// two corridor wedges, the shard count, rotation and wedges, the title tilt
/// and the moving wedge in the expanded plate, or the fitted shards in the
/// folded tab. Two fixtures that drew the same broadside would answer the same
/// shape.
pub(super) fn shape(form: u8, cut: u8, density: Density) -> Vec<u32> {
    shape_at(form, cut, density, 0.)
}

/// The same signature with the moving white wedge at `phase`: the corridor
/// wedges and the shards never read the clock, so only the white wedge's
/// vertices change with the phase.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, phase: f32) -> Vec<u32> {
    let mut values = Vec::new();
    let rect = plate();
    match density {
        Density::Expanded => {
            let frame = broadside::Frame::expanded(rect);
            let disc: Vec<(f32, f32)> = broadside::disc()
                .iter()
                .map(|&(x, y)| frame.point(x, y))
                .collect();
            push_points(&mut values, &disc);
            push_points(&mut values, &broadside::main_diagonal(rect, TEXT_SIZE));
            push_points(&mut values, &broadside::cross_diagonal(rect, TEXT_SIZE));
            values.push(broadside::shard_count(form) as u32);
            values.push(broadside::shard_angle(form, cut).to_bits());
            for triangle in broadside::shards(form, cut) {
                push_points(&mut values, &triangle);
            }
            values.push(broadside::TITLE_TILT.to_bits());
            push_points(&mut values, &broadside::wedge(rect, TEXT_SIZE, phase));
        }
        Density::Tab => {
            values.push(broadside::shard_count(form) as u32);
            values.push(broadside::shard_angle(form, cut).to_bits());
            values.push(broadside::tab_scale(form, cut).to_bits());
            for triangle in broadside::tab_shards(form, cut) {
                push_points(&mut values, &triangle);
            }
        }
    }
    values
}

/// One triangle's vertices pushed into a shape signature, bit for bit.
pub(super) fn triangle_bits(triangle: &[(f32, f32); 3]) -> Vec<u32> {
    let mut values = Vec::new();
    push_points(&mut values, triangle);
    values
}

#[test]
fn the_broadside_sheet_fixture_is_row_one_at_treatment_eighteen() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(DYES[0], 0xED4816);
    // Treatment 18 prints P = 14320 (PRD §11 table, §43), so P = [1, 4, 3, 2,
    // 0] and R = 0 reads F = 1, C = 0, E = 1 with D = 1393523891 (PRD §43).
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
fn the_broadside_plate_pins_the_390_by_108_plate() {
    let expanded = broadside::EXPANDED;
    assert_eq!(expanded.width, 390.);
    assert_eq!(expanded.height, 108.);
    assert_eq!((expanded.narrowest, expanded.widest), (390., 390.));
    // A Constructivist plate with square corners and the sheet's 6 px line gap.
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
    assert_eq!(broadside::V_PAD, 12.);
    assert_eq!(broadside::CANVAS_WIDTH, 380.);
    assert_eq!(broadside::CANVAS_HEIGHT, 108.);
    assert_eq!(broadside::PLATE_WIDTH, 390.);
    assert_eq!(broadside::PLATE_HEIGHT, 108.);
    // The condensed title is shaped 1.8 times the body on the 390 px plate.
    assert_eq!(broadside::PROJECT_SCALE, 1.8);
    // At the sheet's body size the plate is its standard 108 px height.
    assert_eq!(
        measure::expanded_height(Style::Broadside, TEXT_SIZE),
        broadside::EXPANDED.height
    );
    assert!(broadside::tilted_height(TEXT_SIZE) <= broadside::EXPANDED.height);
}

#[test]
fn the_broadside_lead_and_trail_pin_the_room() {
    // The text column starts past the 52-unit disc and its clearance, 66 sheet
    // units across the 380-unit canvas, and keeps 90 sheet units clear of the
    // shard group and the tilted title's rise: 390 − 67.74 − 92.37 = 229.89 px.
    assert!((broadside::TEXT_LEAD - 66. * 390. / 380.).abs() < 1e-4);
    assert!((broadside::TEXT_LEAD - 67.7368).abs() < 1e-3);
    assert!((broadside::TEXT_TRAIL - 90. * 390. / 380.).abs() < 1e-4);
    assert!((broadside::TEXT_TRAIL - 92.3684).abs() < 1e-3);
    let room = 390. - broadside::TEXT_LEAD - broadside::TEXT_TRAIL;
    assert!((room - 229.8947).abs() < 1e-2, "{room}");
    // The trailing room starts left of every rotated shard's reach about the
    // group's centre, so a fitted title never crosses a shard.
    let reach = ((broadside::SHARD_LENGTH / 2.).powi(2)
        + (2. * broadside::SHARD_PITCH + broadside::SHARD_WIDTH / 2.).powi(2))
    .sqrt();
    let leftmost = broadside::SHARD_CENTRE.0 - reach;
    let room_end = 380. - 90.;
    assert!(
        leftmost > room_end,
        "the shards reach {leftmost} into the title's room ending at {room_end}"
    );
}

#[test]
fn the_folded_tab_keeps_the_shard_box_and_square() {
    let tab = broadside::TAB;
    assert_eq!(tab.width, 148.);
    assert_eq!(tab.height, 32.);
    assert_eq!((tab.narrowest, tab.widest), (112., 240.));
    assert_eq!(tab.corners_left, 6.);
    assert_eq!(tab.corners_right, 6.);
    assert_eq!(tab.corners_bottom_right, 6.);
    assert_eq!(tab.gap, 7.);
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (8., 26., 7.));
    assert_eq!(Style::Broadside.metrics(Density::Tab), broadside::TAB);
    assert_eq!(broadside::TAB_BOX, 26.);
    assert_eq!(broadside::TAB_SQUARE, 20.);
    let frame = broadside::Frame::tab(tab);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    assert_eq!(frame.point(13., 13.), (13., 13.));
}

#[test]
fn the_disc_pins_its_diameter_centre_and_ordinal_box() {
    // PRD §43: "Anchor a 52 px disc off the left edge and print the ordinal
    // inside it": a 26-unit radius about (30, 54) in the sheet's canvas.
    assert_eq!(broadside::DISC_CENTRE, (30., 54.));
    assert_eq!(broadside::DISC_RADIUS, 26.);
    assert_eq!(broadside::disc().len(), broadside::CIRCLE_SAMPLES);
    let (mut min_x, mut max_x) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
    for &(x, y) in &broadside::disc() {
        let radius = ((x - 30.).powi(2) + (y - 54.).powi(2)).sqrt();
        assert!((radius - 26.).abs() < 1e-3, "{radius}");
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    // The sampled disc fits the 380 × 108 canvas with the 4-unit left margin.
    assert!(
        min_x >= 0. && max_x <= broadside::CANVAS_WIDTH,
        "the disc spans {min_x}..{max_x}"
    );
    assert!(
        min_y >= 0. && max_y <= broadside::CANVAS_HEIGHT,
        "the disc spans {min_y}..{max_y}"
    );
    // Its bounding box on the placed plate is 52 units across the stretched
    // canvas and centred on the painted disc's own frame.
    let identity = broadside_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    let frame = broadside::Frame::expanded(expanded.rect);
    let box_ = broadside::disc_box(expanded.rect);
    assert!((box_.width() - 52. * frame.ux).abs() < 1e-3);
    assert!((box_.height() - 52. * frame.uy).abs() < 1e-3);
    let (cx, cy) = frame.point(broadside::DISC_CENTRE.0, broadside::DISC_CENTRE.1);
    assert!(((box_.left + box_.width() / 2.) - cx).abs() < 1e-4);
    assert!(((box_.top + box_.height() / 2.) - cy).abs() < 1e-4);
    assert!(box_.left >= expanded.rect.left && box_.right <= expanded.rect.right);
    assert!(box_.top >= expanded.rect.top && box_.bottom <= expanded.rect.bottom);
}

#[test]
fn the_ordinal_fits_inside_the_disc_at_any_text_scale() {
    // PRD §43: "print the ordinal inside it." A short run at the body size is
    // not grown, while a long ordinal or 200% text is scaled into the disc's
    // share so the printed number never leaves the circle (AX-02).
    assert_eq!(broadside::ORDINAL_WIDTH_SHARE, 0.72);
    assert_eq!(broadside::ORDINAL_HEIGHT_SHARE, 0.5);
    let disc_width = 52. * broadside::PLATE_WIDTH / broadside::CANVAS_WIDTH;
    let disc_height = 52. * broadside::PLATE_HEIGHT / broadside::CANVAS_HEIGHT;
    assert_eq!(
        broadside::ordinal_scale(29., 17., disc_width, disc_height),
        1.
    );
    let fitted = broadside::ordinal_scale(58., 34., disc_width, disc_height);
    assert!(fitted < 1., "{fitted}");
    assert!(58. * fitted <= disc_width * broadside::ORDINAL_WIDTH_SHARE + 1e-3);
    assert!(34. * fitted <= disc_height * broadside::ORDINAL_HEIGHT_SHARE + 1e-3);
    // Degenerate input never divides by zero.
    assert_eq!(
        broadside::ordinal_scale(0., 0., disc_width, disc_height),
        1.
    );
}

#[test]
fn the_corridor_pins_the_wedges_and_the_title_tilt() {
    // PRD §43: "Cross diagonal wedges behind a −0.172 radian condensed title."
    // The corridor above the title and below the head line holds both wedges
    // so the words never stand on a wedge (AX-02).
    assert_eq!(broadside::TITLE_TILT, -0.172);
    assert_eq!(broadside::TITLE_ANCHOR, (66., 92.));
    let rect = plate();
    let lead = rect.left + broadside::TEXT_LEAD;
    let room = broadside::text_room(rect);
    assert_eq!(broadside::head_top(rect), 8.);
    assert_eq!(broadside::title_anchor(rect), (lead, 92.));
    let corridor = broadside::corridor(rect, TEXT_SIZE);
    let [top_left, top_right, lower_left] = corridor;
    // The top edge sits the clearance below the head band.
    let head = broadside::head_band(rect, TEXT_SIZE);
    assert!((head.top - 8.).abs() < 1e-4);
    assert!((head.height() - measure::body_height(TEXT_SIZE)).abs() < 1e-4);
    assert!((top_left.1 - (head.bottom + broadside::WEDGE_CLEARANCE)).abs() < 1e-4);
    assert!((top_right.1 - top_left.1).abs() < 1e-4);
    assert!((top_left.0 - lead).abs() < 1e-4);
    assert!((top_right.0 - (lead + room)).abs() < 1e-4);
    // The lower edge starts the clearance above the title's top line.
    let title_top = broadside::title_anchor(rect).1 - TEXT_SIZE * broadside::PROJECT_SCALE;
    assert!((lower_left.1 - (title_top - broadside::WEDGE_CLEARANCE)).abs() < 1e-4);
    assert!((lower_left.0 - lead).abs() < 1e-4);
    // The lower edge is at least as steep as the title's own tilt, so it stays
    // above the title's top line all the way across.
    let slope = (top_right.1 - lower_left.1) / (top_right.0 - lower_left.0);
    assert!(
        slope <= broadside::TITLE_TILT.tan() + 1e-4,
        "the corridor's lower edge {slope} crosses the title"
    );
    // The corridor never intersects the head band or the tilted title band.
    let head_poly = rect_points(head);
    let title_poly = broadside::title_band(rect, TEXT_SIZE);
    assert!(!broadside::overlaps_convex(&corridor, &head_poly));
    assert!(!broadside::overlaps_convex(&corridor, &title_poly));
    assert!(
        title_poly
            .iter()
            .map(|&(_, y)| y)
            .fold(f32::INFINITY, f32::min)
            >= head.bottom,
        "the title's band overlaps the head band"
    );
    check_cross_wedge(rect, &corridor, &head_poly, &title_poly, slope);
    // The title's baseline runs at the same -0.172 radians.
    let origin = broadside::title_anchor(rect);
    let along = broadside::title_point(origin, 100.);
    let tilt = (along.1 - origin.1).atan2(along.0 - origin.0);
    assert!((tilt - broadside::TITLE_TILT).abs() < 1e-5);
    assert!((broadside::title_rise(100.) - 100. * (-broadside::TITLE_TILT).tan()).abs() < 1e-4);
}

fn check_cross_wedge(
    rect: Rect,
    corridor: &[(f32, f32); 3],
    head_poly: &[(f32, f32)],
    title_poly: &[(f32, f32)],
    slope: f32,
) {
    // The cross diagonal's four corners are convex combinations of the
    // corridor's, so it stays inside the corridor and crosses the main wedge:
    // the main rises to the right (-0.18 rad) while the cross descends (+0.4
    // rad), keeping the X of the sheet's cross diagonal wedges.
    let cross = broadside::cross_diagonal(rect, TEXT_SIZE);
    assert!(area(&cross) > 1.);
    assert!(broadside::overlaps_convex(&cross, corridor));
    let kept = broadside::clip_convex(&cross, corridor);
    assert!((area(&kept) - area(&cross)).abs() < 1e-2);
    assert!(!broadside::overlaps_convex(&cross, head_poly));
    assert!(!broadside::overlaps_convex(&cross, title_poly));
    let upper = (
        (cross[0].0 + cross[1].0) / 2.,
        (cross[0].1 + cross[1].1) / 2.,
    );
    let lower = (
        (cross[2].0 + cross[3].0) / 2.,
        (cross[2].1 + cross[3].1) / 2.,
    );
    assert!(lower.0 > upper.0, "the cross band descends to the right");
    assert!(lower.1 > upper.1, "the cross band descends to the right");
    let cross_slope = (lower.1 - upper.1) / (lower.0 - upper.0);
    assert!(
        cross_slope > 0.2,
        "the cross band {cross_slope} does not descend against the main wedge"
    );
    assert!(
        slope < -0.1,
        "the main wedge {slope} does not rise to the right"
    );
}

#[test]
fn the_grown_plate_reserves_the_tilted_title_below_the_head_band() {
    // At 200% text the plate reserves the tilted title's rise below the head
    // line, so the corridor reaches the full room at the title's own tilt.
    let rect = plate();
    let room = broadside::text_room(rect);
    let big = TEXT_SIZE * 2.;
    let height = measure::expanded_height(Style::Broadside, big);
    assert!(height > broadside::EXPANDED.height);
    assert!((height - broadside::tilted_height(big)).abs() < 1e-3);
    let grown = Rect::new(0., 0., broadside::PLATE_WIDTH, height);
    let [a, b, c] = broadside::corridor(grown, big);
    assert!(
        (b.0 - a.0 - room).abs() < 0.5,
        "the corridor reaches {}",
        b.0 - a.0
    );
    let grown_slope = (b.1 - c.1) / (b.0 - a.0);
    assert!(
        (grown_slope - broadside::TITLE_TILT.tan()).abs() < 1e-3,
        "{grown_slope}"
    );
    let grown_head = rect_points(broadside::head_band(grown, big));
    let grown_title = broadside::title_band(grown, big);
    assert!(!broadside::overlaps_convex(&[a, b, c], &grown_head));
    assert!(!broadside::overlaps_convex(&[a, b, c], &grown_title));
    assert!(
        grown_title
            .iter()
            .map(|&(_, y)| y)
            .fold(f32::INFINITY, f32::min)
            >= broadside::head_band(grown, big).bottom - 0.01,
        "at 200% text the title's band reaches the head band"
    );
}

#[test]
fn the_tables_pin_the_shards_and_all_four_single_shard_angles() {
    assert_eq!(broadside::SHARD_ANGLES, [0., -0.8, 0.7, -0.36, 1.43]);
    assert_eq!(broadside::SHARD_CUT_ROTATION, 0.73);
    assert_eq!(broadside::SHARD_CENTRE, (362., 46.));
    assert_eq!(
        broadside::SHARD_GAP,
        broadside::SHARD_PITCH - broadside::SHARD_WIDTH
    );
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
    // cuts give four distinct angles and four distinct drawn wedges.
    let angles: Vec<f32> = (0..4u8).map(|cut| broadside::shard_angle(0, cut)).collect();
    assert_eq!(angles.len(), 4);
    for (index, angle) in angles.iter().enumerate() {
        assert!((angle - 0.73 * index as f32).abs() < 1e-6);
        for other in &angles[index + 1..] {
            assert!((angle - other).abs() > 1e-3);
        }
    }
    let wedges: std::collections::BTreeSet<Vec<u32>> = (0..4u8)
        .map(|cut| {
            let shard = broadside::shards(0, cut);
            assert_eq!(shard.len(), 1);
            triangle_bits(&shard[0])
        })
        .collect();
    assert_eq!(wedges.len(), 4, "two cuts repeat a single shard");
}

#[test]
fn the_shards_are_parallel_with_a_visible_gap() {
    // 1 + F parallel wedges spaced by the pitch, with the gap visible between
    // them.
    for form in 0..5u8 {
        let local = broadside::shard_local(form);
        assert_eq!(local.len(), broadside::shard_count(form));
        for pair in local.windows(2) {
            let step = pair[1][0].1 - pair[0][0].1;
            assert!((step - broadside::SHARD_PITCH).abs() < 1e-4);
            assert!(step - broadside::SHARD_WIDTH > 0., "two shards touch");
        }
        for triangle in &local {
            let base = ((triangle[0].0 - triangle[1].0).powi(2)
                + (triangle[0].1 - triangle[1].1).powi(2))
            .sqrt();
            let length = (triangle[0].0 - triangle[2].0).abs();
            assert!((base - broadside::SHARD_WIDTH).abs() < 1e-4, "{base}");
            assert!((length - broadside::SHARD_LENGTH).abs() < 1e-4, "{length}");
        }
    }
}

#[test]
fn each_shard_group_turns_about_its_centre_by_the_cut_rotation() {
    for form in 0..5u8 {
        let local = broadside::shard_local(form);
        for cut in 0..4u8 {
            let angle = broadside::shard_angle(form, cut);
            let placed = broadside::shards(form, cut);
            assert_eq!(placed.len(), local.len());
            for (before, after) in local.iter().zip(&placed) {
                for (point, drawn) in before.iter().zip(after) {
                    let turned = broadside::rotate(*point, (0., 0.), angle);
                    let want = (
                        broadside::SHARD_CENTRE.0 + turned.0,
                        broadside::SHARD_CENTRE.1 + turned.1,
                    );
                    assert!((drawn.0 - want.0).abs() < 1e-3);
                    assert!((drawn.1 - want.1).abs() < 1e-3);
                }
            }
        }
    }
}

#[test]
fn the_folded_tab_fits_the_shards_in_the_twenty_unit_square_with_gaps() {
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let shards = broadside::tab_shards(form, cut);
            assert_eq!(shards.len(), broadside::shard_count(form));
            let (mut min_x, mut max_x) = (f32::INFINITY, f32::NEG_INFINITY);
            let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
            for triangle in &shards {
                for &(x, y) in triangle {
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
            // The shards fit the 20-unit square centred in the 26-unit box.
            assert!(min_x >= 3. - 1e-3, "form {form} cut {cut}: {min_x}");
            assert!(max_x <= 23. + 1e-3, "form {form} cut {cut}: {max_x}");
            assert!(min_y >= 3. - 1e-3, "form {form} cut {cut}: {min_y}");
            assert!(max_y <= 23. + 1e-3, "form {form} cut {cut}: {max_y}");
            // The fit is tight: the rotated group's largest half-extent about
            // the square's centre is the square's own half-side.
            let half = [
                (min_x - 13.).abs(),
                (max_x - 13.).abs(),
                (min_y - 13.).abs(),
                (max_y - 13.).abs(),
            ];
            let reach = half.iter().copied().fold(0.0_f32, f32::max);
            assert!(
                (reach - broadside::TAB_SQUARE / 2.).abs() < 1e-3,
                "form {form} cut {cut}: the fit reaches {reach} from the centre"
            );
            // The gaps stay proportional to the cut paper after rotation and
            // remain visible: at least TAB_GAP_MIN units between neighbours.
            let scale = broadside::tab_scale(form, cut);
            let gap = broadside::SHARD_PITCH * scale - broadside::SHARD_WIDTH * scale;
            assert!((gap - broadside::tab_gap(form, cut)).abs() < 1e-4);
            if broadside::shard_count(form) > 1 {
                assert!(
                    gap >= broadside::TAB_GAP_MIN,
                    "form {form} cut {cut}: the gap is {gap}"
                );
            }
            // The same cut paper: each shard keeps its width-to-length ratio,
            // its outer edge to the midpoint between the outer edge and point.
            let ratio = broadside::SHARD_WIDTH / broadside::SHARD_LENGTH;
            for triangle in &shards {
                let base = ((triangle[0].0 - triangle[1].0).powi(2)
                    + (triangle[0].1 - triangle[1].1).powi(2))
                .sqrt();
                let midpoint = (
                    (triangle[0].0 + triangle[1].0) / 2.,
                    (triangle[0].1 + triangle[1].1) / 2.,
                );
                let length = ((midpoint.0 - triangle[2].0).powi(2)
                    + (midpoint.1 - triangle[2].1).powi(2))
                .sqrt();
                assert!((base / length - ratio).abs() < 1e-3, "{base} / {length}");
            }
        }
    }
}

#[test]
fn the_white_wedge_travels_the_diagonal_while_the_shards_stay_fixed() {
    assert_eq!(broadside::WEDGE_RATE, 0.85);
    assert_eq!(broadside::phase(false), 0.);
    assert_eq!(broadside::phase_at(0.), 0.);
    assert!((broadside::phase_at(1.) - 0.85).abs() < 1e-5);
    let period = std::f64::consts::TAU / broadside::WEDGE_RATE;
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
    // The sweep runs from the corridor's leading end to its trailing end and
    // back: progress zero, a half and one.
    assert_eq!(broadside::wedge_progress(0.), 0.);
    assert!((broadside::wedge_progress(std::f32::consts::FRAC_PI_2) - 0.5).abs() < 1e-5);
    assert!((broadside::wedge_progress(std::f32::consts::PI) - 1.).abs() < 1e-5);
    let rect = plate();
    let corridor = broadside::corridor(rect, TEXT_SIZE);
    let head_poly = rect_points(broadside::head_band(rect, TEXT_SIZE));
    let title_poly = broadside::title_band(rect, TEXT_SIZE);
    let start = broadside::wedge(rect, TEXT_SIZE, 0.);
    let middle = broadside::wedge(rect, TEXT_SIZE, std::f32::consts::FRAC_PI_2);
    let end = broadside::wedge(rect, TEXT_SIZE, std::f32::consts::PI);
    assert!(start.len() >= 3 && middle.len() >= 3 && end.len() >= 3);
    // The wedge moves up and right along the corridor.
    let centroid = |polygon: &[(f32, f32)]| {
        let count = polygon.len() as f32;
        let sum = polygon
            .iter()
            .fold((0., 0.), |acc, &(x, y)| (acc.0 + x, acc.1 + y));
        (sum.0 / count, sum.1 / count)
    };
    let (s, m, e) = (centroid(&start), centroid(&middle), centroid(&end));
    assert!(m.0 > s.0 && m.1 < s.1, "{s:?} -> {m:?}");
    assert!(e.0 > m.0 && e.1 < m.1, "{m:?} -> {e:?}");
    assert_ne!(
        triangle_bits(&[start[0], start[1], start[2]]),
        triangle_bits(&[middle[0], middle[1], middle[2]])
    );
    check_wedge_sweep(rect, &corridor, &head_poly, &title_poly);
    check_shards_frozen();
}

fn check_wedge_sweep(
    rect: Rect,
    corridor: &[(f32, f32); 3],
    head_poly: &[(f32, f32)],
    title_poly: &[(f32, f32)],
) {
    // At every phase it stays clipped inside the corridor, so it never crosses
    // the head band or the tilted title band (AX-02).
    for step in 0..=24 {
        let phase = std::f32::consts::TAU * step as f32 / 24.;
        let moving = broadside::wedge(rect, TEXT_SIZE, phase);
        assert!(!moving.is_empty(), "phase {phase}");
        let kept = broadside::clip_convex(&moving, corridor);
        assert!(
            (area(&kept) - area(&moving)).abs() < 1e-2,
            "phase {phase}: the white wedge left the corridor"
        );
        assert!(!broadside::overlaps_convex(&moving, head_poly));
        assert!(!broadside::overlaps_convex(&moving, title_poly));
    }
}

fn check_shards_frozen() {
    // The identifying shards never rotate or move: they depend on F and C
    // alone, and the clock changes only the separate white wedge.
    for form in 0..5u8 {
        for cut in 0..4u8 {
            let first = broadside::shards(form, cut);
            let second = broadside::shards(form, cut);
            assert_eq!(first, second);
        }
    }
    assert_ne!(
        shape_at(1, 0, Density::Expanded, 0.),
        shape_at(1, 0, Density::Expanded, std::f32::consts::FRAC_PI_2)
    );
    assert_eq!(
        shape_at(1, 0, Density::Tab, 0.),
        shape_at(1, 0, Density::Tab, std::f32::consts::FRAC_PI_2),
        "the folded shards never read the clock"
    );
}

#[test]
fn broadside_is_style_eighteen_and_keeps_its_own_lead_trail_and_pad() {
    // Treatment 18 is Broadside; 15 is Cassette, 14 is Rose Window, 16 is
    // Primary, 22 is Flyback, 23 is Contact Sheet, 24 is Patchbay and 25 is
    // Phase Portrait; 30 and 40 are past the drawings this build paints.
    assert_eq!(Style::of(Treatment::new(18).unwrap()), Style::Broadside);
    assert_eq!(Style::of(Treatment::new(15).unwrap()), Style::Cassette);
    assert_eq!(Style::of(Treatment::new(14).unwrap()), Style::RoseWindow);
    assert_eq!(Style::of(Treatment::new(16).unwrap()), Style::Primary);
    assert_eq!(Style::of(Treatment::new(22).unwrap()), Style::Flyback);
    assert_eq!(Style::of(Treatment::new(23).unwrap()), Style::ContactSheet);
    assert_eq!(Style::of(Treatment::new(24).unwrap()), Style::Patchbay);
    assert_eq!(Style::of(Treatment::new(25).unwrap()), Style::PhasePortrait);
    assert_eq!(Style::of(Treatment::new(30).unwrap()), Style::Callsign);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Callsign);
    assert_eq!(
        Style::Broadside.metrics(Density::Expanded),
        broadside::EXPANDED
    );
    assert_eq!(Style::Broadside.stub(), 0.);
    assert_eq!(Style::Broadside.project_size(16.), 16. * 1.8);
    assert_eq!(Style::Broadside.lead(), broadside::TEXT_LEAD);
    assert_eq!(Style::Broadside.trail(), broadside::TEXT_TRAIL);
    assert_eq!(Style::Broadside.pad(), broadside::V_PAD);
}

#[test]
fn the_broadside_placements_pin_the_plate_the_lead_and_the_art_box() {
    let identity = broadside_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.rect.width(), 390.);
    assert_eq!(expanded.rect.height(), 108.);
    assert_eq!(expanded.rect.right, 1200. - 12.);
    assert_eq!(expanded.rect.top, 12.);
    let text_room = expanded.rect.width() - broadside::TEXT_LEAD - broadside::TEXT_TRAIL;
    assert!((text_room - 229.8947).abs() < 0.01, "{text_room}");
    // The mask is the whole plate inside its 1 px border.
    assert_eq!(expanded.mask, broadside::art_box(expanded.rect));
    assert_eq!(expanded.mask.left, expanded.rect.left + broadside::BORDER);
    assert_eq!(expanded.mask.width(), 390. - 2. * broadside::BORDER);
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
}

#[test]
fn the_project_is_fitted_to_the_room_the_lead_leaves() {
    let identity = broadside_identity("agent-tubes");
    let expanded = placed(&identity, Density::Expanded);
    let text_room = expanded.rect.width() - broadside::TEXT_LEAD - broadside::TEXT_TRAIL;
    assert_eq!(
        expanded.display.project.as_deref(),
        Some("agent-tubes"),
        "the whole heading fits the room the lead leaves"
    );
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
    assert!(
        project.contains(spaceport_truncate::ELLIPSIS),
        "{project:?}"
    );
    let drawn = advance(Role::Project, project, broadside::PROJECT_SCALE * TEXT_SIZE);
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
    let cjk = broadside_identity(&"端末のアイデンティティを書き直す".repeat(2));
    let grown = place(&cjk, &wide_inputs).expect("the grown plate still fits");
    let project = grown
        .display
        .project
        .as_deref()
        .expect("the grown plate draws the project");
    let drawn = wide_advance(Role::Project, project, broadside::PROJECT_SCALE * big);
    assert!(drawn <= text_room + 1e-3, "{project:?} is {drawn} px");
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
        "the grown plate reserves the tilted title's rise"
    );
    assert!(grown.rect.height() > broadside::EXPANDED.height);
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
