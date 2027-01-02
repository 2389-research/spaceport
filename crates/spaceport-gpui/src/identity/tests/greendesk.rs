// ABOUTME: Pins Green Desk (Atlas vintageArt i = 12, treatment 48): the 361 × 108 Atari ST file window, its hatch, gadgets, track, desktop object and drive light.
// ABOUTME: Headless: the placements are the measure step's and the geometry is the Atlas vintage study's own.
use super::*;

use crate::identity::greendesk;
use display::{Density, Display, Role, Style};
use fixtures::{FIRST, FIXTURES, SCOPE, commit};
use measure::{Inputs, Rect, place};
use palette::Reading;
use spaceport_settings::{ColorMode, Theme, Tint, Treatment};

/// The size every body word of Green Desk is shaped at in these tests: the
/// Atlas's 14 px basic line (2 × 2 pixel cells, seven rows tall).
pub(super) const TEXT_SIZE: f32 = 14.;

/// The fixture project, host and ordinal the plate proofs draw the pixel words
/// from: row 01's `Sidebar rewrite`, `tinyboi` and `#1`.
pub(super) const PROJECT: &str = "Sidebar rewrite";
pub(super) const HOST: &str = "tinyboi";
pub(super) const ORDINAL: &str = "#1";

/// Six-tenths of a character's size a character, ignoring bidi isolates, which
/// carry no width in the model's advance.
pub(super) fn advance(_role: Role, text: &str, at: f32) -> f32 {
    text.chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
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

/// One owner at treatment 48, with the owner's accepted slot and code.
pub(super) fn greendesk_identity(headline: &str) -> state::Commit {
    commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(greendesk::TREATMENT).unwrap())
}

/// The plate's material on the dyed white window, after AX-02's contrast pass.
pub(super) fn reading_of(dye: u8, mode: ColorMode, tint: Tint, theme: &Theme) -> Reading {
    greendesk::reading_of(dye, mode, tint, theme)
}

/// The tint hue the plate's mode ramp uses for `tint` on `theme`.
pub(super) fn hue_of(tint: Tint, theme: &Theme) -> u32 {
    greendesk::hue(tint, theme)
}

/// Whether two points are within a hair of each other.
pub(super) fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// One tone's bit pattern for a design signature.
pub(super) fn tone_bits(tone: greendesk::Tone) -> (u32, u32) {
    match tone {
        greendesk::Tone::Raw(raw) => (0, raw),
        greendesk::Tone::Held(raw) => (1, raw),
    }
}

/// One shape's numbers, flattened into bit patterns for a design signature.
pub(super) fn push_shape(values: &mut Vec<u32>, shape: &greendesk::Shape) {
    match shape {
        greendesk::Shape::Rect {
            x,
            y,
            width,
            height,
            ink,
        } => {
            values.extend([x.to_bits(), y.to_bits(), width.to_bits(), height.to_bits()]);
            let (kind, raw) = tone_bits(*ink);
            values.extend([kind, raw]);
        }
        greendesk::Shape::Line {
            from,
            to,
            ink,
            width,
        } => {
            values.extend([
                from.0.to_bits(),
                from.1.to_bits(),
                to.0.to_bits(),
                to.1.to_bits(),
            ]);
            values.push(width.to_bits());
            let (kind, raw) = tone_bits(*ink);
            values.extend([kind, raw]);
        }
        greendesk::Shape::Polyline { points, ink, width } => {
            for (x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            values.push(width.to_bits());
            let (kind, raw) = tone_bits(*ink);
            values.extend([kind, raw]);
        }
        greendesk::Shape::Polygon { points, ink } => {
            for (x, y) in points {
                values.extend([x.to_bits(), y.to_bits()]);
            }
            let (kind, raw) = tone_bits(*ink);
            values.extend([kind, raw]);
        }
        greendesk::Shape::Disc {
            centre,
            radius,
            fill,
            stroke,
        } => {
            values.extend([centre.0.to_bits(), centre.1.to_bits(), radius.to_bits()]);
            match fill {
                Some(ink) => {
                    values.push(1);
                    let (kind, raw) = tone_bits(*ink);
                    values.extend([kind, raw]);
                }
                None => values.push(0),
            }
            match stroke {
                Some((ink, width)) => {
                    values.push(1);
                    let (kind, raw) = tone_bits(*ink);
                    values.extend([kind, raw]);
                    values.push(width.to_bits());
                }
                None => values.push(0),
            }
        }
    }
}

/// One plate's geometry as plain bits at `density`: the expanded window, head,
/// track, object, drive light and pixel words at the fixture strings, or the
/// folded strip and object. Two fixtures that drew the same design would answer
/// the same bits.
pub(super) fn shape_at(form: u8, cut: u8, density: Density, elapsed: f64) -> Vec<u32> {
    let mut values = vec![u32::from(form), u32::from(cut)];
    match density {
        Density::Expanded => {
            for shape in greendesk::expanded_shapes(
                form,
                cut,
                (PROJECT, HOST, ORDINAL),
                TEXT_SIZE,
                greendesk::PLATE_WIDTH,
                greendesk::PLATE_HEIGHT,
                elapsed,
            ) {
                push_shape(&mut values, &shape);
            }
        }
        Density::Tab => {
            for shape in greendesk::tab_shapes(greendesk::TAB.width, greendesk::TAB.height) {
                push_shape(&mut values, &shape);
            }
            for shape in greendesk::tab_icon_shapes(form, cut) {
                push_shape(&mut values, &shape);
            }
        }
    }
    values
}

/// The bounding box of one shape, `(left, top, right, bottom)`.
pub(super) fn shape_bounds(shape: &greendesk::Shape) -> (f32, f32, f32, f32) {
    let points = |points: &[(f32, f32)]| -> (f32, f32, f32, f32) {
        (
            points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min),
            points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min),
            points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max),
            points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max),
        )
    };
    match shape {
        greendesk::Shape::Rect {
            x,
            y,
            width,
            height,
            ..
        } => (*x, *y, x + width, y + height),
        greendesk::Shape::Line { from, to, .. } => (
            from.0.min(to.0),
            from.1.min(to.1),
            from.0.max(to.0),
            from.1.max(to.1),
        ),
        greendesk::Shape::Polyline { points: path, .. }
        | greendesk::Shape::Polygon { points: path, .. } => points(path),
        greendesk::Shape::Disc { centre, radius, .. } => (
            centre.0 - radius,
            centre.1 - radius,
            centre.0 + radius,
            centre.1 + radius,
        ),
    }
}

/// The rects of one shape list as `(x, y, width, height, tone)`.
pub(super) fn rect_list(shapes: &[greendesk::Shape]) -> Vec<(f32, f32, f32, f32, greendesk::Tone)> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            greendesk::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect()
}

/// Whether `rects` holds a rectangle within a hair of each number.
pub(super) fn has_rect(
    rects: &[(f32, f32, f32, f32, greendesk::Tone)],
    want: (f32, f32, f32, f32, greendesk::Tone),
) -> bool {
    rects.iter().any(|&(x, y, width, height, ink)| {
        (x - want.0).abs() < 0.01
            && (y - want.1).abs() < 0.01
            && (width - want.2).abs() < 0.01
            && (height - want.3).abs() < 0.01
            && ink == want.4
    })
}

/// The expanded plate's pinned fixture-01 shape list: F = 4, C = 0, the rest
/// frame.
pub(super) fn fixture_shapes() -> Vec<greendesk::Shape> {
    greendesk::expanded_shapes(
        4,
        0,
        (PROJECT, HOST, ORDINAL),
        TEXT_SIZE,
        greendesk::PLATE_WIDTH,
        greendesk::PLATE_HEIGHT,
        0.,
    )
}

#[test]
fn the_greendesk_sheet_fixture_is_row_one_at_treatment_forty_eight() {
    let fixture = &FIXTURES[FIRST];
    assert_eq!(fixture.dye, 0);
    assert_eq!(palette::DYES[0], 0xED4816);
    // Treatment 48 prints P = 42130 (PRD §73), so P = [4, 2, 1, 3, 0] and R = 0
    // reads F = 4, C = 0, E = 4 with D = 329878087.
    let treatment = Treatment::new(48).unwrap();
    assert_eq!(permutation::permutation(treatment), [4, 2, 1, 3, 0]);
    let printed: String = permutation::permutation(treatment)
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect();
    assert_eq!(printed, "42130");
    let inputs = permutation::Inputs::of(SCOPE, fixture.id, treatment, expected(FIRST));
    assert_eq!(
        inputs,
        permutation::Inputs {
            cut: 0,
            detail: 329_878_087,
            dye: 0,
            form: 4,
            index: 4,
        }
    );
    assert_eq!(greendesk::TREATMENT, 48);
}

#[test]
fn the_greendesk_plate_pins_the_361_by_108_plate() {
    let expanded = greendesk::EXPANDED;
    assert_eq!((expanded.width, expanded.height), (361., 108.));
    assert_eq!((expanded.narrowest, expanded.widest), (361., 361.));
    assert_eq!(
        (
            expanded.corners_left,
            expanded.corners_right,
            expanded.corners_bottom_right
        ),
        (0., 0., 0.)
    );
    assert_eq!(expanded.gap, 4.);
    assert_eq!(expanded.inset, greendesk::TEXT_LEAD);
    assert_eq!((expanded.mark, expanded.mark_gap), (0., 0.));
    assert_eq!(greendesk::PLATE_WIDTH, 361.);
    assert_eq!(greendesk::PLATE_HEIGHT, 108.);
    assert_eq!(greendesk::CANVAS_WIDTH, 361.);
    assert_eq!(greendesk::CANVAS_HEIGHT, 108.);
    assert_eq!(greendesk::BORDER, 1.);
    // The Atlas desktop band the file window leaves at the right and foot.
    assert_eq!(greendesk::DESK_RIGHT, 9.);
    assert_eq!(greendesk::DESK_BOTTOM, 8.);
    assert_eq!(greendesk::WINDOW_WIDTH, 352.);
    assert_eq!(greendesk::WINDOW_HEIGHT, 100.);
    assert_eq!(greendesk::window_rect(361., 108.), (0., 0., 352., 100.));
    assert_eq!(greendesk::WINDOW_EDGE, 2.);
    assert_eq!(greendesk::V_PAD, 8.);
}

#[test]
fn the_greendesk_style_uses_the_atlas_st_sizes() {
    // The Atlas draws the title and the `DISK ` line at 2 × 2 pixel cells
    // (14 px) and the host at 4 × 4 cells (28 px): the body is the 14 px line,
    // the project is 14/14 and the host 28/14.
    assert_eq!(greendesk::PROJECT_SIZE, 14.);
    assert_eq!(greendesk::LINE_SIZE, 14.);
    assert!((greendesk::PROJECT_SCALE - 1.).abs() < 1e-6);
    assert_eq!(greendesk::HOST_SIZE, 28.);
    assert!((greendesk::HOST_SCALE - 2.).abs() < 1e-6);
    assert_eq!(Style::of(Treatment::new(48).unwrap()), Style::GreenDesk);
    assert_eq!(
        Style::GreenDesk.metrics(Density::Expanded),
        greendesk::EXPANDED
    );
    assert_eq!(Style::GreenDesk.metrics(Density::Tab), greendesk::TAB);
    assert_eq!(Style::GreenDesk.lead(), greendesk::TEXT_LEAD);
    assert_eq!(Style::GreenDesk.trail(), greendesk::TEXT_TRAIL);
    assert_eq!(Style::GreenDesk.pad(), greendesk::V_PAD);
    assert_eq!(Style::GreenDesk.project_size(14.), 14.);
    assert_eq!(Style::GreenDesk.project_size(28.), 28.);
    assert_eq!(Style::GreenDesk.stub(), 0.);
}

#[test]
fn the_greendesk_window_pins_the_atlas_insets() {
    // The title hatch, the clearing, the two square gadgets, the rule, the
    // divider, the stippled track and its thumb, at the Atlas's own numbers.
    assert_eq!((greendesk::HATCH_LEAD, greendesk::HATCH_TOP), (2., 3.));
    assert_eq!(greendesk::HATCH_STEP, 2.);
    assert_eq!(
        (greendesk::TITLE_CLEAR_HALF, greendesk::TITLE_CLEAR_TOP),
        (78., 3.)
    );
    assert_eq!(greendesk::TITLE_CLEAR_HEIGHT, 21.);
    assert_eq!(greendesk::clear_rect(TEXT_SIZE), (98., 3., 156., 21.));
    assert_eq!(
        (
            greendesk::GADGET_LEFT,
            greendesk::GADGET_RIGHT_PAD,
            greendesk::GADGET_TOP
        ),
        (1., 22., 2.)
    );
    assert_eq!(
        (greendesk::GADGET_WIDTH, greendesk::GADGET_HEIGHT),
        (21., 22.)
    );
    assert_eq!(
        (
            greendesk::GADGET_INNER_INSET,
            greendesk::GADGET_INNER_TOP,
            greendesk::GADGET_INNER_SIZE,
            greendesk::GADGET_INNER_EDGE
        ),
        (5., 7., 11., 2.)
    );
    assert_eq!(greendesk::gadget_lefts(greendesk::WINDOW_WIDTH), [1., 330.]);
    assert_eq!((greendesk::RULE_TOP, greendesk::RULE_HEIGHT), (24., 2.));
    assert_eq!(greendesk::DIVIDER_LEFT, 331.);
    assert_eq!(greendesk::DIVIDER_WIDTH, 2.);
    assert_eq!(greendesk::TRACK_LEFT, 333.);
    assert_eq!(greendesk::TRACK_WIDTH, 17.);
    assert_eq!((greendesk::THUMB_HEIGHT, greendesk::THUMB_DROP), (25., 14.));
    // The divider and the track drop one unit below the rule and the divider,
    // and the track stops 1 px inside the window's foot (100 − 27 = 73).
    assert_eq!(greendesk::divider_top(TEXT_SIZE), 25.);
    assert_eq!(greendesk::track_top(TEXT_SIZE), 26.);
    assert_eq!(greendesk::track_height(TEXT_SIZE), 73.);
    assert_eq!(greendesk::thumb_top(TEXT_SIZE), 40.);
    // The title column sits between the gadgets: 308 units from x = 22 to
    // x = 330, centred on the window's centre at x = 176.
    assert_eq!(greendesk::TEXT_LEAD, 22.);
    assert_eq!(greendesk::TITLE_COLUMN, 308.);
    assert_eq!(greendesk::TEXT_TRAIL, 31.);
    assert_eq!(greendesk::TITLE_CENTRE, 176.);
}

#[test]
fn the_greendesk_title_pins_its_centre_room_and_bitmap_fit() {
    assert_eq!((greendesk::TITLE_TOP, greendesk::TITLE_PAD_BELOW), (6., 4.));
    assert!(greendesk::project_bitmap_supports(PROJECT));
    assert!(!greendesk::project_bitmap_supports(
        "端末のアイデンティティ"
    ));
    assert!(!greendesk::project_bitmap_supports("café"));
    // The branch hands `pix` the project in its own case and centres it on
    // x = w / 2 = 176: the 15-character fixture run is 180 px of advance and
    // 178 px of ink, so it starts at 176 − 89 = 87.
    assert_eq!(
        greendesk::project_bitmap_advance(PROJECT, TEXT_SIZE),
        Some(180.)
    );
    assert_eq!(
        greendesk::project_box(PROJECT, TEXT_SIZE),
        (87., 6., 178., 14.)
    );
    // A lowercase project is in the table as it stands: the branch never
    // uppercases the title.
    assert_eq!(
        greendesk::project_bitmap_advance("sidebar", TEXT_SIZE),
        Some(84.)
    );
    assert_eq!(greendesk::project_bitmap_advance("café", TEXT_SIZE), None);
    assert_eq!(
        greendesk::project_fallback_box(TEXT_SIZE),
        (22., 6., 308., 14.)
    );
    let identity = greendesk_identity(PROJECT);
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(
        placed.display.project.as_deref(),
        Some(PROJECT),
        "the fixture title fits the 308-unit title column"
    );
}

#[test]
fn the_greendesk_bands_pin_the_atlas_coordinates() {
    // The desktop object, host, `DISK ` line and drive light at the Atlas's own
    // coordinates on the 361 × 108 plate.
    assert_eq!(
        (
            greendesk::OBJECT_X,
            greendesk::OBJECT_Y,
            greendesk::OBJECT_SCALE
        ),
        (41., 61., 2.25)
    );
    assert_eq!(greendesk::OBJECT_HALF, 22.5);
    assert_eq!(greendesk::OBJECT_TOP, 38.5);
    assert_eq!((greendesk::HOST_LEAD, greendesk::HOST_TOP_PAD), (83., 2.5));
    assert_eq!(greendesk::HOST_MAX_WIDTH, 248.);
    assert_eq!((greendesk::DISK_LEAD, greendesk::DISK_TOP_PAD), (85., 39.5));
    assert_eq!(greendesk::DISK_MAX_WIDTH, 246.);
    assert_eq!(greendesk::BAND_GAP, 12.5);
    assert_eq!(greendesk::HOST_PAD_BELOW, 9.);
    assert_eq!(greendesk::WINDOW_PAD, 8.);
    assert_eq!(
        (
            greendesk::LIGHT_LEFT,
            greendesk::LIGHT_DROP,
            greendesk::LIGHT_WIDTH,
            greendesk::LIGHT_HEIGHT
        ),
        (28., 11., 6., 3.)
    );
    assert_eq!((greendesk::LIGHT_STEP, greendesk::LIGHT_POSITIONS), (5., 5));
    assert_eq!(greendesk::LIGHT_RATE, 6.);
    // The branch's own `pix('DISK ' + code, …)` line carries the model's literal
    // ordinal in place of the zero-padded code.
    assert_eq!(greendesk::disk_line_string(ORDINAL), "DISK #1");
}

#[test]
fn the_greendesk_bands_pin_their_pixel_faces_and_growth() {
    // The pixel faces match the Atlas's three calls: 2/2/0 for the title and
    // the `DISK ` line and 4/4/1 for the host, whose 4 px columns differ from
    // Ready's and Border Load's 3 px ones.
    assert_eq!(
        greendesk::title_face(TEXT_SIZE),
        greendesk::PixFace {
            h: 2.,
            w: 2.,
            heavy: 0.
        }
    );
    assert_eq!(
        greendesk::host_face(TEXT_SIZE),
        greendesk::PixFace {
            h: 4.,
            w: 4.,
            heavy: 1.
        }
    );
    // At the body every band is the Atlas's own, so the plate does not grow.
    assert_eq!(greendesk::bitmap_unit(TEXT_SIZE), 2.);
    assert_eq!(greendesk::row_height(TEXT_SIZE), 14.);
    assert_eq!(greendesk::rule_top(TEXT_SIZE), 24.);
    assert_eq!(greendesk::head_height(TEXT_SIZE), 21.);
    assert_eq!(greendesk::band_top(TEXT_SIZE), 38.5);
    assert_eq!(greendesk::object_centre_y(TEXT_SIZE), 61.);
    assert_eq!(greendesk::host_top(TEXT_SIZE), 41.);
    assert_eq!(greendesk::disk_top(TEXT_SIZE), 78.);
    assert_eq!(greendesk::light_top(TEXT_SIZE), 89.);
    assert_eq!(greendesk::content_bottom(TEXT_SIZE), 92.);
    assert_eq!(greendesk::window_height(TEXT_SIZE), 100.);
    assert_eq!(greendesk::plate_height(TEXT_SIZE), 108.);
    // The host and `DISK ` boxes at the body.
    assert_eq!(greendesk::host_box(HOST, TEXT_SIZE), (83., 41., 171., 28.));
    assert_eq!(greendesk::host_bitmap_advance(HOST, TEXT_SIZE), Some(175.));
    assert_eq!(greendesk::host_bitmap_advance("café", TEXT_SIZE), None);
    assert_eq!(
        greendesk::disk_line_box(ORDINAL, TEXT_SIZE),
        (85., 78., 82., 14.)
    );
    assert!(greendesk::disk_line_bitmap_fits(ORDINAL, TEXT_SIZE));
    assert!(greendesk::disk_line_bitmap_fits(ORDINAL, TEXT_SIZE * 2.));
    // Nine host characters fill most of the 248-unit room; ten overrun it.
    assert_eq!(
        greendesk::host_bitmap_advance("BBBBBBBBB", TEXT_SIZE),
        Some(225.)
    );
    assert_eq!(
        greendesk::host_fallback_box(TEXT_SIZE),
        (83., 41., 248., 28.)
    );
    assert_eq!(
        greendesk::disk_line_fallback_box(TEXT_SIZE),
        (85., 78., 246., 14.)
    );
}

#[test]
fn a_long_ordinal_falls_back_from_the_disks_pixel_line() {
    // The `DISK ` line's room is the 246 units between x = 85 and the divider at
    // x = 331. At the standard body an ordinal of up to fifteen characters
    // (`#` and fourteen digits) still fits as pixel cells; at 200% text the
    // scaled cells run out after five (`#` and four digits), so a longer ordinal
    // keeps the lead and draws natively instead of overrunning the stippled
    // track.
    let big = TEXT_SIZE * 2.;
    assert!(greendesk::disk_line_bitmap_supports("#12345"));
    assert!(greendesk::disk_line_bitmap_supports("#12345678901234"));
    assert!(greendesk::disk_line_bitmap_fits(
        "#12345678901234",
        TEXT_SIZE
    ));
    assert!(!greendesk::disk_line_bitmap_fits(
        "#123456789012345",
        TEXT_SIZE
    ));
    assert!(greendesk::disk_line_bitmap_fits("#1234", big));
    assert!(!greendesk::disk_line_bitmap_fits("#12345", big));
    // The fallback keeps the Atlas lead at x = 85 and the 246-unit room on the
    // line's computed top, one grown body line tall.
    let (left, top, width, height) = greendesk::disk_line_box("#12345", big);
    assert_eq!((left, top, width), (85., 120., 260.));
    assert_eq!(height, 28.);
    assert!(width > greendesk::DISK_MAX_WIDTH);
    assert_eq!(
        greendesk::disk_line_fallback_box(big),
        (85., 120., 246., 28.)
    );
    // An identity with a wide ordinal keeps it whole at 200% text: the ordinal
    // is never elided, and the fallback's room stops clear of the divider.
    let wide = commit(FIRST, PROJECT, HOST, Some(123_456), Some("KJ"))
        .at_treatment(Treatment::new(greendesk::TREATMENT).unwrap());
    let inputs = Inputs {
        advance: &advance,
        obstacles: &[],
        rtl: false,
        start: Density::Expanded,
        text_size: big,
        usable: Rect::new(0., 0., 1200., 720.),
    };
    let grown = place(&wide, &inputs).expect("the grown plate fits a 1200 × 720 pane");
    assert_eq!(text(&grown.display, Role::Ordinal), Some("#123456"));
    assert!(!greendesk::disk_line_bitmap_fits("#123456", big));
    let (left, _, width, _) = greendesk::disk_line_fallback_box(big);
    assert_eq!(left + width, greendesk::DIVIDER_LEFT);
    // The standard body still draws the same seven-character ordinal as pixels.
    let standard = placed(&wide, Density::Expanded);
    assert_eq!(text(&standard.display, Role::Ordinal), Some("#123456"));
    assert!(greendesk::disk_line_bitmap_fits("#123456", TEXT_SIZE));
}
