// ABOUTME: Pins Gridline's painter through the real GPUI window: the plate, panel, livery, stripe, ticks and folded grid.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::gridline;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, SharedString, TestAppContext, TextRun, VisualTestContext, Window, div,
    prelude::*, px, rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Gridline badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Gridline holds its livery fixed either way.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, grid box and list the measure step returned.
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

/// Draws one Gridline plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_gridline(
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

/// Fixture 01's Gridline identity: R = 0, F = 3 (five bars, livery bits 15),
/// C = 0 (one racing-stripe track), D = 3244371306.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(gridline::TREATMENT).unwrap())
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

/// The expanded plate's own outline and art canvas cover the whole plate.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let plate_layer = cx
        .debug_bounds("identity-gridline-plate")
        .expect("the expanded plate draws its own outline");
    assert!(close(plate_layer.left(), placed.rect.left));
    assert!(close(plate_layer.top(), placed.rect.top));
    assert!(close(plate_layer.size.width, placed.rect.width()));
    assert!(close(plate_layer.size.height, placed.rect.height()));
    let art = cx
        .debug_bounds("identity-gridline")
        .expect("the expanded plate draws its panel, livery and stripe");
    assert!(close(art.left(), placed.rect.left));
    assert!(close(art.top(), placed.rect.top));
    assert!(close(art.size.width, placed.rect.width()));
    assert!(close(art.size.height, placed.rect.height()));
}

/// The words stay inside the column the lead and trailing margin leave, above
/// the racing stripe.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let title = rect.top + gridline::title_height(rect.height());
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(project.left(), rect.left + gridline::TEXT_LEAD),
        "the project starts at the 35% lead"
    );
    assert!(
        f32::from(project.right()) <= rect.right - gridline::TEXT_TRAIL + 0.5,
        "the project crossed the trailing margin: {project:?}"
    );
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(title) + px(0.5));
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right));
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            f32::from(drawn.right()) <= rect.right - gridline::TEXT_TRAIL + 0.5,
            "{selector} at {drawn:?} crossed the trailing margin"
        );
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project line"
        );
        assert!(
            f32::from(drawn.bottom()) <= title + 0.5,
            "{selector} crossed the racing stripe"
        );
    }
}

#[gpui::test]
fn gridline_draws_the_plate_the_panel_and_the_racing_stripe(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_gridline(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 367.);
    assert_eq!(placed.rect.height(), 92.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 3, C = 0, E = 3, D = 3244371306.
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
        (0, 3, 0, 3, 3_244_371_306)
    );
    // The plate paints the model's bounded operations: its own fill and
    // outline, the panel, four livery strokes, five bars, the numeral's shaped
    // line, one racing-stripe track and five ticks. No wall-clock timing: the
    // native frame and GPU cost stays owed on #1384.
    let count = gridline::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= gridline::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 19, "the pinned frame's bounded operation count");
    assert_eq!(gridline::livery(inputs.form).len(), 4);
    assert_eq!(gridline::bars(inputs.form), 5);
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Gridline draws no Waybill stub"
    );
    // The livery is fixed and asks for no frame of its own.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the livery asks for no frame of its own");
    assert_gridline_empty_slot(cx);
}

#[gpui::test]
fn gridline_draws_the_folded_tab_with_the_open_grid(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_gridline(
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
        .expect("the folded tab draws its grid box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-gridline-grid")
        .expect("the folded tab draws its open grid");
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
    // The visible number is printed separately in the tab's label, and the
    // canvas draws no numeral.
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the tab prints the visible number in the label");
    assert!(ordinal.right() <= px(placed.rect.right));
    assert!(cx.debug_bounds("identity-stub").is_none());
    let count = gridline::primitive_count(3, 0, Density::Tab);
    assert_eq!(count, 6, "one panel and five grid cells");
}

#[gpui::test]
fn gridline_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_gridline(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let outline = cx
            .debug_bounds("identity-gridline-plate")
            .unwrap_or_else(|| panic!("{mode:?}: no plate is drawn"));
        let art = cx
            .debug_bounds("identity-gridline")
            .unwrap_or_else(|| panic!("{mode:?}: no art is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(367.));
        assert_eq!(plate.size.height, px(92.));
        assert_eq!(placed.mask, gridline::art_box(placed.rect));
        drawn.push((mode, outline, art, project));
    }
    let found = |want: ColorMode| {
        drawn
            .iter()
            .find(|(mode, ..)| *mode == want)
            .map(|(_, outline, art, project)| (*outline, *art, *project))
            .unwrap()
    };
    let full = found(ColorMode::Full);
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        assert_eq!(found(mode), full, "{mode:?}");
    }
}

#[gpui::test]
fn the_reduced_motion_frame_reads_the_same_words_as_a_running_one(cx: &mut TestAppContext) {
    // A working agent's corner and a paused one draw the same plate: the
    // plate, the art canvas, the project line and the host line are the same
    // bounds, and no frame is asked for by the canvas either way.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_gridline(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let art = cx
            .debug_bounds("identity-gridline")
            .unwrap_or_else(|| panic!("animates={animates}: no art"));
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
        seen.push((plate, art, project, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the livery");
}

/// A workspace that holds every slot has no accepted dye: the plate and its
/// words stay, and no number panel, livery or racing stripe is drawn.
fn assert_gridline_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(gridline::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_gridline(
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
        cx.debug_bounds("identity-gridline-plate").is_some(),
        "the cut plate is still drawn"
    );
    assert!(
        cx.debug_bounds("identity-gridline").is_none(),
        "no accepted slot draws no panel, livery or stripe"
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 367.);
    assert_eq!(placed.rect.height(), 92.);
}

/// The width, ascent and descent the window shapes `text` at in the mono face.
fn shapes(window: &Window, text: &str, size: f32) -> (f32, f32, f32) {
    let config = crate::config::Config::default();
    let font = crate::config::font_for(&config.terminal);
    let line = window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size),
        &[TextRun {
            len: text.len(),
            font,
            color: rgb(0xffffff).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }],
        None,
    );
    (
        line.width().as_f32(),
        line.ascent.as_f32(),
        line.descent.as_f32(),
    )
}

#[gpui::test]
fn gridline_holds_a_wide_glyph_and_a_long_number_inside_the_plate_at_two_hundred_percent_text(
    cx: &mut TestAppContext,
) {
    // At 200% text the plate grows above the racing stripe, and a one-em CJK
    // heading is elided in the window's own shaping so it stays inside the
    // room the lead leaves and inside the plate (AX-02).
    let big = TEXT_SIZE * 2.;
    let identity = commit(
        FIRST,
        &"端末のアイデンティティを書き直す".repeat(2),
        "tinyboi",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(gridline::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_gridline(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 367.);
    let content = measure::body_height(gridline::PROJECT_SCALE * big)
        + measure::body_height(big)
        + gridline::EXPANDED.gap;
    assert!(placed.rect.height() > gridline::EXPANDED.height);
    let title = gridline::title_height(placed.rect.height());
    assert!(
        title >= content + 2. * gridline::V_PAD - 0.01,
        "the grown title {title} keeps the model's words {content} and padding"
    );
    assert_eq!(placed.mask, gridline::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(project.right()) <= placed.rect.right - gridline::TEXT_TRAIL + 0.5,
        "the CJK heading crossed the trailing margin: {project:?}"
    );
    assert!(
        project.top() >= px(placed.rect.top),
        "the grown project left the plate: {project:?}"
    );
    let stripe_top = px(placed.rect.top + title);
    assert!(
        project.bottom() <= stripe_top + px(0.5),
        "the grown project crossed the racing stripe: {project:?}"
    );
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        assert!(
            f32::from(drawn.bottom()) <= title + placed.rect.top + 0.5,
            "{selector} crossed the racing stripe: {drawn:?}"
        );
    }
    // The numeral is fitted to the sheared panel with the window's own
    // shaping: the pinned "01" keeps a readable size and its upright box stays
    // inside the panel; a six-digit number shrinks to fit too.
    let frame = gridline::Frame::expanded(placed.rect);
    let natural = gridline::numeral_size(frame.uy);
    let (scale, size) = cx.update(|window, _| {
        let (width, ascent, descent) = shapes(window, "01", natural);
        let scale = gridline::numeral_fit(width, ascent, descent, frame.ux, frame.uy);
        (scale, natural * scale)
    });
    assert!(scale > 0. && scale <= 1., "{scale}");
    assert!(size >= gridline::MIN_NUMERAL_SIZE, "{size}");
    cx.update(|window, _| {
        for text in ["01", "123456"] {
            let (width, ascent, descent) = shapes(window, text, natural);
            let scale = gridline::numeral_fit(width, ascent, descent, frame.ux, frame.uy);
            for (x, y) in gridline::numeral_box(width, ascent, descent, scale, frame.ux, frame.uy) {
                assert!(x >= gridline::panel_left(y) - 1e-3, "{text}: {x}");
                assert!(x <= gridline::panel_right(y) + 1e-3, "{text}: {x}");
            }
        }
    });
    let art = cx
        .debug_bounds("identity-gridline")
        .expect("the grown plate draws its art");
    assert!(close(art.left(), placed.rect.left));
    assert!(close(art.size.height, placed.rect.height()));
}
