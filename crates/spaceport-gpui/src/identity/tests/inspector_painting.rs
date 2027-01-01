// ABOUTME: Pins Inspector's painter through the real GPUI window: the black panel, tile, icon, close box, recess, white plate, status light, words and folded strip.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::inspector;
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

/// One Inspector badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// The handoff clip box, when a travel is cutting the plate.
    clip: Option<Rect>,
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Inspector steps its status light only on the expanded plate.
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

/// Draws one Inspector plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate painted.
fn draw_inspector(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    draw_inspector_clip(cx, identity, density, text_size, color_mode, animates, None)
}

/// Draws one Inspector plate cut by an explicit handoff `clip`, for the travel
/// anchoring test.
fn draw_inspector_clip(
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

/// Fixture 01's Inspector identity: R = 0, F = 1, C = 0, E = 1,
/// D = 1473909739.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(inspector::TREATMENT).unwrap())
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
        .debug_bounds("identity-inspector")
        .expect("the expanded plate draws its inspector canvas");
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
        cx.debug_bounds("identity-inspector-tab").is_none(),
        "the expanded plate never draws the folded strip"
    );
    assert!(
        cx.debug_bounds("identity-inspector-icon").is_none(),
        "the expanded plate draws its icon in the panel canvas"
    );
}

/// The expanded words: the project centred in its Atlas column, the host inside
/// the white plate and the ordinal in its fixed box on the recess.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    let title_left = rect.left + inspector::TEXT_LEAD;
    let title_right = title_left + inspector::PROJECT_MAX_WIDTH;
    assert!(
        f32::from(project.left()) >= title_left - 1.,
        "the project starts inside the 180-unit title column: {project:?}"
    );
    assert!(
        f32::from(project.right()) <= title_right + 1.,
        "the project crossed the 180-unit title column: {project:?}"
    );
    let centre = (f32::from(project.left()) + f32::from(project.right())) / 2.;
    assert!(
        (centre - (rect.left + inspector::PROJECT_CENTRE_X)).abs() <= 1.5,
        "the project is centred at x = 220: {centre}"
    );
    let project_top = rect.top + inspector::project_top(TEXT_SIZE);
    let project_size = inspector::project_size(TEXT_SIZE);
    assert!(
        f32::from(project.top()) >= project_top - 1.,
        "the project sits at its line box top: {project:?}"
    );
    assert!(
        f32::from(project.bottom()) <= project_top + project_size + 1.,
        "the project stays on its line box: {project:?}"
    );
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its host line");
    let host_top = rect.top + inspector::host_plate_top(TEXT_SIZE) + inspector::HOST_PAD;
    assert!(
        close(host.left(), rect.left + inspector::HOST_LEAD),
        "the host starts at x = 111: {host:?}"
    );
    assert!(
        f32::from(host.top()) >= host_top - 1.,
        "the host sits inside the white plate: {host:?}"
    );
    assert!(
        f32::from(host.bottom())
            <= rect.top
                + inspector::host_plate_top(TEXT_SIZE)
                + inspector::host_plate_height(TEXT_SIZE)
                + 1.,
        "the host stays inside the white plate: {host:?}"
    );
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate draws its ordinal");
    let ordinal_size = inspector::ordinal_size(TEXT_SIZE);
    let ordinal_top = rect.top + inspector::ordinal_baseline(TEXT_SIZE) - ordinal_size;
    assert!(
        close(ordinal.left(), rect.left + inspector::ORDINAL_LEAD),
        "the ordinal starts at x = 300: {ordinal:?}"
    );
    assert!(
        close(ordinal.size.width, inspector::ORDINAL_ROOM),
        "the ordinal keeps its 43-unit box: {ordinal:?}"
    );
    assert!(
        close(ordinal.top(), ordinal_top),
        "the ordinal's box sits on the shared baseline: {ordinal:?}"
    );
    assert!(
        close(ordinal.size.height, ordinal_size),
        "the ordinal's box is its shaped size: {ordinal:?}"
    );
    assert!(
        f32::from(ordinal.right()) <= rect.right,
        "the ordinal stays inside the plate: {ordinal:?}"
    );
    assert!(
        cx.debug_bounds(selector(Role::Code)).is_none(),
        "the expanded plate prints no extra code"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

#[gpui::test]
fn inspector_draws_the_plate_its_tile_icon_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_inspector(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 345.);
    assert_eq!(placed.rect.height(), 98.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 1, C = 0, E = 1, D = 1473909739.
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
        (0, 1, 0, 1, 1_473_909_739)
    );
    assert_eq!(inspector::icon_class(inputs.cut), 0);
    assert_eq!(inspector::icon_object(inputs.form), 1);
    // The plate paints the frame's solid quads: the panel ground, the tile and
    // recess grey, the white plate, the held shadow and the yellow light at
    // rest; the native frame cost stays owed on #1384.
    let theme = crate::config::Theme::default();
    let reading = super::inspector::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = inspector::hue(Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground) >= 1,
        "the black panel field is painted"
    );
    assert!(
        counted(
            &quads,
            inspector::paint_ink(inspector::TILE, reading, ColorMode::Full, hue)
        ) >= 1,
        "the application tile is painted"
    );
    assert!(
        counted(
            &quads,
            inspector::paint_ink(inspector::WHITE, reading, ColorMode::Full, hue)
        ) >= 1,
        "the white host plate is painted"
    );
    assert!(
        counted(&quads, inspector::shadow_ink(reading, ColorMode::Full, hue)) >= 1,
        "the held shadow paints the bevels"
    );
    assert!(
        counted(
            &quads,
            inspector::paint_ink(inspector::YELLOW, reading, ColorMode::Full, hue)
        ) >= 1,
        "the rest frame paints the yellow status light at x = 10"
    );
    let count = inspector::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= inspector::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen window asks for no frame");
    assert_inspector_empty_slot(cx);
}

/// The folded tab's shared line sits centred in the title column between the
/// tile box and the reserved close box, with the host, ordinal and code drawn.
fn check_tab_line(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let (title_x, title_w) = inspector::tab_title_box(placed.rect.width());
    assert!(title_w <= inspector::TAB_TITLE_MAX + 0.5);
    let icon_right = placed.rect.left + inspector::TAB.inset + inspector::TAB.mark;
    let close_left = placed.rect.right - inspector::TAB.inset - inspector::CLOSE.0;
    for role in [Role::Initials, Role::Host, Role::Ordinal, Role::Code] {
        let Some(drawn) = cx.debug_bounds(selector(role)) else {
            continue;
        };
        assert!(
            f32::from(drawn.left()) >= icon_right + 1.,
            "{role:?} crossed the tile box: {drawn:?}"
        );
        assert!(
            f32::from(drawn.right()) <= close_left + 0.5,
            "{role:?} crossed the close box: {drawn:?}"
        );
        assert!(
            f32::from(drawn.left()) >= placed.rect.left + title_x - 1.
                && f32::from(drawn.right()) <= placed.rect.left + title_x + title_w + 1.
        );
        assert!(drawn.top() >= px(placed.rect.top));
        assert!(drawn.bottom() <= px(placed.rect.bottom));
    }
    for role in [Role::Host, Role::Ordinal, Role::Code] {
        assert!(
            cx.debug_bounds(selector(role)).is_some(),
            "{} is drawn on the folded line",
            selector(role)
        );
    }
}

#[gpui::test]
fn inspector_draws_the_folded_tab_with_its_tile_and_title(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_inspector(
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
        .expect("the folded tab draws its tile box");
    assert!(close(mark.size.width, 25.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + inspector::TAB.inset));
    assert!(close(mark.top(), placed.rect.top + inspector::TAB_TILE_Y));
    let icon = cx
        .debug_bounds("identity-inspector-icon")
        .expect("the folded tab draws its mini icon");
    assert!(close(icon.left(), f32::from(mark.left())));
    assert!(close(icon.top(), f32::from(mark.top())));
    assert!(close(icon.size.width, f32::from(mark.size.width)));
    assert!(close(icon.size.height, f32::from(mark.size.height)));
    let strip = cx
        .debug_bounds("identity-inspector-tab")
        .expect("the folded tab draws its panel strip");
    assert!(close(strip.left(), placed.rect.left + 1.));
    assert!(close(strip.top(), placed.rect.top + 1.));
    assert!(close(strip.size.width, placed.rect.width() - 2.));
    assert!(close(strip.size.height, placed.rect.height() - 2.));
    assert!(
        cx.debug_bounds("identity-inspector").is_none(),
        "the folded tab never draws the expanded panel"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
    check_tab_line(cx, &placed);
    assert!(cx.debug_bounds("identity-stub").is_none());
    let count = inspector::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert!(count <= inspector::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn inspector_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_inspector(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-inspector")
            .unwrap_or_else(|| panic!("{mode:?}: no panel canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(345.));
        assert_eq!(plate.size.height, px(98.));
        assert_eq!(placed.mask, inspector::art_box(placed.rect));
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
    // canvas, project line, host line and ordinal, and the reduced-motion
    // frame has every word inside the plate: only the status light steps, and
    // it stands at the rest frame when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_inspector(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-inspector")
            .unwrap_or_else(|| panic!("animates={animates}: no canvas"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no project"));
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
        seen.push((plate, canvas, project, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
    assert_eq!(inspector::clock(false, Density::Expanded), 0.);
    assert_eq!(inspector::clock(true, Density::Tab), 0.);
    assert_eq!(
        inspector::light_step(0.),
        0,
        "the paused plate rests at step zero"
    );
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no panel, tile, icon or light is drawn.
fn assert_inspector_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(inspector::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_inspector(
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
        "the ordinal stays on the recess"
    );
    assert!(
        cx.debug_bounds("identity-inspector").is_none(),
        "no accepted slot draws no panel"
    );
    assert!(cx.debug_bounds("identity-inspector-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 345.);
    assert_eq!(placed.rect.height(), 98.);
    // The folded tab also keeps its words and its tile box without its strip.
    let (cx, tab, tab_plate) = draw_inspector(
        cx,
        identity,
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(tab_plate, &tab);
    assert!(cx.debug_bounds("identity-inspector-icon").is_none());
    assert!(cx.debug_bounds("identity-inspector-tab").is_none());
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
}

/// At 200% text the grown plate keeps a wide CJK heading, the host line and
/// the ordinal inside it, with the recess, white plate and panel growing
/// (AX-02).
#[gpui::test]
fn inspector_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(inspector::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_inspector(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 345.);
    let expected = inspector::plate_height(big);
    assert!(placed.rect.height() > inspector::PLATE_HEIGHT);
    assert!(
        (placed.rect.height() - expected).abs() < 0.01,
        "the grown plate {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, inspector::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::Inspector, big),
        placed.rect.height()
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    // The measure step elided the heading into the Atlas 180-unit project
    // column and the painter shapes the fitted string inside it.
    let fitted = placed
        .display
        .project
        .clone()
        .expect("the grown plate keeps its project line");
    let project_size = inspector::project_size(big);
    let measured = cx.update(|window, _| {
        let config = crate::config::Config::default();
        shaped(window, &config, Role::Project, &fitted, project_size)
    });
    assert!(
        measured <= inspector::PROJECT_MAX_WIDTH + 1.,
        "the fitted heading {fitted:?} shaped to {measured} past the 180-unit project column"
    );
    let title_left = placed.rect.left + inspector::TEXT_LEAD;
    let title_right = title_left + inspector::PROJECT_MAX_WIDTH;
    assert!(
        f32::from(project.left()) >= title_left - 1.
            && f32::from(project.right()) <= title_right + 1.,
        "the CJK heading crossed the project column: {project:?}"
    );
    let project_top = placed.rect.top + inspector::project_top(big);
    assert!(f32::from(project.top()) >= project_top - 1.);
    assert!(f32::from(project.bottom()) <= project_top + project_size + 1.);
    // Every part of the sheet stays inside the grown plate.
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the host is drawn");
    assert!(host.left() >= px(placed.rect.left) && host.right() <= px(placed.rect.right));
    assert!(
        f32::from(host.top())
            >= placed.rect.top + inspector::host_plate_top(big) + inspector::HOST_PAD - 1.
    );
    assert!(
        f32::from(host.bottom())
            <= placed.rect.top
                + inspector::host_plate_top(big)
                + inspector::host_plate_height(big)
                + 1.
    );
    assert!(
        f32::from(host.size.height) >= inspector::host_size(big) - 0.5,
        "the host is shorter than its 28/13 line: {:?}",
        host.size.height
    );
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the ordinal is drawn");
    assert!(ordinal.left() >= px(placed.rect.left) && ordinal.right() <= px(placed.rect.right));
    assert!(
        f32::from(ordinal.top()) >= placed.rect.top + inspector::head(big) - 0.5,
        "the ordinal has moved with the grown recess top: {ordinal:?}"
    );
    assert!(
        f32::from(ordinal.bottom()) <= placed.rect.bottom,
        "the ordinal stays inside the plate: {ordinal:?}"
    );
    assert!(
        f32::from(ordinal.size.height) >= inspector::ordinal_size(big) - 0.5,
        "the ordinal is shorter than its 22/13 box: {:?}",
        ordinal.size.height
    );
    // The canvas covers the grown plate and the panel keeps its Atlas top.
    let canvas = cx
        .debug_bounds("identity-inspector")
        .expect("the grown plate draws its panel canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// During the reveal/fold travel the handoff cuts the badge to the moving clip
/// box; the art, words and folded strip stay anchored to the destination plate
/// rect instead of sliding and reflowing with the clip (MT-01).
#[gpui::test]
fn inspector_anchors_art_and_words_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_inspector(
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
    let canvas = cx
        .debug_bounds("identity-inspector")
        .expect("art canvas drawn");
    let clip = Rect {
        left: placed.rect.left + 70.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, badge) = draw_inspector_clip(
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
            "canvas",
            canvas,
            cx.debug_bounds("identity-inspector")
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

/// The folded tab's strip and tile box stay anchored to the destination plate
/// while the handoff cuts the badge.
#[gpui::test]
fn inspector_tab_stays_anchored_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_inspector(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    let strip = cx
        .debug_bounds("identity-inspector-tab")
        .expect("tab strip drawn");
    let icon = cx
        .debug_bounds("identity-mark")
        .expect("tab tile box drawn");
    let clip = Rect {
        left: placed.rect.left + 20.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, _) = draw_inspector_clip(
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
        .debug_bounds("identity-inspector-tab")
        .expect("tab strip drawn clipped");
    let icon_after = cx
        .debug_bounds("identity-mark")
        .expect("tab tile box drawn clipped");
    for (name, before, after) in [("strip", strip, strip_after), ("icon", icon, icon_after)] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}
