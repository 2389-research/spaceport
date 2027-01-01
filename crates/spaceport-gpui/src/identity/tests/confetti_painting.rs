// ABOUTME: Pins Confetti's painter through the real GPUI window: the rail, dots, tilted label, motifs, backings and folded tab.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::confetti;
use crate::window::identity::shaped;
use display::{Density, Role, Style};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, TestAppContext, VisualTestContext, Window, div, prelude::*, px, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Confetti badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Confetti bounces its motif only on the expanded plate.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, motif box and list the measure step returned.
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

/// Draws one Confetti plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_confetti(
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

/// Fixture 01's Confetti identity: R = 0, F = 1 (the six-point burst), C = 0
/// (the plain ground), E = 1 and D = 375863394.
fn identity() -> state::Commit {
    commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(confetti::TREATMENT).unwrap())
}

/// Row 20's Confetti identity: R = 15, F = 1 (the six-point burst) on C = 3
/// (the ink disc), so the folded tab draws the rimmed burst on the ink disc.
fn rimmed_identity() -> state::Commit {
    commit(19, "agent-tubes", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(confetti::TREATMENT).unwrap())
}

/// Row 02's Confetti identity: R = 1, F = 4 (paired dots), C = 1 (the
/// contrasting square).
fn squared_identity() -> state::Commit {
    commit(1, "agent-tubes", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(confetti::TREATMENT).unwrap())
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
        .debug_bounds("identity-confetti")
        .expect("the expanded plate draws its art");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the art box is drawn");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-confetti-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// Checks `selector`'s four box corners lie inside the tilted label face,
/// converting the drawn window pixels into the canvas units the face is drawn
/// in.
fn check_selector_inside_label(
    cx: &mut VisualTestContext,
    placed: &measure::Placement,
    selector: &'static str,
) {
    let drawn = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"));
    let ux = placed.rect.width() / confetti::CANVAS_WIDTH;
    let uy = placed.rect.height() / confetti::CANVAS_HEIGHT;
    let left = (f32::from(drawn.left()) - placed.rect.left) / ux;
    let right = (f32::from(drawn.right()) - placed.rect.left) / ux;
    let top = (f32::from(drawn.top()) - placed.rect.top) / uy;
    let bottom = (f32::from(drawn.bottom()) - placed.rect.top) / uy;
    for (x, y) in [(left, top), (right, top), (right, bottom), (left, bottom)] {
        assert!(
            confetti::inside_label_face((x, y)),
            "{selector} at ({x:.2}, {y:.2}) leaves the tilted label face"
        );
    }
}

/// Checks both word lines — the project line and every part of the host line —
/// lie inside the tilted label face and inside the centred 219 px column.
fn check_words_inside_label(cx: &mut VisualTestContext, placed: &measure::Placement) {
    check_selector_inside_label(cx, placed, "identity-project");
    for part in &placed.display.line {
        check_selector_inside_label(cx, placed, selector(part.role));
    }
    let centre = placed.rect.left + confetti::TEXT_CENTRE_X;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    let project_centre = (f32::from(project.left()) + f32::from(project.right())) / 2.;
    assert!(
        (project_centre - centre).abs() <= 1.,
        "the project is not centred at x = 178: {project_centre} against {centre}"
    );
    let mut row_left = f32::INFINITY;
    let mut row_right = f32::NEG_INFINITY;
    for part in &placed.display.line {
        let drawn = cx
            .debug_bounds(selector(part.role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(part.role)));
        row_left = row_left.min(f32::from(drawn.left()));
        row_right = row_right.max(f32::from(drawn.right()));
    }
    let row_centre = (row_left + row_right) / 2.;
    assert!(
        (row_centre - centre).abs() <= 1.,
        "the host line is not centred at x = 178: {row_centre} against {centre}"
    );
}

/// The words stay inside the centred 219 px column and the tilted label face.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(rect.bottom));
    assert!(
        close(project.size.height, confetti::PROJECT_SCALE * TEXT_SIZE),
        "the project line box {} against {}",
        f32::from(project.size.height),
        confetti::PROJECT_SCALE * TEXT_SIZE
    );
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right));
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            drawn.top() >= project.bottom() - px(1.),
            "{selector} sits over the project line"
        );
        assert!(
            close(drawn.size.height, TEXT_SIZE),
            "{selector} line box {} against {}",
            f32::from(drawn.size.height),
            TEXT_SIZE
        );
    }
    check_words_inside_label(cx, placed);
}

/// Whether the badge painted its ground quad across the plate in `ground`.
fn ground_painted(cx: &mut VisualTestContext, placed: &measure::Placement, ground: u32) -> bool {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let target = gpui::rgb(ground);
        let wanted = placed.rect;
        window.painted_quads().into_iter().any(|quad| {
            let Some(solid) = quad.background.as_solid().map(gpui::Rgba::from) else {
                return false;
            };
            let near = |a: f32, b: f32| (a - b).abs() <= 3. / 255.;
            near(solid.r, target.r)
                && near(solid.g, target.g)
                && near(solid.b, target.b)
                && solid.a > 0.5
                && quad.bounds.origin.x.0 <= wanted.left * scale + 2.
                && quad.bounds.origin.y.0 <= wanted.top * scale + 2.
                && quad.bounds.origin.x.0 + quad.bounds.size.width.0 >= wanted.right * scale - 2.
                && quad.bounds.origin.y.0 + quad.bounds.size.height.0 >= wanted.bottom * scale - 2.
        })
    })
}

#[gpui::test]
fn confetti_draws_the_dots_the_label_and_the_far_end(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_confetti(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 366.);
    assert_eq!(placed.rect.height(), 105.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // A painted-op check: the badge paints its ground quad across the plate,
    // and the canvas draws the Atlas field over it.
    let config = crate::config::Config::default();
    let theme = crate::config::Theme::default();
    let ink = Ink {
        color_mode: ColorMode::Full,
        mono: &config.terminal,
        project: &config.sidebar,
        text_size: TEXT_SIZE,
        theme: &theme,
        opaque: false,
        tint: Tint::Theme,
        animates: false,
    };
    let reading = paint::reading(&placed, &ink);
    let ground = reading.ground;
    assert!(
        ground_painted(cx, &placed, ground),
        "the badge paints its ground quad across the plate"
    );
    // The pinned fixture-01 frame: R = 0, F = 1 (the six-point burst), C = 0
    // (the plain ground), E = 1, D = 375863394.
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
        (0, 1, 0, 1, 375_863_394)
    );
    assert_eq!(
        confetti::form_of(inputs.form),
        confetti::Form::SixPointBurst
    );
    assert_eq!(confetti::cut_of(inputs.cut), confetti::Cut::PlainGround);
    // The plate paints the model's bounded operations: the field, the rail, 77
    // dots, the cropped disc, six lines, three slabs, the zigzag and the
    // burst's one fill. No wall-clock timing: the native frame and GPU cost
    // stays owed on #1384.
    let count = confetti::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= confetti::MAX_PRIMITIVES, "{count}");
    assert_eq!(
        count,
        confetti::DOTS + 1 + 1 + 1 + confetti::STROKE_LINES + 3 + 1 + 1,
        "the pinned frame's bounded operation count"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Confetti draws no Waybill stub"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_confetti_empty_slot(cx);
}

#[gpui::test]
fn confetti_draws_the_folded_tab_with_the_rimmed_burst_on_the_ink_disc(cx: &mut TestAppContext) {
    // Row 20 holds R = 15, so F = 1 (the six-point burst) and C = 3 (the ink
    // disc): the folded tab fills its 26 px art box with the rimmed burst.
    let (cx, placed, plate) = draw_confetti(
        cx,
        rimmed_identity(),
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
        .expect("row 20 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (1, 3));
    assert_eq!(
        confetti::form_of(inputs.form),
        confetti::Form::SixPointBurst
    );
    assert_eq!(confetti::cut_of(inputs.cut), confetti::Cut::DarkDisc);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its art box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-confetti-tab")
        .expect("the folded tab draws its motif");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-confetti").is_none(),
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
    // The tab draws only `C`'s ink disc, the rim and the burst.
    let count = confetti::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(
        count,
        1 + 1 + 1,
        "the ink disc, the burst's rim and the burst's fill"
    );
    assert!(count < confetti::DOTS);
}

#[gpui::test]
fn confetti_draws_the_folded_tab_with_the_contrasting_square(cx: &mut TestAppContext) {
    // Row 02 holds R = 1, so F = 4 (paired dots) on C = 1 (the contrasting
    // square): the tab keeps the same backing at its own size.
    let (cx, placed, plate) = draw_confetti(
        cx,
        squared_identity(),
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
    assert_eq!((inputs.form, inputs.cut), (4, 1));
    assert_eq!(confetti::form_of(inputs.form), confetti::Form::PairedDots);
    assert_eq!(
        confetti::cut_of(inputs.cut),
        confetti::Cut::ContrastingSquare
    );
    assert!(cx.debug_bounds("identity-confetti-tab").is_some());
    let count = confetti::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(
        count,
        1 + 4,
        "the companion square and the two ringed accent dots"
    );
}

#[gpui::test]
fn confetti_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_confetti(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-confetti")
            .unwrap_or_else(|| panic!("{mode:?}: no art is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(366.));
        assert_eq!(plate.size.height, px(105.));
        assert_eq!(placed.mask, confetti::art_box(placed.rect));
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
    // every word inside the tilted label face: only the motif inside the canvas
    // bounces, and it stands at the midpoint y = 39 when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_confetti(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-confetti")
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
        for drawn in row.iter().flatten() {
            assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
            assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        }
        check_words_inside_label(cx, &placed);
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "animates={animates}: a canvas asks for no frame");
        seen.push((plate, canvas, project, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
    assert_eq!(confetti::bounce(false), 0.);
    assert_eq!(confetti::bounce_at(0.), 0.);
}

/// A workspace that holds every slot has no accepted dye: the plate and the
/// words stay, and no dots, label, motif or far end are drawn.
fn assert_confetti_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(confetti::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_confetti(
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
        cx.debug_bounds("identity-confetti").is_none(),
        "no accepted slot draws no art"
    );
    assert!(cx.debug_bounds("identity-confetti-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 366.);
    assert_eq!(placed.rect.height(), 105.);
}

/// At 200% text the grown plate keeps a wide CJK heading and the host line
/// inside the tilted label face and the centred column, with both lines at
/// their explicit 1.0 line heights (AX-02).
#[gpui::test]
fn confetti_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(confetti::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_confetti(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 366.);
    let expected = confetti::plate_height(big);
    assert!(expected > confetti::EXPANDED.height, "{expected}");
    assert!(
        (placed.rect.height() - expected).abs() <= 0.5,
        "the 200% plate height {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(measure::expanded_height(Style::Confetti, big), expected);
    assert_eq!(placed.mask, confetti::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        project.top() >= px(placed.rect.top),
        "the grown project left the plate: {project:?}"
    );
    let project_size = confetti::PROJECT_SCALE * big;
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
        let height = f32::from(drawn.size.height);
        assert!(
            (height - big).abs() <= 0.5,
            "{selector} line box {height} against {big}"
        );
        assert!(
            height < placed.rect.height() - 2. * confetti::V_PAD,
            "{selector} outgrew the grown plate: {height}"
        );
    }
    // Both word lines lie inside the tilted label face at 200% text.
    check_words_inside_label(cx, &placed);
    // The canvas covers the grown plate and the art stretches with it.
    let canvas = cx
        .debug_bounds("identity-confetti")
        .expect("the grown plate draws its art");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}
