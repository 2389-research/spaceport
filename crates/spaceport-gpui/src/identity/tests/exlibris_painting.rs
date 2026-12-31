// ABOUTME: Pins Ex Libris's painter through the real GPUI window: the double frame, the seal and the folded tab.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::exlibris;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, TestAppContext, VisualTestContext, Window, div, prelude::*, px, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Ex Libris badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02): Ex
    /// Libris holds its engraving still either way.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, seal box and list the measure step returned.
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

/// Draws one Ex Libris plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_exlibris(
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

/// Fixture 01's Ex Libris identity: R = 0, F = 2 (4 rays), C = 0 (open
/// guilloché), D = 1759724156.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(exlibris::TREATMENT).unwrap())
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

/// The expanded plate's seal canvas and its seal box agree with the art box
/// the measure step returned.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-exlibris")
        .expect("the expanded plate draws its seal");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the seal's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
}

/// The words stay inside the column the lead and the hairline frame leave.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(
            project.left(),
            rect.left + exlibris::BORDER + exlibris::TEXT_LEAD
        ),
        "the project starts at the 30% lead"
    );
    assert!(
        f32::from(project.right()) <= rect.right - exlibris::BORDER - exlibris::TEXT_TRAIL + 0.5,
        "the project crossed the hairline frame's margin: {project:?}"
    );
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(rect.bottom));
    let inner = exlibris::frame_rect(rect, exlibris::FRAME_INNER_INSET);
    assert!(
        f32::from(project.top()) >= inner.top - 0.5,
        "the project sits above the inner hairline: {project:?}"
    );
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right));
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            f32::from(drawn.right()) <= rect.right - exlibris::TEXT_TRAIL + 2.5,
            "{selector} at {drawn:?} crossed the hairline frame's margin"
        );
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project line"
        );
        assert!(
            f32::from(drawn.bottom()) <= inner.bottom + 0.5,
            "{selector} crossed the inner hairline"
        );
    }
}

#[gpui::test]
fn exlibris_draws_the_plate_the_double_frame_and_the_seal(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_exlibris(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 344.);
    assert_eq!(placed.rect.height(), 100.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 2, C = 0, E = 2, D = 1759724156.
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
        (0, 2, 0, 2, 1_759_724_156)
    );
    // The plate paints the model's bounded operations: 2 frame strokes, 32
    // ellipses, no surround (C = 0), the disc fill and rim, the ring, the
    // rosette fill and the hub. No wall-clock timing: the native frame and GPU
    // cost stays owed on #1384.
    let count = exlibris::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= exlibris::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 39, "the pinned frame's bounded operation count");
    assert_eq!(
        exlibris::ellipses(inputs.form).len(),
        exlibris::ELLIPSES,
        "the pinned frame rotates 32 ellipses"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Ex Libris draws no Waybill stub"
    );
    // The engraving is still and asks for no frame of its own.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the engraving asks for no frame of its own");
    assert_exlibris_empty_slot(cx);
}

#[gpui::test]
fn exlibris_draws_the_folded_tab_cropped_to_the_seal(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_exlibris(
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
        .expect("the folded tab draws its seal box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-exlibris")
        .expect("the folded tab draws its cropped seal");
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
    assert!(cx.debug_bounds("identity-stub").is_none());
    // The tab paints no doubled frame strokes and its cut count is two lower.
    let count = exlibris::primitive_count(2, 0, Density::Tab);
    assert_eq!(count, 37);
    assert_eq!(
        count + 2,
        exlibris::primitive_count(2, 0, Density::Expanded)
    );
}

#[gpui::test]
fn exlibris_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_exlibris(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-exlibris")
            .unwrap_or_else(|| panic!("{mode:?}: no seal is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(344.));
        assert_eq!(plate.size.height, px(100.));
        assert_eq!(placed.mask, exlibris::art_box(placed.rect));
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
    // A working agent's corner and a paused one draw the same engraving: the
    // plate, the seal canvas, the project line and the host line are the same
    // bounds, and no frame is asked for by the canvas either way.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_exlibris(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-exlibris")
            .unwrap_or_else(|| panic!("animates={animates}: no seal"));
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
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "animates={animates}: a canvas asks for no frame");
        seen.push((plate, canvas, project, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the engraving");
}

/// A workspace that holds every slot has no accepted dye: the plate and its
/// words stay, and no seal or double frame is drawn.
fn assert_exlibris_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(exlibris::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_exlibris(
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
        cx.debug_bounds("identity-exlibris").is_none(),
        "no accepted slot draws no seal or frame"
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 344.);
    assert_eq!(placed.rect.height(), 100.);
}

#[gpui::test]
fn exlibris_holds_a_wide_glyph_at_two_hundred_percent_text(cx: &mut TestAppContext) {
    // At 200% text the plate grows, and a one-em CJK heading is elided in the
    // window's own shaping so it stays inside the room the lead and the hairline
    // frame leave and inside the grown plate (AX-02).
    let big = TEXT_SIZE * 2.;
    let identity = commit(
        FIRST,
        &"端末のアイデンティティを書き直す".repeat(2),
        "tinyboi",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(exlibris::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_exlibris(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 344.);
    let content = measure::body_height(exlibris::PROJECT_SCALE * big)
        + measure::body_height(big)
        + exlibris::EXPANDED.gap;
    assert!(placed.rect.height() > exlibris::EXPANDED.height);
    assert!(
        placed.rect.height() >= content + 2. * exlibris::V_PAD - 0.01,
        "the grown plate keeps {} px above and below its words",
        exlibris::V_PAD
    );
    assert_eq!(placed.mask, exlibris::art_box(placed.rect));
    let inner = exlibris::frame_rect(placed.rect, exlibris::FRAME_INNER_INSET);
    assert!(
        inner.height() >= content - 0.5,
        "the inner frame {} is shorter than the model's words {content}",
        inner.height()
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(project.right())
            <= placed.rect.left + exlibris::BORDER + placed.rect.width() - exlibris::TEXT_TRAIL
                + 0.5,
        "the CJK heading crossed the hairline frame's margin: {project:?}"
    );
    // The grown plate never clips its words (AX-02). The hairline sits inside
    // the 12 px padding, so the widest face at 200% may reach it; the plate
    // bounds hold every drawn word.
    assert!(
        project.top() >= px(placed.rect.top + exlibris::BORDER),
        "the grown project left the plate: {project:?}"
    );
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
    }
    let canvas = cx
        .debug_bounds("identity-exlibris")
        .expect("the grown plate draws its seal");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.height, placed.mask.height()));
}
