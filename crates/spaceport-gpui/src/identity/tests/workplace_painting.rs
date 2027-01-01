// ABOUTME: Pins Workplace's painter through the real GPUI window: the notebook, title bar, index tabs, binding, icon, pointer, words and folded tab.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::workplace;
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

/// One Workplace badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// The handoff clip box, when a travel is cutting the plate.
    clip: Option<Rect>,
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Workplace bobs its pointer only on the expanded plate.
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
            .child(paint::badge(&self.placement, self.clip, &[], &ink))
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

/// Draws one Workplace plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate painted.
fn draw_workplace(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    draw_workplace_clip(cx, identity, density, text_size, color_mode, animates, None)
}

/// Draws one Workplace plate cut by an explicit handoff `clip`, for the travel
/// anchoring test.
fn draw_workplace_clip(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
    clip: Option<Rect>,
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
            clip,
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

/// Fixture 01's Workplace identity: R = 0, F = 2, C = 0, E = 2, D = 4068277231.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(workplace::TREATMENT).unwrap())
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

/// Whether `quad` paints `colour` (within two steps of an 8-bit channel, as
/// the window's own blending may round).
fn paints(quad: &Painted, colour: u32) -> bool {
    let target = rgb(colour);
    let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
    near(quad.solid.r, target.r) && near(quad.solid.g, target.g) && near(quad.solid.b, target.b)
}

/// How many of `quads` paint `colour`.
fn counted(quads: &[Painted], colour: u32) -> usize {
    quads.iter().filter(|quad| paints(quad, colour)).count()
}

/// The expanded plate's canvas covers the measured mask and the density's
/// selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-workplace")
        .expect("the expanded plate draws its notebook canvas");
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
        cx.debug_bounds("identity-workplace-tab").is_none(),
        "the expanded plate never draws the folded strip"
    );
    assert!(
        cx.debug_bounds("identity-workplace-icon").is_none(),
        "the expanded plate draws its icon in the notebook canvas"
    );
}

/// The expanded words: the project left in the title bar, the host and ordinal
/// on the paper and the three index labels centred in their tabs.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let title = workplace::title_height(TEXT_SIZE);
    let page = workplace::page_top(TEXT_SIZE);
    let paper_bottom = rect.top + page + workplace::page_height(TEXT_SIZE);
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    let title_left = rect.left + workplace::TITLE_LEAD;
    assert!(
        f32::from(project.left()) >= title_left - 0.5,
        "the project starts at x = 32: {project:?}"
    );
    assert!(
        f32::from(project.right()) <= title_left + workplace::PROJECT_MAX_WIDTH + 0.5,
        "the project crossed the 250-unit title column: {project:?}"
    );
    assert!(project.top() >= px(rect.top + workplace::BAR_INSET - 0.5));
    assert!(project.bottom() <= px(rect.top + workplace::BAR_INSET + title));
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its host line");
    assert!(
        close(host.left(), rect.left + workplace::HOST_LEAD),
        "the host starts at x = 52: {host:?}"
    );
    assert!(
        host.top() >= px(rect.top + page + workplace::V_PAD - 0.5),
        "the host is on the paper: {host:?}"
    );
    assert!(host.bottom() <= px(paper_bottom));
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate draws its ordinal");
    assert!(
        close(ordinal.left(), rect.left + workplace::ORDINAL_LEAD),
        "the ordinal starts at x = 54: {ordinal:?}"
    );
    assert!(
        ordinal.top() >= host.bottom(),
        "the ordinal sits below the host"
    );
    assert!(ordinal.bottom() <= px(paper_bottom));
    assert!(
        cx.debug_bounds(selector(Role::Code)).is_none(),
        "the expanded plate prints no extra code beside the ordinal"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
    let label = cx
        .debug_bounds("identity-index-label")
        .expect("the expanded plate draws the index-tab labels");
    assert!(
        f32::from(label.left()) >= rect.left + workplace::INDEX_X - 0.5,
        "the label starts in the index column: {label:?}"
    );
    assert!(
        f32::from(label.right()) <= rect.left + workplace::INDEX_X + workplace::INDEX_WIDTH + 0.5,
        "the label crossed the index column: {label:?}"
    );
    let first = page + workplace::INDEX_TOP_GAP;
    let last = first
        + workplace::INDEX_PITCH * (workplace::INDEX_LABELS.len() - 1) as f32
        + workplace::INDEX_HEIGHT;
    assert!(f32::from(label.top()) >= rect.top + first - 1.5);
    assert!(f32::from(label.bottom()) <= rect.top + last + 1.5);
}

/// Checks the expanded plate paints its chassis, violet title bar, paper, the
/// three index stocks, the held outlines and fixture 01's computer body and
/// screen; the native frame cost stays owed on #1384.
fn check_expanded_paints(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let inputs = placed
        .display
        .commit
        .art
        .inputs
        .expect("fixture 01 holds an accepted dye");
    let theme = crate::config::Theme::default();
    let reading = workplace::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = workplace::hue(Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground) >= 1,
        "the chassis is painted"
    );
    for (name, colour) in [
        (
            "the violet title bar",
            workplace::paint_ink(workplace::VIOLET, reading, ColorMode::Full, hue),
        ),
        (
            "the paper",
            workplace::paint_ink(workplace::PAPER, reading, ColorMode::Full, hue),
        ),
        (
            "the held outline",
            workplace::outline_ink(reading, ColorMode::Full, hue),
        ),
        (
            "the held shadow",
            workplace::shadow_ink(reading, ColorMode::Full, hue),
        ),
        (
            "the computer body",
            workplace::paint_ink(workplace::COMPUTER_BODY[2], reading, ColorMode::Full, hue),
        ),
        (
            "the computer screen",
            workplace::paint_ink(workplace::COMPUTER_SCREEN[2], reading, ColorMode::Full, hue),
        ),
    ] {
        assert!(counted(&quads, colour) >= 1, "{name} is painted");
    }
    for (index, ink) in workplace::INDEX.iter().enumerate() {
        assert!(
            counted(
                &quads,
                workplace::paint_ink(*ink, reading, ColorMode::Full, hue)
            ) >= 1,
            "index tab {index} is painted"
        );
    }
}

/// Checks the drawing list carries the seven binding holes and the one violet
/// pointer inside the fixture's plate.
fn check_workplace_drawing(inputs: permutation::Inputs) {
    let shapes = workplace::expanded_shapes(
        inputs.form,
        inputs.cut,
        TEXT_SIZE,
        workplace::PLATE_WIDTH,
        workplace::PLATE_HEIGHT,
        workplace::triangle_y(0.),
    );
    let holes = shapes
        .iter()
        .filter(|shape| {
            matches!(
                shape,
                workplace::Shape::Rect {
                    x,
                    y: _,
                    width,
                    height,
                    ink,
                } if (*x - 28.).abs() < 0.01
                    && (*width - 7.).abs() < 0.01
                    && (*height - 6.).abs() < 0.01
                    && *ink == workplace::INK
            )
        })
        .count();
    assert_eq!(holes, 7, "the binding draws seven rows");
    assert_eq!(
        shapes
            .iter()
            .filter(|shape| matches!(shape, workplace::Shape::Polygon { .. }))
            .count(),
        1,
        "the expanded plate draws one violet pointer"
    );
}

#[gpui::test]
fn workplace_draws_the_plate_its_controls_icons_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_workplace(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 370.);
    assert_eq!(placed.rect.height(), 118.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 2, C = 0, E = 2, D = 4068277231.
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
        (0, 2, 0, 2, 4_068_277_231)
    );
    assert_eq!(workplace::icon_class(inputs.cut), 0);
    assert_eq!(workplace::icon_object(inputs.form), 2);
    check_expanded_paints(cx, &placed);
    check_workplace_drawing(inputs);
    let count = workplace::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= workplace::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen window asks for no frame");
    assert_workplace_empty_slot(cx);
}

#[gpui::test]
fn workplace_draws_the_folded_tab_with_its_icon_and_title(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_workplace(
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
    assert_eq!((inputs.form, inputs.cut), (2, 0));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its system button box");
    assert!(close(mark.size.width, 22.));
    assert!(close(mark.size.height, placed.rect.height() - 8.));
    assert!(close(mark.left(), placed.rect.left + workplace::TAB.inset));
    assert!(close(
        mark.top(),
        placed.rect.top + workplace::TAB_BUTTON_MARGIN
    ));
    let icon = cx
        .debug_bounds("identity-workplace-icon")
        .expect("the folded tab draws its mini icon");
    assert!(close(icon.left(), f32::from(mark.left())));
    assert!(close(icon.top(), f32::from(mark.top())));
    assert!(close(icon.size.width, f32::from(mark.size.width)));
    assert!(close(icon.size.height, f32::from(mark.size.height)));
    let strip = cx
        .debug_bounds("identity-workplace-tab")
        .expect("the folded tab draws its strip");
    assert!(close(strip.left(), placed.rect.left + 1.));
    assert!(close(strip.top(), placed.rect.top + 1.));
    assert!(close(strip.size.width, placed.rect.width() - 2.));
    assert!(close(strip.size.height, placed.rect.height() - 2.));
    assert!(
        cx.debug_bounds("identity-workplace").is_none(),
        "the folded tab never draws the expanded notebook"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
    // The shared line sits centred in the title column between the raised
    // system button and the right title button. GPUI rounds each shaped run to
    // device pixels, so a full column can overhang its measured width by under
    // a pixel without reaching either control.
    let (title_x, title_w) = workplace::tab_title_box(placed.rect.width());
    assert!(title_w <= workplace::TAB_TITLE_MAX + 0.5);
    let rounding = 2.;
    for part in &placed.display.line {
        let drawn = cx
            .debug_bounds(selector(part.role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(part.role)));
        assert!(
            f32::from(drawn.left()) >= placed.rect.left + title_x - rounding,
            "{:?} crossed the system button: {drawn:?}",
            part.role
        );
        assert!(
            f32::from(drawn.right()) <= placed.rect.left + title_x + title_w + rounding,
            "{:?} crossed the right title button: {drawn:?}",
            part.role
        );
        assert!(drawn.top() >= px(placed.rect.top));
        assert!(drawn.bottom() <= px(placed.rect.bottom));
    }
    assert!(cx.debug_bounds("identity-stub").is_none());
    let count = workplace::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert!(count <= workplace::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn workplace_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_workplace(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-workplace")
            .unwrap_or_else(|| panic!("{mode:?}: no notebook canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(370.));
        assert_eq!(plate.size.height, px(118.));
        assert_eq!(placed.mask, workplace::art_box(placed.rect));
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
    // canvas, project line, host line, ordinal and index labels, and the
    // reduced-motion frame has every word inside the plate: only the pointer
    // bobs, and it stands at the rest frame when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_workplace(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-workplace")
            .unwrap_or_else(|| panic!("animates={animates}: no canvas"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no project"));
        let label = cx
            .debug_bounds("identity-index-label")
            .unwrap_or_else(|| panic!("animates={animates}: no index label"));
        assert!(label.left() >= px(placed.rect.left) && label.right() <= px(placed.rect.right));
        assert!(label.top() >= px(placed.rect.top) && label.bottom() <= px(placed.rect.bottom));
        let row: Vec<Option<Bounds<Pixels>>> = placed
            .display
            .line
            .iter()
            .filter(|part| part.role != Role::Code)
            .map(|part| cx.debug_bounds(selector(part.role)))
            .collect();
        assert!(
            row.iter().all(Option::is_some),
            "animates={animates}: the host and ordinal are drawn"
        );
        for drawn in row.iter().flatten() {
            assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
            assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        }
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "animates={animates}: a canvas asks for no frame");
        seen.push((plate, canvas, project, label, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
    assert_eq!(workplace::clock(false, Density::Expanded), 0.);
    assert_eq!(workplace::clock(true, Density::Tab), 0.);
    assert_eq!(
        workplace::triangle_y(0.),
        44.,
        "the paused plate stands still"
    );
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no notebook, index tab or pointer is drawn.
fn assert_workplace_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(workplace::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_workplace(
        cx,
        identity.clone(),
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
        cx.debug_bounds("identity-workplace").is_none(),
        "no accepted slot draws no notebook"
    );
    assert!(cx.debug_bounds("identity-workplace-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 370.);
    assert_eq!(placed.rect.height(), 118.);
    // The folded tab also keeps its words and its art box without its strip.
    let (cx, tab, tab_plate) = draw_workplace(
        cx,
        identity,
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(tab_plate, &tab);
    assert!(cx.debug_bounds("identity-workplace-icon").is_none());
    assert!(cx.debug_bounds("identity-workplace-tab").is_none());
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
}

/// At 200% text the grown plate keeps a wide CJK heading, the host line, the
/// ordinal and the index labels inside it, with the title bar and paper
/// growing (AX-02).
#[gpui::test]
fn workplace_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(workplace::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_workplace(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 370.);
    let expected = workplace::plate_height(big);
    assert!(placed.rect.height() > workplace::PLATE_HEIGHT);
    assert!(
        (placed.rect.height() - expected).abs() < 0.01,
        "the grown plate {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, workplace::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::Workplace, big),
        placed.rect.height()
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    // The measure step elided the heading into the Atlas 250-unit title
    // maximum and the title bar shapes the fitted string inside it.
    let fitted = placed
        .display
        .project
        .clone()
        .expect("the grown plate keeps its project line");
    let project_size = workplace::project_size(big);
    let measured = cx.update(|window, _| {
        let config = crate::config::Config::default();
        shaped(window, &config, Role::Project, &fitted, project_size)
    });
    assert!(
        measured <= workplace::PROJECT_MAX_WIDTH + 1.,
        "the fitted heading {fitted:?} shaped to {measured} past the 250-unit title column"
    );
    let title_left = placed.rect.left + workplace::TEXT_LEAD;
    let title_right = title_left + workplace::PROJECT_MAX_WIDTH;
    assert!(
        f32::from(project.left()) >= title_left - 1.
            && f32::from(project.right()) <= title_right + 1.,
        "the CJK heading crossed the title column: {project:?}"
    );
    assert!(project.top() >= px(placed.rect.top + workplace::BAR_INSET - 0.5));
    assert!(
        project.bottom()
            <= px(placed.rect.top + workplace::BAR_INSET + workplace::title_height(big))
    );
    // Every part of the paper stays inside the grown plate.
    let page = workplace::page_top(big);
    let paper_bottom = placed.rect.top + page + workplace::page_height(big);
    for role in [Role::Host, Role::Ordinal] {
        let drawn = cx
            .debug_bounds(selector(role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(role)));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top + page - 0.5));
        assert!(drawn.bottom() <= px(paper_bottom));
        assert!(
            f32::from(drawn.size.height) >= big - 0.5,
            "{role:?} is shorter than the model line: {:?}",
            drawn.size.height
        );
    }
    let host = cx.debug_bounds(selector(Role::Host)).unwrap();
    let ordinal = cx.debug_bounds(selector(Role::Ordinal)).unwrap();
    assert!(
        ordinal.top() >= host.bottom(),
        "the ordinal sits below the grown host"
    );
    let label = cx
        .debug_bounds("identity-index-label")
        .expect("the grown plate draws the index labels");
    assert!(
        label.left() >= px(placed.rect.left + workplace::INDEX_X - 0.5)
            && label.right()
                <= px(placed.rect.left + workplace::INDEX_X + workplace::INDEX_WIDTH + 0.5),
        "the index labels crossed their column: {label:?}"
    );
    assert!(label.top() >= px(placed.rect.top + page));
    assert!(label.bottom() <= px(placed.rect.bottom));
    // The canvas covers the grown plate and the title bar's controls stay at
    // the top of the grown window.
    let canvas = cx
        .debug_bounds("identity-workplace")
        .expect("the grown plate draws its notebook canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// During the reveal/fold travel the handoff cuts the badge to the moving clip
/// box; the art, words, index labels and folded strip stay anchored to the
/// destination plate rect instead of sliding and reflowing with the clip
/// (MT-01).
#[gpui::test]
fn workplace_anchors_art_and_words_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_workplace(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    let project = cx.debug_bounds("identity-project").expect("project drawn");
    let host = cx.debug_bounds(selector(Role::Host)).expect("host drawn");
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("ordinal drawn");
    let label = cx
        .debug_bounds("identity-index-label")
        .expect("index label drawn");
    let canvas = cx
        .debug_bounds("identity-workplace")
        .expect("art canvas drawn");
    let clip = Rect {
        left: placed.rect.left + 70.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, badge) = draw_workplace_clip(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        true,
        Some(clip),
    );
    assert_eq!(clipped.rect, placed.rect);
    assert!(close(badge.left(), clip.left));
    for (name, before, after) in [
        (
            "project",
            project,
            cx.debug_bounds("identity-project")
                .expect("project drawn clipped"),
        ),
        (
            "host",
            host,
            cx.debug_bounds(selector(Role::Host))
                .expect("host drawn clipped"),
        ),
        (
            "ordinal",
            ordinal,
            cx.debug_bounds(selector(Role::Ordinal))
                .expect("ordinal drawn clipped"),
        ),
        (
            "label",
            label,
            cx.debug_bounds("identity-index-label")
                .expect("index label drawn clipped"),
        ),
        (
            "canvas",
            canvas,
            cx.debug_bounds("identity-workplace")
                .expect("art canvas drawn clipped"),
        ),
    ] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}

/// The folded tab's strip and system-button box stay anchored to the
/// destination plate while the handoff cuts the badge.
#[gpui::test]
fn workplace_tab_stays_anchored_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_workplace(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    let strip = cx
        .debug_bounds("identity-workplace-tab")
        .expect("tab strip drawn");
    let icon = cx.debug_bounds("identity-mark").expect("tab icon drawn");
    let clip = Rect {
        left: placed.rect.left + 20.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, _) = draw_workplace_clip(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        true,
        Some(clip),
    );
    assert_eq!(clipped.rect, placed.rect);
    let strip_after = cx
        .debug_bounds("identity-workplace-tab")
        .expect("tab strip drawn clipped");
    let icon_after = cx
        .debug_bounds("identity-mark")
        .expect("tab icon drawn clipped");
    for (name, before, after) in [("strip", strip, strip_after), ("icon", icon, icon_after)] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}
