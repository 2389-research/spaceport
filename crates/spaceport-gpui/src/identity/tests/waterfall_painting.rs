// ABOUTME: Pins Waterfall's painter through the real GPUI window: the 122 columns, the five meter marks and the folded tab.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::waterfall;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, Rgba, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use palette::Reading;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Waterfall badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02).
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, mark box and list the measure step returned.
    placement: measure::Placement,
    /// The size every part of the list is shaped at.
    text_size: f32,
}

impl Render for Plate {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let config = crate::config::Config::default();
        let theme = crate::config::Theme::default();
        let ink = Ink {
            color_mode: self.color_mode,
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: self.text_size,
            theme: &theme,
            opaque: false,
            tint: Tint::Theme,
            animates: self.animates,
        };
        div()
            .relative()
            .size_full()
            .child(paint::badge(&self.placement, None, &[], &ink))
    }
}

/// The pane every draw here leaves room in: 1200 × 720, so a plate grown for
/// 200% text still sits inside LY-01's height and area ceilings.
const USABLE: Rect = Rect {
    bottom: 720.,
    left: 0.,
    right: 1200.,
    top: 0.,
};

/// Draws one Waterfall plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_waterfall(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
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
                text_size,
                usable: USABLE,
            },
        )
        .unwrap();
        Plate {
            animates,
            color_mode,
            placement,
            text_size,
        }
    });
    cx.simulate_resize(size(px(1200.), px(720.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |plate, _| plate.placement.clone());
    let plate = cx
        .debug_bounds("identity-badge")
        .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
    (cx, placed, plate)
}

/// The reading the plate paints `placed` with in `color_mode` at `text_size`.
fn reading_of(placed: &measure::Placement, color_mode: ColorMode, text_size: f32) -> Reading {
    let config = crate::config::Config::default();
    let theme = crate::config::Theme::default();
    let ink = Ink {
        color_mode,
        mono: &config.terminal,
        project: &config.sidebar,
        text_size,
        theme: &theme,
        opaque: false,
        tint: Tint::Theme,
        animates: false,
    };
    paint::reading(placed, &ink)
}

/// Fixture 01's Waterfall identity: R = 0, F = 2 (the V), C = 0 (bottom), D =
/// 1209971899.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(waterfall::TREATMENT).unwrap())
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
#[derive(Clone, Copy)]
struct Painted {
    /// The lower edge.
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

/// Whether `quad` paints `colour` at `alpha` within two steps of an 8-bit
/// channel, as the window's own blending may round.
fn near_ink(quad: &Painted, colour: u32, alpha: u32) -> bool {
    let target = rgb(colour);
    let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
    near(quad.solid.r, target.r)
        && near(quad.solid.g, target.g)
        && near(quad.solid.b, target.b)
        && near(quad.solid.a, alpha as f32 / 255.)
}

/// How many of `quads` paint `colour` at `alpha`.
fn counted(quads: &[Painted], colour: u32, alpha: u32) -> usize {
    quads
        .iter()
        .filter(|quad| near_ink(quad, colour, alpha))
        .count()
}

/// Every ink the expanded spectrum paints a segment in: the ten ramp steps and
/// the pale playhead.
fn ramp_inks(reading: Reading) -> Vec<u32> {
    let mut inks: Vec<u32> = (0..waterfall::SEGMENTS)
        .map(|step| waterfall::step_ink(step, reading))
        .collect();
    inks.push(waterfall::pale(reading));
    inks
}

/// How many quads paint one of `inks` at full alpha.
fn spectrum_quads(quads: &[Painted], reading: Reading) -> usize {
    let inks = ramp_inks(reading);
    quads
        .iter()
        .filter(|quad| inks.iter().any(|&ink| near_ink(quad, ink, 0xff)))
        .count()
}

/// The logical rectangle the reserved strip occupies on `placed`'s plate.
fn strip_zone(placed: &measure::Placement) -> Rect {
    let rect = placed.rect;
    Rect::new(
        rect.left + waterfall::BORDER,
        rect.top + waterfall::title_height(rect.width(), rect.height()),
        rect.width() - 2. * waterfall::BORDER,
        waterfall::strip_height(rect.width()),
    )
}

/// The logical rectangle the five meter marks occupy on `placed`'s plate.
fn meter_zone(placed: &measure::Placement) -> Rect {
    let rect = placed.rect;
    let ux = rect.width() / waterfall::CANVAS_WIDTH;
    let uy = waterfall::unit_y(rect.width());
    let (last, _, width, _) = waterfall::meter_rect(waterfall::METERS - 1);
    Rect::new(
        rect.left + waterfall::METER_X * ux - 1.,
        rect.top + waterfall::METER_Y * uy - 1.,
        (last + width - waterfall::METER_X) * ux + 2.,
        waterfall::METER_HEIGHT * uy + 2.,
    )
}

/// The expanded plate's canvas, its project row and its host line, each where
/// the sheet puts it and all of it above the reserved strip.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-waterfall")
        .expect("the expanded plate draws its spectrum");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the spectrum's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
}

/// The words stay inside the column the lead and the meter marks leave, and
/// above the reserved strip.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let strip = rect.top + waterfall::title_height(rect.width(), rect.height());
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(
            project.left(),
            rect.left + waterfall::BORDER + waterfall::TEXT_LEAD
        ),
        "the project starts at the 5% lead"
    );
    assert!(
        f32::from(project.right()) <= rect.right - waterfall::BORDER - waterfall::TEXT_TRAIL + 0.5,
        "the project crossed into the meter marks' zone"
    );
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(rect.bottom));
    assert!(
        f32::from(project.bottom()) <= strip + 0.5,
        "the project crossed into the reserved strip: {:?} against {strip}",
        project
    );
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right));
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            f32::from(drawn.right()) <= rect.right - waterfall::TEXT_TRAIL + 2.5,
            "{selector} at {drawn:?} crossed into the meter marks' zone"
        );
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project line"
        );
        assert!(
            f32::from(drawn.bottom()) <= strip + 0.5,
            "{selector} crossed into the reserved strip"
        );
    }
}

/// Checks that every segment the model draws is painted where the frame puts
/// it, in its ramp ink or the pale playhead, and that nothing else in the
/// reserved strip is painted in a spectrum ink.
fn check_spectrum_quads(
    cx: &mut VisualTestContext,
    placed: &measure::Placement,
    reading: Reading,
    phase: f32,
) {
    let segments = waterfall::spectrum(2, 0, 1_209_971_899, Density::Expanded);
    let zone = strip_zone(placed);
    let quads = painted_in(cx, zone);
    assert_eq!(
        spectrum_quads(&quads, reading),
        segments.len(),
        "the strip paints one quad per segment"
    );
    let scale = cx.update(|window, _| window.scale_factor());
    let frame = waterfall::Frame::expanded(placed.rect);
    let pale = waterfall::pale(reading);
    let mut missing = 0;
    for segment in &segments {
        let (x, y, width, height) = waterfall::segment_rect(segment, Density::Expanded);
        let (left, top) = frame.band(placed.rect, x, y);
        let colour = if waterfall::on_playhead(
            phase,
            waterfall::normalized(segment.column, waterfall::COLUMNS),
        ) {
            pale
        } else {
            waterfall::step_ink(segment.step, reading)
        };
        let (want_left, want_top) = (left * scale, top * scale);
        let (want_width, want_height) = (width * frame.ux * scale, height * frame.uy * scale);
        let found = quads.iter().any(|quad| {
            near_ink(quad, colour, 0xff)
                && (quad.left - want_left).abs() <= 1.
                && (quad.top - want_top).abs() <= 1.
                && (quad.right - quad.left - want_width).abs() <= 1.5
                && (quad.bottom - quad.top - want_height).abs() <= 1.5
        });
        if !found {
            missing += 1;
        }
    }
    assert_eq!(missing, 0, "segments missing from the painted strip");
}

/// Checks the five meter marks: the F-th in the soft ink at full alpha and the
/// other four in the dye at 44%, each at its sheet position.
fn check_meter_quads(cx: &mut VisualTestContext, placed: &measure::Placement, reading: Reading) {
    let quads = painted_in(cx, meter_zone(placed));
    let soft = waterfall::soft(reading);
    assert_eq!(counted(&quads, soft, 0xff), 1, "one lit meter mark");
    assert_eq!(
        counted(&quads, reading.mark, waterfall::METER_ALPHA),
        4,
        "four dim meter marks"
    );
    let scale = cx.update(|window, _| window.scale_factor());
    let frame = waterfall::Frame::expanded(placed.rect);
    for index in 0..waterfall::METERS {
        let (x, y, width, height) = waterfall::meter_rect(index);
        let (left, top) = frame.point(x, y);
        let (colour, alpha) = waterfall::meter(index, 2, reading);
        let found = quads.iter().any(|quad| {
            near_ink(quad, colour, alpha)
                && (quad.left - left * scale).abs() <= 1.
                && (quad.top - top * scale).abs() <= 1.
                && (quad.right - quad.left - width * frame.ux * scale).abs() <= 1.5
                && (quad.bottom - quad.top - height * frame.uy * scale).abs() <= 1.5
        });
        assert!(found, "meter mark {index} is missing");
    }
}

#[gpui::test]
fn waterfall_draws_the_plate_the_122_columns_and_the_five_meters(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_waterfall(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 372.);
    assert_eq!(placed.rect.height(), 112.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 2, C = 0, E = 2, D = 1209971899.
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
        (0, 2, 0, 2, 1_209_971_899)
    );
    let reading = reading_of(&placed, ColorMode::Full, TEXT_SIZE);
    // The reduced-motion frame stands at the playhead's phase zero: the first
    // three columns take the pale ink and the rest carry the ramp.
    check_spectrum_quads(cx, &placed, reading, 0.);
    check_meter_quads(cx, &placed, reading);
    // The plate's bounded frame this host can count: one quad per segment of
    // the fixture's spectrum plus the five meter marks, inside the 122 × 10
    // segment ceiling (the five meter marks are a separate five quads). No
    // wall-clock timing: the native frame and GPU cost stays owed on #1384.
    let segments = waterfall::spectrum(2, 0, 1_209_971_899, Density::Expanded);
    assert_eq!(segments.len(), 756);
    let ceiling = waterfall::COLUMNS * waterfall::SEGMENTS;
    assert!(
        segments.len() <= ceiling,
        "{} segments past the {ceiling} the band holds",
        segments.len()
    );
    let pale = waterfall::pale(reading);
    let strip = painted_in(cx, strip_zone(&placed));
    assert_eq!(
        counted(&strip, pale, 0xff),
        30,
        "the first three columns' 30 segments are pale"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Waterfall draws no Waybill stub"
    );
    assert_waterfall_empty_slot(cx);
}

#[gpui::test]
fn waterfall_draws_the_folded_tab_as_twelve_columns(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_waterfall(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its spectrum box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-waterfall")
        .expect("the folded tab draws its 12 columns");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
    assert!(
        cx.debug_bounds("identity-initials").is_some(),
        "the folded tab keeps its initials"
    );
    // The tab paints the model's 12 columns in the pale ink and no meter mark.
    let reading = reading_of(&placed, ColorMode::Full, TEXT_SIZE);
    let zone = Rect::new(
        f32::from(mark.left()),
        f32::from(mark.top()),
        f32::from(mark.size.width),
        f32::from(mark.size.height),
    );
    let quads = painted_in(cx, zone);
    let segments = waterfall::spectrum(2, 0, 1_209_971_899, Density::Tab);
    assert_eq!(segments.len(), 75);
    assert_eq!(
        counted(&quads, waterfall::pale(reading), 0xff),
        segments.len()
    );
    assert_eq!(
        counted(&quads, waterfall::soft(reading), 0xff),
        0,
        "the folded tab draws no lit meter mark"
    );
    assert_eq!(
        counted(&quads, reading.mark, waterfall::METER_ALPHA),
        0,
        "the folded tab draws no dim meter marks"
    );
    // Twelve columns: every one of them lit at least once, at x 1 + 2i of the
    // 26 px box.
    let scale = cx.update(|window, _| window.scale_factor());
    let mut columns: Vec<i32> = quads
        .iter()
        .filter(|quad| near_ink(quad, waterfall::pale(reading), 0xff))
        .map(|quad| (quad.left / scale - f32::from(mark.left())).round() as i32)
        .collect();
    columns.sort_unstable();
    columns.dedup();
    assert_eq!(
        columns.len(),
        12,
        "the folded tab lights twelve distinct columns"
    );
}

#[gpui::test]
fn waterfall_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_waterfall(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-waterfall")
            .unwrap_or_else(|| panic!("{mode:?}: no spectrum is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        let reading = reading_of(&placed, mode, TEXT_SIZE);
        let strip = painted_in(cx, strip_zone(&placed));
        assert_eq!(
            spectrum_quads(&strip, reading),
            756,
            "{mode:?}: the spectrum's segments"
        );
        let meters = painted_in(cx, meter_zone(&placed));
        assert_eq!(
            counted(&meters, waterfall::soft(reading), 0xff),
            1,
            "{mode:?}: the lit meter mark"
        );
        assert_eq!(
            counted(&meters, reading.mark, waterfall::METER_ALPHA),
            4,
            "{mode:?}: the dim meter marks"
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
fn the_reduced_motion_frame_reads_the_same_words_as_a_running_one(cx: &mut TestAppContext) {
    // A frozen plate keeps every word where a running one draws it: the plate,
    // the spectrum's canvas, the project line and the host line are the same
    // bounds. Only the playhead's pale columns differ, and the fixed spectrum
    // is the same segments either way.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_waterfall(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-waterfall")
            .unwrap_or_else(|| panic!("animates={animates}: no spectrum"));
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
            "animates={animates}: every part of the host line is drawn"
        );
        let reading = reading_of(&placed, ColorMode::Full, TEXT_SIZE);
        let strip = painted_in(cx, strip_zone(&placed));
        assert_eq!(
            spectrum_quads(&strip, reading),
            756,
            "animates={animates}: the spectrum is the same segments"
        );
        let pale = counted(&strip, waterfall::pale(reading), 0xff);
        assert!(
            (1..756).contains(&pale),
            "animates={animates}: {pale} pale segments, neither none nor all"
        );
        // The words never overlap the reserved strip either way.
        let strip_top =
            placed.rect.top + waterfall::title_height(placed.rect.width(), placed.rect.height());
        assert!(f32::from(project.bottom()) <= strip_top + 0.5);
        seen.push((plate, canvas, project, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves a word");
}

#[gpui::test]
fn a_waterfall_canvas_asks_for_no_frame_of_its_own(cx: &mut TestAppContext) {
    for animates in [false, true] {
        let (cx, _, _) = draw_waterfall(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(
            asked, 0,
            "animates={animates}: a canvas asks for no frame of its own"
        );
    }
}

/// A workspace that holds every slot has no accepted dye: the plate, its canvas
/// and its words stay, and no segment or meter mark is drawn.
fn assert_waterfall_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(waterfall::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_waterfall(
        cx,
        identity,
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(
        cx.debug_bounds("identity-waterfall").is_none(),
        "no accepted slot draws no spectrum"
    );
    let reading = reading_of(&placed, ColorMode::Full, TEXT_SIZE);
    assert_eq!(
        spectrum_quads(&painted_in(cx, strip_zone(&placed)), reading),
        0
    );
    assert_eq!(painted_in(cx, meter_zone(&placed)).len(), 0);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 372.);
    assert_eq!(placed.rect.height(), 112.);
}

#[gpui::test]
fn waterfall_holds_a_wide_glyph_at_two_hundred_percent_text(cx: &mut TestAppContext) {
    // At 200% text the plate grows, and a one-em CJK heading is elided in the
    // window's own shaping so it stays inside the room the lead and the meter
    // marks leave and above the reserved strip (AX-02).
    let big = TEXT_SIZE * 2.;
    let identity = commit(
        FIRST,
        &"端末のアイデンティティを書き直す".repeat(2),
        "tinyboi",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(waterfall::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_waterfall(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 372.);
    let strip = waterfall::strip_height(placed.rect.width());
    let content = measure::body_height(waterfall::PROJECT_SCALE * big)
        + measure::body_height(big)
        + waterfall::EXPANDED.gap;
    let title = waterfall::title_height(placed.rect.width(), placed.rect.height());
    assert!(placed.rect.height() > waterfall::EXPANDED.height);
    assert!(
        title >= content,
        "the grown title {title} is under the {content} its words need"
    );
    assert!(
        placed.rect.height() >= content + 2. * waterfall::V_PAD + strip - 0.01,
        "the grown plate keeps the strip below its words"
    );
    assert_eq!(placed.mask, waterfall::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(project.right())
            <= placed.rect.left + waterfall::BORDER + placed.rect.width() - waterfall::TEXT_TRAIL
                + 0.5,
        "the CJK heading crossed into the meter marks' zone: {project:?}"
    );
    assert!(
        f32::from(project.bottom()) <= placed.rect.top + title + 0.5,
        "the grown project crossed into the reserved strip"
    );
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        assert!(f32::from(drawn.bottom()) <= placed.rect.top + title + 0.5);
    }
    // The spectrum keeps its own scale at the bottom of the grown plate: every
    // segment the model draws is still painted where the frame puts it.
    let reading = reading_of(&placed, ColorMode::Full, big);
    check_spectrum_quads(cx, &placed, reading, 0.);
}
