// ABOUTME: Pins Truss's painter through the real GPUI window: the four plates, hatching, reverse dye and folded diamonds.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::truss;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, Rgba, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use palette::Field;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Truss badge on an empty plate, drawn at one text size, colour mode and
/// cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Truss breathes only on the expanded plate.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, diamond box and list the measure step returned.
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

/// Draws one Truss plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_truss(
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

/// Fixture 01's Truss identity: R = 0, F = 3 (radii [51,16,16,51]), C = 0 (the
/// bottom plate filled), D = 4014870489.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(truss::TREATMENT).unwrap())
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

/// The art zone left of the text lead, inside the plate's 1 px border: every
/// wall hatch strap and the folded bar sit here.
fn art_zone(placed: &measure::Placement) -> Rect {
    Rect::new(
        placed.rect.left + truss::BORDER,
        placed.rect.top + truss::BORDER,
        truss::TEXT_LEAD - truss::BORDER,
        placed.rect.height() - 2. * truss::BORDER,
    )
}

/// The expanded plate's own canvas covers the measured art box, and the
/// density's selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-truss")
        .expect("the expanded plate draws its assembly");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the assembly's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-truss-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The words stay inside the column the lead and trailing margin leave.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(project.left(), rect.left + truss::BORDER + truss::TEXT_LEAD),
        "the project starts at the 38% lead"
    );
    assert!(
        f32::from(project.right()) <= rect.right - truss::BORDER - truss::TEXT_TRAIL + 0.5,
        "the project crossed the trailing margin: {project:?}"
    );
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(rect.bottom));
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right));
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            f32::from(drawn.right()) <= rect.right - truss::BORDER - truss::TEXT_TRAIL + 0.5,
            "{selector} at {drawn:?} crossed the trailing margin"
        );
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project line"
        );
    }
}

#[gpui::test]
fn truss_draws_the_four_plates_the_hatching_and_the_selected_dye(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_truss(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 383.);
    assert_eq!(placed.rect.height(), 116.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 3, C = 0, E = 3, D = 4014870489.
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
        (0, 3, 0, 3, 4_014_870_489)
    );
    // The plate paints the model's bounded operations: four plates of rim fill
    // and stroke, seventeen wall straps, top fill and stroke and five reverse
    // hatch lines. No wall-clock timing: the native frame and GPU cost stays
    // owed on #1384.
    let count = truss::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= truss::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 104, "the pinned frame's bounded operation count");
    // The wall straps are the quads the assembly actually paints in the accent.
    let theme = crate::config::Theme::default();
    let field = Field::of(crate::caption::dark(&theme));
    let reading = super::truss::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let accent = truss::ink(reading, field);
    let quads = painted_in(cx, art_zone(&placed));
    assert_eq!(
        counted(&quads, accent, Some(0xff)),
        truss::PLATES * truss::WALL_HATCH_LINES,
        "four plates of seventeen vertical straps"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Truss draws no Waybill stub"
    );
    // The frozen frame asks for no frame of its own in this harness; the
    // window's spinning path is pinned in `window::tests::identity`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_truss_empty_slot(cx);
}

#[gpui::test]
fn truss_draws_the_folded_tab_with_stacked_diamonds(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_truss(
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
        .expect("the folded tab draws its diamond box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-truss-tab")
        .expect("the folded tab draws its stacked diamonds");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-truss").is_none(),
        "the folded tab never draws the expanded selector"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
    assert!(
        cx.debug_bounds("identity-initials").is_some(),
        "the folded tab keeps its initials"
    );
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the tab prints the visible number in the label");
    assert!(ordinal.right() <= px(placed.rect.right));
    assert!(cx.debug_bounds("identity-stub").is_none());
    let count = truss::primitive_count(3, 0, Density::Tab);
    assert_eq!(count, 9, "four outlined diamonds and one selected bar");
    // The selected layer's bar is the one quad inside the diamond box, in the
    // tab's contrasting ink and inside the 26 px box.
    let theme = crate::config::Theme::default();
    let field = Field::of(crate::caption::dark(&theme));
    let reading = super::truss::reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    let contrast = truss::contrast(reading, field);
    let quads = painted_in(cx, placed.mask);
    assert_eq!(
        counted(&quads, contrast, Some(0xff)),
        1,
        "one selected layer is barred"
    );
    let bar = quads
        .iter()
        .find(|quad| {
            let target = rgb(contrast);
            (quad.solid.r - target.r).abs() <= 2. / 255.
                && (quad.solid.g - target.g).abs() <= 2. / 255.
                && (quad.solid.b - target.b).abs() <= 2. / 255.
        })
        .expect("the selected layer's bar is painted");
    let scale = cx.update(|window, _| window.scale_factor());
    assert!(
        bar.left >= f32::from(mark.left()) * scale - 1.
            && bar.right <= f32::from(mark.right()) * scale + 1.
            && bar.top >= f32::from(mark.top()) * scale - 1.
            && bar.bottom <= f32::from(mark.bottom()) * scale + 1.,
        "the selected bar sits outside the 26 px diamond box"
    );
    // The bar spans the selected diamond's width and sits on its centre line.
    let (x, y, width, height) = truss::tab_bar(0, 3);
    let left = placed.mask.left + x;
    let top = placed.mask.top + y;
    assert!(
        (bar.left - left * scale).abs() <= 1.,
        "{} against {left}",
        bar.left
    );
    assert!(
        (bar.top - top * scale).abs() <= 1.,
        "{} against {top}",
        bar.top
    );
    assert!((bar.right - (left + width) * scale).abs() <= 1.);
    assert!((bar.bottom - (top + height) * scale).abs() <= 1.);
}

#[gpui::test]
fn truss_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_truss(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-truss")
            .unwrap_or_else(|| panic!("{mode:?}: no assembly is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(383.));
        assert_eq!(plate.size.height, px(116.));
        assert_eq!(placed.mask, truss::art_box(placed.rect));
        drawn.push((mode, plate, canvas, project));
    }
    let found = |want: ColorMode| {
        drawn
            .iter()
            .find(|(mode, ..)| *mode == want)
            .map(|(_, plate, canvas, project)| (*plate, *canvas, *project))
            .unwrap()
    };
    let full = found(ColorMode::Full);
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        assert_eq!(found(mode), full, "{mode:?}");
    }
}

#[gpui::test]
fn the_reduced_motion_frame_reads_the_same_words_as_a_running_one(cx: &mut TestAppContext) {
    // A working agent's corner and a paused one draw the same plate outline,
    // art box, project line and host line, and the reduced-motion frame has
    // every word inside the plate: only the plates' pitch inside the canvas
    // moves, and it stands at phase zero when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_truss(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-truss")
            .unwrap_or_else(|| panic!("animates={animates}: no assembly"));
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
        for drawn in row.iter().flatten() {
            assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
            assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        }
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "animates={animates}: a canvas asks for no frame");
        seen.push((plate, canvas, project, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no plate, hatching or diamond is drawn.
fn assert_truss_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(truss::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_truss(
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
        cx.debug_bounds("identity-truss").is_none(),
        "no accepted slot draws no assembly"
    );
    assert!(cx.debug_bounds("identity-truss-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 383.);
    assert_eq!(placed.rect.height(), 116.);
}

/// At 200% text the grown plate keeps a wide CJK heading and the host line
/// inside it, with the project line's own 1.0 line height (AX-02).
#[gpui::test]
fn truss_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
    cx: &mut TestAppContext,
) {
    // At 200% text the plate grows, and a one-em CJK heading is elided in the
    // window's own shaping so it stays inside the room the lead leaves and
    // inside the plate (AX-02).
    let big = TEXT_SIZE * 2.;
    let identity = commit(
        FIRST,
        &"端末のアイデンティティを書き直す".repeat(2),
        "tinyboi",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(truss::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_truss(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 383.);
    let content = measure::body_height(truss::PROJECT_SCALE * big)
        + measure::body_height(big)
        + truss::EXPANDED.gap;
    assert!(placed.rect.height() > truss::EXPANDED.height);
    assert!(
        content + 2. * truss::V_PAD <= placed.rect.height() + 0.01,
        "the grown plate {} keeps the model's words {content} and padding",
        placed.rect.height()
    );
    assert_eq!(placed.mask, truss::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(project.right()) <= placed.rect.right - truss::BORDER - truss::TEXT_TRAIL + 0.5,
        "the CJK heading crossed the trailing margin: {project:?}"
    );
    assert!(
        project.top() >= px(placed.rect.top),
        "the grown project left the plate: {project:?}"
    );
    // The Atlas gives the project line an explicit 1.0 line height, which the
    // painter keeps: the real box is the shaped size, not GPUI's 1.618 default.
    let project_size = truss::PROJECT_SCALE * big;
    assert!(
        (f32::from(project.size.height) - project_size).abs() <= 0.5,
        "the project line box {} against {project_size}",
        f32::from(project.size.height)
    );
    // Every part of the host line — whose real line box is the window's own
    // default shaping, taller than the model's 20/14 estimate — stays inside
    // the grown plate.
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        let host_height = f32::from(drawn.size.height);
        assert!(
            host_height > measure::body_height(big) - 0.5,
            "{selector} is shorter than the model line: {host_height}"
        );
        assert!(
            host_height < placed.rect.height() - 2. * truss::V_PAD,
            "{selector} outgrew the grown plate: {host_height}"
        );
    }
    // The whole word column stays inside the plate vertically.
    let top = f32::from(project.top());
    let bottom = placed
        .display
        .line
        .iter()
        .filter_map(|part| cx.debug_bounds(selector(part.role)))
        .map(|drawn| f32::from(drawn.bottom()))
        .fold(top, f32::max);
    assert!(top >= placed.rect.top && bottom <= placed.rect.bottom);
    // The canvas covers the grown plate and the wall straps scale with it.
    let canvas = cx
        .debug_bounds("identity-truss")
        .expect("the grown plate draws its assembly");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}
