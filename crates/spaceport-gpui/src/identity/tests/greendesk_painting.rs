// ABOUTME: Pins Green Desk's painter through the real GPUI window: the window, hatch, gadgets, track, object, pixel words, drive light and folded strip.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::selector;
use crate::identity::greendesk;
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

/// The body size Green Desk's words are shaped at in the window: the Atlas
/// 2 × 2 pixel line, 14 px.
const BODY: f32 = 14.;

/// One Green Desk badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// The handoff clip box, when a travel is cutting the plate.
    clip: Option<Rect>,
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Green Desk steps its drive light only on the expanded plate.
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

/// Draws one Green Desk plate at `density`, `text_size`, `color_mode` and
/// `animates`.
fn draw_greendesk(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    draw_greendesk_clip(cx, identity, density, text_size, color_mode, animates, None)
}

/// Draws one Green Desk plate in a pane only `width` wide, for the squeezed
/// folded tab.
fn draw_greendesk_narrow(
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

/// Draws one Green Desk plate cut by an explicit handoff `clip`, for the
/// travel anchoring test.
fn draw_greendesk_clip(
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

/// Fixture 01's Green Desk identity: R = 0, F = 4, C = 0, E = 4,
/// D = 329878087.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(greendesk::TREATMENT).unwrap())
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
        .debug_bounds("identity-greendesk")
        .expect("the expanded plate draws its window canvas");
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
        cx.debug_bounds("identity-greendesk-tab").is_none(),
        "the expanded plate never draws the folded strip"
    );
    assert!(
        cx.debug_bounds("identity-greendesk-icon").is_none(),
        "the expanded plate draws its object in the window canvas"
    );
}

/// The expanded words: the centred pixel project, the oversized host and the
/// `DISK ` line.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project");
    assert!(close(project.left(), rect.left + 87.));
    assert!(close(project.top(), rect.top + greendesk::TITLE_TOP));
    assert!(close(project.size.width, 178.));
    assert!(close(project.size.height, 14.));
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its host line");
    assert!(close(host.left(), rect.left + greendesk::HOST_LEAD));
    assert!(close(host.top(), rect.top + greendesk::host_top(BODY)));
    assert!(close(host.size.width, 171.));
    assert!(close(host.size.height, 28.));
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate draws its DISK line");
    assert!(close(ordinal.left(), rect.left + greendesk::DISK_LEAD));
    assert!(close(ordinal.top(), rect.top + greendesk::disk_top(BODY)));
    assert!(
        f32::from(ordinal.right()) <= rect.left + greendesk::DIVIDER_LEFT,
        "the DISK line stays clear of the divider: {ordinal:?}"
    );
    assert!(
        cx.debug_bounds(selector(Role::Code)).is_none(),
        "the expanded plate prints no extra code beside the ordinal"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

#[gpui::test]
fn greendesk_draws_the_plate_its_window_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_greendesk(
        cx,
        identity(),
        Density::Expanded,
        BODY,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 361.);
    assert_eq!(placed.rect.height(), 108.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 4, C = 0, E = 4, D = 329878087.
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
        (0, 4, 0, 4, 329_878_087)
    );
    // The plate paints the desktop dye, the dyed white paper, the held dark ink
    // of the divider, drive light and words and the black of the hatch, edges
    // and title; it paints no gradient.
    let theme = crate::config::Theme::default();
    let reading = super::greendesk::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = greendesk::hue(Tint::Theme, &theme);
    let paper = reading.ground;
    let word = greendesk::word_ink(reading, ColorMode::Full, hue);
    let desk = greendesk::paint_ink(greendesk::DESK, reading, ColorMode::Full, hue);
    let quads = painted_in(cx, placed.rect);
    assert!(counted(&quads, desk) >= 1, "the desktop dye is painted");
    assert!(
        counted(&quads, paper) >= 1,
        "the dyed white file window is painted"
    );
    assert!(
        counted(&quads, word) >= 1,
        "the divider, drive light and words take the held dark ink"
    );
    assert!(
        counted(&quads, 0x0000_0000) >= 1,
        "the hatch, the edges and the title take the black"
    );
    let count = greendesk::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= greendesk::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen window asks for no frame");
    assert_greendesk_empty_slot(cx);
}

#[gpui::test]
fn greendesk_draws_the_folded_tab_with_the_object_box_and_gadget(cx: &mut TestAppContext) {
    let (cx, placed, plate) =
        draw_greendesk(cx, identity(), Density::Tab, BODY, ColorMode::Full, false);
    check_plate(plate, &placed);
    let inputs = placed
        .display
        .commit
        .art
        .inputs
        .expect("fixture 01 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (4, 0));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its object box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + greendesk::TAB.inset));
    // The shared measure grows the tab to 36 px for the 14 px body line, and
    // the object box centres on the actual height as Ready's and Border Load's
    // do: (36 − 26) / 2 = 5.
    assert!((placed.rect.height() - 36.).abs() < 0.01);
    assert!(close(mark.top(), placed.rect.top + 5.));
    assert_eq!(
        greendesk::tab_box(placed.rect, greendesk::TAB),
        placed.mask,
        "the art box is the centred object box the measure step returned"
    );
    let icon = cx
        .debug_bounds("identity-greendesk-icon")
        .expect("the folded tab draws its object");
    assert!(close(icon.left(), f32::from(mark.left())));
    assert!(close(icon.top(), f32::from(mark.top())));
    assert!(close(icon.size.width, f32::from(mark.size.width)));
    assert!(close(icon.size.height, f32::from(mark.size.height)));
    let strip = cx
        .debug_bounds("identity-greendesk-tab")
        .expect("the folded tab draws its strip");
    assert!(close(strip.left(), placed.rect.left + 1.));
    assert!(close(strip.top(), placed.rect.top + 1.));
    assert!(close(strip.size.width, placed.rect.width() - 2.));
    assert!(close(strip.size.height, placed.rect.height() - 2.));
    assert!(
        cx.debug_bounds("identity-greendesk").is_none(),
        "the folded tab never draws the expanded canvas"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
    let count = greendesk::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert!(count <= greendesk::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn greendesk_draws_the_folded_line_after_the_reserved_gadget(cx: &mut TestAppContext) {
    let (cx, placed, plate) =
        draw_greendesk(cx, identity(), Density::Tab, BODY, ColorMode::Full, false);
    check_plate(plate, &placed);
    let (gadget_x, _, gadget_w, _) =
        greendesk::tab_gadget_box(placed.rect.width(), placed.rect.height());
    let (line_x, line_w) = greendesk::tab_column_box(placed.rect.width());
    assert!(line_w > 0.);
    let gadget_left = placed.rect.left + gadget_x;
    let right = placed.rect.left + line_x + line_w;
    assert!(
        right <= gadget_left + 1.5,
        "the line column runs under the gadget"
    );
    assert!(
        right <= placed.rect.right - greendesk::TAB.inset + 1.5,
        "the line column runs past the trailing inset"
    );
    assert!(gadget_w > 0.);
    for part in &placed.display.line {
        let drawn = cx
            .debug_bounds(selector(part.role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(part.role)));
        assert!(
            f32::from(drawn.left()) >= placed.rect.left + greendesk::TAB_TITLE_LEAD - 0.5,
            "{:?} crossed the object box: {drawn:?}",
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

/// A pane that squeezes the folded tab narrower than its preferred 148 px
/// trims the trailing gadget first (PRD §73): the strip, object and shared line
/// still draw, and the gadget's rects are absent.
#[gpui::test]
fn a_squeezed_folded_tab_drops_the_greendesk_gadget_and_keeps_its_line(cx: &mut TestAppContext) {
    let (cx, placed) = draw_greendesk_narrow(cx, identity(), 130.);
    assert!(placed.rect.width() < greendesk::TAB.width);
    assert!(placed.rect.width() >= greendesk::TAB.narrowest);
    assert!(!greendesk::tab_keeps_gadget(placed.rect.width()));
    assert!(cx.debug_bounds("identity-greendesk-tab").is_some());
    assert!(cx.debug_bounds("identity-greendesk-icon").is_some());
    // The line takes the room the gadget would have held: its column runs past
    // the gadget's reserved left edge.
    let (gadget_x, ..) = greendesk::tab_gadget_box(placed.rect.width(), placed.rect.height());
    let gadget_left = placed.rect.left + gadget_x;
    let (line_x, line_w) = greendesk::tab_column_box(placed.rect.width());
    assert!(line_w > 0.);
    let right = placed.rect.left + line_x + line_w;
    assert!(
        right > gadget_left,
        "the squeezed tab gives the line the gadget's room: {right} <= {gadget_left}"
    );
    for part in &placed.display.line {
        let drawn = cx
            .debug_bounds(selector(part.role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(part.role)));
        assert!(
            f32::from(drawn.left()) >= placed.rect.left + greendesk::TAB_TITLE_LEAD - 0.5,
            "{:?} crossed the object box: {drawn:?}",
            part.role
        );
        assert!(
            f32::from(drawn.right()) <= right + 1.5,
            "{:?} crossed the title column: {drawn:?}",
            part.role
        );
    }
}

/// At 200% text the shared measure grows the folded tab to 56 px; the object
/// box, the trailing gadget and its inner edge centre on the grown height and
/// the clearing spans the inner band, so the 40 px shared line always stands on
/// pale paper (AX-02).
#[gpui::test]
fn greendesk_grows_its_folded_tab_art_with_the_body_line(cx: &mut TestAppContext) {
    let big = BODY * 2.;
    let (cx, placed, plate) =
        draw_greendesk(cx, identity(), Density::Tab, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.height(), 56.);
    assert!(placed.rect.height() > greendesk::TAB.height);
    // The object box centres on the 56 px tab: (56 − 26) / 2 = 15, and the
    // measure step's mask is that same box.
    assert_eq!(placed.mask, greendesk::tab_box(placed.rect, greendesk::TAB));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the grown tab draws its object box");
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.top(), placed.rect.top + 15.));
    assert!(close(mark.left(), placed.rect.left + greendesk::TAB.inset));
    let icon = cx
        .debug_bounds("identity-greendesk-icon")
        .expect("the grown tab draws its object");
    assert!(close(icon.top(), f32::from(mark.top())));
    assert!(close(icon.size.height, 26.));
    // The clearing spans the inner band from y = 3 to y = 53, which holds every
    // part of the shared line the painter centres on the 56 px tab.
    let (clear_left, clear_top, clear_width, clear_height) =
        greendesk::tab_clear_box(placed.rect.width(), placed.rect.height());
    assert!((clear_left - greendesk::TAB_TITLE_LEAD).abs() < 0.01);
    assert!((clear_top - greendesk::TAB_HATCH_TOP).abs() < 0.01);
    assert!((clear_height - 50.).abs() < 0.01);
    let clear_bottom = placed.rect.top + clear_top + clear_height;
    assert!(clear_bottom <= placed.rect.bottom - greendesk::TAB_HATCH_TOP + 0.01);
    let clear_right = placed.rect.left + clear_left + clear_width;
    let mut drawn_parts = 0;
    for part in &placed.display.line {
        let drawn = cx
            .debug_bounds(selector(part.role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(part.role)));
        drawn_parts += 1;
        assert!(
            f32::from(drawn.top()) >= placed.rect.top + clear_top - 0.5,
            "{:?} rose above the clearing: {drawn:?}",
            part.role
        );
        assert!(
            f32::from(drawn.bottom()) <= clear_bottom + 0.5,
            "{:?} fell below the clearing: {drawn:?}",
            part.role
        );
        assert!(
            f32::from(drawn.right()) <= clear_right + 1.5,
            "{:?} crossed the title column: {drawn:?}",
            part.role
        );
    }
    assert!(drawn_parts >= 2, "the grown tab still draws its line");
    // The trailing gadget and its inner edge centre on the grown height too.
    let strip = cx
        .debug_bounds("identity-greendesk-tab")
        .expect("the grown tab draws its strip");
    assert!(close(strip.size.height, placed.rect.height() - 2.));
    let (_, gadget_top, _, gadget_height) =
        greendesk::tab_gadget_box(placed.rect.width(), placed.rect.height());
    assert!((gadget_top - 14.).abs() < 0.01);
    assert!((gadget_height - 28.).abs() < 0.01);
    let shapes = greendesk::tab_shapes(placed.rect.width(), placed.rect.height());
    let black = greendesk::Tone::Raw(greendesk::BLACK);
    let rects: Vec<(f32, f32, f32, f32, greendesk::Tone)> = shapes
        .iter()
        .filter_map(|shape| match shape {
            greendesk::Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => Some((*x, *y, *width, *height, *ink)),
            _ => None,
        })
        .collect();
    let has = |want: (f32, f32, f32, f32, greendesk::Tone)| {
        rects.iter().any(|&(x, y, width, height, ink)| {
            (x - want.0).abs() < 0.01
                && (y - want.1).abs() < 0.01
                && (width - want.2).abs() < 0.01
                && (height - want.3).abs() < 0.01
                && ink == want.4
        })
    };
    let gadget_x = placed.rect.width() - greendesk::TAB.inset - greendesk::GADGET_WIDTH;
    assert!(has((
        gadget_x,
        14.,
        21.,
        28.,
        greendesk::Tone::Raw(greendesk::PAPER)
    )));
    // The inner edge takes the 8-unit drop below the gadget's top: 14 + 8 = 22.
    assert!(has((gadget_x + 5., 22., 11., 2., black)));
    assert!(has((gadget_x + 5., 22., 2., 11., black)));
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the grown tab asks for no frame");
}

#[gpui::test]
fn greendesk_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_greendesk(cx, identity(), Density::Expanded, BODY, mode, false);
        let canvas = cx
            .debug_bounds("identity-greendesk")
            .unwrap_or_else(|| panic!("{mode:?}: no window canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(361.));
        assert_eq!(plate.size.height, px(108.));
        assert_eq!(placed.mask, greendesk::art_box(placed.rect));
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
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_greendesk(
            cx,
            identity(),
            Density::Expanded,
            BODY,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-greendesk")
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
    assert_eq!(greendesk::clock(false, Density::Expanded), 0.);
    assert_eq!(greendesk::clock(true, Density::Tab), 0.);
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no window, hatch, gadget, track, object or light
/// is drawn.
fn assert_greendesk_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(greendesk::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_greendesk(
        cx,
        identity.clone(),
        Density::Expanded,
        BODY,
        ColorMode::Full,
        false,
    );
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(
        cx.debug_bounds("identity-ordinal").is_some(),
        "the DISK line stays"
    );
    assert!(
        cx.debug_bounds("identity-greendesk").is_none(),
        "no accepted slot draws no window or track"
    );
    assert!(cx.debug_bounds("identity-greendesk-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 361.);
    assert_eq!(placed.rect.height(), 108.);
    // The folded tab also keeps its words and its art box without its strip.
    let (cx, tab, tab_plate) =
        draw_greendesk(cx, identity, Density::Tab, BODY, ColorMode::Full, false);
    check_plate(tab_plate, &tab);
    assert!(cx.debug_bounds("identity-greendesk-icon").is_none());
    assert!(cx.debug_bounds("identity-greendesk-tab").is_none());
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
}

/// At 200% text the grown plate keeps a wide CJK project, the host line and the
/// `DISK ` line inside it, with the file window and desktop band growing in
/// height (AX-02).
#[gpui::test]
fn greendesk_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
    cx: &mut TestAppContext,
) {
    let big = BODY * 2.;
    let identity = commit(
        FIRST,
        &"端末のアイデンティティを書き直す".repeat(2),
        "tinyboi",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(greendesk::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_greendesk(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 361.);
    let expected = greendesk::plate_height(big);
    assert!(placed.rect.height() > greendesk::PLATE_HEIGHT);
    assert!(
        (placed.rect.height() - expected).abs() < 0.01,
        "the grown plate {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, greendesk::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::GreenDesk, big),
        placed.rect.height()
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project");
    let fitted = placed
        .display
        .project
        .clone()
        .expect("the grown plate keeps its project line");
    assert!(!greendesk::project_bitmap_supports(&fitted));
    let project_left = placed.rect.left + greendesk::TEXT_LEAD;
    let project_right = placed.rect.left + greendesk::TEXT_LEAD + greendesk::TITLE_COLUMN;
    assert!(
        f32::from(project.left()) >= project_left - 1.
            && f32::from(project.right()) <= project_right + 1.,
        "the CJK project crossed its column: {project:?}"
    );
    let project_top = placed.rect.top + greendesk::TITLE_TOP;
    assert!(project.top() >= px(project_top - 1.));
    assert!(project.bottom() <= px(project_top + greendesk::title_row_height(big) + 1.));
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the grown plate draws its host");
    assert!(host.left() >= px(placed.rect.left) && host.right() <= px(placed.rect.right));
    assert!(host.top() >= px(placed.rect.top + greendesk::host_top(big) - 1.));
    assert!(
        f32::from(host.size.height) >= greendesk::host_size(big) - 0.5,
        "the host is shorter than the Atlas scale: {:?}",
        host.size.height
    );
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the grown plate draws its DISK line");
    assert!(ordinal.left() >= px(placed.rect.left));
    assert!(ordinal.right() <= px(placed.rect.left + greendesk::DIVIDER_LEFT));
    let canvas = cx
        .debug_bounds("identity-greendesk")
        .expect("the grown plate draws its window canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// The `DISK ` line's pixel cells run out at 200% text for a long ordinal: the
/// line keeps its Atlas lead at x = 85 and draws in the configured mono face in
/// the 246-unit fallback box, never reaching the divider at x = 331.
#[gpui::test]
fn greendesk_falls_back_to_the_native_disk_line_for_a_wide_ordinal_at_two_hundred_percent_text(
    cx: &mut TestAppContext,
) {
    let big = BODY * 2.;
    let identity = commit(
        FIRST,
        "Sidebar rewrite",
        "tinyboi",
        Some(123_456),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(greendesk::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_greendesk(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    let ordinal = placed
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Ordinal)
        .expect("the wide ordinal is kept whole");
    assert_eq!(ordinal.text, "#123456");
    assert!(!greendesk::disk_line_bitmap_fits(&ordinal.text, big));
    let drawn = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the grown plate draws its DISK line");
    let (left, top, width, height) = greendesk::disk_line_fallback_box(big);
    assert!(close(drawn.left(), placed.rect.left + left));
    assert!(close(drawn.top(), placed.rect.top + top));
    assert!(
        close(drawn.size.width, width),
        "the native fallback fills its 246-unit room: {:?}",
        drawn.size.width
    );
    assert!(close(drawn.size.height, height));
    assert!(
        f32::from(drawn.right()) <= placed.rect.left + greendesk::DIVIDER_LEFT,
        "the fallback line reaches the divider: {drawn:?}"
    );
    // The host and project are still drawn beside it.
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
}

/// During the reveal/fold travel the handoff cuts the badge to the moving clip
/// box; the canvas, object, words and gadget stay anchored to the destination
/// plate rect instead of sliding and reflowing with the clip (MT-01).
#[gpui::test]
fn greendesk_anchors_art_and_words_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_greendesk(
        cx,
        identity(),
        Density::Expanded,
        BODY,
        ColorMode::Full,
        true,
    );
    let project = cx.debug_bounds("identity-project").expect("project drawn");
    let host = cx.debug_bounds(selector(Role::Host)).expect("host drawn");
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("ordinal drawn");
    let canvas = cx.debug_bounds("identity-greendesk").expect("canvas drawn");
    let clip = Rect {
        left: placed.rect.left + 70.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, badge) = draw_greendesk_clip(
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
                .expect("ordinal drawn clipped"),
        ),
        (
            "canvas",
            canvas,
            cx.debug_bounds("identity-greendesk")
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

/// The folded tab's strip, object box, gadget and object stay anchored to the
/// destination plate while the handoff cuts the badge.
#[gpui::test]
fn greendesk_tab_stays_anchored_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_greendesk(cx, identity(), Density::Tab, BODY, ColorMode::Full, true);
    let strip = cx
        .debug_bounds("identity-greendesk-tab")
        .expect("tab strip drawn");
    let icon = cx
        .debug_bounds("identity-greendesk-icon")
        .expect("tab object drawn");
    let clip = Rect {
        left: placed.rect.left + 20.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, _) = draw_greendesk_clip(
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
        .debug_bounds("identity-greendesk-tab")
        .expect("tab strip drawn clipped");
    let icon_after = cx
        .debug_bounds("identity-greendesk-icon")
        .expect("tab object drawn clipped");
    for (name, before, after) in [("strip", strip, strip_after), ("object", icon, icon_after)] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}
