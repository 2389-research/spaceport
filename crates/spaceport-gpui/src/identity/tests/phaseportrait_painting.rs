// ABOUTME: Pins Phase Portrait's painter through the real GPUI window: the scope, the curve, the words and the folded tab.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::selector;
use crate::identity::phaseportrait;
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

/// One Phase Portrait badge on an empty plate, drawn at one text size, colour
/// mode and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Phase Portrait moves its bright point only on the expanded plate.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, scope box and list the measure step returned.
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

/// Draws one Phase Portrait plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate the window
/// painted.
fn draw_phaseportrait(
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

/// Fixture 01's Phase Portrait identity: R = 0, F = 3 (the (5, 4) frequency
/// pair), C = 0 (the (52, 38, .25) amplitudes and phase), D = 2323569432.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(phaseportrait::TREATMENT).unwrap())
}

/// Row 02's Phase Portrait identity: R = 1, F = 1 (the (2, 1) frequency pair),
/// C = 1 (the (28, 38, −.62) amplitudes and phase), so the folded tab draws an
/// off-axis curve.
fn turned_identity() -> state::Commit {
    commit(1, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(phaseportrait::TREATMENT).unwrap())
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

/// The expanded plate's own canvas covers the measured art box, and the
/// density's selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-phaseportrait")
        .expect("the expanded plate draws its scope");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the scope's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-phaseportrait-tab").is_none(),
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
        close(project.left(), rect.left + phaseportrait::TEXT_LEAD),
        "the project starts at the text lead from the plate's outer edge"
    );
    assert!(
        f32::from(project.right()) <= rect.right - phaseportrait::TEXT_TRAIL + 0.5,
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
            f32::from(drawn.right()) <= rect.right - phaseportrait::TEXT_TRAIL + 0.5,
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
            rect.left + phaseportrait::TEXT_LEAD + phaseportrait::HOST_LEAD
        ),
        "the host line starts one unit in from the text lead"
    );
}

#[gpui::test]
fn phaseportrait_draws_the_scope_the_graticule_the_curve_and_the_moving_point(
    cx: &mut TestAppContext,
) {
    let (cx, placed, plate) = draw_phaseportrait(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 386.);
    assert_eq!(placed.rect.height(), 108.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 3 (the (5, 4) frequency pair),
    // C = 0 (the (52, 38, .25) amplitudes and phase), E = 3, D = 2323569432.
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
        (0, 3, 0, 3, 2_323_569_432)
    );
    assert_eq!(phaseportrait::frequencies(inputs.form), (5., 4.));
    assert_eq!(phaseportrait::amplitudes(inputs.cut), (52., 38., 0.25));
    // The plate paints the model's bounded operations. No wall-clock timing:
    // the native frame and GPU cost stays owed on #1384.
    let count = phaseportrait::primitive_count(Density::Expanded);
    assert_eq!(
        count,
        phaseportrait::MAX_PRIMITIVES,
        "the pinned frame's count"
    );
    // The scope box is a 119 × 94 quad at (8, 7) in the study's ink at 11/255.
    let theme = crate::config::Theme::default();
    let reading =
        super::phaseportrait::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = phaseportrait::hue(Tint::Theme, &theme);
    let ink = phaseportrait::ink(reading, ColorMode::Full, hue);
    let quads = painted_in(cx, placed.rect);
    assert_eq!(
        counted(&quads, ink, Some(phaseportrait::SCOPE_ALPHA)),
        1,
        "the one scope box"
    );
    let target = rgb(ink);
    let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
    let scope = quads
        .iter()
        .find(|quad| {
            near(quad.solid.r, target.r)
                && near(quad.solid.g, target.g)
                && near(quad.solid.b, target.b)
                && near(quad.solid.a, phaseportrait::SCOPE_ALPHA as f32 / 255.)
        })
        .expect("the scope box is painted as a quad");
    let scale = cx.update(|window, _| window.scale_factor());
    let want_left = (placed.rect.left + phaseportrait::SCOPE.0) * scale;
    let want_top = (placed.rect.top + phaseportrait::SCOPE.1) * scale;
    let want_right = want_left + phaseportrait::SCOPE.2 * scale;
    let want_bottom = want_top + phaseportrait::SCOPE.3 * scale;
    assert!(
        (scope.left - want_left).abs() <= 1.5,
        "{} against {want_left}",
        scope.left
    );
    assert!(
        (scope.top - want_top).abs() <= 1.5,
        "{} against {want_top}",
        scope.top
    );
    assert!(
        (scope.right - want_right).abs() <= 1.5,
        "{} against {want_right}",
        scope.right
    );
    assert!(
        (scope.bottom - want_bottom).abs() <= 1.5,
        "{} against {want_bottom}",
        scope.bottom
    );
    assert!(
        counted(&quads, reading.ground, Some(0xff)) >= 1,
        "the plate's dark stock is painted"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Phase Portrait draws no Waybill stub"
    );
    // The frozen frame asks for no frame of its own in this harness; the
    // window's spinning path is pinned in `window::tests::identity`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_phaseportrait_empty_slot(cx);
}

#[gpui::test]
fn phaseportrait_draws_the_folded_tab_with_its_curve(cx: &mut TestAppContext) {
    // Row 02 holds R = 1, so F = 1 (the (2, 1) frequency pair) and C = 1 (the
    // (28, 38, −.62) amplitudes and phase): the folded tab fills its off-axis
    // curve.
    let (cx, placed, plate) = draw_phaseportrait(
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
    assert_eq!(phaseportrait::frequencies(inputs.form), (2., 1.));
    assert_eq!(phaseportrait::amplitudes(inputs.cut), (28., 38., -0.62));
    assert_eq!(phaseportrait::tab_amplitudes(inputs.cut), (7., 12.));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its scope box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-phaseportrait-tab")
        .expect("the folded tab draws its curve");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-phaseportrait").is_none(),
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
        phaseportrait::primitive_count(Density::Tab),
        1,
        "the folded tab paints its one curve"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn phaseportrait_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_phaseportrait(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-phaseportrait")
            .unwrap_or_else(|| panic!("{mode:?}: no scope is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(386.));
        assert_eq!(plate.size.height, px(108.));
        assert_eq!(placed.mask, phaseportrait::art_box(placed.rect));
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
    // every word inside the plate: only the bright point inside the canvas
    // moves, and it stands at phase zero when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_phaseportrait(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-phaseportrait")
            .unwrap_or_else(|| panic!("animates={animates}: no scope"));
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
/// and the art box stay, and no scope, graticule or curve is drawn.
fn assert_phaseportrait_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(phaseportrait::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_phaseportrait(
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
        cx.debug_bounds("identity-phaseportrait").is_none(),
        "no accepted slot draws no scope"
    );
    assert!(cx.debug_bounds("identity-phaseportrait-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 386.);
    assert_eq!(placed.rect.height(), 108.);
}

/// At 200% text the grown plate keeps a wide CJK heading and the host line
/// inside it, with the project line's own 1.0 line height (AX-02).
#[gpui::test]
fn phaseportrait_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(phaseportrait::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_phaseportrait(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 386.);
    let content = measure::body_height(phaseportrait::PROJECT_SCALE * big)
        + measure::body_height(big)
        + phaseportrait::EXPANDED.gap;
    assert!(placed.rect.height() > phaseportrait::EXPANDED.height);
    assert!(
        content + 2. * phaseportrait::V_PAD <= placed.rect.height() + 0.01,
        "the grown plate {} keeps the model's words {content} and padding",
        placed.rect.height()
    );
    assert_eq!(placed.mask, phaseportrait::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    // The window rounds the fitted line's box up to the next pixel, so the
    // heading may sit a pixel past the measured 208-unit column.
    assert!(
        f32::from(project.right()) <= placed.rect.right - phaseportrait::TEXT_TRAIL + 1.5,
        "the CJK heading crossed the trailing margin: {project:?}"
    );
    assert!(
        project.top() >= px(placed.rect.top),
        "the grown project left the plate: {project:?}"
    );
    // The Atlas gives the project line an explicit 1.0 line height, which the
    // painter keeps: the real box is the shaped size.
    let project_size = phaseportrait::PROJECT_SCALE * big;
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
            host_height < placed.rect.height() - 2. * phaseportrait::V_PAD,
            "{selector} outgrew the grown plate: {host_height}"
        );
    }
    // The canvas covers the grown plate and the scope keeps its own scale.
    let canvas = cx
        .debug_bounds("identity-phaseportrait")
        .expect("the grown plate draws its scope");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// The Atlas's `F+'0b'` / `F+'38'` / `F+'44'` / `A+'39'` suffixes are
/// `rrggbbaa`: GPUI's `rgba()` reads `0xRRGGBBAA`, so a 24-bit palette colour
/// shifted left eight bits with its alpha is what paints the right pigment at
/// the right opacity. A mix-up here would shift every channel and is not
/// visible to `painted_quads()` (paths carry colours), so it is pinned here.
#[test]
fn the_alpha_suffixes_encode_as_rrggbbaa() {
    assert_eq!(phaseportrait::paint_with_alpha(0xED4816, 0x39), 0xED48_1639);
    assert_eq!(
        phaseportrait::paint_with_alpha(0x00D1_FFE5, 0x0b),
        0xD1FF_E50B
    );
    assert_eq!(phaseportrait::paint_with_alpha(0xFFFFFF, 0xff), 0xFFFF_FFFF);
}
