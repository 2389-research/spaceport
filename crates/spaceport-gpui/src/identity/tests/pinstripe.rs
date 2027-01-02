// ABOUTME: Pins Pinstripe (Atlas vintageArt i = 4, treatment 40): the 370 × 113 Mac OS X 10.0 sheet, its beads, housing and barber pole.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::pinstripe;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::Reading;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every part of a display list is shaped at in these tests.
pub(super) const TEXT_SIZE: f32 = 12.;

/// Six-tenths of a character's size a character, ignoring bidi isolates, which
/// carry no width in the model's advance.
pub(super) fn advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| *c != '\u{2066}' && *c != '\u{2069}')
        .count() as f32
        * at
        * 0.6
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
        .expect("a 1200 × 720 pane fits the plate")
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

/// One owner at treatment 40, with the owner's accepted slot and code.
pub(super) fn pinstripe_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(pinstripe::TREATMENT).unwrap())
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    pinstripe::hue(tint, theme)
}

/// The plate's material on the Atlas pale sheet, after AX-02's contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    pinstripe::reading_of(dye, mode, tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01
}

/// One shape's numbers, flattened into bit patterns for a design signature.
pub(super) fn push_shape(values: &mut Vec<u32>, shape: &pinstripe::Shape) {
    match shape {
        pinstripe::Shape::Rect {
            x,
            y,
            width,
            height,
            ink,
        } => {
            values.extend([x.to_bits(), y.to_bits(), width.to_bits(), height.to_bits()]);
            values.push(*ink);
        }
        pinstripe::Shape::Bands {
            x,
            y,
            width,
            height,
            stops,
        } => {
            values.extend([x.to_bits(), y.to_bits(), width.to_bits(), height.to_bits()]);
            values.extend(stops.iter().copied());
        }
        pinstripe::Shape::Round {
            x,
            y,
            width,
            height,
            radius,
            fill,
            stroke,
        } => {
            values.extend([
                x.to_bits(),
                y.to_bits(),
                width.to_bits(),
                height.to_bits(),
                radius.to_bits(),
            ]);
            push_fill(values, fill);
            push_stroke(values, *stroke);
        }
        pinstripe::Shape::Disc {
            centre,
            radius,
            fill,
            stroke,
        } => {
            values.extend([centre.0.to_bits(), centre.1.to_bits(), radius.to_bits()]);
            match fill {
                Some(fill) => {
                    values.push(1);
                    push_fill(values, fill);
                }
                None => values.push(0),
            }
            push_stroke(values, *stroke);
        }
        pinstripe::Shape::Ellipse {
            centre,
            rx,
            ry,
            ink,
        } => {
            values.extend([
                centre.0.to_bits(),
                centre.1.to_bits(),
                rx.to_bits(),
                ry.to_bits(),
            ]);
            values.push(*ink);
        }
        pinstripe::Shape::Polygon { points, ink } => {
            values.push(points.len() as u32);
            for (x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.push(*ink);
        }
    }
}

/// One fill's numbers, flattened into the design signature.
fn push_fill(values: &mut Vec<u32>, fill: &pinstripe::Fill) {
    match fill {
        pinstripe::Fill::Flat(ink) => {
            values.push(0);
            values.push(*ink);
        }
        pinstripe::Fill::Vertical(top, bottom) => {
            values.push(1);
            values.extend([*top, *bottom]);
        }
        pinstripe::Fill::Bands(stops) => {
            values.push(2);
            values.push(stops.len() as u32);
            values.extend(stops.iter().copied());
        }
    }
}

/// One stroke's numbers, flattened into the design signature.
fn push_stroke(values: &mut Vec<u32>, stroke: Option<(u32, f32)>) {
    match stroke {
        Some((ink, width)) => {
            values.push(1);
            values.extend([ink, width.to_bits()]);
        }
        None => values.push(0),
    }
}

/// One plate's geometry as plain bits at `density` and pole `phase`: the
/// expanded plate's sheet, lamps, beads and pole, or the folded strip and its
/// little bead canvas. Two fixtures that drew the same design would answer the
/// same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, phase: f32) -> Vec<u32> {
    let mut values = Vec::new();
    match density {
        Density::Expanded => {
            for shape in pinstripe::expanded_shapes(
                form,
                cut,
                pinstripe::LINE_SIZE,
                pinstripe::PLATE_WIDTH,
                pinstripe::PLATE_HEIGHT,
            ) {
                push_shape(&mut values, &shape);
            }
            for shape in pinstripe::pole_shapes(pinstripe::LINE_SIZE, pinstripe::PLATE_WIDTH, phase)
            {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in pinstripe::tab_shapes(pinstripe::TAB.width, pinstripe::TAB.height) {
                push_shape(&mut values, &shape);
            }
            for shape in pinstripe::tab_beads(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The bounding box of one shape, `(left, top, right, bottom)`, including the
/// stroke width of a path stroke, which is centred on the path. A GPUI inset
/// border (`Shape::Round`) stays inside the shape's own box.
pub(super) fn shape_bounds(shape: &pinstripe::Shape) -> (f32, f32, f32, f32) {
    match shape {
        pinstripe::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        }
        | pinstripe::Shape::Bands {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        pinstripe::Shape::Round {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        pinstripe::Shape::Disc {
            centre,
            radius,
            stroke,
            ..
        } => {
            let line = stroke.map_or(0., |(_, l)| l);
            (
                centre.0 - radius - line,
                centre.1 - radius - line,
                centre.0 + radius + line,
                centre.1 + radius + line,
            )
        }
        pinstripe::Shape::Ellipse { centre, rx, ry, .. } => {
            (centre.0 - rx, centre.1 - ry, centre.0 + rx, centre.1 + ry)
        }
        pinstripe::Shape::Polygon { points, .. } => {
            let left = points.iter().map(|p| p.0).fold(f32::MAX, f32::min);
            let right = points.iter().map(|p| p.0).fold(f32::MIN, f32::max);
            let top = points.iter().map(|p| p.1).fold(f32::MAX, f32::min);
            let bottom = points.iter().map(|p| p.1).fold(f32::MIN, f32::max);
            (left, top, right, bottom)
        }
    }
}

#[test]
fn the_pinstripe_sheet_fixture_is_row_one_at_treatment_forty() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 40 prints P = 32140, so P = [3, 2, 1, 4, 0] and R = 0 reads
    // F = 3, C = 0, E = 3 with D = 22692485 (PRD §65's pinned fixture 01).
    let treatment = Treatment::new(pinstripe::TREATMENT).unwrap();
    assert_eq!(permutation::permutation(treatment), [3, 2, 1, 4, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "32140");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 22_692_485,
            dye: 0,
            form: 3,
            index: 3,
        }
    );
    assert_eq!(pinstripe::TREATMENT, 40);
    assert_eq!(pinstripe::housing_kind(inputs.cut), 0, "bare glass");
    assert_eq!(pinstripe::bead_count(inputs.form), 3, "the triple");
    assert_eq!(pinstripe::bead_ink(inputs.form), pinstripe::BEAD_INKS[3]);
}

#[test]
fn the_pinstripe_plate_pins_the_370_by_113_plate() {
    let expanded = pinstripe::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (370., 113.));
    assert_eq!((expanded.narrowest, expanded.widest), (370., 370.));
    // `.retro.t39 { border-radius: 10px 10px 6px 6px }`.
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (10., 10., 6.)
    );
    assert_eq!(expanded.gap, pinstripe::LINE_GAP);
    assert_eq!(expanded.inset, pinstripe::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(pinstripe::PLATE_WIDTH, 370.);
    assert_eq!(pinstripe::PLATE_HEIGHT, 113.);
    assert_eq!(pinstripe::CANVAS_WIDTH, 370.);
    assert_eq!(pinstripe::CANVAS_HEIGHT, 113.);
    assert_eq!(pinstripe::BORDER, 1.);
    assert_eq!(pinstripe::V_PAD, 16.);
}

#[test]
fn the_pinstripe_style_uses_the_atlas_blood_sizes() {
    // The Atlas draws the project at 15 px, the host at 27 px and the ordinal
    // line at 14 px: the body is the 14 px line.
    assert_eq!(pinstripe::PROJECT_SIZE, 15.);
    assert_eq!(pinstripe::LINE_SIZE, 14.);
    assert!((pinstripe::PROJECT_SCALE - 15. / 14.).abs() < 1e-6);
    assert_eq!(pinstripe::HOST_SIZE, 27.);
    assert!((pinstripe::HOST_SCALE - 27. / 14.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(
        Style::Pinstripe.metrics(Density::Expanded),
        pinstripe::EXPANDED
    );
    assert_eq!(Style::Pinstripe.metrics(Density::Tab), pinstripe::TAB);
    assert_eq!(Style::Pinstripe.lead(), pinstripe::TEXT_LEAD);
    assert_eq!(Style::Pinstripe.trail(), pinstripe::TEXT_TRAIL);
    assert_eq!(Style::Pinstripe.pad(), pinstripe::V_PAD);
    assert_eq!(Style::Pinstripe.project_size(14.), 15.);
    assert_eq!(Style::Pinstripe.stub(), 0.);
}

#[test]
fn the_pinstripe_title_pins_the_centred_column() {
    // The Atlas sets the project in a 186-unit centred column
    // (`ctr(project, W / 2, 20, 15, K, 'UI', 186)`).
    assert_eq!(pinstripe::PROJECT_MAX_WIDTH, 186.);
    assert_eq!(pinstripe::TEXT_CENTRE_X, 185.);
    assert_eq!(pinstripe::TEXT_LEAD, 92.);
    assert_eq!(pinstripe::TEXT_TRAIL, 92.);
    assert_eq!(
        pinstripe::TEXT_LEAD + pinstripe::PROJECT_MAX_WIDTH + pinstripe::TEXT_TRAIL,
        pinstripe::PLATE_WIDTH
    );
    let identity = pinstripe_identity("Sidebar rewrite");
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), 370.);
    assert_eq!(placed.rect.height(), 113.);
    let fitted = placed
        .display
        .project
        .as_deref()
        .expect("the plate draws its project");
    assert!(advance(Role::Project, fitted, pinstripe::PROJECT_SIZE) <= 186.);
}

#[test]
fn the_pinstripe_host_column_pins_its_leads_and_growth() {
    assert_eq!(pinstripe::HOST_LEAD, 86.);
    assert_eq!(pinstripe::HOST_MAX_WIDTH, 170.);
    assert_eq!(pinstripe::ORDINAL_CENTRE, 316.);
    assert_eq!(
        pinstripe::ORDINAL_LEAD + pinstripe::ORDINAL_WIDTH / 2.,
        316.
    );
    // The host column never reaches the ordinal's, and the ordinal stays on
    // the plate.
    assert_eq!(
        pinstripe::HOST_LEAD + pinstripe::HOST_MAX_WIDTH,
        256.,
        "the host column's right edge"
    );
    assert_eq!(
        pinstripe::ORDINAL_LEAD,
        278.5,
        "the ordinal column's left edge"
    );
    assert_eq!(
        pinstripe::ORDINAL_LEAD + pinstripe::ORDINAL_WIDTH,
        353.5,
        "the ordinal column's right edge"
    );
    // The ordinal sits on the Atlas's 75 × 27 glass capsule.
    assert_eq!(pinstripe::CAPSULE_LEAD, 279.);
    assert_eq!(pinstripe::CAPSULE_TOP, 40.);
    assert_eq!(pinstripe::CAPSULE_WIDTH, 75.);
    assert_eq!(pinstripe::CAPSULE_HEIGHT, 27.);
    assert_eq!(pinstripe::CAPSULE_RADIUS, 14.);
    assert_eq!(
        (
            pinstripe::CAPSULE_LEAD as u32,
            (pinstripe::CAPSULE_LEAD + pinstripe::CAPSULE_WIDTH) as u32,
        ),
        (279, 354),
        "the capsule spans 279..354"
    );
    assert!(
        (pinstripe::CAPSULE_LEAD + pinstripe::CAPSULE_WIDTH / 2. - pinstripe::ORDINAL_CENTRE).abs()
            <= 1.,
        "the ordinal is centred on the capsule"
    );
    // The Atlas's two baselines, 64 and 59, carry the 27 px host above the
    // 14 px ordinal: the column starts 16 under the 27-unit title bar.
    let line = pinstripe::LINE_SIZE;
    assert_eq!(pinstripe::title_height(line), 27.);
    assert_eq!(pinstripe::host_top(line), 43.);
    assert_eq!(pinstripe::ordinal_top(line), 48.);
    assert_eq!(pinstripe::pole_top(line), 80.);
    assert_eq!(pinstripe::plate_height(line), 113.);
    for size in [line, 18., 24., 28.] {
        let height = pinstripe::plate_height(size);
        assert!(height >= 113.);
        let pole = pinstripe::pole_top(size);
        assert_eq!(height, pole + pinstripe::POLE_HEIGHT + pinstripe::POLE_FOOT);
        assert!(
            pole > pinstripe::host_top(size) + pinstripe::host_size(size),
            "{size}"
        );
    }
    assert!(
        pinstripe::plate_height(28.) > pinstripe::PLATE_HEIGHT,
        "200% text outgrows the standard plate"
    );
}

#[test]
fn the_pinstripe_bead_arrangements_follow_f_and_c() {
    // The Atlas `layouts` table: one bead, a diagonal pair, a triangle, a
    // horizontal triple and a square of four.
    let counts: Vec<usize> = (0..5).map(pinstripe::bead_count).collect();
    assert_eq!(counts, vec![1, 2, 3, 3, 4]);
    let beads: Vec<(f32, f32, f32)> = pinstripe::bead_layout(3).to_vec();
    assert_eq!(beads, vec![(-6., 0., 3.), (0., 0., 3.), (6., 0., 3.)]);
    assert_eq!(
        pinstripe::bead_ink(0),
        0x367E_DFFF,
        "the first arrangement's blue"
    );
    assert_eq!(pinstripe::bead_ink(4), 0xEF74_2BFF, "the square's orange");
    // Past the study's five arrangements and four housings the first is read.
    assert_eq!(pinstripe::clamped_form(5), 0);
    assert_eq!(pinstripe::clamped_cut(4), 0);
    assert_eq!(pinstripe::housing_kind(2), 2);
    // C adds its housing before the beads: 1 for the dark disc and the metal
    // tile, 2 for the double outline, none for bare glass.
    let housing = |cut: u8| {
        pinstripe::expanded_shapes(0, cut, pinstripe::LINE_SIZE, 370., 113.)
            .into_iter()
            .filter(|shape| matches!(shape, pinstripe::Shape::Round { radius, .. } if *radius == pinstripe::HOUSING_TILE_RADIUS))
            .count()
    };
    assert_eq!(housing(0), 0);
    assert_eq!(housing(2), 1, "the rounded metal tile");
    // The beads sit at the Atlas centre (45, 65) at 2.9 units.
    let discs: Vec<(f32, f32, f32)> = pinstripe::expanded_shapes(
        3,
        0,
        pinstripe::LINE_SIZE,
        pinstripe::PLATE_WIDTH,
        pinstripe::PLATE_HEIGHT,
    )
    .into_iter()
    .filter_map(|shape| match shape {
        pinstripe::Shape::Disc { centre, radius, .. } => Some((centre.0, centre.1, radius)),
        _ => None,
    })
    .collect();
    // The three ordinary lamps at (15, 14), (35, 14) and (55, 14), then the
    // fixture's horizontal triple at (45 − 6 · 2.9, 65), (45, 65) and
    // (45 + 6 · 2.9, 65).
    assert_eq!(discs[0], (15., 14., 7.));
    assert_eq!(discs[1], (35., 14., 7.));
    assert_eq!(discs[2], (55., 14., 7.));
    let triple = 3. * 2.9;
    assert!(
        discs[3].0 == 45. - 6. * 2.9 && discs[3].1 == 65. && (discs[3].2 - triple).abs() < 0.01
    );
    assert!(discs[4].0 == 45. && discs[4].1 == 65. && (discs[4].2 - triple).abs() < 0.01);
    assert!(
        discs[5].0 == 45. + 6. * 2.9 && discs[5].1 == 65. && (discs[5].2 - triple).abs() < 0.01
    );
}

#[test]
fn the_ordinal_sits_on_the_atlas_glass_capsule() {
    // The Atlas `i = 4` branch's `round(279, 40, 75, 27, 14, grad(0, 40, 0, 67,
    // #3392e7, #cdf5ff, #65b9ff, #b4edff), #3f74ab)` — the ordinal's blue glass
    // pill. Its ramp is the rounded shape's own fill, so the silhouette and its
    // stroke share one 14-radius outline and no square band paints its corners.
    let shapes = pinstripe::expanded_shapes(
        3,
        0,
        pinstripe::LINE_SIZE,
        pinstripe::PLATE_WIDTH,
        pinstripe::PLATE_HEIGHT,
    );
    let capsule_at = shapes
        .iter()
        .position(|shape| {
            matches!(
                shape,
                pinstripe::Shape::Round { x, y, radius, .. }
                    if (*x - pinstripe::CAPSULE_LEAD).abs() < 1e-3
                        && (*y - pinstripe::CAPSULE_TOP).abs() < 1e-3
                        && (*radius - pinstripe::CAPSULE_RADIUS).abs() < 1e-3
            )
        })
        .expect("the ordinal's glass capsule is painted in the sheet's own shapes");
    let capsule = &shapes[capsule_at];
    match capsule {
        pinstripe::Shape::Round {
            width,
            height,
            fill,
            stroke,
            ..
        } => {
            assert_eq!(*width, 75.);
            assert_eq!(*height, 27.);
            assert_eq!(
                fill,
                &pinstripe::Fill::Bands(pinstripe::CAPSULE_GLASS.to_vec()),
                "the four-stop blue glass ramp fills the rounded capsule itself"
            );
            assert_eq!(*stroke, Some((pinstripe::CAPSULE_STROKE, 1.)));
        }
        _ => unreachable!("matched a Round"),
    }
    // It is painted after the beads and before the pole's housing, as the
    // Atlas branch does.
    let beads = shapes
        .iter()
        .rposition(|shape| matches!(shape, pinstripe::Shape::Disc { .. }))
        .expect("the beads are painted");
    let pole = shapes
        .iter()
        .position(|shape| {
            matches!(
                shape,
                pinstripe::Shape::Round { x, y, .. }
                    if (*x - pinstripe::POLE_LEAD).abs() < 1e-3
                        && (*y - pinstripe::pole_top(pinstripe::LINE_SIZE)).abs() < 1e-3
            )
        })
        .expect("the pole's housing is painted");
    assert!(beads < capsule_at, "the capsule is painted after the beads");
    assert!(capsule_at < pole, "the capsule is painted before the pole");
    // The capsule is inside the plate and is the ordinal's own column.
    let (left, top, right, bottom) = shape_bounds(capsule);
    assert!(left >= 0. && top >= 0.);
    assert!(right <= pinstripe::PLATE_WIDTH && bottom <= pinstripe::PLATE_HEIGHT);
    assert_eq!(pinstripe::CAPSULE_RADIUS, 14.);
    assert!(
        (pinstripe::CAPSULE_LEAD + pinstripe::CAPSULE_WIDTH / 2. - pinstripe::ORDINAL_CENTRE).abs()
            <= 1.,
        "the ordinal is centred on the capsule"
    );
    // Its inks are the branch's four glass stops and the held `#3f74ab` outline.
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let reading = pinstripe::reading_of(0, ColorMode::Full, Tint::Custom(0x6641CF), &theme);
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for glass in pinstripe::CAPSULE_GLASS {
        let painted = pinstripe::paint_ink(glass, reading, ColorMode::Full, hue) >> 8;
        assert_eq!(painted, pinstripe::enamel(glass >> 8, reading.mark));
    }
    assert_eq!(
        pinstripe::paint_ink(pinstripe::CAPSULE_STROKE, reading, ColorMode::Full, hue) >> 8,
        pinstripe::capsule_ink(reading, ColorMode::Full, hue)
    );
    assert!(
        spaceport_settings::contrast::ratio(
            pinstripe::capsule_ink(reading, ColorMode::Full, hue),
            reading.ground
        ) >= palette::GRAPHIC_CONTRAST,
        "the capsule's outline clears the graphic floor"
    );
}

#[test]
fn the_pinstripe_pole_pins_its_housing_bars_and_gloss() {
    assert_eq!(pinstripe::POLE_LEAD, 86.);
    assert_eq!(pinstripe::POLE_WIDTH, 266.);
    assert_eq!(pinstripe::POLE_HEIGHT, 15.);
    assert_eq!(pinstripe::POLE_INNER_INSET, 1.);
    assert_eq!(pinstripe::POLE_INNER_WIDTH, 264.);
    assert_eq!(pinstripe::POLE_INNER_HEIGHT, 13.);
    assert_eq!(pinstripe::POLE_BAR_PITCH, 19.);
    assert_eq!(pinstripe::POLE_BAR_RATE, 19.);
    assert_eq!(pinstripe::POLE_BAR_START, 62.);
    assert_eq!(
        pinstripe::POLE_LEAD + pinstripe::POLE_INNER_INSET,
        87.,
        "the Atlas clip starts at x = 87"
    );
    // The bars scroll at 19 units a second over one 19-unit pitch: the phase is
    // zero at the start and every whole second.
    assert_eq!(pinstripe::pole_phase(0.), 0.);
    assert!((pinstripe::pole_phase(0.5) - 9.5).abs() < 1e-6);
    assert!(pinstripe::pole_phase(1.).abs() < 1e-3);
    // Every bar is 17 units across at the foot and 9 at the head, and the
    // count never changes as the phase advances: the pole scrolls, never
    // stretches.
    let rest = pinstripe::pole_shapes(pinstripe::LINE_SIZE, pinstripe::PLATE_WIDTH, 0.);
    let bars = |shapes: &[pinstripe::Shape]| {
        shapes
            .iter()
            .filter(|shape| matches!(shape, pinstripe::Shape::Polygon { .. }))
            .count()
    };
    assert_eq!(bars(&rest), 17);
    for phase in [0., 3.5, 9.5, 18.9] {
        let moved = pinstripe::pole_shapes(pinstripe::LINE_SIZE, pinstripe::PLATE_WIDTH, phase);
        let count = bars(&moved);
        assert!(
            (16..=17).contains(&count),
            "phase {phase} draws the pole's bars wall to wall: {count}"
        );
        for shape in &moved {
            if let pinstripe::Shape::Polygon { ink, .. } = shape {
                assert_eq!(*ink, pinstripe::POLE_BAR);
                let (left, top, right, bottom) = shape_bounds(shape);
                assert!((right - left - 17.).abs() < 1e-3);
                assert!(
                    (bottom - top - 13.).abs() < 1e-3,
                    "the pole's full inner height"
                );
            }
        }
    }
    // The gloss is the four-stop rect over the pole's inner span.
    assert!(rest.iter().any(|shape| matches!(
        shape,
        pinstripe::Shape::Bands { stops, height, .. }
            if stops.len() == 4 && (*height - 13.).abs() < 1e-3
    )));
}

#[test]
fn the_folded_tab_pins_its_metrics_and_title_column() {
    let tab = pinstripe::TAB;
    assert_eq!((tab.width, tab.height), (148., 32.));
    assert_eq!((tab.narrowest, tab.widest), (112., 178.));
    assert_eq!(
        (
            tab.corners_left,
            tab.corners_right,
            tab.corners_bottom_right
        ),
        (10., 10., 6.)
    );
    assert_eq!((tab.inset, tab.mark, tab.mark_gap), (6., 30., 10.));
    assert_eq!(pinstripe::MINI_HOUSING, 24.);
    assert_eq!(pinstripe::MINI_STRIP_WIDTH, 172.);
    assert_eq!(pinstripe::MINI_STRIP_HEIGHT, 32.);
    assert_eq!(pinstripe::TAB_TITLE_MAX, 119.);
    assert_eq!(pinstripe::TAB_TRAIL, 7.);
    // The Atlas strip is 172 wide and its key line starts at x = 46 with a
    // 119-unit maximum, leaving 7 units on the right.
    assert_eq!(
        tab.inset + tab.mark + tab.mark_gap,
        46.,
        "the title column starts at the Atlas x = 46"
    );
    assert_eq!(46. + pinstripe::TAB_TITLE_MAX + pinstripe::TAB_TRAIL, 172.);
    // At the preferred 148 px width the title column is centred between the
    // beads and the reserved margin; at the widest it is the full 119 units.
    let (x, width) = pinstripe::tab_title_box(148.);
    assert_eq!(x, 46.);
    assert_eq!(width, 89.);
    assert_eq!(
        pinstripe::tab_title_box(178.),
        (46., pinstripe::TAB_TITLE_MAX)
    );
    assert!(pinstripe::tab_title_box(112.).1 <= pinstripe::TAB_TITLE_MAX);
    // The mini beads scale the 24-unit housing into the 30 px art box.
    let frame = pinstripe::Frame::tab(tab).at(100., 100.);
    assert_eq!((frame.ux, frame.uy), (30. / 24., 30. / 24.));
    assert!(near(frame.point(12., 0.), (100. + 15., 100.)));
}

#[test]
fn the_folded_strip_covers_the_sheet_and_its_rules() {
    // The Atlas mini draws the title ramp over the whole strip, covering the
    // field it painted first: the tab paints the ramp and its rules only, plus
    // the title ramp below the 27-unit mark when the tab has grown.
    let shapes = pinstripe::tab_shapes(pinstripe::TAB.width, pinstripe::TAB.height);
    assert!(matches!(
        &shapes[0],
        pinstripe::Shape::Bands { stops, height, .. }
            if stops == &vec![pinstripe::RAMP_TOP, pinstripe::RAMP_MID, pinstripe::RAMP_LOW]
                && (*height - pinstripe::TITLE_BAR).abs() < 1e-3
    ));
    assert!(shapes.iter().any(|shape| matches!(
        shape,
        pinstripe::Shape::Rect { y, height, ink, .. }
            if (*y - pinstripe::TITLE_BAR).abs() < 1e-3
                && (*height - 5.).abs() < 1e-3
                && *ink == pinstripe::RAMP_LOW
    )));
    assert_eq!(
        shapes
            .iter()
            .filter(|shape| matches!(shape, pinstripe::Shape::Rect { height, .. } if (*height - 1.).abs() < 1e-3))
            .count(),
        11,
        "one white rule every 3 units across the 32-unit strip"
    );
    // Every strip shape sits inside the tab.
    for shape in &shapes {
        let (left, top, right, bottom) = shape_bounds(shape);
        assert!(left >= 0. && top >= 0., "{left} {top}");
        assert!(right <= pinstripe::TAB.width + 0.01);
        assert!(bottom <= pinstripe::TAB.height + 0.01);
    }
}

#[test]
fn the_art_boxes_pin_the_plate_and_the_tab_box() {
    let identity = pinstripe_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.mask, pinstripe::art_box(expanded.rect));
    assert_eq!(
        expanded.mask,
        Rect::new(expanded.rect.left + 1., expanded.rect.top + 1., 368., 111.)
    );
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.mask, pinstripe::tab_box(tab.rect, pinstripe::TAB));
    assert_eq!(tab.mask.left, tab.rect.left + 6.);
    assert_eq!(tab.mask.width(), 30.);
    assert_eq!(tab.mask.height(), 30.);
    assert!(tab.mask.top >= tab.rect.top);
    assert!(tab.mask.bottom <= tab.rect.bottom);
}

#[test]
fn the_barber_pole_scrolls_on_the_expanded_plate_only() {
    assert_eq!(pinstripe::clock(false, Density::Expanded), 0.);
    assert_eq!(pinstripe::clock(true, Density::Tab), 0.);
    assert_eq!(pinstripe::clock(false, Density::Tab), 0.);
    assert!(pinstripe::clock(true, Density::Expanded) >= 0.);
    // The bars are the only thing that moves: the rest of the plate is
    // identical at any phase, and the folded tab never reads the clock.
    let rest = shape_at(3, 0, Density::Expanded, 0.);
    let moved = shape_at(3, 0, Density::Expanded, 9.5);
    assert_ne!(rest, moved, "the bars move with the phase");
    assert_eq!(
        shape_at(3, 0, Density::Tab, 0.),
        shape_at(3, 0, Density::Tab, 9.5),
        "the folded tab never reads the clock"
    );
    let chrome = |phase: f32| {
        let mut values = Vec::new();
        for shape in pinstripe::expanded_shapes(
            3,
            0,
            pinstripe::LINE_SIZE,
            pinstripe::PLATE_WIDTH,
            pinstripe::PLATE_HEIGHT,
        ) {
            push_shape(&mut values, &shape);
        }
        let _ = phase;
        values
    };
    assert_eq!(chrome(0.), chrome(9.5), "only the pole layer moves");
}

#[test]
fn the_primitive_bound_covers_every_plate() {
    let mut max_expanded = 0;
    let mut max_tab = 0;
    for form in 0..5u8 {
        for cut in 0..4u8 {
            max_expanded =
                max_expanded.max(pinstripe::primitive_count(form, cut, Density::Expanded));
            max_tab = max_tab.max(pinstripe::primitive_count(form, cut, Density::Tab));
        }
    }
    assert_eq!(
        pinstripe::MAX_PRIMITIVES,
        max_expanded,
        "the published bound is the largest expanded plate"
    );
    assert!(max_tab <= max_expanded);
    let pinned = pinstripe::primitive_count(3, 0, Density::Expanded);
    assert!(pinned <= pinstripe::MAX_PRIMITIVES);
    assert_eq!(
        pinned,
        pinstripe::expanded_shapes(
            3,
            0,
            pinstripe::LINE_SIZE,
            pinstripe::PLATE_WIDTH,
            pinstripe::PLATE_HEIGHT
        )
        .len()
            + pinstripe::pole_shapes(pinstripe::LINE_SIZE, pinstripe::PLATE_WIDTH, 0.).len()
    );
}

#[test]
fn pinstripe_is_style_forty_and_pins_the_sibling_fallbacks() {
    // Treatment 40 is Pinstripe; 36 is WindowShade, 35 is Raster Rush, 41 is
    // Professional, 46 is Ready, 47 is Border Load and 48 is Green Desk, and
    // 43 and 45 remain Callsign until their studies land.
    assert_eq!(Style::of(Treatment::new(40).unwrap()), Style::Pinstripe);
    assert_eq!(Style::of(Treatment::new(36).unwrap()), Style::WindowShade);
    assert_eq!(Style::of(Treatment::new(35).unwrap()), Style::RasterRush);
    assert_eq!(Style::of(Treatment::new(34).unwrap()), Style::TwoPass);
    assert_eq!(Style::of(Treatment::new(41).unwrap()), Style::Professional);
    assert_eq!(Style::of(Treatment::new(46).unwrap()), Style::Ready);
    assert_eq!(Style::of(Treatment::new(47).unwrap()), Style::BorderLoad);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(Style::of(Treatment::new(49).unwrap()), Style::Filer);
    assert_eq!(Style::of(Treatment::new(50).unwrap()), Style::OneBit);
    assert_eq!(Style::of(Treatment::CALLSIGN), Style::Callsign);
}
