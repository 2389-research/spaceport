// ABOUTME: Pins One Bit's painter through the real GPUI window: the dotted shadow, hatch, pixel project, object, watch, words and folded strip.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::selector;
use crate::identity::onebit;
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

/// The body size One Bit's words are shaped at in the window: the Atlas's 14 px
/// basic line.
const BODY: f32 = 14.;

/// One One Bit badge on an empty plate, drawn at one text size, colour mode and
/// cadence.
struct Plate {
    /// The handoff clip box, when a travel is cutting the plate.
    clip: Option<Rect>,
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02): One
    /// Bit steps its watch hand only on the expanded plate.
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

/// Draws one One Bit plate at `density`, `text_size`, `color_mode` and
/// `animates`.
fn draw_onebit(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    draw_onebit_clip(cx, identity, density, text_size, color_mode, animates, None)
}

/// Draws one One Bit plate in a pane only `width` wide, for the squeezed folded
/// tab.
fn draw_onebit_narrow(
    cx: &mut TestAppContext,
    identity: state::Commit,
    width: f32,
) -> (&mut VisualTestContext, measure::Placement) {
    let (view, cx) = cx.add_window_view(move |window, _| {
        let config = crate::config::Config::default();
        let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
        let placement = place(
            &identity,
            &Inputs {
                advance: &run,
                obstacles: &[],
                rtl: false,
                start: Density::Tab,
                text_size: BODY,
                usable: Rect::new(0., 0., width, 720.),
            },
        )
        .unwrap();
        Plate {
            clip: None,
            animates: false,
            color_mode: ColorMode::Full,
            placement,
            text_size: BODY,
        }
    });
    cx.simulate_resize(size(px(1200.), px(720.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |plate, _| plate.placement.clone());
    (cx, placed)
}

/// Draws one One Bit plate cut by an explicit handoff `clip`, for the travel
/// anchoring test.
fn draw_onebit_clip(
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

/// Fixture 01's One Bit identity: R = 0, F = 2, C = 0, E = 2, D = 4050767123.
fn identity() -> state::Commit {
    commit(FIRST, "Ports", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(onebit::TREATMENT).unwrap())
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

/// One quad's identity for [`painted_in`]'s tally.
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

/// Whether `quad` paints `colour` (within two steps of an 8-bit channel).
fn paints(quad: &Painted, colour: u32) -> bool {
    let target = rgb(colour);
    let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
    near(quad.solid.r, target.r) && near(quad.solid.g, target.g) && near(quad.solid.b, target.b)
}

/// How many of `quads` paint `colour`.
fn counted(quads: &[Painted], colour: u32) -> usize {
    quads.iter().filter(|quad| paints(quad, colour)).count()
}

/// The expanded plate's canvas covers the measured mask and the folded
/// selectors are absent.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-onebit")
        .expect("the expanded plate draws its plate canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the plate draws its art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-onebit-tab").is_none(),
        "the expanded plate never draws the folded strip"
    );
    assert!(
        cx.debug_bounds("identity-onebit-icon").is_none(),
        "the expanded plate draws its object in the plate canvas"
    );
}

/// The expanded words: the pixel project in the clearing, the oversized host
/// at its Atlas lead and the tag beside the watch.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project");
    let (left, top, width, height) = onebit::project_box("Ports", BODY);
    assert!(close(project.left(), rect.left + left));
    assert!(close(project.top(), rect.top + top));
    assert!(close(project.size.width, width));
    assert!(close(project.size.height, height));
    assert_eq!(placed.display.line[0].role, Role::Host);
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its host");
    let (left, top, width, height) = onebit::host_box(BODY);
    assert!(close(host.left(), rect.left + left));
    assert!(close(host.top(), rect.top + top));
    assert!(
        close(host.size.height, height),
        "the host is not shaped at the Atlas scale: {host:?}"
    );
    assert!(
        f32::from(host.right()) <= rect.left + left + width + 0.5,
        "the host overruns its 139-unit room: {host:?}"
    );
    assert!(
        f32::from(host.right()) <= rect.left + onebit::TAG_LEAD + 0.5,
        "the host reaches the tag: {host:?}"
    );
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate draws its tag");
    let (left, top, width, height) = onebit::tag_box(BODY);
    assert!(close(ordinal.left(), rect.left + left));
    assert!(close(ordinal.top(), rect.top + top));
    assert!(close(ordinal.size.width, width));
    assert!(close(ordinal.size.height, height));
    assert!(
        f32::from(ordinal.right()) <= rect.left + onebit::TAG_LEAD + onebit::TAG_MAX_WIDTH + 0.5,
        "the tag reaches the watch: {ordinal:?}"
    );
    assert!(
        cx.debug_bounds(selector(Role::Code)).is_none(),
        "the expanded plate prints no extra code beside the ordinal"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

#[gpui::test]
fn onebit_draws_the_plate_its_shadow_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_onebit(
        cx,
        identity(),
        Density::Expanded,
        BODY,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 327.);
    assert_eq!(placed.rect.height(), 96.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 2, C = 0, E = 2, D = 4050767123.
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
        (0, 2, 0, 2, 4_050_767_123)
    );
    // The plate paints the dyed white paper, the held dark ink, the black edge
    // and the object's white fill; it paints no gradient.
    let theme = crate::config::Theme::default();
    let reading = onebit::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = onebit::hue(Tint::Theme, &theme);
    let paper = reading.ground;
    let word = onebit::word_ink(reading, ColorMode::Full, hue);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, paper) >= 1,
        "the white plate and clearing are painted"
    );
    assert!(
        counted(&quads, word) >= 1,
        "the dark ink of the dots, arrows and hand is painted"
    );
    assert!(
        counted(&quads, 0x0000_0000) >= 1,
        "the 2 px edge, hatch, rule and dial ring take the black"
    );
    let count = onebit::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= onebit::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen window asks for no frame");
    assert_onebit_empty_slot(cx);
}

#[gpui::test]
fn onebit_draws_the_folded_tab_with_the_title_well_and_object(cx: &mut TestAppContext) {
    let (cx, placed, plate) =
        draw_onebit(cx, identity(), Density::Tab, BODY, ColorMode::Full, false);
    check_plate(plate, &placed);
    let inputs = placed
        .display
        .commit
        .art
        .inputs
        .expect("fixture 01 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (2, 0));
    // The 32 px Atlas strip: the shared measure's body line leaves the tab at
    // its own height.
    assert!((placed.rect.height() - 32.).abs() < 0.01);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its title well");
    assert!(close(mark.left(), placed.rect.left + onebit::TAB.inset));
    assert!(close(mark.top(), placed.rect.top + onebit::TAB_MARK_TOP));
    assert!(close(mark.size.width, onebit::TAB.mark));
    assert!(close(mark.size.height, onebit::TAB_MARK_HEIGHT));
    assert_eq!(
        onebit::tab_box(placed.rect, onebit::TAB),
        placed.mask,
        "the art box is the title well the measure step returned"
    );
    let icon = cx
        .debug_bounds("identity-onebit-icon")
        .expect("the folded tab draws its object");
    assert!(close(icon.left(), f32::from(mark.left())));
    assert!(close(icon.top(), f32::from(mark.top())));
    assert!(close(icon.size.width, f32::from(mark.size.width)));
    assert!(close(icon.size.height, f32::from(mark.size.height)));
    // The object sits on its well's centre: bevel-local y = 10 at `rect.top +
    // 3` is window y = 13, the Atlas mini's `computer(4, 3, .84, true)` centre
    // about the well at (3, 3).
    let (_, centre_y) = onebit::tab_object_centre(placed.rect.height());
    let object_y = f32::from(icon.top()) + centre_y;
    assert!(
        close(px(object_y), placed.rect.top + 13.),
        "the object sits off its well's centre: {object_y}"
    );
    let strip = cx
        .debug_bounds("identity-onebit-tab")
        .expect("the folded tab draws its strip");
    assert!(close(strip.left(), placed.rect.left + 1.));
    assert!(close(strip.top(), placed.rect.top + 1.));
    assert!(close(strip.size.width, placed.rect.width() - 2.));
    assert!(close(strip.size.height, placed.rect.height() - 2.));
    assert!(
        cx.debug_bounds("identity-onebit").is_none(),
        "the folded tab never draws the expanded canvas"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
    let count = onebit::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert!(count <= onebit::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn onebit_draws_the_folded_line_inside_its_column(cx: &mut TestAppContext) {
    let (cx, placed, plate) =
        draw_onebit(cx, identity(), Density::Tab, BODY, ColorMode::Full, false);
    check_plate(plate, &placed);
    let (line_x, line_w) = onebit::tab_column_box(placed.rect.width());
    assert!(line_w > 0.);
    let right = placed.rect.left + line_x + line_w;
    assert!(
        right <= placed.rect.right - onebit::TAB.inset - onebit::TAB_TRAIL + 1.5,
        "the line column runs into the dotted shadow band"
    );
    for part in &placed.display.line {
        let drawn = cx
            .debug_bounds(selector(part.role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(part.role)));
        assert!(
            f32::from(drawn.left()) >= placed.rect.left + onebit::TAB_TITLE_LEAD - 0.5,
            "{:?} crossed the title well: {drawn:?}",
            part.role
        );
        assert!(
            f32::from(drawn.right()) <= right + 1.5,
            "{:?} crossed the title column: {drawn:?}",
            part.role
        );
        assert!(drawn.top() >= px(placed.rect.top));
        assert!(drawn.bottom() <= px(placed.rect.bottom));
    }
}

/// A pane that squeezes the folded tab narrower than its preferred 148 px still
/// draws the strip, the title well and the shared line in the column the
/// painter draws.
#[gpui::test]
fn a_squeezed_folded_tab_keeps_the_onebit_line_and_drops_the_dotted_band(cx: &mut TestAppContext) {
    let (cx, placed) = draw_onebit_narrow(cx, identity(), 130.);
    assert!(placed.rect.width() < onebit::TAB.width);
    assert!(placed.rect.width() >= onebit::TAB.narrowest);
    assert!(cx.debug_bounds("identity-onebit-tab").is_some());
    assert!(cx.debug_bounds("identity-onebit-icon").is_some());
    let (line_x, line_w) = onebit::tab_column_box(placed.rect.width());
    let right = placed.rect.left + line_x + line_w;
    assert!(line_w > 0.);
    for part in &placed.display.line {
        let drawn = cx
            .debug_bounds(selector(part.role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(part.role)));
        assert!(
            f32::from(drawn.left()) >= placed.rect.left + onebit::TAB_TITLE_LEAD - 0.5,
            "{:?} crossed the title well: {drawn:?}",
            part.role
        );
        assert!(
            f32::from(drawn.right()) <= right + 1.5,
            "{:?} crossed the title column: {drawn:?}",
            part.role
        );
    }
}

/// At 200% text the shared measure grows the folded tab to 48 px; the title
/// well grows downward and the object centres on the grown well (AX-02).
#[gpui::test]
fn onebit_grows_its_folded_tab_art_with_the_body_line(cx: &mut TestAppContext) {
    let big = BODY * 2.;
    let (cx, placed, plate) =
        draw_onebit(cx, identity(), Density::Tab, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    let grown = onebit::TAB
        .height
        .max(big * 20. / 14. + 2. * onebit::TAB.inset);
    assert!((placed.rect.height() - grown).abs() < 0.01);
    assert!(placed.rect.height() > onebit::TAB.height);
    assert_eq!(placed.mask, onebit::tab_box(placed.rect, onebit::TAB));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the grown tab draws its title well");
    assert!(close(mark.size.width, 23.));
    assert!(close(mark.size.height, onebit::tab_well_height(grown)));
    assert!(close(mark.top(), placed.rect.top + onebit::TAB_MARK_TOP));
    assert!(close(mark.left(), placed.rect.left + onebit::TAB.inset));
    let icon = cx
        .debug_bounds("identity-onebit-icon")
        .expect("the grown tab draws its object");
    assert!(close(icon.size.height, onebit::tab_well_height(grown)));
    let mut drawn_parts = 0;
    for part in &placed.display.line {
        let drawn = cx
            .debug_bounds(selector(part.role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(part.role)));
        drawn_parts += 1;
        assert!(
            drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom),
            "{:?} leaves the grown tab {drawn:?} of {:?}",
            part.role,
            placed.rect
        );
        assert!(
            f32::from(drawn.right()) <= placed.rect.left + placed.rect.width() + 1.5,
            "{:?} crossed the tab: {drawn:?}",
            part.role
        );
    }
    assert!(drawn_parts >= 2, "the grown tab still draws its line");
    assert_eq!(drawn_parts, placed.display.line.len());
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the grown tab asks for no frame");
}

#[gpui::test]
fn onebit_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) = draw_onebit(cx, identity(), Density::Expanded, BODY, mode, false);
        let canvas = cx
            .debug_bounds("identity-onebit")
            .unwrap_or_else(|| panic!("{mode:?}: no plate canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(327.));
        assert_eq!(plate.size.height, px(96.));
        assert_eq!(placed.mask, onebit::art_box(placed.rect));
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
fn the_reduced_motion_onebit_frame_reads_the_same_words_as_a_running_one(cx: &mut TestAppContext) {
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_onebit(
            cx,
            identity(),
            Density::Expanded,
            BODY,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-onebit")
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
            "animates={animates}: the host and tag are drawn"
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
    assert_eq!(onebit::clock(false, Density::Expanded), 0.);
    assert_eq!(onebit::clock(true, Density::Tab), 0.);
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no dotted shadow, hatch, object, watch or strip is
/// drawn.
fn assert_onebit_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(onebit::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_onebit(
        cx,
        identity.clone(),
        Density::Expanded,
        BODY,
        ColorMode::Full,
        false,
    );
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
    assert!(
        cx.debug_bounds(selector(Role::Ordinal)).is_some(),
        "the tag stays"
    );
    assert!(
        cx.debug_bounds("identity-onebit").is_none(),
        "no accepted slot draws no dotted shadow, hatch or object"
    );
    assert!(cx.debug_bounds("identity-onebit-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 327.);
    assert_eq!(placed.rect.height(), 96.);
    // The folded tab also keeps its words and its art box without its strip.
    let (cx, tab, tab_plate) =
        draw_onebit(cx, identity, Density::Tab, BODY, ColorMode::Full, false);
    check_plate(tab_plate, &tab);
    assert!(cx.debug_bounds("identity-onebit-icon").is_none());
    assert!(cx.debug_bounds("identity-onebit-tab").is_none());
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
}

/// At 200% of the interface text (24 px) the grown plate keeps a wide CJK
/// project, the host and the wide tag inside it (AX-02).
#[gpui::test]
fn onebit_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
    cx: &mut TestAppContext,
) {
    let big = 12. * 2.;
    let identity = commit(
        FIRST,
        &"端末のアイデンティティを書き直す".repeat(2),
        "a-very-long-host-name-for-the-header-path",
        Some(123_456),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(onebit::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_onebit(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 327.);
    let expected = onebit::plate_height(big);
    assert!(placed.rect.height() > onebit::PLATE_HEIGHT);
    assert!(
        (placed.rect.height() - expected).abs() < 0.01,
        "the grown plate {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, onebit::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::OneBit, big),
        placed.rect.height()
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project");
    let (left, top, width, height) = onebit::project_fallback_box(big);
    assert!(close(project.left(), placed.rect.left + left));
    assert!(close(project.top(), placed.rect.top + top));
    assert!(close(project.size.width, width));
    assert!(close(project.size.height, height));
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the grown plate draws its host");
    let (left, top, width, height) = onebit::host_box(big);
    assert!(close(host.left(), placed.rect.left + left));
    assert!(close(host.top(), placed.rect.top + top));
    assert!(close(host.size.height, height));
    assert!(
        f32::from(host.right()) <= placed.rect.left + left + width + 0.5,
        "the host overruns its 139-unit room: {host:?}"
    );
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the grown plate draws its wide tag");
    let (left, top, width, height) = onebit::tag_box(big);
    assert!(close(ordinal.left(), placed.rect.left + left));
    assert!(close(ordinal.top(), placed.rect.top + top));
    assert!(close(ordinal.size.width, width));
    assert!(close(ordinal.size.height, height));
    let canvas = cx
        .debug_bounds("identity-onebit")
        .expect("the grown plate draws its plate canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// During the reveal/fold travel the handoff cuts the badge to the moving clip
/// box; the canvas, object and words stay anchored to the destination plate
/// rect instead of sliding and reflowing with the clip (MT-01).
#[gpui::test]
fn onebit_anchors_art_and_words_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_onebit(
        cx,
        identity(),
        Density::Expanded,
        BODY,
        ColorMode::Full,
        true,
    );
    let project = cx.debug_bounds("identity-project").expect("project drawn");
    let host = cx.debug_bounds(selector(Role::Host)).expect("host drawn");
    let ordinal = cx.debug_bounds(selector(Role::Ordinal)).expect("tag drawn");
    let canvas = cx.debug_bounds("identity-onebit").expect("canvas drawn");
    let clip = Rect {
        left: placed.rect.left + 70.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, badge) = draw_onebit_clip(
        cx,
        identity(),
        Density::Expanded,
        BODY,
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
                .expect("tag drawn clipped"),
        ),
        (
            "canvas",
            canvas,
            cx.debug_bounds("identity-onebit")
                .expect("canvas drawn clipped"),
        ),
    ] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}

/// The folded tab's strip, title well and object stay anchored to the
/// destination plate while the handoff cuts the badge.
#[gpui::test]
fn onebit_tab_stays_anchored_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_onebit(cx, identity(), Density::Tab, BODY, ColorMode::Full, true);
    let strip = cx
        .debug_bounds("identity-onebit-tab")
        .expect("tab strip drawn");
    let icon = cx
        .debug_bounds("identity-onebit-icon")
        .expect("tab object drawn");
    let clip = Rect {
        left: placed.rect.left + 20.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, _) = draw_onebit_clip(
        cx,
        identity(),
        Density::Tab,
        BODY,
        ColorMode::Full,
        true,
        Some(clip),
    );
    assert_eq!(clipped.rect, placed.rect);
    let strip_after = cx
        .debug_bounds("identity-onebit-tab")
        .expect("tab strip drawn clipped");
    let icon_after = cx
        .debug_bounds("identity-onebit-icon")
        .expect("tab object drawn clipped");
    for (name, before, after) in [("strip", strip, strip_after), ("object", icon, icon_after)] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}
