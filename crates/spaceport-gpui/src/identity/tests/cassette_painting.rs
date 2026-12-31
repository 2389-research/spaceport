// ABOUTME: Pins Cassette's painter through the real GPUI window: the stripes, window, reels, lamps and folded reel.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::cassette;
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

/// One Cassette badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Cassette turns its teeth only on the expanded plate.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, reel box and list the measure step returned.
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

/// Draws one Cassette plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_cassette(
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

/// Fixture 01's Cassette identity: R = 0, F = 2 (four teeth), C = 0 (the
/// 4-unit hub, no rim or bar), D = 3035419152.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(cassette::TREATMENT).unwrap())
}

/// Row 05's Cassette identity: R = 3, F = 1 (six teeth and the reinforced
/// rim), C = 3 (the upright centre bar), so the folded tab draws its bar.
fn barred_identity() -> state::Commit {
    commit(4, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(cassette::TREATMENT).unwrap())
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

/// The one quad painted in `colour` at `alpha` inside `quads`.
fn only_quad(quads: &[Painted], colour: u32) -> &Painted {
    let target = rgb(colour);
    let mut found = quads.iter().filter(|quad| {
        let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
        near(quad.solid.r, target.r)
            && near(quad.solid.g, target.g)
            && near(quad.solid.b, target.b)
            && near(quad.solid.a, 1.)
    });
    let first = found.next().expect("the quad is painted");
    assert!(found.next().is_none(), "expected one quad in this ink");
    first
}

/// The expanded plate's own canvas covers the measured art box, and the
/// density's selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-cassette")
        .expect("the expanded plate draws its reels");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the reels' art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-cassette-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The words stay inside the column the 5% lead and the window strip leave.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(project.left(), rect.left + cassette::TEXT_LEAD),
        "the project starts at the 5% lead from the plate's outer edge"
    );
    assert!(
        f32::from(project.right()) <= rect.right - cassette::TEXT_TRAIL + 0.5,
        "the project crossed the window strip: {project:?}"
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
            f32::from(drawn.right()) <= rect.right - cassette::TEXT_TRAIL + 0.5,
            "{selector} at {drawn:?} crossed the window strip"
        );
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project line"
        );
    }
}

#[gpui::test]
fn cassette_draws_the_label_the_window_the_reels_and_the_lamps(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_cassette(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 386.);
    assert_eq!(placed.rect.height(), 114.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 2 (four teeth), C = 0 (the
    // 4-unit hub), E = 2, D = 3035419152.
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
        (0, 2, 0, 2, 3_035_419_152)
    );
    assert_eq!(cassette::teeth(inputs.form), 4);
    assert_eq!(cassette::hub_radius(inputs.cut), 4.);
    assert!(!cassette::reinforced(inputs.form));
    // The plate paints the model's bounded operations: the strip, the two
    // stripes, the two windows, nine lamps and two reels of nine operations
    // each. No wall-clock timing: the native frame and GPU cost stays owed on
    // #1384.
    let count = cassette::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= cassette::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 32, "the pinned frame's bounded operation count");
    // The sheet rectangles the assembly paints as quads, in their own inks:
    // the inner window in the deep ink, the recess's black frame, the first
    // paper stripe and the lit lamp in the dye and the eight unlit lamps in the
    // light ink. The window strip and the lower stripe touch the plate's 10 px
    // corners, so they are clipped paths and never appear among the quads.
    let theme = crate::config::Theme::default();
    let reading = super::cassette::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert_eq!(
        counted(&quads, cassette::deep(reading), Some(0xff)),
        1,
        "the inner window"
    );
    assert_eq!(
        counted(&quads, cassette::BLACK, Some(0xff)),
        1,
        "the recess's black frame"
    );
    assert_eq!(
        counted(&quads, reading.mark, Some(0xff)),
        2,
        "the first stripe and the F-th lamp"
    );
    assert_eq!(
        counted(&quads, reading.contour, Some(0xff)),
        0,
        "the lower stripe is cut by the rounded corner and painted as a path"
    );
    assert_eq!(
        counted(&quads, cassette::light(reading), Some(0xff)),
        cassette::LAMPS - 1,
        "the eight unlit lamps"
    );
    // The first paper stripe runs from the plate's leading edge to the window
    // strip: 228 of the sheet's 380 units.
    let scale = cx.update(|window, _| window.scale_factor());
    let ux = (placed.rect.width() / cassette::CANVAS_WIDTH) * scale;
    let target = rgb(reading.mark);
    let stripe = quads
        .iter()
        .filter(|quad| {
            let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
            near(quad.solid.r, target.r)
                && near(quad.solid.g, target.g)
                && near(quad.solid.b, target.b)
                && near(quad.solid.a, 1.)
        })
        .max_by(|a, b| (a.right - a.left).total_cmp(&(b.right - b.left)))
        .expect("the first stripe is painted as a quad");
    assert!(
        (stripe.left - placed.rect.left * scale).abs() <= 1.,
        "{} against the plate's leading edge",
        stripe.left
    );
    assert!(
        (stripe.right - (placed.rect.left * scale + cassette::STRIPE_RIGHT * ux)).abs() <= 1.,
        "{} against the window strip's 228 units",
        stripe.right
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Cassette draws no Waybill stub"
    );
    // The frozen frame asks for no frame of its own in this harness; the
    // window's spinning path is pinned in `window::tests::identity`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_cassette_empty_slot(cx);
}

#[gpui::test]
fn cassette_draws_the_folded_tab_with_one_reel(cx: &mut TestAppContext) {
    // Row 05 holds R = 3, so F = 1 (six teeth and the reinforced rim) and
    // C = 3 (the upright centre bar): the folded tab fills its bar.
    let (cx, placed, plate) = draw_cassette(
        cx,
        barred_identity(),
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
        .expect("row 05 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (1, 3));
    assert_eq!(cassette::teeth(inputs.form), 6);
    assert!(cassette::reinforced(inputs.form));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its reel box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-cassette-tab")
        .expect("the folded tab draws its single reel");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-cassette").is_none(),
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
    let count = cassette::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(count, 3 + 6 + 1, "outer, face, hub, six teeth and the bar");
    // The C 3 centre bar is the one quad inside the reel box, in the deep ink
    // and upright at `rect(11, 1, 4, 24)` on the 26-unit canvas.
    let theme = crate::config::Theme::default();
    let reading = super::cassette::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let deep = cassette::deep(reading);
    let quads = painted_in(cx, placed.mask);
    assert_eq!(counted(&quads, deep, Some(0xff)), 1, "one centre bar");
    let bar = only_quad(&quads, deep);
    let scale = cx.update(|window, _| window.scale_factor());
    let frame = cassette::Frame::tab(cassette::TAB);
    assert_eq!((frame.ux, frame.uy), (1., 1.));
    let left = placed.mask.left + 11.;
    let top = placed.mask.top + 1.;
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
    assert!((bar.right - (left + 4.) * scale).abs() <= 1.);
    assert!((bar.bottom - (top + 24.) * scale).abs() <= 1.);
}

#[gpui::test]
fn cassette_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_cassette(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-cassette")
            .unwrap_or_else(|| panic!("{mode:?}: no reels are drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(386.));
        assert_eq!(plate.size.height, px(114.));
        assert_eq!(placed.mask, cassette::art_box(placed.rect));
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
    // every word inside the plate: only the teeth inside the canvas move, and
    // they stand at phase zero when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_cassette(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-cassette")
            .unwrap_or_else(|| panic!("animates={animates}: no reels"));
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
/// and the art box stay, and no reels, stripes or lamps are drawn.
fn assert_cassette_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(cassette::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_cassette(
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
        cx.debug_bounds("identity-cassette").is_none(),
        "no accepted slot draws no reels"
    );
    assert!(cx.debug_bounds("identity-cassette-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 386.);
    assert_eq!(placed.rect.height(), 114.);
}

/// At 200% text the grown plate keeps a wide CJK heading and the host line
/// inside it, with the project line's own 1.0 line height (AX-02).
#[gpui::test]
fn cassette_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(cassette::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_cassette(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 386.);
    let content = measure::body_height(cassette::PROJECT_SCALE * big)
        + measure::body_height(big)
        + cassette::EXPANDED.gap;
    assert!(placed.rect.height() > cassette::EXPANDED.height);
    assert!(
        content + 2. * cassette::V_PAD <= placed.rect.height() + 0.01,
        "the grown plate {} keeps the model's words {content} and padding",
        placed.rect.height()
    );
    assert_eq!(placed.mask, cassette::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(project.right()) <= placed.rect.right - cassette::TEXT_TRAIL + 0.5,
        "the CJK heading crossed the window strip: {project:?}"
    );
    assert!(
        project.top() >= px(placed.rect.top),
        "the grown project left the plate: {project:?}"
    );
    // The Atlas gives the project line an explicit 1.0 line height, which the
    // painter keeps: the real box is the shaped size, not GPUI's 1.618 default.
    let project_size = cassette::PROJECT_SCALE * big;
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
        let host_height = f32::from(drawn.size.height);
        assert!(
            host_height > measure::body_height(big) - 0.5,
            "{selector} is shorter than the model line: {host_height}"
        );
        assert!(
            host_height < placed.rect.height() - 2. * cassette::V_PAD,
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
    // The canvas covers the grown plate and the reels scale with it.
    let canvas = cx
        .debug_bounds("identity-cassette")
        .expect("the grown plate draws its reels");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}
