// ABOUTME: Pins Two Pass's painter through the real GPUI window: the two-ink canvas, the words, the folded discs and 200% text.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless; paths stay pinned by the geometry tests.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use super::twopass::reading_of;
use crate::identity::twopass;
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

/// One Two Pass badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02): Two
    /// Pass swings its knockout stripes only on the expanded plate.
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
/// larger text still sits inside LY-01's height and area ceilings.
const USABLE: Rect = Rect {
    bottom: 720.,
    left: 0.,
    right: 1200.,
    top: 0.,
};

/// Draws one Two Pass plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate the window
/// painted.
fn draw_twopass(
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

/// Fixture 01's Two Pass identity: R = 0, F = 4, C = 0, E = 4, D = 1006236775.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(twopass::TREATMENT).unwrap())
}

/// Row 02's Two Pass identity: R = 1, F = 2, C = 1, E = 7, so the folded tab
/// rotates by 1.3 radians and draws four lines at the 6-unit pitch.
fn turned_identity() -> state::Commit {
    commit(1, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(twopass::TREATMENT).unwrap())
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

/// The expanded plate's own canvas covers the measured art box, and the
/// density's selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-twopass")
        .expect("the expanded plate draws its two-ink canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the two-ink canvas's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-twopass-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The words stay inside the column the text lead and the trailing margin
/// leave, with the host line two units in from the project.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(project.left(), rect.left + twopass::TEXT_LEAD),
        "the project starts at the Atlas text lead from the plate's outer edge"
    );
    assert!(
        f32::from(project.right()) <= rect.right - twopass::TEXT_TRAIL + 1.5,
        "the project crossed the trailing margin: {project:?}"
    );
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(rect.bottom));
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(
            drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right),
            "{selector} left the plate: {drawn:?}"
        );
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            f32::from(drawn.right()) <= rect.right - twopass::TEXT_TRAIL + 1.5,
            "{selector} crossed the trailing margin"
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
        (f32::from(host.left()) - (rect.left + twopass::TEXT_LEAD + twopass::MONO_INDENT)).abs()
            <= 1.,
        "the host line starts two units in from the text lead: {host:?}"
    );
}

#[gpui::test]
fn twopass_draws_the_ink_fields_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_twopass(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 375.);
    assert_eq!(placed.rect.height(), 106.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 4, C = 0, E = 4, D = 1006236775.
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
        (0, 4, 0, 4, 1_006_236_775)
    );
    assert_eq!(twopass::screen_angle(inputs.form), 1.63);
    assert_eq!(twopass::stripe_angle(inputs.form), 2.6);
    let dots = twopass::screen_dots(inputs.form);
    assert_eq!(dots.len(), 517);
    assert!(super::twopass::near(dots[0].centre, (107.812, 3.031)));
    assert_eq!(
        twopass::stripe_segments(inputs.form, inputs.cut, 0.).len(),
        17
    );
    let count = twopass::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert_eq!(count, 535);
    // The plate paints the light study's paper at full alpha; the disc, the
    // dots and the stripes are paths, pinned by the geometry tests.
    let theme = crate::config::Theme::default();
    let reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground, Some(0xff)) >= 1,
        "the light paper is painted"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Two Pass draws no Waybill stub"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_twopass_empty_slot(cx);
}

#[gpui::test]
fn twopass_draws_the_folded_ink_discs(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_twopass(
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
    assert_eq!(twopass::tab_angle(inputs.form), 1.3);
    assert_eq!(twopass::tab_pitch(inputs.cut), 6.);
    assert_eq!(twopass::tab_lines(inputs.form, inputs.cut).len(), 4);
    let (first, second) = twopass::tab_disc_centres(inputs.form);
    assert!(((first.0 - second.0).hypot(first.1 - second.1) - 10.).abs() < 1e-3);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its 26 px art box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-twopass-tab")
        .expect("the folded tab draws its mini canvas");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-twopass").is_none(),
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
        twopass::primitive_count(inputs.form, inputs.cut, Density::Tab),
        6,
        "the folded tab paints its two discs and four lines"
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
fn twopass_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_twopass(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-twopass")
            .unwrap_or_else(|| panic!("{mode:?}: no two-ink canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(375.));
        assert_eq!(plate.size.height, px(106.));
        assert_eq!(placed.mask, twopass::art_box(placed.rect));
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
    // every word inside the plate: only the knockout stripes swing, and they
    // stand at their rest frame when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_twopass(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-twopass")
            .unwrap_or_else(|| panic!("animates={animates}: no two-ink canvas"));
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
    // The reduced-motion frame paints the rest phase: x = 53, no swing.
    assert_eq!(twopass::phase(false, Density::Expanded), 0.);
    assert_eq!(twopass::stripe_x(0.), 53.);
}

/// A workspace that holds every slot has no accepted dye: the plate and the
/// words stay, and no two-ink canvas or folded discs are drawn.
fn assert_twopass_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(twopass::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_twopass(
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
        cx.debug_bounds("identity-twopass").is_none(),
        "no accepted slot draws no two-ink canvas"
    );
    assert!(cx.debug_bounds("identity-twopass-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 375.);
    assert_eq!(placed.rect.height(), 106.);
}

#[gpui::test]
fn twopass_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(twopass::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_twopass(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 375.);
    let content = measure::body_height(big * twopass::PROJECT_SCALE)
        + measure::body_height(big)
        + twopass::EXPANDED.gap;
    let expected = content + 2. * twopass::V_PAD;
    assert!(expected > twopass::EXPANDED.height, "{expected}");
    assert!(
        (placed.rect.height() - expected).abs() <= 0.5,
        "the 200% plate height {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(measure::expanded_height(Style::TwoPass, big), expected);
    assert_eq!(placed.mask, twopass::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(project.right()) <= placed.rect.right - twopass::TEXT_TRAIL + 1.5,
        "the CJK heading crossed the trailing margin: {project:?}"
    );
    assert!(project.top() >= px(placed.rect.top));
    // The painter keeps the project line on its explicit 1.0 line box.
    let project_size = twopass::PROJECT_SCALE * big;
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
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project"
        );
        let host_height = f32::from(drawn.size.height);
        assert!(
            host_height < placed.rect.height() - 2. * twopass::V_PAD,
            "{selector} outgrew the grown plate: {host_height}"
        );
    }
    let canvas = cx
        .debug_bounds("identity-twopass")
        .expect("the grown plate draws its two-ink canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}
