// ABOUTME: Pins Departures' painter through the real GPUI window: the board, its flaps, arrow, lamps and folded tab.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{Badge, TEXT_SIZE, selector};
use crate::identity::departures;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{Bounds, Pixels, Rgba, TestAppContext, VisualTestContext, px, rgb, size};
use measure::{Inputs, Rect, place};
use paint::Ink;
use palette::Reading;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// Draws one Departures board at `density` in `color_mode`, answering the
/// placement, the plate the window painted and the context its window is drawn
/// in.
fn draw_departures(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    let usable = Rect::new(0., 0., 800., 600.);
    let (view, cx) = cx.add_window_view(move |window, _| {
        let config = crate::config::Config::default();
        let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
        let placement = place(
            &identity,
            &Inputs {
                advance: &run,
                obstacles: &[],
                rtl: false,
                start: density,
                text_size: TEXT_SIZE,
                usable,
            },
        )
        .unwrap();
        Badge {
            animates,
            color_mode,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |badge, _| badge.placement.clone());
    let plate = cx
        .debug_bounds("identity-badge")
        .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
    (cx, placed, plate)
}

/// The reading the board paints `placed` with in `color_mode`.
fn reading_of(placed: &measure::Placement, color_mode: ColorMode) -> Reading {
    let config = crate::config::Config::default();
    let theme = crate::config::Theme::default();
    let ink = Ink {
        color_mode,
        mono: &config.terminal,
        project: &config.sidebar,
        text_size: TEXT_SIZE,
        theme: &theme,
        opaque: false,
        tint: Tint::Theme,
        animates: false,
    };
    paint::reading(placed, &ink)
}

/// Fixture 01's Departures identity: R = 0, F = 2 (northwest), C = 0 (bare
/// flap), D = 1504848168.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(departures::TREATMENT).unwrap())
}

/// Whether a drawn pixel edge sits within half a pixel of the measured value.
fn close(left: Pixels, right: f32) -> bool {
    (f32::from(left) - right).abs() <= 0.5
}

/// Checks the measured plate agrees with the drawn badge.
fn check_plate(plate: Bounds<Pixels>, placed: &measure::Placement) {
    assert!(close(plate.left(), placed.rect.left));
    assert!(close(plate.top(), placed.rect.top));
    assert!(close(plate.size.width, placed.rect.width()));
    assert!(close(plate.size.height, placed.rect.height()));
}

/// One quad the window painted, in the window's own pixels.
struct Painted {
    /// The upper edge.
    bottom: f32,
    /// The left edge.
    left: f32,
    /// The right edge.
    right: f32,
    /// The colour, as painted.
    solid: Rgba,
    /// The upper edge.
    top: f32,
}

/// Every quad the window painted inside the logical rectangle `area`, counted
/// once each: GPUI tessellates a quad with corner radii into its corners and
/// body, which share one bounds, so the same rectangle arrives several times.
fn painted_in(cx: &mut VisualTestContext, area: Rect) -> Vec<Painted> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let (x0, y0) = (area.left * scale, area.top * scale);
        let (x1, y1) = (area.right * scale, area.bottom * scale);
        let mut seen: Vec<(u32, u32, u32, u32, u32)> = Vec::new();
        let mut found: Vec<Painted> = Vec::new();
        for quad in window.painted_quads() {
            let Some(solid) = quad.background.as_solid().map(Rgba::from) else {
                continue;
            };
            let bounds = quad.bounds;
            let left = bounds.origin.x.0;
            let top = bounds.origin.y.0;
            let right = left + bounds.size.width.0;
            let bottom = top + bounds.size.height.0;
            if left < x0 - 1. || right > x1 + 1. || top < y0 - 1. || bottom > y1 + 1. {
                continue;
            }
            let key = (
                solid.r.to_bits(),
                solid.g.to_bits(),
                solid.b.to_bits(),
                solid.a.to_bits(),
                (left + top * 4096.).to_bits(),
            );
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            found.push(Painted {
                bottom,
                left,
                right,
                solid,
                top,
            });
        }
        found
    })
}

/// How many of `quads` paint `colour` at `alpha` (within two steps of an 8-bit
/// channel, as the window's own blending may round).
fn counted(quads: &[Painted], colour: u32, alpha: Option<u32>) -> usize {
    let target = rgb(colour);
    quads
        .iter()
        .filter(|quad| {
            let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
            near(quad.solid.r, target.r)
                && near(quad.solid.g, target.g)
                && near(quad.solid.b, target.b)
                && alpha.is_none_or(|alpha| near(quad.solid.a, alpha as f32 / 255.))
        })
        .count()
}

/// The quads of the board's own art inside `area`: the flaps' two halves and
/// their split, the lit lamp and the five unlit ones.
fn board_quads(quads: &[Painted], reading: Reading) -> usize {
    let ground = reading.ground;
    let metal = departures::soft(reading);
    counted(quads, departures::cell_top(ground), Some(0xff))
        + counted(quads, departures::cell_split(ground), Some(0xff))
        + counted(quads, departures::cell_bottom(ground), Some(0xff))
        + counted(quads, metal, Some(departures::LIT_ALPHA))
        + counted(quads, metal, Some(departures::LAMP_ALPHA))
}

/// The expanded board's canvas, its project row and its host rail, each where
/// the sheet puts it.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-departures")
        .expect("the expanded board draws its device");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the board's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
}

/// The project's flap cells stay inside the column the lead and the arrow's
/// zone leave, and above the host rail.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded board draws its project in flap cells");
    // The badge's 1 px border shifts every child inward by that pixel, as it
    // does for every treatment's list.
    assert!(
        close(
            project.left(),
            placed.rect.left + departures::BORDER + departures::TEXT_LEAD
        ),
        "the project starts at the 4% lead"
    );
    assert!(
        f32::from(project.right())
            <= placed.rect.right - departures::BORDER - departures::TEXT_TRAIL + 0.5,
        "the project crossed into the arrow's zone"
    );
    let height = departures::cell_height(departures::cell_text_size(TEXT_SIZE));
    assert!(close(project.size.height, height), "{:?}", project.size);
    assert!(project.top() >= px(placed.rect.top) && project.bottom() <= px(placed.rect.bottom));
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        assert!(
            f32::from(drawn.right()) <= placed.rect.right - departures::TEXT_TRAIL + 0.5,
            "{selector} at {drawn:?} crossed into the arrow's zone"
        );
        // The host rail sits on the lower line, below the flaps.
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the flaps"
        );
    }
}

/// The rectangle the six lamps occupy on `placed`'s board, in logical pixels.
fn lamp_zone(placed: &measure::Placement) -> Rect {
    let frame = departures::Frame::expanded(placed.rect);
    let (left, top) = frame.point(departures::LAMP_START, departures::LAMP_Y);
    let (last, ..) = departures::lamp_rect(departures::LAMPS - 1);
    Rect::new(
        left,
        top,
        (last + departures::LAMP_WIDTH - departures::LAMP_START) * frame.ux,
        departures::LAMP_HEIGHT * frame.uy,
    )
}

#[gpui::test]
fn departures_draws_the_board_the_arrow_and_the_six_lamps(cx: &mut TestAppContext) {
    let (cx, placed, plate) =
        draw_departures(cx, identity(), Density::Expanded, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 379.);
    assert_eq!(placed.rect.height(), 92.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 2, C = 0, E = 2, D = 1504848168.
    let inputs = placed
        .display
        .commit
        .art
        .inputs
        .expect("fixture 01 holds an accepted dye");
    assert_eq!(
        (
            inputs.dye,
            inputs.form,
            inputs.cut,
            inputs.index,
            inputs.detail
        ),
        (0, 2, 0, 2, 1_504_848_168)
    );
    let reading = reading_of(&placed, ColorMode::Full);
    let metal = departures::soft(reading);
    // The reduced-motion frame paints the board's own quads: three per flap
    // cell (its two halves and the split between them) and one per lamp, the
    // first lit. That count is the bounded frame budget this host can measure;
    // no wall-clock timing — the native frame cost stays owed on #1384.
    let cells = departures::cells(placed.display.project.as_deref().expect("a project")).len();
    assert_eq!(cells, 7);
    let project = cx
        .debug_bounds("identity-project")
        .expect("the flap row is drawn");
    let flaps = painted_in(
        cx,
        Rect::new(
            f32::from(project.left()),
            f32::from(project.top()),
            f32::from(project.size.width),
            f32::from(project.size.height),
        ),
    );
    assert_eq!(board_quads(&flaps, reading), 3 * cells);
    // The six lamps at the sheet's x 284 on a 12-unit pitch: one lit, five at
    // 34% alpha.
    let lamps = painted_in(cx, lamp_zone(&placed));
    assert_eq!(counted(&lamps, metal, Some(departures::LIT_ALPHA)), 1);
    assert_eq!(counted(&lamps, metal, Some(departures::LAMP_ALPHA)), 5);
    assert_eq!(board_quads(&lamps, reading), departures::LAMPS);
    // The lit lamp is the first at rest: its left edge is the sheet's x 284.
    let frame = departures::Frame::expanded(placed.rect);
    let (lamp_x, _) = frame.point(departures::LAMP_START, departures::LAMP_Y);
    let scale = cx.update(|window, _| window.scale_factor());
    let lit = lamps
        .iter()
        .find(|quad| {
            counted(
                std::slice::from_ref(quad),
                metal,
                Some(departures::LIT_ALPHA),
            ) == 1
        })
        .expect("the lit lamp is painted");
    assert!(
        (lit.left - lamp_x * scale).abs() < 1.,
        "{} against {}",
        lit.left,
        lamp_x * scale
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Departures draws no Waybill stub"
    );
    assert_departures_empty_slot(cx);
}

#[gpui::test]
fn departures_draws_the_folded_tab_as_the_arrow_and_its_split_line(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_departures(cx, identity(), Density::Tab, ColorMode::Full, false);
    check_plate(plate, &placed);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its departure box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-departures")
        .expect("the folded tab draws its arrow box");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project's flap cells"
    );
    assert!(
        cx.debug_bounds("identity-initials").is_some(),
        "the folded tab keeps its initials"
    );
    // The box paints the bare flap's tile and the single split line, and no
    // lamp: the tab draws no motion and no lamps.
    let reading = reading_of(&placed, ColorMode::Full);
    let zone = Rect::new(
        f32::from(mark.left()),
        f32::from(mark.top()),
        f32::from(mark.size.width),
        f32::from(mark.size.height),
    );
    let quads = painted_in(cx, zone);
    assert_eq!(
        counted(&quads, 0xffffff, Some(departures::TAB_FLAP_ALPHA)),
        1,
        "the bare flap's tile"
    );
    assert_eq!(
        counted(&quads, reading.ground, Some(0xff)),
        1,
        "the single split line"
    );
    assert_eq!(board_quads(&quads, reading), 0, "no flap cells or lamps");
    // The split line spans the whole box at the sheet's y 12, one unit tall.
    let scale = cx.update(|window, _| window.scale_factor());
    let frame = departures::Frame::tab(departures::TAB);
    let (_, split_y) = frame.point(0., departures::TAB_SPLIT.0);
    let split = quads
        .iter()
        .find(|quad| counted(std::slice::from_ref(quad), reading.ground, Some(0xff)) == 1)
        .expect("the split line is painted");
    let box_top = f32::from(mark.top()) * scale;
    assert!((split.top - box_top - split_y * scale).abs() < 1.);
    assert!((split.bottom - split.top - scale).abs() < 1.);
    assert!((split.left - f32::from(mark.left()) * scale).abs() < 1.);
    assert!((split.right - f32::from(mark.right()) * scale).abs() < 1.);
}

#[gpui::test]
fn departures_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) = draw_departures(cx, identity(), Density::Expanded, mode, false);
        let canvas = cx
            .debug_bounds("identity-departures")
            .unwrap_or_else(|| panic!("{mode:?}: no device is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        let reading = reading_of(&placed, mode);
        let flaps = painted_in(
            cx,
            Rect::new(
                f32::from(project.left()),
                f32::from(project.top()),
                f32::from(project.size.width),
                f32::from(project.size.height),
            ),
        );
        let lamps = painted_in(cx, lamp_zone(&placed));
        assert_eq!(
            board_quads(&flaps, reading),
            3 * 7,
            "{mode:?}: the flap cells"
        );
        assert_eq!(
            board_quads(&lamps, reading),
            departures::LAMPS,
            "{mode:?}: the six lamps"
        );
        drawn.push((mode, plate, canvas, project));
    }
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let found = |want: ColorMode| {
            drawn
                .iter()
                .find(|(mode, ..)| *mode == want)
                .map(|(_, plate, canvas, project)| (*plate, *canvas, *project))
                .unwrap()
        };
        let (full_plate, full_canvas, full_project) = found(ColorMode::Full);
        let (plate, canvas, project) = found(mode);
        assert_eq!(plate, full_plate, "{mode:?}");
        assert_eq!(canvas, full_canvas, "{mode:?}");
        assert_eq!(project, full_project, "{mode:?}");
    }
}

#[gpui::test]
fn the_reduced_motion_board_reads_the_same_words_as_a_running_one(cx: &mut TestAppContext) {
    // A frozen board keeps every word where a running one draws it: the plate,
    // the flap cells, the project row and the host rail are the same bounds,
    // and only the lit lamp may differ.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) =
            draw_departures(cx, identity(), Density::Expanded, ColorMode::Full, animates);
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no project"));
        let row: Vec<Option<Bounds<Pixels>>> = placed
            .display
            .line
            .iter()
            .map(|part| cx.debug_bounds(selector(part.role)))
            .collect();
        assert!(
            row.iter().all(Option::is_some),
            "animates={animates}: every part of the host rail is drawn"
        );
        // The reduced-motion frame lights the first lamp and the running one
        // lights some lamp: the two frames both paint six.
        let reading = reading_of(&placed, ColorMode::Full);
        let lamps = painted_in(cx, lamp_zone(&placed));
        assert_eq!(board_quads(&lamps, reading), departures::LAMPS);
        assert_eq!(
            counted(
                &lamps,
                departures::soft(reading),
                Some(departures::LIT_ALPHA)
            ),
            1,
            "animates={animates}: exactly one lamp is lit"
        );
        seen.push((plate, project, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves a word");
}

#[gpui::test]
fn a_departures_canvas_asks_for_no_frame_of_its_own(cx: &mut TestAppContext) {
    for animates in [false, true] {
        let (cx, _, _) =
            draw_departures(cx, identity(), Density::Expanded, ColorMode::Full, animates);
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(
            asked, 0,
            "animates={animates}: a canvas asks for no frame of its own"
        );
    }
}

/// A workspace that holds every slot has no accepted dye: the board, its flap
/// cells and its words stay, and no arrow, housing or lamp is drawn.
fn assert_departures_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(departures::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, _) = draw_departures(cx, identity, Density::Expanded, ColorMode::Full, false);
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(
        cx.debug_bounds("identity-departures").is_none(),
        "no accepted slot draws no device"
    );
    let reading = reading_of(&placed, ColorMode::Full);
    let lamps = painted_in(cx, lamp_zone(&placed));
    assert_eq!(
        board_quads(&lamps, reading),
        0,
        "no accepted slot paints no lamp"
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the flap row is drawn");
    let flaps = painted_in(
        cx,
        Rect::new(
            f32::from(project.left()),
            f32::from(project.top()),
            f32::from(project.size.width),
            f32::from(project.size.height),
        ),
    );
    assert_eq!(
        counted(&flaps, departures::cell_top(reading.ground), Some(0xff)),
        7,
        "the flap cells still draw"
    );
}
