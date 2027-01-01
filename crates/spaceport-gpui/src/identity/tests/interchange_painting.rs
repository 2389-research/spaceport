// ABOUTME: Pins Interchange's painter through the real GPUI window: the stopIcon, the route, the stops, the marker, the words and the folded sign.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::interchange;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, Rgba, SharedString, TestAppContext, TextRun, VisualTestContext,
    Window, div, prelude::*, px, rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Interchange badge on an empty plate, drawn at one text size, colour
/// mode and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Interchange moves its marker only on the expanded plate.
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
/// 200% text still sits inside LY-01's height and area ceilings.
const USABLE: Rect = Rect {
    bottom: 720.,
    left: 0.,
    right: 1200.,
    top: 0.,
};

/// Draws one Interchange plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_interchange(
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

/// Fixture 01's Interchange identity: R = 0, F = 4 (the north-east arrow at the
/// 74-unit detour), C = 0 (the disc housing, no paper ring), D = 2896630838.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(interchange::TREATMENT).unwrap())
}

/// Row 03's Interchange identity: R = 2, F = 1 (the right arrow at the 95-unit
/// detour) and C = 2 (the four-point burst).
fn burst_identity() -> state::Commit {
    commit(2, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(interchange::TREATMENT).unwrap())
}

/// Row 05's Interchange identity: R = 3, F = 3 (the left arrow at the 90-unit
/// detour) and C = 3 (the concentric housing), so the folded tab keeps its
/// paper ring.
fn ringed_identity() -> state::Commit {
    commit(4, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(interchange::TREATMENT).unwrap())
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

/// Every solid quad the window painted inside the logical rectangle `area`, as
/// its colour and its logical bounds, counted once each: GPUI tessellates a
/// quad with corner radii into its corners and body, which share one bounds, so
/// the same rectangle arrives several times.
fn painted_in(cx: &mut VisualTestContext, area: Rect) -> Vec<(u32, Rect)> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let mut seen: Vec<(u32, u32, u32, u32, u32)> = Vec::new();
        let mut found: Vec<(u32, Rect)> = Vec::new();
        for quad in window.painted_quads() {
            let Some(solid) = quad.background.as_solid().map(Rgba::from) else {
                continue;
            };
            let bounds = quad.bounds;
            let left = bounds.origin.x.0 / scale;
            let top = bounds.origin.y.0 / scale;
            let right = left + bounds.size.width.0 / scale;
            let bottom = top + bounds.size.height.0 / scale;
            if left < area.left - 1. || right > area.right + 1. {
                continue;
            }
            if top < area.top - 1. || bottom > area.bottom + 1. {
                continue;
            }
            let colour = ((solid.r * 255.).round() as u32) << 16
                | ((solid.g * 255.).round() as u32) << 8
                | (solid.b * 255.).round() as u32;
            let key = (
                colour,
                (left + top * 4096.).to_bits(),
                right.to_bits(),
                bottom.to_bits(),
                0,
            );
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            found.push((colour, Rect::new(left, top, right - left, bottom - top)));
        }
        found
    })
}

/// The union of the quads painted in `colour`, in logical pixels.
fn extent(quads: &[(u32, Rect)], colour: u32) -> Option<Rect> {
    let mut union: Option<Rect> = None;
    for &(painted, rect) in quads {
        if painted != colour {
            continue;
        }
        union = Some(match union {
            Some(held) => Rect {
                bottom: held.bottom.max(rect.bottom),
                left: held.left.min(rect.left),
                right: held.right.max(rect.right),
                top: held.top.min(rect.top),
            },
            None => rect,
        });
    }
    union
}

/// The expanded plate's own canvas covers the measured art box, and the
/// density's selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-interchange")
        .expect("the expanded plate draws its wayfinding canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the wayfinding art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-interchange-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The words stand at the Atlas's origins and baselines: the 41/14 host at
/// (85, 47), the mono row at (87, 67) and the ordinal by itself at (313, 54).
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project_size = interchange::PROJECT_SCALE * TEXT_SIZE;
    let host_size = interchange::host_size(TEXT_SIZE);
    let band_top = rect.bottom - interchange::ART_BAND;
    let host = cx
        .debug_bounds("identity-host")
        .expect("the expanded plate draws its oversized host");
    assert!(
        close(host.left(), rect.left + interchange::TEXT_LEAD),
        "the host starts at the Atlas's 85 px lead: {host:?}"
    );
    assert!(
        close(host.size.height, host_size),
        "the host is shaped at the Atlas's 41/14 size: {host:?}"
    );
    assert!(
        close(
            host.bottom(),
            band_top - project_size - interchange::EXPANDED.gap
        ),
        "the host stands above the mono row at {host:?}, against the band top {band_top}"
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(project.left(), rect.left + interchange::MONO_LEAD),
        "the mono row starts 2 px in from the host: {project:?}"
    );
    assert!(
        close(project.bottom(), band_top),
        "the mono row stands on the Atlas's y = 67: {project:?}"
    );
    assert!(
        close(project.size.height, project_size),
        "the mono row's 1.0 line box: {project:?}"
    );
    assert!(
        f32::from(project.right()) <= rect.right - interchange::TEXT_TRAIL + 0.5,
        "the project crossed the ordinal's box: {project:?}"
    );
    let code = cx
        .debug_bounds("identity-code")
        .expect("the mono row carries the pane's code");
    assert!(
        code.left() >= project.right(),
        "the code sits beside the project: {code:?} against {project:?}"
    );
    assert!(
        f32::from(code.right()) <= rect.right - interchange::TEXT_TRAIL + 0.5,
        "the code crossed the ordinal's box: {code:?}"
    );
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the expanded plate draws its ordinal");
    assert!(
        close(ordinal.left(), rect.left + interchange::ORDINAL_X),
        "the ordinal starts at the Atlas's 313: {ordinal:?}"
    );
    assert!(
        close(
            ordinal.bottom(),
            rect.bottom - interchange::ART_BAND - interchange::ORDINAL_LIFT
        ),
        "the ordinal stands on the Atlas's y = 54: {ordinal:?}"
    );
    assert!(
        close(ordinal.size.width, interchange::ORDINAL_MAX_WIDTH),
        "the ordinal keeps the Atlas's 53 px box: {ordinal:?}"
    );
    assert!(
        ordinal.left() > project.right(),
        "the ordinal stands apart at the far end: {ordinal:?} against {project:?}"
    );
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right));
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            f32::from(drawn.bottom()) <= rect.bottom - interchange::ART_BAND + 0.5,
            "{selector} at {drawn:?} crosses the route's band"
        );
    }
}

#[gpui::test]
fn interchange_draws_the_stop_icon_the_route_its_stops_and_the_marker(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_interchange(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 399.);
    assert_eq!(placed.rect.height(), 101.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 4 (the north-east arrow at the
    // 74-unit detour), C = 0 (the disc housing, no paper ring), E = 4,
    // D = 2896630838.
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
        (0, 4, 0, 4, 2_896_630_838)
    );
    assert_eq!(interchange::arrow_angle(inputs.form), -0.79);
    assert_eq!(interchange::detour(inputs.form), 74.);
    assert_eq!(interchange::housing(inputs.cut), interchange::Housing::Disc);
    assert!(!interchange::ring(inputs.cut));
    // The plate paints the model's bounded operations: the route's stroke, six
    // ringed stops, the ringed marker, the disc housing and the arrow's filled
    // polygon. No wall-clock timing: the native frame and GPU cost stays owed
    // on #1384.
    let count = interchange::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= interchange::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 17, "the pinned frame's bounded operation count");
    // The plate's own box is painted in the reading's ground, covering the
    // measured plate: the art inside it is drawn as paths, never as solid
    // quads.
    let theme = crate::config::Theme::default();
    let reading = super::interchange::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    let plate_quad =
        extent(&quads, reading.ground).expect("the plate stands in the reading's ground");
    assert!(
        (plate_quad.left - placed.rect.left).abs() <= 1.,
        "{plate_quad:?}"
    );
    assert!(
        (plate_quad.top - placed.rect.top).abs() <= 1.,
        "{plate_quad:?}"
    );
    assert!(
        (plate_quad.right - placed.rect.right).abs() <= 1.,
        "{plate_quad:?}"
    );
    assert!(
        (plate_quad.bottom - placed.rect.bottom).abs() <= 1.,
        "{plate_quad:?}"
    );
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Interchange draws no Waybill stub"
    );
    // The frozen frame asks for no frame of its own in this harness; the
    // window's spinning path is pinned in `window::tests::identity`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_interchange_empty_slot(cx);
}

#[gpui::test]
fn interchange_draws_the_folded_tab_with_the_sign_alone(cx: &mut TestAppContext) {
    // Row 05 holds R = 3, so F = 3 (the left arrow) and C = 3 (the concentric
    // housing the tab preserves its paper ring for).
    let (cx, placed, plate) = draw_interchange(
        cx,
        ringed_identity(),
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
    assert_eq!((inputs.form, inputs.cut), (3, 3));
    assert_eq!(interchange::arrow_angle(inputs.form), std::f32::consts::PI);
    assert_eq!(
        interchange::housing(inputs.cut),
        interchange::Housing::Ringed
    );
    assert!(interchange::ring(inputs.cut));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its sign box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-interchange-tab")
        .expect("the folded tab draws its sign alone");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, 26.));
    assert!(close(box_.size.height, 26.));
    assert!(
        cx.debug_bounds("identity-interchange").is_none(),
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
    // The folded tab draws the sign alone: the housing, the C = 3 paper ring and
    // the arrow, with no route, stops or marker.
    let count = interchange::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(count, 1 + 1 + 1, "the housing, the ring and the arrow");
}

#[gpui::test]
fn interchange_draws_the_burst_in_the_folded_tab(cx: &mut TestAppContext) {
    // Row 03 holds R = 2, so F = 1 and C = 2: the tab draws the four-point burst
    // with no paper ring.
    let (cx, placed, plate) = draw_interchange(
        cx,
        burst_identity(),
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
        .expect("row 03 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (1, 2));
    assert_eq!(
        interchange::housing(inputs.cut),
        interchange::Housing::Burst
    );
    assert!(!interchange::ring(inputs.cut));
    assert_eq!(
        interchange::hub(
            inputs.cut,
            interchange::TAB_CENTRE,
            interchange::TAB_SIGN_RADIUS
        )
        .len(),
        8
    );
    assert!(
        cx.debug_bounds("identity-interchange-tab").is_some(),
        "the folded tab draws the burst"
    );
    let count = interchange::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(count, 1 + 1, "the burst and the arrow, with no paper ring");
}

#[gpui::test]
fn interchange_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_interchange(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-interchange")
            .unwrap_or_else(|| panic!("{mode:?}: no wayfinding canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(399.));
        assert_eq!(plate.size.height, px(101.));
        assert_eq!(placed.mask, interchange::art_box(placed.rect));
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
    // art box, host, mono row and ordinal, and the reduced-motion frame has
    // every word inside the plate: only the marker inside the canvas moves, and
    // it stands at the Atlas's rest frame when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_interchange(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-interchange")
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
    // The paused marker stands at the Atlas's rest frame, on the route's first
    // vertex.
    let (x, y) = interchange::marker(4, false).expect("the rest frame draws a marker");
    assert_eq!((x, y), (0., 86.));
    assert!(y - interchange::MARKER_RADIUS >= interchange::ROUTE_TOP);
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no stopIcon, route or marker is drawn.
fn assert_interchange_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(interchange::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_interchange(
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
        "the ordinal stays at the far end"
    );
    assert!(
        cx.debug_bounds("identity-interchange").is_none(),
        "no accepted slot draws no wayfinding canvas"
    );
    assert!(cx.debug_bounds("identity-interchange-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 399.);
    assert_eq!(placed.rect.height(), 101.);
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

/// At 200% text the grown plate keeps a wide CJK heading, the oversized host,
/// the code and the ordinal inside it and above the route's band, with the
/// mono row's own 1.0 line height (Atlas `volumeArt` `ix = 5`, AX-02).
#[gpui::test]
fn interchange_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(interchange::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_interchange(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 399.);
    let content =
        interchange::host_size(big) + interchange::PROJECT_SCALE * big + interchange::EXPANDED.gap;
    assert!(placed.rect.height() > interchange::EXPANDED.height);
    assert!(
        content + 2. * interchange::V_PAD + interchange::ART_BAND <= placed.rect.height() + 0.01,
        "the grown plate {} keeps the model's words {content}, its padding and the route's band",
        placed.rect.height()
    );
    assert_eq!(placed.mask, interchange::art_box(placed.rect));
    let host = cx
        .debug_bounds("identity-host")
        .expect("the grown plate draws its host");
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(host.left()) >= placed.rect.left + interchange::TEXT_LEAD - 0.5,
        "the host left its lead: {host:?}"
    );
    assert!(
        f32::from(host.right()) <= placed.rect.right - interchange::TEXT_TRAIL + 0.5,
        "the host crossed the ordinal's box: {host:?}"
    );
    assert!(
        f32::from(project.right()) <= placed.rect.right - interchange::TEXT_TRAIL + 0.5,
        "the CJK heading crossed the ordinal's box: {project:?}"
    );
    assert!(
        f32::from(project.bottom()) <= placed.rect.bottom - interchange::ART_BAND + 0.5,
        "the CJK heading crossed the route's band: {project:?}"
    );
    assert!(
        project.top() >= px(placed.rect.top),
        "the grown project left the plate: {project:?}"
    );
    // The mono row has an explicit 1.0 line height, which the painter keeps:
    // the real box is the shaped size, not GPUI's 1.618 default.
    let project_size = interchange::PROJECT_SCALE * big;
    assert!(
        (f32::from(project.size.height) - project_size).abs() <= 0.5,
        "the project line box {} against {project_size}",
        f32::from(project.size.height)
    );
    let host_size = interchange::host_size(big);
    assert!(
        (f32::from(host.size.height) - host_size).abs() <= 0.5,
        "the host line box {} against {host_size}",
        f32::from(host.size.height)
    );
    // Every part of the display list stays inside the grown plate and above the
    // route's band.
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        assert!(
            f32::from(drawn.bottom()) <= placed.rect.bottom - interchange::ART_BAND + 0.5,
            "{selector} at {drawn:?} crosses the route's band"
        );
    }
    // The ordinal is scaled to the Atlas's 53 px maximum width with the
    // window's own shaping.
    let natural = interchange::ordinal_size(big);
    cx.update(|window, _| {
        for text in ["#1", "#20", "#12345"] {
            let (width, _ascent, _descent) = shapes(window, text, natural);
            let scale = interchange::ordinal_fit(width);
            assert!(scale > 0. && scale <= 1., "{text}: {scale}");
            let fitted = width * scale;
            assert!(
                fitted <= interchange::ORDINAL_MAX_WIDTH + 0.6,
                "{text}: fitted width {fitted}"
            );
        }
    });
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the grown plate draws its ordinal");
    assert!(
        close(ordinal.left(), placed.rect.left + interchange::ORDINAL_X),
        "the grown ordinal keeps its 313 origin: {ordinal:?}"
    );
    assert!(ordinal.right() <= px(placed.rect.right));
    // The canvas covers the grown plate and anchors the route to its foot.
    let canvas = cx
        .debug_bounds("identity-interchange")
        .expect("the grown plate draws its wayfinding canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}
