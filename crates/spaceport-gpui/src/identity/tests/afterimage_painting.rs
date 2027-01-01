// ABOUTME: Pins Afterimage's painter through the real GPUI window: the warped checker, the nameplate, the words and the folded checker.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::afterimage::reading_of;
use super::painting::{TEXT_SIZE, selector};
use crate::identity::afterimage;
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

/// One Afterimage badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Afterimage advances its checker phase only on the expanded plate.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, checker box and list the measure step returned.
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
/// larger text still sits inside LY-01's height and area ceilings.
const USABLE: Rect = Rect {
    bottom: 720.,
    left: 0.,
    right: 1200.,
    top: 0.,
};

/// Draws one Afterimage plate at `density`, `text_size`, `color_mode` and
/// cadence, answering the placement, the plate the window painted and the
/// context its window is drawn in.
fn draw_afterimage(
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

/// Fixture 01's Afterimage identity: R = 0, F = 3 (12 px tiles, the reversed
/// vertical displacement), C = 0 (10 px sine, no shear), D = 1313472163.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(afterimage::TREATMENT).unwrap())
}

/// Row 02's Afterimage identity: R = 1, F = 4 (9 px tiles, 2 + 4 = 6 cells per
/// side in the folded tab), C = 1 (the 2 px sine, −0.4 shear and 0.39 radian
/// turn), so the folded tab draws its rotated checker.
fn turned_identity() -> state::Commit {
    commit(1, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(afterimage::TREATMENT).unwrap())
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

/// The expanded plate's own canvas covers the measured art box, and the
/// density's selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-afterimage")
        .expect("the expanded plate draws its checker field");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the checker field's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-afterimage-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The host and the project/ordinal line stay inside the pill and are centred
/// at x = 132 on the standard plate.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let nameplate = afterimage::nameplate_box(rect);
    let centre = rect.left + afterimage::TEXT_CENTRE_X;
    let host = cx
        .debug_bounds("identity-host")
        .expect("the expanded plate draws its host line");
    assert!(
        f32::from(host.left()) >= nameplate.left - 0.5
            && f32::from(host.right()) <= nameplate.right + 0.5,
        "the host crossed the pill: {host:?}"
    );
    assert!(
        host.top() >= px(nameplate.top) && host.bottom() <= px(nameplate.bottom),
        "the host left the pill: {host:?}"
    );
    let host_centre = (f32::from(host.left()) + f32::from(host.right())) / 2.;
    assert!(
        (host_centre - centre).abs() <= 1.,
        "the host is not centred at x = 132: {host_centre} against {centre}"
    );
    assert!(
        f32::from(host.size.width) <= afterimage::HOST_MAX_WIDTH + 0.5,
        "the host outgrew the Atlas 188 px maximum: {:?}",
        host.size.width
    );
    assert!(
        close(host.size.height, afterimage::host_size(TEXT_SIZE)),
        "the host line height {:?} is not the Atlas 40/14 scale",
        host.size.height
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the expanded plate draws its ordinal");
    for drawn in [project, ordinal] {
        assert!(
            f32::from(drawn.left()) >= nameplate.left - 0.5
                && f32::from(drawn.right()) <= nameplate.right + 0.5,
            "a lower line part crossed the pill: {drawn:?}"
        );
        assert!(
            drawn.top() >= px(nameplate.top) && drawn.bottom() <= px(nameplate.bottom),
            "a lower line part left the pill: {drawn:?}"
        );
        assert!(
            drawn.top() >= host.bottom() - px(1.),
            "a lower line part sits over the host line: {drawn:?}"
        );
        assert!(
            close(drawn.size.height, afterimage::PROJECT_SCALE * TEXT_SIZE),
            "a lower line part's height {:?} is not the body scale",
            drawn.size.height
        );
    }
    let row_left = f32::from(project.left());
    let row_right = f32::from(ordinal.right());
    let row_centre = (row_left + row_right) / 2.;
    assert!(
        (row_centre - centre).abs() <= 1.,
        "the project/ordinal line is not centred at x = 132: {row_centre} against {centre}"
    );
    assert!(
        cx.debug_bounds("identity-code").is_none(),
        "the expanded plate drops the code the Atlas branch does not print"
    );
}

#[gpui::test]
fn afterimage_draws_the_warped_checker_the_nameplate_and_the_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_afterimage(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 379.);
    assert_eq!(placed.rect.height(), 108.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 3 (12 px tiles, reversed vertical
    // displacement), C = 0 (10 px sine, no shear), E = 3, D = 1313472163.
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
        (0, 3, 0, 3, 1_313_472_163)
    );
    assert_eq!(afterimage::tile_size(inputs.form), 12.);
    assert_eq!(afterimage::vertical_sign(inputs.form), -1.);
    assert_eq!(afterimage::sine_amplitude(inputs.cut), 10.);
    assert_eq!(afterimage::shear(inputs.cut), 0.);
    assert_eq!(afterimage::tab_cells(inputs.form), 5);
    // The plate paints the model's bounded operations: 160 dark checks plus
    // the opaque pill. No wall-clock timing: the native frame and GPU cost
    // stays owed on #1384.
    let count = afterimage::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= afterimage::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 160 + 1, "the pinned frame's bounded operation count");
    // The opaque pill is painted over the checks in the lightly dyed paper:
    // 240 × 84 at (14, 12), radius 42, inside the 379 × 108 plate.
    let theme = crate::config::Theme::default();
    let reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    let scale = cx.update(|window, _| window.scale_factor());
    let nameplate = afterimage::nameplate_box(placed.rect);
    let found = quads.iter().any(|quad| {
        let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
        let solid = rgb(reading.ground);
        near(quad.solid.r, solid.r)
            && near(quad.solid.g, solid.g)
            && near(quad.solid.b, solid.b)
            && near(quad.solid.a, 1.)
            && (quad.left - nameplate.left * scale).abs() <= 1.
            && (quad.top - nameplate.top * scale).abs() <= 1.
            && (quad.right - nameplate.right * scale).abs() <= 1.
            && (quad.bottom - nameplate.bottom * scale).abs() <= 1.
    });
    assert!(
        found,
        "the opaque paper pill is painted at the Atlas 240 × 84 box at (14, 12)"
    );
    assert!(
        counted(&quads, reading.ground, Some(0xff)) >= 2,
        "the paper ground and the opaque nameplate are both painted"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Afterimage draws no Waybill stub"
    );
    // The frozen frame asks for no frame of its own in this harness; the
    // window's spinning path is pinned in `window::tests::identity`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_afterimage_empty_slot(cx);
}

#[gpui::test]
fn afterimage_draws_the_folded_tab_with_its_rotated_checker(cx: &mut TestAppContext) {
    // Row 02 holds R = 1, so F = 4 (nine-pixel tiles, six cells per side in
    // the folded tab) and C = 1 (the 0.39 radian turn), so the folded tab's
    // checker is rotated and clipped to its 28 × 28 box.
    let (cx, placed, plate) = draw_afterimage(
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
    assert_eq!((inputs.form, inputs.cut), (4, 1));
    assert_eq!(afterimage::tab_cells(inputs.form), 6);
    assert_eq!(afterimage::tab_rotation(inputs.cut), 0.39);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its checker box");
    assert!(close(mark.size.width, 28.));
    assert!(close(mark.size.height, 28.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-afterimage-tab")
        .expect("the folded tab draws its checker canvas");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-afterimage").is_none(),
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
    let count = afterimage::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(
        count, 18,
        "the clipped six-per-side checker keeps 18 dark checks"
    );
    let theme = crate::config::Theme::default();
    let reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let quads = painted_in(cx, placed.mask);
    assert_eq!(
        counted(&quads, reading.ground, Some(0xff)),
        1,
        "the paper backs the folded checker inside the 28 × 28 box"
    );
}

#[gpui::test]
fn afterimage_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_afterimage(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-afterimage")
            .unwrap_or_else(|| panic!("{mode:?}: no checker field is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(379.));
        assert_eq!(plate.size.height, px(108.));
        assert_eq!(placed.mask, afterimage::art_box(placed.rect));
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
    // art box, centred pill, host line and project/ordinal line, and the
    // reduced-motion frame has every word inside the paper: only the checks
    // behind the pill move, and they stand at phase zero when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_afterimage(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-afterimage")
            .unwrap_or_else(|| panic!("animates={animates}: no checker field"));
        let host = cx
            .debug_bounds(selector(Role::Host))
            .unwrap_or_else(|| panic!("animates={animates}: no host"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no project"));
        let ordinal = cx
            .debug_bounds(selector(Role::Ordinal))
            .unwrap_or_else(|| panic!("animates={animates}: no ordinal"));
        let nameplate = afterimage::nameplate_box(placed.rect);
        for drawn in [host, project, ordinal] {
            assert!(drawn.left() >= px(nameplate.left) && drawn.right() <= px(nameplate.right));
            assert!(drawn.top() >= px(nameplate.top) && drawn.bottom() <= px(nameplate.bottom));
        }
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "animates={animates}: a canvas asks for no frame");
        seen.push((plate, canvas, host, project, ordinal));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
}

/// A workspace that holds every slot has no accepted dye: the plate, the name
/// plate's paper and the words stay, and no checker checks are drawn.
fn assert_afterimage_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(afterimage::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_afterimage(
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
        cx.debug_bounds("identity-afterimage").is_none(),
        "no accepted slot draws no checker field"
    );
    assert!(cx.debug_bounds("identity-afterimage-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 379.);
    assert_eq!(placed.rect.height(), 108.);
}

/// Checks the host, the project/ordinal line and the omitted code of a grown
/// plate at `big` text size.
fn check_two_hundred_percent_lines(
    cx: &mut VisualTestContext,
    placed: &measure::Placement,
    big: f32,
) {
    let nameplate = afterimage::nameplate_box(placed.rect);
    let centre = placed.rect.left + afterimage::TEXT_CENTRE_X;
    let host = cx
        .debug_bounds("identity-host")
        .expect("the plate draws its host line");
    assert!(
        f32::from(host.left()) >= nameplate.left - 0.5
            && f32::from(host.right()) <= nameplate.right + 0.5,
        "the host crossed the pill: {host:?}"
    );
    assert!(host.top() >= px(nameplate.top) && host.bottom() <= px(nameplate.bottom));
    assert!(
        f32::from(host.size.width) <= afterimage::HOST_MAX_WIDTH + 0.5,
        "the host outgrew the Atlas 188 px maximum: {:?}",
        host.size.width
    );
    assert!(
        (f32::from(host.size.height) - afterimage::host_size(big)).abs() <= 0.5,
        "the host line box {} against {}",
        f32::from(host.size.height),
        afterimage::host_size(big)
    );
    let host_centre = (f32::from(host.left()) + f32::from(host.right())) / 2.;
    assert!(
        (host_centre - centre).abs() <= 1.,
        "{host_centre} against {centre}"
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the plate draws its project line");
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the plate draws its ordinal");
    for drawn in [project, ordinal] {
        assert!(
            f32::from(drawn.left()) >= nameplate.left - 0.5
                && f32::from(drawn.right()) <= nameplate.right + 0.5,
            "the CJK lower line crossed the pill: {drawn:?}"
        );
        assert!(drawn.top() >= px(nameplate.top) && drawn.bottom() <= px(nameplate.bottom));
        assert!(
            (f32::from(drawn.size.height) - afterimage::PROJECT_SCALE * big).abs() <= 0.5,
            "a lower line part {} against {}",
            f32::from(drawn.size.height),
            afterimage::PROJECT_SCALE * big
        );
    }
    assert!(
        cx.debug_bounds("identity-code").is_none(),
        "the expanded plate drops the code"
    );
}

/// At 200% text the plate grows for the 40/14 host and the body-size
/// project/ordinal line, and the wide CJK heading and the host stay inside
/// the grown pill (AX-02).
#[gpui::test]
fn afterimage_holds_a_wide_glyph_and_a_long_heading_inside_the_pill_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(afterimage::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_afterimage(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 379.);
    let content =
        afterimage::host_size(big) + afterimage::PROJECT_SCALE * big + afterimage::LINE_GAP;
    let expected = content + 2. * afterimage::V_PAD;
    assert!(expected > afterimage::PLATE_HEIGHT, "{expected}");
    assert!(
        (placed.rect.height() - expected).abs() <= 0.5,
        "the 200% plate height {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(measure::expanded_height(Style::Afterimage, big), expected);
    let nameplate = afterimage::nameplate_box(placed.rect);
    assert!(
        (nameplate.height() - content).abs() <= 0.5,
        "the grown pill {} against the words {content}",
        nameplate.height()
    );
    check_two_hundred_percent_lines(cx, &placed, big);
    // The canvas covers the grown plate and the checker scales with it.
    let canvas = cx
        .debug_bounds("identity-afterimage")
        .expect("the plate draws its checker field");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
    // The opaque paper pill is still painted over the checks.
    let theme = crate::config::Theme::default();
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    let scale = cx.update(|window, _| window.scale_factor());
    assert!(
        quads.iter().any(|quad| {
            let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
            let solid = rgb(reading.ground);
            near(quad.solid.r, solid.r)
                && near(quad.solid.g, solid.g)
                && near(quad.solid.b, solid.b)
                && (quad.left - nameplate.left * scale).abs() <= 1.
                && (quad.top - nameplate.top * scale).abs() <= 1.
                && (quad.right - nameplate.right * scale).abs() <= 1.
                && (quad.bottom - nameplate.bottom * scale).abs() <= 1.
        }),
        "the grown pill is painted at 200% text"
    );
}
