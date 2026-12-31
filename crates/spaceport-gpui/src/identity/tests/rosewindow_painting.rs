// ABOUTME: Pins Rose Window's painter through the real GPUI window: the rosette, its facets and lead lines, the boss and folded silhouette.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::rosewindow;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, Rgba, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Rose Window badge on an empty plate, drawn at one text size, colour
/// mode and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Rose Window's facets breathe only on the expanded plate.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, rosette box and list the measure step returned.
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

/// Draws one Rose Window plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_rosewindow(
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

/// Fixture 01's Rose Window identity: R = 0, F = 4 (six sectors), C = 0 (the
/// 4-unit boss), D = 2663065186.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(rosewindow::TREATMENT).unwrap())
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
    /// The left edge.
    left: f32,
    /// The colour, as painted.
    solid: Rgba,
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
                left.to_bits(),
            );
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            found.push(Painted { left, solid });
        }
        found
    })
}

/// The expanded plate's own canvas covers the measured art box, and the
/// density's selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-rosewindow")
        .expect("the expanded plate draws its rosette");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the rosette's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-rosewindow-tab").is_none(),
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
        close(
            project.left(),
            rect.left + rosewindow::BORDER + rosewindow::TEXT_LEAD
        ),
        "the project starts at the 33% lead"
    );
    assert!(
        f32::from(project.right())
            <= rect.right - rosewindow::BORDER - rosewindow::TEXT_TRAIL + 0.5,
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
            f32::from(drawn.right())
                <= rect.right - rosewindow::BORDER - rosewindow::TEXT_TRAIL + 0.5,
            "{selector} at {drawn:?} crossed the trailing margin"
        );
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project line"
        );
    }
}

#[gpui::test]
fn rosewindow_draws_the_rosette_the_lead_lines_and_the_boss(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_rosewindow(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 370.);
    assert_eq!(placed.rect.height(), 111.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 4 (six sectors), C = 0 (the
    // 4-unit boss), E = 4, D = 2663065186.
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
        (0, 4, 0, 4, 2_663_065_186)
    );
    // The plate paints the model's bounded operations: the disc's fill and rim,
    // six sectors of two halves of filled and ledged facets, the spoke star's
    // fill and edge and the 4-unit boss. No wall-clock timing: the native frame
    // and GPU cost stays owed on #1384.
    let count = rosewindow::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= rosewindow::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 2 + 8 * 6 + 2 + 1, "the pinned frame's bounded count");
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Rose Window draws no Waybill stub"
    );
    // The frozen frame asks for no frame of its own in this harness; the
    // window's spinning path is pinned in `window::tests::identity`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_rosewindow_empty_slot(cx);
}

#[gpui::test]
fn rosewindow_draws_the_folded_tab_with_the_petal_silhouette(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_rosewindow(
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
        .expect("the folded tab draws its rosette box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let canvas = cx
        .debug_bounds("identity-rosewindow-tab")
        .expect("the folded tab draws its rosette");
    assert!(close(canvas.left(), f32::from(mark.left())));
    assert!(close(canvas.top(), f32::from(mark.top())));
    assert!(close(canvas.size.width, f32::from(mark.size.width)));
    assert!(close(canvas.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-rosewindow").is_none(),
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
    let inputs = placed
        .display
        .commit
        .art
        .inputs
        .expect("fixture 01 holds an accepted dye");
    let count = rosewindow::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(
        count,
        2 + 8 * 6 + 2 + 1 + 2,
        "the shared glass, the petal silhouette and C = 0's undrawn hub"
    );
    assert!(count <= rosewindow::MAX_PRIMITIVES, "{count}");
}

#[gpui::test]
fn rosewindow_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_rosewindow(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-rosewindow")
            .unwrap_or_else(|| panic!("{mode:?}: no rosette is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(370.));
        assert_eq!(plate.size.height, px(111.));
        assert_eq!(placed.mask, rosewindow::art_box(placed.rect));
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
    // rosette canvas, project line and host line, and the reduced-motion frame
    // has every word inside the plate: only the companion facets' brightness
    // inside the canvas moves, and it stands at phase zero when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_rosewindow(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-rosewindow")
            .unwrap_or_else(|| panic!("animates={animates}: no rosette"));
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
/// and the art box stay, and no rosette is drawn.
fn assert_rosewindow_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(rosewindow::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_rosewindow(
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
        cx.debug_bounds("identity-rosewindow").is_none(),
        "no accepted slot draws no rosette"
    );
    assert!(cx.debug_bounds("identity-rosewindow-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 370.);
    assert_eq!(placed.rect.height(), 111.);
}

/// At 200% text the grown plate keeps a wide CJK heading and the host line
/// inside it, with the project line's own 1.0 line height (AX-02).
#[gpui::test]
fn rosewindow_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(rosewindow::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_rosewindow(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 370.);
    let content = measure::body_height(rosewindow::PROJECT_SCALE * big)
        + measure::body_height(big)
        + rosewindow::EXPANDED.gap;
    assert!(placed.rect.height() > rosewindow::EXPANDED.height);
    assert!(
        content + 2. * rosewindow::V_PAD <= placed.rect.height() + 0.01,
        "the grown plate {} keeps the model's words {content} and padding",
        placed.rect.height()
    );
    assert_eq!(placed.mask, rosewindow::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(project.right())
            <= placed.rect.right - rosewindow::BORDER - rosewindow::TEXT_TRAIL + 0.5,
        "the CJK heading crossed the trailing margin: {project:?}"
    );
    assert!(
        project.top() >= px(placed.rect.top),
        "the grown project left the plate: {project:?}"
    );
    // The Atlas gives the project line an explicit 1.0 line height, which the
    // painter keeps: the real box is the shaped size, not GPUI's 1.618 default.
    let project_size = rosewindow::PROJECT_SCALE * big;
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
            host_height < placed.rect.height() - 2. * rosewindow::V_PAD,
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
    // The canvas covers the grown plate.
    let canvas = cx
        .debug_bounds("identity-rosewindow")
        .expect("the grown plate draws its rosette");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// The eight-sector (F = 1) and thirteen-sector (F = 3) versions at 1× text in
/// neutral gray: both draw the rosette and keep the words inside the standard
/// plate, with every painted quad a neutral value.
#[gpui::test]
fn the_eight_and_thirteen_sector_versions_draw_in_neutral_gray_at_one_x(cx: &mut TestAppContext) {
    let treatment = Treatment::new(rosewindow::TREATMENT).unwrap();
    for (fixture, sectors) in [(FIRST + 4, 8usize), (FIRST + 2, 13usize)] {
        let identity = commit(fixture, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
            .at_treatment(treatment);
        let inputs = identity.art.inputs.expect("the fixture holds a slot");
        assert_eq!(rosewindow::sectors(inputs.form), sectors);
        let (cx, placed, plate) = draw_rosewindow(
            cx,
            identity,
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Monochrome,
            false,
        );
        check_plate(plate, &placed);
        assert_eq!(placed.rect.width(), 370.);
        assert_eq!(placed.rect.height(), 111.);
        check_expanded_art(cx, &placed);
        check_expanded_words(cx, &placed);
        // Every solid quad painted inside the plate is a neutral gray at 1×.
        let quads = painted_in(cx, placed.rect);
        assert!(!quads.is_empty(), "the plate paints its ground");
        for quad in &quads {
            let (red, green, blue) = (quad.solid.r, quad.solid.g, quad.solid.b);
            let spread = red.max(green).max(blue) - red.min(green).min(blue);
            assert!(
                spread <= 2. / 255.,
                "a painted quad at {} carries a hue: {spread}",
                quad.left
            );
        }
    }
}
