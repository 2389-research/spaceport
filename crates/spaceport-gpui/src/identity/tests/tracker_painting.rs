// ABOUTME: Pins Tracker's painter through the real GPUI window: the dyed tab, depth squares, document, icon, meter, words and folded strip.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::tracker;
use crate::window::identity::shaped;
use display::{Density, Role, Style};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, Rgba, SharedString, TestAppContext, TextRun, VisualTestContext,
    Window, div, prelude::*, px, rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Tracker badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// The handoff clip box, when a travel is cutting the plate.
    clip: Option<Rect>,
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Tracker steps its three activity bars only on the expanded plate.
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

/// Draws one Tracker plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate painted.
fn draw_tracker(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    draw_tracker_clip(cx, identity, density, text_size, color_mode, animates, None)
}

/// Draws one Tracker plate cut by an explicit handoff `clip`, for the travel
/// anchoring test.
fn draw_tracker_clip(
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

/// Fixture 01's Tracker identity: R = 0, F = 3, C = 0, E = 3, D = 357207785.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(tracker::TREATMENT).unwrap())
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
        .debug_bounds("identity-tracker")
        .expect("the expanded plate draws its tab and document canvas");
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
        cx.debug_bounds("identity-tracker-tab").is_none(),
        "the expanded plate never draws the folded strip"
    );
    assert!(
        cx.debug_bounds("identity-tracker-icon").is_none(),
        "the expanded plate draws its icon in the document canvas"
    );
}

/// The expanded words: the host in the tab band, the project and ordinal on
/// the document at the Atlas origins.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let tab = tracker::tab_height(TEXT_SIZE);
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its host line");
    assert!(
        close(host.left(), rect.left + tracker::HOST_LEAD),
        "the host starts at x = 28: {host:?}"
    );
    assert!(
        host.top() >= px(rect.top),
        "the host is inside the tab band: {host:?}"
    );
    assert!(
        host.bottom() <= px(rect.top + tab),
        "the host stays inside the tab band: {host:?}"
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(project.left(), rect.left + tracker::TEXT_LEAD),
        "the project starts at x = 81: {project:?}"
    );
    assert!(
        f32::from(project.right())
            <= rect.left + tracker::TEXT_LEAD + tracker::PROJECT_MAX_WIDTH + 1.,
        "the project crossed its 165-unit column: {project:?}"
    );
    assert!(project.top() >= px(rect.top + tracker::DOCUMENT_TOP));
    assert!(project.bottom() <= px(rect.bottom - 5.));
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate draws its ordinal");
    assert!(
        close(ordinal.left(), rect.left + tracker::TAG_LEAD),
        "the ordinal starts at x = 258: {ordinal:?}"
    );
    assert!(
        f32::from(ordinal.right()) <= rect.left + tracker::TAG_LEAD + tracker::TAG_MAX_WIDTH + 1.,
        "the ordinal crossed the room before the meter: {ordinal:?}"
    );
    assert!(ordinal.top() >= px(rect.top + tracker::DOCUMENT_TOP));
    assert!(ordinal.bottom() <= px(rect.bottom - 5.));
    assert!(
        cx.debug_bounds(selector(Role::Code)).is_none(),
        "the expanded plate prints no extra code beside the ordinal"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

#[gpui::test]
fn tracker_draws_the_plate_its_tab_icon_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_tracker(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 326.);
    assert_eq!(placed.rect.height(), 100.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 3, C = 0, E = 3, D = 357207785.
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
        (0, 3, 0, 3, 357_207_785)
    );
    assert_eq!(tracker::icon_class(inputs.cut), 2, "the program class");
    assert_eq!(tracker::icon_object(inputs.form), 3, "the fourth object");
    // The plate paints the frame's solid quads, the tab's and the depth
    // square's gradients and the three activity bars; the native frame cost
    // stays owed on #1384.
    let theme = crate::config::Theme::default();
    let reading = super::tracker::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = tracker::hue(Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground) >= 1,
        "the document is painted"
    );
    assert!(
        counted(&quads, tracker::outline_ink(reading, ColorMode::Full, hue)) >= 1,
        "the held outline paints the tab's edge, the document's top edge and the gadget"
    );
    assert!(
        counted(
            &quads,
            tracker::bar_ink(true, reading, ColorMode::Full, hue)
        ) >= 1,
        "the rest frame lights the first activity bar"
    );
    assert!(
        counted(
            &quads,
            tracker::bar_ink(false, reading, ColorMode::Full, hue)
        ) >= 2,
        "the other two bars stand unlit"
    );
    assert!(
        counted(
            &quads,
            tracker::paint_ink(tracker::YELLOW, reading, ColorMode::Full, hue)
        ) >= 1,
        "the depth gadget takes its enameled yellow"
    );
    assert!(
        gradients_in(cx, placed.rect) >= 2,
        "the tab and the depth square are painted as gradients"
    );
    let count = tracker::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= tracker::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen window asks for no frame");
    assert_tracker_empty_slot(cx);
}

#[gpui::test]
fn tracker_draws_the_folded_tab_with_its_icon_and_title(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_tracker(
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
    assert_eq!((inputs.form, inputs.cut), (3, 0));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its art box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + tracker::TAB.inset));
    let icon = cx
        .debug_bounds("identity-tracker-icon")
        .expect("the folded tab draws its mini icon");
    assert!(close(icon.left(), f32::from(mark.left())));
    assert!(close(icon.top(), f32::from(mark.top())));
    assert!(close(icon.size.width, f32::from(mark.size.width)));
    assert!(close(icon.size.height, f32::from(mark.size.height)));
    let strip = cx
        .debug_bounds("identity-tracker-tab")
        .expect("the folded tab draws its strip");
    assert!(close(strip.left(), placed.rect.left + 1.));
    assert!(close(strip.top(), placed.rect.top + 1.));
    assert!(close(strip.size.width, placed.rect.width() - 2.));
    assert!(close(strip.size.height, placed.rect.height() - 2.));
    assert!(
        cx.debug_bounds("identity-tracker").is_none(),
        "the folded tab never draws the expanded plate"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
    // The shared line sits in the title column between the art box and the
    // reserved trailing depth gadget.
    let (_, title_w) = tracker::tab_title_box(placed.rect.width());
    assert!(title_w <= tracker::TAB_TITLE_MAX + 0.5);
    let icon_right = placed.rect.left + tracker::TAB.inset + tracker::TAB.mark;
    let gadget_left = placed.rect.right - tracker::TAB_TRAIL;
    for role in [Role::Host, Role::Ordinal, Role::Code] {
        let drawn = cx
            .debug_bounds(selector(role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(role)));
        assert!(
            f32::from(drawn.left()) >= icon_right + 1.,
            "{role:?} crossed the art box: {drawn:?}"
        );
        assert!(
            f32::from(drawn.right()) <= gadget_left - 1.,
            "{role:?} crossed the depth gadget: {drawn:?}"
        );
        assert!(drawn.top() >= px(placed.rect.top));
        assert!(drawn.bottom() <= px(placed.rect.bottom));
    }
    assert!(cx.debug_bounds("identity-stub").is_none());
    let count = tracker::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert!(count <= tracker::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn tracker_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_tracker(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-tracker")
            .unwrap_or_else(|| panic!("{mode:?}: no tab and document canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(326.));
        assert_eq!(plate.size.height, px(100.));
        assert_eq!(placed.mask, tracker::art_box(placed.rect));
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
    // frame has every word inside the plate: only the three activity bars
    // step, and the rest frame lights the first one when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_tracker(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-tracker")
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
    assert_eq!(tracker::clock(false, Density::Expanded), 0.);
    assert_eq!(tracker::clock(true, Density::Tab), 0.);
    assert_eq!(tracker::lit_bar(0.), 0, "the paused plate lights bar one");
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no tab, document, icon or meter is drawn.
fn assert_tracker_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(tracker::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_tracker(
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
        "the ordinal stays on the document"
    );
    assert!(
        cx.debug_bounds("identity-tracker").is_none(),
        "no accepted slot draws no tab or document"
    );
    assert!(cx.debug_bounds("identity-tracker-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 326.);
    assert_eq!(placed.rect.height(), 100.);
    // The folded tab also keeps its words and its art box without its strip.
    let (cx, tab, tab_plate) = draw_tracker(
        cx,
        identity,
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(tab_plate, &tab);
    assert!(cx.debug_bounds("identity-tracker-icon").is_none());
    assert!(cx.debug_bounds("identity-tracker-tab").is_none());
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
}

/// At 200% text the grown plate keeps a wide CJK heading, the host line and
/// the ordinal inside it, with the tab band and the document growing (AX-02).
#[gpui::test]
fn tracker_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(tracker::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_tracker(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 326.);
    let expected = tracker::plate_height(big);
    assert!(placed.rect.height() > tracker::PLATE_HEIGHT);
    assert!(
        (placed.rect.height() - expected).abs() < 0.01,
        "the grown plate {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, tracker::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::Tracker, big),
        placed.rect.height()
    );
    let tab = tracker::tab_height(big);
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the grown plate draws its host line");
    assert!(host.top() >= px(placed.rect.top));
    assert!(host.bottom() <= px(placed.rect.top + tab));
    // The measure step elided the heading into the Atlas 165-unit project
    // column and the plate shapes the fitted string inside it.
    let fitted = placed
        .display
        .project
        .clone()
        .expect("the grown plate keeps its project line");
    let project_size = tracker::project_size(big);
    let measured = cx.update(|window, _| {
        let config = crate::config::Config::default();
        shaped(window, &config, Role::Project, &fitted, project_size)
    });
    assert!(
        measured <= tracker::PROJECT_MAX_WIDTH + 1.,
        "the fitted heading {fitted:?} shaped to {measured} past the 165-unit column"
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    let column_left = placed.rect.left + tracker::TEXT_LEAD;
    let column_right = column_left + tracker::PROJECT_MAX_WIDTH;
    assert!(
        f32::from(project.left()) >= column_left - 1.
            && f32::from(project.right()) <= column_right + 1.,
        "the CJK heading crossed the project column: {project:?}"
    );
    assert!(project.top() >= px(placed.rect.top + tracker::document_top(big)));
    // Every word of the document stays inside the raised sheet.
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the grown plate draws its ordinal");
    assert!(ordinal.left() >= px(placed.rect.left + tracker::TAG_LEAD));
    assert!(
        ordinal.right() <= px(placed.rect.left + tracker::TAG_LEAD + tracker::TAG_MAX_WIDTH + 1.),
        "the ordinal crossed the room before the meter: {ordinal:?}"
    );
    assert!(ordinal.top() >= px(placed.rect.top + tracker::document_top(big)));
    assert!(ordinal.bottom() <= px(placed.rect.bottom - 5.));
    // The canvas covers the grown plate.
    let canvas = cx
        .debug_bounds("identity-tracker")
        .expect("the grown plate draws its tab and document canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// The shaped line's width, ascent and descent in the window's own text system.
fn shapes(window: &Window, text: &str, size: f32) -> (f32, f32, f32) {
    let config = crate::config::Config::default();
    let font = crate::config::font_for(&config.terminal);
    let line = window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size),
        &[TextRun {
            len: text.len(),
            font,
            color: rgb(0xffffff).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }],
        None,
    );
    (
        line.width().as_f32(),
        line.ascent.as_f32(),
        line.descent.as_f32(),
    )
}

/// The ordinal is scaled to its 31-unit room before the motion bars with the
/// window's own shaping (AX-02).
#[gpui::test]
fn tracker_scales_a_wide_ordinal_into_the_room_before_the_meter(cx: &mut TestAppContext) {
    let (cx, _, _) = draw_tracker(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    let natural = tracker::ordinal_size(TEXT_SIZE * 2.);
    cx.update(|window, _| {
        for text in ["#1", "#20", "#12345"] {
            let (width, _ascent, _descent) = shapes(window, text, natural);
            let scale = tracker::ordinal_fit(width);
            assert!(scale > 0. && scale <= 1., "{text}: {scale}");
            let fitted = width * scale;
            assert!(
                fitted <= tracker::TAG_MAX_WIDTH + 0.6,
                "{text}: fitted width {fitted} past the {} room",
                tracker::TAG_MAX_WIDTH
            );
        }
    });
    assert_eq!(tracker::ordinal_fit(0.), 0.);
    assert_eq!(tracker::ordinal_fit(10.), 1.);
    assert!(
        (tracker::ordinal_fit(62.) - 0.5).abs() < 1e-6,
        "twice the room scales by half"
    );
}

/// During the reveal/fold travel the handoff cuts the badge to the moving clip
/// box; the art, words and folded strip stay anchored to the destination plate
/// rect instead of sliding and reflowing with the clip (MT-01).
#[gpui::test]
fn tracker_anchors_art_and_words_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_tracker(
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
        .debug_bounds("identity-tracker")
        .expect("art canvas drawn");
    let clip = Rect {
        left: placed.rect.left + 70.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, badge) = draw_tracker_clip(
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
            cx.debug_bounds("identity-tracker")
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

/// The folded tab's strip and art box stay anchored to the destination plate
/// while the handoff cuts the badge.
#[gpui::test]
fn tracker_tab_stays_anchored_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_tracker(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    let strip = cx
        .debug_bounds("identity-tracker-tab")
        .expect("tab strip drawn");
    let icon = cx.debug_bounds("identity-mark").expect("tab icon drawn");
    let clip = Rect {
        left: placed.rect.left + 20.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, _) = draw_tracker_clip(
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
        .debug_bounds("identity-tracker-tab")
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
