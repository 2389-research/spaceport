// ABOUTME: Pins Professional's painter through the real GPUI window: the chassis, title rail, controls, document, machines, bars, status rail and folded strip.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::professional;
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

/// One Professional badge on an empty plate, drawn at one text size, colour
/// mode and cadence.
struct Plate {
    /// The handoff clip box, when a travel is cutting the plate.
    clip: Option<Rect>,
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Professional varies its signal bars only on the expanded plate.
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

/// Draws one Professional plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate painted.
fn draw_professional(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    draw_professional_clip(cx, identity, density, text_size, color_mode, animates, None)
}

/// Draws one Professional plate cut by an explicit handoff `clip`, for the
/// travel anchoring test.
fn draw_professional_clip(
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

/// Fixture 01's Professional identity: R = 0, F = 2, C = 0, E = 2, D = 3364263505.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(professional::TREATMENT).unwrap())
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
        .debug_bounds("identity-professional")
        .expect("the expanded plate draws its window canvas");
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
        cx.debug_bounds("identity-professional-tab").is_none(),
        "the expanded plate never draws the folded strip"
    );
    assert!(
        cx.debug_bounds("identity-professional-icon").is_none(),
        "the expanded plate draws its icon in the window canvas"
    );
}

/// The expanded words: the project and ordinal on the title rail, the oversized
/// host on the white document and the project and ordinal in the status rail.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let title_top = rect.top + professional::TITLE_TOP + professional::TITLE_PAD;
    let title_size = professional::project_size(TEXT_SIZE);
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        f32::from(project.left()) >= rect.left + professional::TEXT_LEAD - 0.5,
        "the project starts on the title rail's lead: {project:?}"
    );
    assert!(
        f32::from(project.right())
            <= rect.left + professional::TEXT_LEAD + professional::TITLE_MAX_WIDTH + 0.5,
        "the project crossed the title column: {project:?}"
    );
    assert!(project.top() >= px(title_top - 0.5));
    assert!(project.bottom() <= px(title_top + title_size + 0.5));
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate draws its ordinal on the title rail");
    assert!(
        f32::from(ordinal.left()) >= f32::from(project.right()) - 0.5,
        "the ordinal stands after the project and its separator: {ordinal:?}"
    );
    assert!(
        f32::from(ordinal.right())
            <= rect.left + professional::TEXT_LEAD + professional::TITLE_MAX_WIDTH + 0.5,
        "the ordinal crossed the title column: {ordinal:?}"
    );
    assert!(ordinal.top() >= px(title_top - 0.5));
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its host line");
    assert!(
        close(host.left(), rect.left + professional::HOST_LEAD),
        "the host starts at x = 23: {host:?}"
    );
    assert!(
        host.top() >= px(rect.top + professional::document_top(TEXT_SIZE)),
        "the host is inside the white document"
    );
    assert!(host.bottom() <= px(rect.bottom - professional::BOTTOM_MARGIN));
    let status_project = cx
        .debug_bounds("identity-status-project")
        .expect("the status rail prints the project");
    assert!(
        close(
            status_project.left(),
            rect.left + professional::STATUS_LEADS[1]
        ),
        "the status project starts at x = 122: {status_project:?}"
    );
    assert!(
        f32::from(status_project.right())
            <= rect.left + professional::STATUS_LEADS[1] + professional::STATUS_ROOM + 0.5,
        "the status project crossed its box: {status_project:?}"
    );
    assert!(
        status_project.top()
            >= px(rect.top + professional::rail_top(TEXT_SIZE) + professional::RAIL_PAD - 0.5)
    );
    let status_ordinal = cx
        .debug_bounds("identity-status-ordinal")
        .expect("the status rail prints the ordinal");
    assert!(
        close(
            status_ordinal.left(),
            rect.left + professional::STATUS_LEADS[2]
        ),
        "the status ordinal starts at x = 289: {status_ordinal:?}"
    );
    assert!(status_ordinal.bottom() <= px(rect.bottom - professional::BOTTOM_MARGIN));
    assert!(
        cx.debug_bounds(selector(Role::Code)).is_none(),
        "the expanded plate prints no extra code beside the ordinal"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

#[gpui::test]
fn professional_draws_the_plate_its_chassis_rail_document_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_professional(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 373.);
    assert_eq!(placed.rect.height(), 111.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 2, C = 0, E = 2, D = 3364263505.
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
        (0, 2, 0, 2, 3_364_263_505)
    );
    assert_eq!(professional::icon_class(inputs.cut), 0);
    assert_eq!(professional::icon_object(inputs.form), 2);
    // The plate paints the frame's solid quads and its graduated title rail;
    // the native frame cost stays owed on #1384.
    let theme = crate::config::Theme::default();
    let reading = super::professional::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = professional::hue(Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground) >= 1,
        "the chassis is painted"
    );
    assert!(
        counted(&quads, 0xFFFFFF) >= 1,
        "the host's document is white"
    );
    assert!(
        counted(
            &quads,
            professional::outline_ink(reading, ColorMode::Full, hue)
        ) >= 1,
        "the held outline paints the controls and the status bevels"
    );
    assert!(
        counted(
            &quads,
            professional::bar_ink(false, reading, ColorMode::Full, hue)
        ) >= 1,
        "the rest frame paints the unlit signal bars"
    );
    assert!(
        counted(
            &quads,
            professional::bar_ink(true, reading, ColorMode::Full, hue)
        ) >= 1,
        "the rest frame lights bars 0 through 3"
    );
    assert!(
        counted(
            &quads,
            professional::paint_ink(professional::NAV, reading, ColorMode::Full, hue)
        ) >= 1,
        "the nav strip takes its dye-tinted enamel"
    );
    assert!(
        gradients_in(cx, placed.rect) >= 1,
        "the graduated title rail is painted as a gradient"
    );
    let count = professional::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= professional::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen window asks for no frame");
    assert_professional_empty_slot(cx);
}

#[gpui::test]
fn professional_draws_the_folded_tab_with_its_well_and_title(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_professional(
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
        .expect("the folded tab draws its icon well");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(
        mark.left(),
        placed.rect.left + professional::TAB.inset
    ));
    let icon = cx
        .debug_bounds("identity-professional-icon")
        .expect("the folded tab draws its mini icon");
    assert!(close(icon.left(), f32::from(mark.left())));
    assert!(close(icon.top(), f32::from(mark.top())));
    assert!(close(icon.size.width, f32::from(mark.size.width)));
    assert!(close(icon.size.height, f32::from(mark.size.height)));
    let strip = cx
        .debug_bounds("identity-professional-tab")
        .expect("the folded tab draws its strip");
    assert!(close(strip.left(), placed.rect.left + 1.));
    assert!(close(strip.top(), placed.rect.top + 1.));
    assert!(close(strip.size.width, placed.rect.width() - 2.));
    assert!(close(strip.size.height, placed.rect.height() - 2.));
    assert!(
        cx.debug_bounds("identity-professional").is_none(),
        "the folded tab never draws the expanded window"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
    // The shared line sits centred between the icon box and the reserved
    // control bevel, inside the title column.
    let (_, title_w) = professional::tab_title_box(placed.rect.width());
    assert!(title_w <= professional::TAB_TITLE_MAX + 0.5);
    let icon_right = placed.rect.left + professional::TAB.inset + professional::TAB.mark;
    let control_left =
        placed.rect.right - professional::TAB.inset - professional::TAB_CONTROL_OUTER;
    for role in [Role::Host, Role::Ordinal, Role::Code] {
        let drawn = cx
            .debug_bounds(selector(role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(role)));
        assert!(
            f32::from(drawn.left()) >= icon_right + 1.,
            "{role:?} crossed the icon box: {drawn:?}"
        );
        assert!(
            f32::from(drawn.right()) <= control_left - 1.,
            "{role:?} crossed the control bevel: {drawn:?}"
        );
        assert!(drawn.top() >= px(placed.rect.top));
        assert!(drawn.bottom() <= px(placed.rect.bottom));
    }
    assert!(
        cx.debug_bounds("identity-initials").is_none(),
        "the tight title column elides the initials before the host"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
    let count = professional::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert!(count <= professional::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn professional_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_professional(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-professional")
            .unwrap_or_else(|| panic!("{mode:?}: no window canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(373.));
        assert_eq!(plate.size.height, px(111.));
        assert_eq!(placed.mask, professional::art_box(placed.rect));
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
    // canvas, project line, host line and ordinal, and the reduced-motion frame
    // has every word inside the plate: only the signal bars move, and they stand
    // at the rest frame when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_professional(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-professional")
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
    assert_eq!(professional::clock(false, Density::Expanded), 0.);
    assert_eq!(professional::clock(true, Density::Tab), 0.);
    assert!(
        professional::bar_lit(3, 0.) && !professional::bar_lit(4, 0.),
        "the paused plate stands at the rest frame"
    );
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no chassis, machine, bar or status bevel is drawn.
fn assert_professional_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(professional::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_professional(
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
        "the ordinal stays on the title rail"
    );
    assert!(
        cx.debug_bounds("identity-status-project").is_some(),
        "the status rail keeps the project"
    );
    assert!(
        cx.debug_bounds("identity-professional").is_none(),
        "no accepted slot draws no window"
    );
    assert!(cx.debug_bounds("identity-professional-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 373.);
    assert_eq!(placed.rect.height(), 111.);
    // The folded tab also keeps its words and its art box without its strip.
    let (cx, tab, tab_plate) = draw_professional(
        cx,
        identity,
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(tab_plate, &tab);
    assert!(cx.debug_bounds("identity-professional-icon").is_none());
    assert!(cx.debug_bounds("identity-professional-tab").is_none());
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
}

/// At 200% text the grown plate keeps a wide CJK heading, the host line and the
/// status rail's words inside it, with the title rail, the document and the
/// rail growing (AX-02).
#[gpui::test]
fn professional_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(professional::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_professional(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 373.);
    let expected = professional::plate_height(big);
    assert!(placed.rect.height() > professional::PLATE_HEIGHT);
    assert!(
        (placed.rect.height() - expected).abs() < 0.01,
        "the grown plate {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, professional::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::Professional, big),
        placed.rect.height()
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    // The measure step elided the heading into the status rail's 157-unit room
    // and the grown plate shapes the fitted string inside the title column.
    let fitted = placed
        .display
        .project
        .clone()
        .expect("the grown plate keeps its project line");
    let title_size = professional::project_size(big);
    let measured = cx.update(|window, _| {
        let config = crate::config::Config::default();
        shaped(window, &config, Role::Project, &fitted, title_size)
    });
    assert!(
        measured <= professional::STATUS_ROOM + 1.,
        "the fitted heading {fitted:?} shaped to {measured} past the status rail's 157-unit room"
    );
    let title_left = placed.rect.left + professional::TEXT_LEAD;
    let title_right = title_left + professional::TITLE_MAX_WIDTH;
    assert!(
        f32::from(project.left()) >= title_left - 1.
            && f32::from(project.right()) <= title_right + 1.,
        "the CJK heading crossed the title column: {project:?}"
    );
    let title_top = placed.rect.top + professional::TITLE_TOP + professional::TITLE_PAD;
    assert!(project.top() >= px(title_top - 0.5));
    assert!(project.bottom() <= px(title_top + title_size + 0.5));
    // Every part of the document and the status rail stays inside the grown
    // plate.
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the grown plate draws its host");
    assert!(host.left() >= px(placed.rect.left) && host.right() <= px(placed.rect.right));
    assert!(host.top() >= px(placed.rect.top + professional::document_top(big)));
    assert!(
        host.bottom() <= px(placed.rect.top + professional::rail_top(big)),
        "the host stays inside the document"
    );
    assert!(
        f32::from(host.size.height) >= professional::host_size(big) - 0.5,
        "the host is shorter than the Atlas scale: {:?}",
        host.size.height
    );
    for (name, drawn) in [
        (
            "status project",
            cx.debug_bounds("identity-status-project")
                .expect("the status rail prints the project"),
        ),
        (
            "status ordinal",
            cx.debug_bounds("identity-status-ordinal")
                .expect("the status rail prints the ordinal"),
        ),
    ] {
        assert!(
            drawn.top() >= px(placed.rect.top + professional::rail_top(big)),
            "{name} sits inside the status rail"
        );
        assert!(
            drawn.bottom() <= px(placed.rect.bottom - professional::BOTTOM_MARGIN + 0.5),
            "{name} stays inside the grown plate: {drawn:?}"
        );
    }
    // The canvas covers the grown plate and the title rail's controls stay at
    // the top of the grown window.
    let canvas = cx
        .debug_bounds("identity-professional")
        .expect("the grown plate draws its window canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// During the reveal/fold travel the handoff cuts the badge to the moving clip
/// box; the art, words and folded strip stay anchored to the destination plate
/// rect instead of sliding and reflowing with the clip (MT-01).
#[gpui::test]
fn professional_anchors_art_and_words_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_professional(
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
        .debug_bounds("identity-professional")
        .expect("art canvas drawn");
    let clip = Rect {
        left: placed.rect.left + 70.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, badge) = draw_professional_clip(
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
            cx.debug_bounds("identity-professional")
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

/// The folded tab's strip and icon well stay anchored to the destination plate
/// while the handoff cuts the badge.
#[gpui::test]
fn professional_tab_stays_anchored_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_professional(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    let strip = cx
        .debug_bounds("identity-professional-tab")
        .expect("tab strip drawn");
    let icon = cx.debug_bounds("identity-mark").expect("tab icon drawn");
    let clip = Rect {
        left: placed.rect.left + 20.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, _) = draw_professional_clip(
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
        .debug_bounds("identity-professional-tab")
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
