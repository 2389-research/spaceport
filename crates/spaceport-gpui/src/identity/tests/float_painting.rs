// ABOUTME: Pins Float's painter through the real GPUI window: the glass plate, lens, dimples, bubbles, words and folded lens.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::float;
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

/// One Float badge on an empty plate, drawn at one text size, colour mode and
/// cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Float raises its bubbles only on the expanded plate.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate and art box the measure step returned.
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

/// Draws one Float plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate the window
/// painted.
fn draw_float(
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

/// Fixture 01's Float identity: R = 0, F = 1 (two dimples on radius 15),
/// C = 0 (no rim, the glint at (66, 46)), E = 1, D = 3643628804.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(float::TREATMENT).unwrap())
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

/// One quad's identity for [`painted_in`]'s tally: the four colour channels
/// and the four edges, each as its bits.
type QuadKey = (u32, u32, u32, u32, u32, u32, u32, u32);

/// One quad the window painted, in the window's own pixels.
struct Painted {
    /// The colour, as painted.
    solid: Rgba,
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
            found.push(Painted { solid });
        }
        found
    })
}

/// How many non-solid (gradient) quads intersect `area`.
fn gradients_in(cx: &mut VisualTestContext, area: Rect) -> usize {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background.as_solid().is_none())
            .filter(|quad| {
                let left = quad.bounds.origin.x.0 / scale;
                let top = quad.bounds.origin.y.0 / scale;
                let right = left + quad.bounds.size.width.0 / scale;
                let bottom = top + quad.bounds.size.height.0 / scale;
                !(right < area.left || left > area.right || bottom < area.top || top > area.bottom)
            })
            .count()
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

/// The expanded plate's art box and canvas both cover the measured mask, and
/// the density's selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-float")
        .expect("the expanded plate draws its glass canvas");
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
        cx.debug_bounds("identity-float-tab").is_none(),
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
        close(project.left(), rect.left + float::TEXT_LEAD),
        "the project starts at the text lead from the plate's outer edge"
    );
    assert!(
        f32::from(project.right()) <= rect.right - float::TEXT_TRAIL + 0.5,
        "the project crossed the trailing margin: {project:?}"
    );
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(rect.bottom));
    assert!(
        (f32::from(project.size.height) - float::PROJECT_SCALE * TEXT_SIZE).abs() <= 0.5,
        "the project's 1.0 line box: {project:?}"
    );
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right));
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project"
        );
    }
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the host line is drawn");
    assert!(
        close(host.left(), rect.left + float::TEXT_LEAD + float::HOST_LEAD),
        "the host line starts two units in from the text lead"
    );
}

#[gpui::test]
fn float_draws_the_glass_plate_its_lens_and_the_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_float(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 346.);
    assert_eq!(placed.rect.height(), 92.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 1 (two dimples), C = 0 (no rim,
    // glint at (66, 46)), E = 1, D = 3643628804.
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
        (0, 1, 0, 1, 3_643_628_804)
    );
    assert_eq!(float::rim_style(inputs.cut), float::RimStyle::Clear);
    assert_eq!(float::expanded_dimples(inputs.form).len(), 2);
    // The plate paints the model's bounded operations. No wall-clock timing:
    // the native frame and GPU cost stays owed on #1384.
    let count = float::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert_eq!(count, 25, "the pinned frame's bounded count");
    // The plate's field is four gradient bands under the label plane, which is
    // the light ink at 166/255 over the pale glass.
    assert!(
        gradients_in(cx, placed.rect) >= 4,
        "the plate field is painted as its four gradient bands"
    );
    let theme = crate::config::Theme::default();
    let reading = super::float::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground, None) >= 1,
        "the plate's pale ground is painted"
    );
    assert!(
        counted(&quads, reading.ground, Some(float::LABEL_ALPHA)) >= 1,
        "the clear label plane is painted"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Float draws no Waybill stub"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_float_empty_slot(cx);
}

#[gpui::test]
fn float_draws_the_folded_tab_with_its_mini_lens(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_float(
        cx,
        identity(),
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
        .expect("fixture 01 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (1, 0));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its lens box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + float::TAB_INSET));
    let box_ = cx
        .debug_bounds("identity-float-tab")
        .expect("the folded tab draws its mini lens");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-float").is_none(),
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
        float::primitive_count(inputs.form, inputs.cut, Density::Tab),
        2 + 1 + 2 * 2,
        "two lens bands, the glint and two dimples"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn float_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_float(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-float")
            .unwrap_or_else(|| panic!("{mode:?}: no glass canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(346.));
        assert_eq!(plate.size.height, px(92.));
        assert_eq!(placed.mask, float::art_box(placed.rect));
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
    // every word inside the plate: only the five bubbles inside the canvas
    // rise, and they stand at the rest frame when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_float(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-float")
            .unwrap_or_else(|| panic!("animates={animates}: no canvas"));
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
    // A paused plate draws its bubbles at the rest frame t = 0; the folded tab
    // draws no bubbles and never reads the clock.
    assert_eq!(float::rise(false, Density::Expanded), 0.);
    assert_eq!(float::rise(true, Density::Tab), 0.);
    assert_eq!(float::bubbles_at(0.).len(), 5);
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no glass, dimple or bubble is drawn.
fn assert_float_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(float::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_float(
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
        cx.debug_bounds("identity-ordinal").is_some(),
        "the ordinal stays on the host line"
    );
    assert!(
        cx.debug_bounds("identity-float").is_none(),
        "no accepted slot draws no glass"
    );
    assert!(cx.debug_bounds("identity-float-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 346.);
    assert_eq!(placed.rect.height(), 92.);
}

/// At 200% text the grown plate keeps a wide CJK heading and the host line
/// inside it, with the project line's own 1.0 line height (AX-02).
#[gpui::test]
fn float_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(float::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_float(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 346.);
    let content = measure::body_height(float::PROJECT_SCALE * big)
        + measure::body_height(big)
        + float::EXPANDED.gap;
    let expected = content + 2. * float::V_PAD;
    assert!(placed.rect.height() > float::EXPANDED.height);
    assert!(
        (placed.rect.height() - expected).abs() < 0.01,
        "the grown plate {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, float::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::Float, big),
        placed.rect.height()
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    // The measure step elided the heading into the Atlas's 202-unit column, and
    // the window shapes the fitted string inside it (within the pixel the box
    // rounds up to).
    let fitted = placed
        .display
        .project
        .clone()
        .expect("the grown plate keeps its project line");
    let project_size = float::PROJECT_SCALE * big;
    let measured = cx.update(|window, _| {
        let config = crate::config::Config::default();
        shaped(window, &config, Role::Project, &fitted, project_size)
    });
    assert!(
        measured <= float::NAME_MAX + 1.,
        "the fitted heading {fitted:?} shaped to {measured} past the 202-unit column"
    );
    assert!(
        f32::from(project.right())
            <= placed.rect.right - float::TEXT_TRAIL + float::HOST_LEAD + 1.5,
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
            host_height < placed.rect.height() - 2. * float::V_PAD,
            "{selector} outgrew the grown plate: {host_height}"
        );
    }
    // The canvas covers the grown plate and the lens keeps its own scale.
    let canvas = cx
        .debug_bounds("identity-float")
        .expect("the grown plate draws its glass canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// The Atlas's alpha suffixes are `rrggbbaa`: GPUI's `rgba()` reads
/// `0xRRGGBBAA`, so the filter's suffixes paint the right pigment at the right
/// opacity. A mix-up here would shift every channel and is not visible to
/// `painted_quads()` for path fills, so it is pinned here.
#[test]
fn the_alpha_suffixes_encode_as_rrggbbaa() {
    assert_eq!(float::with_alpha(0xE6F4FF, 0x33), 0xE6F4_FF33);
    assert_eq!(float::with_alpha(0x2763F4, 0x3a), 0x2763_F43A);
    assert_eq!(float::with_alpha(0x102C46, 0x32), 0x102C_4632);
    assert_eq!(float::with_alpha(0xE6F4FF, 0x66), 0xE6F4_FF66);
    assert_eq!(float::with_alpha(0x102C46, 0x6c), 0x102C_466C);
    assert_eq!(float::with_alpha(0xE6F4FF, 0xa6), 0xE6F4_FFA6);
    assert_eq!(float::with_alpha(0x102C46, 0x71), 0x102C_4671);
    assert_eq!(float::with_alpha(0xE6F4FF, 0x84), 0xE6F4_FF84);
}
