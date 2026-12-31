// ABOUTME: Pins Rose Window's painter through the real GPUI window: the disc, the facets, the leadwork, the boss and the folded rosette.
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

/// One Rose Window badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02): Rose
    /// Window fades its facets only on the expanded plate.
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

/// Row 03's Rose Window identity: R = 2, F = 3 (thirteen sectors), C = 2 (the
/// hollow boss), so the folded tab draws its light 19-unit disc and deep
/// 9-unit opening.
fn hollow_identity() -> state::Commit {
    commit(2, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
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
    let mark = cx.debug_bounds("identity-mark").expect("the rosette's box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-rosewindow-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The words stay inside the column the 33% lead and the trailing margin leave.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(project.left(), rect.left + rosewindow::TEXT_LEAD),
        "the project starts at the 33% lead from the plate's outer edge"
    );
    assert!(
        f32::from(project.right()) <= rect.right - rosewindow::TEXT_TRAIL + 0.5,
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
            f32::from(drawn.right()) <= rect.right - rosewindow::TEXT_TRAIL + 0.5,
            "{selector} at {drawn:?} crossed the trailing margin"
        );
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project line"
        );
    }
}

/// The rosette is painted as paths, not quads: no quad sits inside the art
/// box, so a proof reads the canvas bounds and the scene's own data.
fn no_quads_in(cx: &mut VisualTestContext, area: Rect) -> bool {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let (x0, y0) = (area.left * scale, area.top * scale);
        let (x1, y1) = (area.right * scale, area.bottom * scale);
        !window.painted_quads().iter().any(|quad| {
            if quad.background.as_solid().map(Rgba::from).is_none() {
                return false;
            }
            let left = quad.bounds.origin.x.0;
            let top = quad.bounds.origin.y.0;
            let right = left + quad.bounds.size.width.0;
            let bottom = top + quad.bounds.size.height.0;
            !(left < x0 - 1. || right > x1 + 1. || top < y0 - 1. || bottom > y1 + 1.)
        })
    })
}

#[gpui::test]
fn rosewindow_draws_the_disc_the_facets_the_spokes_and_the_boss(cx: &mut TestAppContext) {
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
    assert!(
        no_quads_in(cx, placed.mask),
        "the rosette is painted as paths, not quads"
    );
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
    assert_eq!(rosewindow::sectors(inputs.form), 6);
    assert_eq!(rosewindow::boss_radius(inputs.cut), 4.);
    // The plate paints the model's bounded operations: the disc's fill and rim,
    // eight lead-lined fills per sector, the spokes' fill and stroke and the
    // boss. No wall-clock timing: the native frame and GPU cost stays owed on
    // #1384.
    let count = rosewindow::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= rosewindow::MAX_PRIMITIVES, "{count}");
    assert_eq!(
        count,
        5 + 8 * 6,
        "the pinned frame's bounded operation count"
    );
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
fn rosewindow_draws_the_folded_tab_with_its_hollow_rosette(cx: &mut TestAppContext) {
    // Row 03 holds R = 2, so F = 3 (thirteen sectors) and C = 2 (the hollow
    // boss: a 19-unit light disc with the 9-unit deep opening in the tab).
    let (cx, placed, plate) = draw_rosewindow(
        cx,
        hollow_identity(),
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
        .expect("row 03 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (3, 2));
    assert_eq!(rosewindow::sectors(inputs.form), 13);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its rosette box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-rosewindow-tab")
        .expect("the folded tab draws its rosette");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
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
    let count = rosewindow::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(
        count,
        5 + 8 * 13 + 1 + 2 + 3,
        "thirteen sectors, the hollow boss, the tab's spokes and its two discs"
    );
    assert!(
        no_quads_in(cx, placed.mask),
        "the folded rosette is painted as paths, not quads"
    );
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
    // art box, project line and host line, and the reduced-motion frame has
    // every word inside the plate: only the q = 1 facets' brightness moves
    // inside the canvas, and it stands at phase zero when paused.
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
        f32::from(project.right()) <= placed.rect.right - rosewindow::TEXT_TRAIL + 0.5,
        "the CJK heading crossed the trailing margin: {project:?}"
    );
    assert!(
        project.top() >= px(placed.rect.top),
        "the grown project left the plate: {project:?}"
    );
    let project_size = rosewindow::PROJECT_SCALE * big;
    assert!(
        (f32::from(project.size.height) - project_size).abs() <= 0.5,
        "the project line box {} against {project_size}",
        f32::from(project.size.height)
    );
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
    let top = f32::from(project.top());
    let bottom = placed
        .display
        .line
        .iter()
        .filter_map(|part| cx.debug_bounds(selector(part.role)))
        .map(|drawn| f32::from(drawn.bottom()))
        .fold(top, f32::max);
    assert!(top >= placed.rect.top && bottom <= placed.rect.bottom);
    let canvas = cx
        .debug_bounds("identity-rosewindow")
        .expect("the grown plate draws its rosette");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}
