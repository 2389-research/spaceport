// ABOUTME: Pins Herbarium's painter through the real GPUI window: the speckles, the fronds, the words and the folded tab.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::selector;
use crate::identity::herbarium;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, Rgba, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Herbarium badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Herbarium sways its foreground sprig only on the expanded plate.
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

/// The size every part is measured and drawn at.
const TEXT_SIZE: f32 = painting::TEXT_SIZE;

/// Draws one Herbarium plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate the window
/// painted.
fn draw_herbarium(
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

/// Fixture 01's Herbarium identity: R = 0, F = 3 (five stems, frond 2 wide),
/// C = 0 (no tilt, every node), D = 1438874380.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(herbarium::TREATMENT).unwrap())
}

/// Row 02's Herbarium identity: R = 1, F = 1 (two stems, frond 3 wide), C = 1
/// (a −0.42 radian tilt, every node), so the folded tab leans its own stems.
fn turned_identity() -> state::Commit {
    commit(1, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(herbarium::TREATMENT).unwrap())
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

/// One quad's identity for [`painted_in`]'s own tally: the four colour channels
/// and the four edges, each as its bits.
type QuadKey = (u32, u32, u32, u32, u32, u32, u32, u32);

/// One quad the window painted, in the window's own pixels.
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
/// once each.
fn painted_in(cx: &mut VisualTestContext, area: Rect) -> Vec<Painted> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let (x0, y0) = (area.left * scale, area.top * scale);
        let (x1, y1) = (area.right * scale, area.bottom * scale);
        let mut seen: Vec<QuadKey> = Vec::new();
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
                top.to_bits(),
                right.to_bits(),
                bottom.to_bits(),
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

/// Whether `quad` paints `colour` at `alpha` (within two steps of an 8-bit
/// channel, as the window's own blending may round).
fn paints(quad: &Painted, colour: u32, alpha: Option<u32>) -> bool {
    let target = rgb(colour);
    let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
    near(quad.solid.r, target.r)
        && near(quad.solid.g, target.g)
        && near(quad.solid.b, target.b)
        && alpha.is_none_or(|alpha| near(quad.solid.a, alpha as f32 / 255.))
}

/// How many of `quads` paint `colour` at `alpha`.
fn counted(quads: &[Painted], colour: u32, alpha: Option<u32>) -> usize {
    quads
        .iter()
        .filter(|quad| paints(quad, colour, alpha))
        .count()
}

/// How many quads the window painted inside the logical rectangle `area` in
/// `colour` at `alpha`, counting every quad the painter issued: the speckles
/// may share a device pixel, so this counts what was painted rather than the
/// distinct rectangles [`painted_in`] keeps.
fn painted_count(cx: &mut VisualTestContext, area: Rect, colour: u32, alpha: u32) -> usize {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let target = rgb(colour);
        let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
        window
            .painted_quads()
            .into_iter()
            .filter(|quad| {
                let Some(solid) = quad.background.as_solid().map(Rgba::from) else {
                    return false;
                };
                let bounds = quad.bounds;
                let (left, top) = (bounds.origin.x.0, bounds.origin.y.0);
                let (right, bottom) = (left + bounds.size.width.0, top + bounds.size.height.0);
                let inside = left >= area.left * scale - 1.
                    && right <= area.right * scale + 1.
                    && top >= area.top * scale - 1.
                    && bottom <= area.bottom * scale + 1.;
                inside
                    && near(solid.r, target.r)
                    && near(solid.g, target.g)
                    && near(solid.b, target.b)
                    && near(solid.a, alpha as f32 / 255.)
            })
            .count()
    })
}

/// The speckle field: one quad for each of the 1150 speckles `D` places, in the
/// study's ink at 41/255, spread across the plate's own canvas. The plate's
/// 38 px rounded trailing corner and its 1 px border clip a handful.
fn check_speckles(cx: &mut VisualTestContext, placed: &measure::Placement, ink: u32) {
    let painted = painted_count(cx, placed.rect, ink, herbarium::SPECKLE_ALPHA);
    assert!(
        painted <= herbarium::SPECKLES,
        "the plate painted more speckles than D places: {painted}"
    );
    assert!(
        painted >= herbarium::SPECKLES * 9 / 10,
        "the speckle field is missing: {painted} of {}",
        herbarium::SPECKLES
    );
    let quads = painted_in(cx, placed.rect);
    let speckles: Vec<&Painted> = quads
        .iter()
        .filter(|quad| paints(quad, ink, Some(herbarium::SPECKLE_ALPHA)))
        .collect();
    assert!(!speckles.is_empty(), "the speckle field is painted");
    let scale = cx.update(|window, _| window.scale_factor());
    let (x0, y0) = (placed.rect.left * scale, placed.rect.top * scale);
    let (x1, y1) = (placed.rect.right * scale, placed.rect.bottom * scale);
    let edges = speckles
        .iter()
        .fold((f32::MAX, f32::MIN, f32::MAX, f32::MIN), |edges, quad| {
            (
                edges.0.min(quad.left),
                edges.1.max(quad.right),
                edges.2.min(quad.top),
                edges.3.max(quad.bottom),
            )
        });
    let (left, right, top, bottom) = edges;
    for (edge, name, bound) in [
        (left, "left", x0 - 1.),
        (right, "right", -(x1 + 1.)),
        (top, "top", y0 - 1.),
        (bottom, "bottom", -(y1 + 1.)),
    ] {
        let inside = if bound.is_sign_negative() {
            edge <= -bound
        } else {
            edge >= bound
        };
        assert!(inside, "a speckle left the plate on its {name}: {edge}");
    }
    assert!(
        right - left > x1 - x0 - 2. * herbarium::SPECKLE_RADIUS,
        "the speckles reach across the plate: {left} to {right}"
    );
    assert!(
        bottom - top > y1 - y0 - 2. * herbarium::SPECKLE_RADIUS,
        "the speckles reach down the plate: {top} to {bottom}"
    );
}

/// The expanded plate's own canvas covers the measured art box, and the
/// density's selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-herbarium")
        .expect("the expanded plate draws its fronds");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the plate's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-herbarium-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The words stay inside the column the text lead and the trailing margin
/// leave.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(project.left(), rect.left + herbarium::TEXT_LEAD),
        "the project starts at the text lead from the plate's outer edge"
    );
    assert!(
        f32::from(project.right()) <= rect.right - herbarium::TEXT_TRAIL + 0.5,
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
            f32::from(drawn.right()) <= rect.right - herbarium::TEXT_TRAIL + 0.5,
            "{selector} at {drawn:?} crossed the trailing margin"
        );
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project"
        );
    }
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the host line is drawn");
    assert!(
        close(
            host.left(),
            rect.left + herbarium::TEXT_LEAD + herbarium::HOST_LEAD
        ),
        "the host line starts four units in from the text lead"
    );
}

#[gpui::test]
fn herbarium_draws_the_speckles_the_fronds_and_the_sprig(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_herbarium(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 374.);
    assert_eq!(placed.rect.height(), 114.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 3 (five stems, frond 2 wide),
    // C = 0 (no tilt, every node), E = 3, D = 1438874380.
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
        (0, 3, 0, 3, 1_438_874_380)
    );
    assert_eq!(herbarium::plant(inputs.form), 5);
    assert_eq!(herbarium::frond(inputs.form), 2.);
    assert_eq!(herbarium::tilt(inputs.cut), 0.);
    // The plate paints the model's bounded operations. No wall-clock timing:
    // the native frame and GPU cost stays owed on #1384.
    let count = herbarium::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert_eq!(count, herbarium::MAX_PRIMITIVES, "the pinned frame's count");
    // The plate's dark stock is painted under the speckle field, which is one
    // quad for each of the 1150 speckles `D` places.
    let theme = crate::config::Theme::default();
    let reading = super::herbarium::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = herbarium::hue(Tint::Theme, &theme);
    let ink = herbarium::ink(reading, ColorMode::Full, hue);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground, Some(0xff)) >= 1,
        "the plate's dark stock is painted"
    );
    check_speckles(cx, &placed, ink);
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Herbarium draws no Waybill stub"
    );
    // The frozen frame asks for no frame of its own in this harness; the
    // window's spinning path is pinned in `window::tests::identity`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_herbarium_empty_slot(cx);
}

#[gpui::test]
fn herbarium_draws_the_folded_tab_with_its_stems(cx: &mut TestAppContext) {
    // Row 02 holds R = 1, so F = 1 (two stems, frond 3 wide) and C = 1 (a
    // −0.42 radian tilt): the folded tab leans its stems and draws its pairs.
    let (cx, placed, plate) = draw_herbarium(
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
    assert_eq!((inputs.form, inputs.cut), (1, 1));
    assert_eq!(herbarium::plant(inputs.form), 2);
    assert_eq!(herbarium::frond(inputs.form), 3.);
    assert_eq!(herbarium::tilt(inputs.cut), -0.42);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its botanical box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-herbarium-tab")
        .expect("the folded tab draws its converged stems");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-herbarium").is_none(),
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
    assert_eq!(
        herbarium::primitive_count(inputs.form, inputs.cut, Density::Tab),
        2 * (1 + 8),
        "the folded tab paints its stems and leaf strokes alone"
    );
    // The folded tab draws no sprig, so it paints no speckle quad either.
    let theme = crate::config::Theme::default();
    let reading = super::herbarium::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let ink = herbarium::ink(
        reading,
        ColorMode::Full,
        herbarium::hue(Tint::Theme, &theme),
    );
    let quads = painted_in(cx, placed.rect);
    assert_eq!(
        counted(&quads, ink, Some(herbarium::SPECKLE_ALPHA)),
        0,
        "the folded tab draws no speckles"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn herbarium_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_herbarium(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-herbarium")
            .unwrap_or_else(|| panic!("{mode:?}: no fronds are drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(374.));
        assert_eq!(plate.size.height, px(114.));
        assert_eq!(placed.mask, herbarium::art_box(placed.rect));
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
    // every word inside the plate: only the foreground sprig inside the canvas
    // moves, and it stands at the rest frame when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_herbarium(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-herbarium")
            .unwrap_or_else(|| panic!("animates={animates}: no fronds"));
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
/// and the art box stay, and no speckle, stem or leaf is drawn.
fn assert_herbarium_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(herbarium::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_herbarium(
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
        cx.debug_bounds("identity-herbarium").is_none(),
        "no accepted slot draws no fronds"
    );
    assert!(cx.debug_bounds("identity-herbarium-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 374.);
    assert_eq!(placed.rect.height(), 114.);
}

/// At 200% text the grown plate keeps a wide CJK heading and the host line
/// inside it, with the project line's own 1.0 line height (AX-02).
#[gpui::test]
fn herbarium_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(herbarium::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_herbarium(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 374.);
    let content = measure::body_height(herbarium::PROJECT_SCALE * big)
        + measure::body_height(big)
        + herbarium::EXPANDED.gap;
    assert!(placed.rect.height() > herbarium::EXPANDED.height);
    assert!(
        content + 2. * herbarium::V_PAD <= placed.rect.height() + 0.01,
        "the grown plate {} keeps the model's words {content} and padding",
        placed.rect.height()
    );
    assert_eq!(placed.mask, herbarium::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    // The measure step elided the heading into the Atlas's 193-unit column, and
    // the window shapes the fitted string inside it (within the pixel the box
    // rounds up to).
    let fitted = placed
        .display
        .project
        .clone()
        .expect("the grown plate keeps its project line");
    let project_size = herbarium::PROJECT_SCALE * big;
    let measured = cx.update(|window, _| {
        let config = crate::config::Config::default();
        shaped(window, &config, Role::Project, &fitted, project_size)
    });
    assert!(
        measured <= herbarium::NAME_MAX + 1.,
        "the fitted heading {fitted:?} shaped to {measured} past the 193-unit column"
    );
    // The column's two lines share one flex column, so the window stretches the
    // shorter line's box to the widest one's: at 200% text that is the host
    // line, which the Atlas sets four units in from the text lead
    // (`mono(detail, 22, 84, 16, F)` beside the project's 18). The words reach
    // no further than that lead past the column.
    assert!(
        f32::from(project.right())
            <= placed.rect.right - herbarium::TEXT_TRAIL + herbarium::HOST_LEAD + 1.5,
        "the CJK heading crossed the trailing margin: {project:?}"
    );
    assert!(
        project.top() >= px(placed.rect.top),
        "the grown project left the plate: {project:?}"
    );
    // The Atlas gives the project line an explicit 1.0 line height, which the
    // painter keeps: the real box is the shaped size.
    assert!(
        (f32::from(project.size.height) - project_size).abs() <= 0.5,
        "the project line box {} against {project_size}",
        f32::from(project.size.height)
    );
    // Every part of the host line stays inside the grown plate.
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project"
        );
        let host_height = f32::from(drawn.size.height);
        assert!(
            host_height > measure::body_height(big) - 0.5,
            "{selector} is shorter than the model line: {host_height}"
        );
        assert!(
            host_height < placed.rect.height() - 2. * herbarium::V_PAD,
            "{selector} outgrew the grown plate: {host_height}"
        );
    }
    // The canvas covers the grown plate and the fronds keep their own scale.
    let canvas = cx
        .debug_bounds("identity-herbarium")
        .expect("the grown plate draws its fronds");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// The Atlas's `L+'29'` / `A+'bf'` suffixes are `rrggbbaa`: GPUI's `rgba()`
/// reads `0xRRGGBBAA`, so a 24-bit palette colour shifted left eight bits with
/// its alpha is what paints the right pigment at the right opacity. A mix-up
/// here would shift every channel and is not visible to `painted_quads()`
/// (paths carry colours), so it is pinned here.
#[test]
fn the_alpha_suffixes_encode_as_rrggbbaa() {
    assert_eq!(herbarium::paint_with_alpha(0xED4816, 0x29), 0xED48_1629);
    assert_eq!(herbarium::paint_with_alpha(0x00F0_FAFF, 0xbf), 0xF0FA_FFBF);
    assert_eq!(herbarium::paint_with_alpha(0xFFFFFF, 0xff), 0xFFFF_FFFF);
}
