// ABOUTME: Pins Raster Rush's painter through the real GPUI window: the art canvases, sheared host, strip words, folded sun and 200% text.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless; paths stay pinned by the geometry tests.
use super::*;

use super::painting::TEXT_SIZE;
use super::rasterrush::reading_of;
use crate::identity::rasterrush;
use crate::window::identity::shaped;
use display::{Density, Role, Style};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, Rgba, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Raster Rush badge on an empty plate, drawn at one text size, colour
/// mode and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Raster Rush scrolls its grid and glints only on the expanded plate.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, art box and list the measure step returned.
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

/// Draws one Raster Rush plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate the window
/// painted.
fn draw_rasterrush(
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

/// Fixture 01's Raster Rush identity: R = 0, F = 4 (5 slits), C = 0, E = 4,
/// D = 957376538.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(rasterrush::TREATMENT).unwrap())
}

/// Row 02's Raster Rush identity: R = 1, F = 2 (3 slits), C = 1, E = 7, so
/// the folded tab draws three cuts turned 45°.
fn turned_identity() -> state::Commit {
    commit(1, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(rasterrush::TREATMENT).unwrap())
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
                (left + top * 4096.).to_bits(),
            );
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            found.push(Painted { solid });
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

/// The expanded plate's three canvases cover the inner plate and the density's
/// selectors are the expanded ones.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    for selector in [
        "identity-rasterrush",
        "identity-host",
        "identity-rasterrush-front",
    ] {
        let canvas = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("the expanded plate draws {selector}"));
        assert!(close(canvas.left(), placed.mask.left), "{selector}");
        assert!(close(canvas.top(), placed.mask.top), "{selector}");
        assert!(close(canvas.size.width, placed.mask.width()), "{selector}");
        assert!(
            close(canvas.size.height, placed.mask.height()),
            "{selector}"
        );
    }
    assert!(
        cx.debug_bounds("identity-rasterrush-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The expanded plate's words sit centred inside the Atlas plain strip, with
/// the project at the text lead and never past the 199 px room.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let frame = rasterrush::Frame::expanded(rect);
    let (strip_x, strip_y, strip_w, strip_h) = frame.rect(
        rasterrush::STRIP_LEFT,
        rasterrush::STRIP_TOP,
        rasterrush::STRIP_WIDTH,
        rasterrush::STRIP_HEIGHT,
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the expanded plate draws its ordinal");
    assert!(
        close(project.left(), rect.left + rasterrush::TEXT_LEAD),
        "the project starts at the Atlas text lead: {project:?}"
    );
    for drawn in [project, ordinal] {
        assert!(
            f32::from(drawn.left()) >= rect.left + rasterrush::TEXT_LEAD - 1.5,
            "{drawn:?}"
        );
        assert!(
            f32::from(drawn.right()) <= rect.right - rasterrush::TEXT_TRAIL + 1.5,
            "the word crossed the trailing margin: {drawn:?}"
        );
        assert!(
            f32::from(drawn.top()) >= strip_y - 1.,
            "the word left the plain strip: {drawn:?}"
        );
        assert!(
            f32::from(drawn.bottom()) <= strip_y + strip_h + 1.,
            "the word left the plain strip: {drawn:?}"
        );
        assert!(drawn.left() >= px(strip_x - 1.) && drawn.right() <= px(strip_x + strip_w + 1.));
    }
    assert!(
        cx.debug_bounds("identity-code").is_none(),
        "the expanded plate prints the Atlas project/ordinal line, not the code"
    );
}

#[gpui::test]
fn rasterrush_draws_the_sunset_host_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_rasterrush(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 404.);
    assert_eq!(placed.rect.height(), 117.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 4 (5 slits), C = 0, E = 4,
    // D = 957376538.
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
        (0, 4, 0, 4, 957_376_538)
    );
    assert_eq!(rasterrush::slit_count(inputs.form), 5);
    assert_eq!(rasterrush::sun_slits(inputs.form, inputs.cut).len(), 5);
    assert_eq!(
        rasterrush::primitive_count(inputs.form, inputs.cut, Density::Expanded),
        rasterrush::MAX_PRIMITIVES
    );
    let theme = crate::config::Theme::default();
    let reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground, Some(0xff)) >= 1,
        "the dark paper backs the sky, ridge and strips"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Raster Rush draws no Waybill stub"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a canvas asks for no frame");
    assert_rasterrush_empty_slot(cx);
}

#[gpui::test]
fn rasterrush_draws_the_folded_sun(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_rasterrush(
        cx,
        turned_identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    let inputs = placed
        .display
        .commit
        .art
        .inputs
        .expect("row 02 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (2, 1));
    assert_eq!(rasterrush::tab_slits(inputs.form, inputs.cut).len(), 3);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its 26 px art box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-rasterrush-tab")
        .expect("the folded tab draws its mini canvas");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-rasterrush").is_none(),
        "the folded tab never draws the expanded art selector"
    );
    assert!(cx.debug_bounds("identity-rasterrush-front").is_none());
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
    assert_eq!(
        rasterrush::primitive_count(inputs.form, inputs.cut, Density::Tab),
        rasterrush::TAB_SUN_SAMPLES + 3,
        "the folded tab paints its sampled sun and three cuts"
    );
    let theme = crate::config::Theme::default();
    let reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground, Some(0xff)) >= 1,
        "the paper backs the folded tab"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn rasterrush_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (
        ColorMode,
        Bounds<Pixels>,
        Bounds<Pixels>,
        Bounds<Pixels>,
        Bounds<Pixels>,
    );
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_rasterrush(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let art = cx
            .debug_bounds("identity-rasterrush")
            .unwrap_or_else(|| panic!("{mode:?}: no back canvas is drawn"));
        let host = cx
            .debug_bounds("identity-host")
            .unwrap_or_else(|| panic!("{mode:?}: no host canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(404.));
        assert_eq!(plate.size.height, px(117.));
        assert_eq!(placed.mask, rasterrush::art_box(placed.rect));
        drawn.push((mode, plate, art, host, project));
    }
    let found = |want: ColorMode| {
        drawn
            .iter()
            .find(|(mode, ..)| *mode == want)
            .map(|(_, plate, art, host, project)| (*plate, *art, *host, *project))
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
    // canvases, project strip words and host canvas: only the scrolling grid
    // lines and the glint move, and they stand at t = 0 when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_rasterrush(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let art = cx
            .debug_bounds("identity-rasterrush")
            .unwrap_or_else(|| panic!("animates={animates}: no back canvas"));
        let host = cx
            .debug_bounds("identity-host")
            .unwrap_or_else(|| panic!("animates={animates}: no host canvas"));
        let front = cx
            .debug_bounds("identity-rasterrush-front")
            .unwrap_or_else(|| panic!("animates={animates}: no front canvas"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no project"));
        let ordinal = cx
            .debug_bounds("identity-ordinal")
            .unwrap_or_else(|| panic!("animates={animates}: no ordinal"));
        for drawn in [art, host, front, project, ordinal] {
            assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
            assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        }
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "animates={animates}: a canvas asks for no frame");
        seen.push((plate, art, host, front, project, ordinal));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
}

/// A workspace that holds every slot has no accepted dye: the plate and the
/// words stay, and no sunset, sun, stars, ridge, grid, chrome or folded sun is
/// drawn.
fn assert_rasterrush_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(rasterrush::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_rasterrush(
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
        cx.debug_bounds("identity-rasterrush").is_none(),
        "no accepted slot draws no back canvas"
    );
    assert!(cx.debug_bounds("identity-rasterrush-front").is_none());
    assert!(cx.debug_bounds("identity-rasterrush-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 404.);
    assert_eq!(placed.rect.height(), 117.);
}

#[gpui::test]
fn rasterrush_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
    cx: &mut TestAppContext,
) {
    let big = TEXT_SIZE * 2.;
    let identity = commit(
        FIRST,
        &"端末のアイデンティティを書き直す".repeat(2),
        "tinyboi extraction and verification host",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(rasterrush::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_rasterrush(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 404.);
    let expected = rasterrush::plate_height(big);
    assert!(expected > rasterrush::EXPANDED.height, "{expected}");
    assert!(
        (placed.rect.height() - expected).abs() <= 0.5,
        "the 200% plate height {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(measure::expanded_height(Style::RasterRush, big), expected);
    assert_eq!(placed.mask, rasterrush::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the grown plate draws its ordinal");
    assert!(
        f32::from(project.right()) <= placed.rect.right - rasterrush::TEXT_TRAIL + 1.5,
        "the CJK heading crossed the trailing margin: {project:?}"
    );
    let project_size = big * rasterrush::PROJECT_SCALE;
    assert!(
        (f32::from(project.size.height) - project_size).abs() <= 0.5,
        "the project line box {} against {project_size}",
        f32::from(project.size.height)
    );
    assert!(project.top() >= px(placed.rect.top) && project.bottom() <= px(placed.rect.bottom));
    assert!(ordinal.top() >= px(placed.rect.top) && ordinal.bottom() <= px(placed.rect.bottom));
    let fitted = placed
        .display
        .project
        .as_deref()
        .expect("the grown plate draws its project");
    assert!(fitted.contains(spaceport_truncate::ELLIPSIS), "{fitted:?}");
    let host = placed
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Host)
        .map(|part| part.text.as_str())
        .expect("a host line");
    assert!(host.contains(spaceport_truncate::ELLIPSIS), "{host:?}");
    let canvas = cx
        .debug_bounds("identity-rasterrush")
        .expect("the grown plate draws its back canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
    assert!(cx.debug_bounds("identity-host").is_some());
}
