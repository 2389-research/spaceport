// ABOUTME: Pins Cut & Paste's painter through the real GPUI window: the torn plate, grain, band, slips, strip, burst, ordinal and folded square.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::cutpaste;
use crate::window::identity::shaped;
use display::{Density, Role, Style};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, Rgba, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Cut & Paste badge on an empty plate, drawn at one text size, colour
/// mode and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02): Cut &
    /// Paste flexes its underline only on the expanded plate.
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

/// Draws one Cut & Paste plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_cutpaste(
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

/// Fixture 01's Cut & Paste identity: R = 0, F = 1 (the five-point burst, inner
/// 18, no rotation), C = 0, E = 1, D = 3451880207.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(cutpaste::TREATMENT).unwrap())
}

/// Row 03's Cut & Paste identity: R = 2, so F = 3 (eight burst points) and
/// C = 2 (inner 11, turned .74 radians).
fn opening_identity() -> state::Commit {
    commit(2, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(cutpaste::TREATMENT).unwrap())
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

/// Every expanded layer covers the whole plate, and the words sit inside it.
fn check_expanded_layers(cx: &mut VisualTestContext, placed: &measure::Placement) {
    for selector in [
        "identity-cutpaste-plate",
        "identity-cutpaste",
        "identity-host",
        "identity-cutpaste-top",
    ] {
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("the expanded plate draws {selector}"));
        assert!(close(drawn.left(), placed.rect.left), "{selector}");
        assert!(close(drawn.top(), placed.rect.top), "{selector}");
        assert!(close(drawn.size.width, placed.rect.width()), "{selector}");
        assert!(close(drawn.size.height, placed.rect.height()), "{selector}");
    }
    assert_eq!(placed.mask, placed.rect, "the plate is the art's mask");
    assert!(
        cx.debug_bounds("identity-cutpaste-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
    for selector in ["identity-project", "identity-code", "identity-ordinal"] {
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("the expanded plate draws {selector}"));
        assert!(drawn.left() >= px(placed.rect.left), "{selector}");
        assert!(drawn.right() <= px(placed.rect.right), "{selector}");
        assert!(drawn.top() >= px(placed.rect.top), "{selector}");
        assert!(drawn.bottom() <= px(placed.rect.bottom), "{selector}");
    }
}

/// Every solid quad the window painted inside the logical rectangle `area`, as
/// its colour and its logical bounds, counted once each: GPUI tessellates a
/// quad with corner radii into its corners and body, which share one bounds, so
/// the same rectangle arrives several times.
fn painted_in(cx: &mut VisualTestContext, area: Rect) -> Vec<(u32, Rect)> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let mut seen: Vec<(u32, u32, u32, u32)> = Vec::new();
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

#[gpui::test]
fn cutpaste_draws_the_torn_plate_the_art_the_slips_the_strip_and_the_ordinal(
    cx: &mut TestAppContext,
) {
    let (cx, placed, plate) = draw_cutpaste(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 390.);
    assert_eq!(placed.rect.height(), 108.);
    check_expanded_layers(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 1 (the five-point burst, inner
    // 18, no rotation), C = 0, E = 1, D = 3451880207.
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
        (0, 1, 0, 1, 3_451_880_207)
    );
    assert_eq!(cutpaste::expanding_burst(inputs.form, inputs.cut).len(), 10);
    assert_eq!(cutpaste::tab_angle(inputs.cut), -0.2);
    // The plate paints the model's bounded operations: its own fill and edge,
    // the 2400 grain boxes, the band and its 1820 dots, the strip box, the
    // burst and the underline. No wall-clock timing: the native frame and GPU
    // cost stays owed on #1384.
    let count = cutpaste::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert_eq!(count, cutpaste::MAX_PRIMITIVES);
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Cut & Paste draws no Waybill stub"
    );
    // The underline rests without asking for a frame of its own, and the grain
    // and dots paint in the study ink as quads.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    let theme = crate::config::Theme::default();
    let reading = super::cutpaste::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let texture = cutpaste::study_ink(reading, ColorMode::Full, 0);
    let quads = painted_in(cx, placed.rect);
    assert!(
        quads.iter().any(|&(colour, _)| colour == texture),
        "the grain and dots paint the study ink ({texture:06x})"
    );
    assert_cutpaste_empty_slot(cx);
}

#[gpui::test]
fn cutpaste_draws_the_folded_tab_with_its_turned_square_and_reversed_burst(
    cx: &mut TestAppContext,
) {
    // Row 03 holds R = 2, so F = 3 (eight burst points) and C = 2 (inner 11).
    let (cx, placed, plate) = draw_cutpaste(
        cx,
        opening_identity(),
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
    assert_eq!((inputs.form, inputs.cut), (3, 2));
    assert_eq!(cutpaste::tab_burst(inputs.form, inputs.cut).len(), 8);
    assert_eq!(cutpaste::TAB_INNER[usize::from(inputs.cut)], 3.);
    assert!((cutpaste::tab_angle(inputs.cut) - 0.54).abs() < 1e-5);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its square box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-cutpaste-tab")
        .expect("the folded tab draws its mini square");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, 26.));
    assert!(close(box_.size.height, 26.));
    assert!(
        cx.debug_bounds("identity-cutpaste").is_none(),
        "the folded tab never draws the expanded selector"
    );
    assert!(
        cx.debug_bounds("identity-cutpaste-top").is_none(),
        "the folded tab draws no strip or underline"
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
        cutpaste::primitive_count(inputs.form, inputs.cut, Density::Tab),
        2,
        "the square and its burst"
    );
}

#[gpui::test]
fn cutpaste_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_cutpaste(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let art = cx
            .debug_bounds("identity-cutpaste")
            .unwrap_or_else(|| panic!("{mode:?}: no base art canvas is drawn"));
        let host = cx
            .debug_bounds("identity-host")
            .unwrap_or_else(|| panic!("{mode:?}: no host canvas is drawn"));
        assert_eq!(plate.size.width, px(390.));
        assert_eq!(plate.size.height, px(108.));
        assert_eq!(placed.mask, cutpaste::art_box(placed.rect));
        drawn.push((mode, plate, art, host));
    }
    let found = |want: ColorMode| {
        drawn
            .iter()
            .find(|(mode, ..)| *mode == want)
            .map(|(_, plate, art, host)| (*plate, *art, *host))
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
    // art canvases, project and host line: only the underline flexes inside the
    // canvas, and it stands at its rest frame when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_cutpaste(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let art = cx
            .debug_bounds("identity-cutpaste")
            .unwrap_or_else(|| panic!("animates={animates}: no base canvas"));
        let host = cx
            .debug_bounds("identity-host")
            .unwrap_or_else(|| panic!("animates={animates}: no host canvas"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no project"));
        let ordinal = cx
            .debug_bounds("identity-ordinal")
            .unwrap_or_else(|| panic!("animates={animates}: no ordinal"));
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
        seen.push((plate, art, host, project, ordinal, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
    // A paused plate draws the underline at its Atlas rest frame, x = 285.
    assert_eq!(cutpaste::underline_x(false), 285.);
    assert_eq!(cutpaste::scene_underline_x(Density::Tab, true), 285.);
}

/// A workspace that holds every slot has no accepted dye: the plate, its words
/// and the host layer stay, and no grain, band, strip, burst or folded square
/// is drawn.
fn assert_cutpaste_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(cutpaste::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_cutpaste(
        cx,
        identity,
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    assert!(cx.debug_bounds("identity-cutpaste-plate").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(
        cx.debug_bounds("identity-ordinal").is_some(),
        "the ordinal stays on the plate"
    );
    assert!(cx.debug_bounds("identity-code").is_some());
    assert!(
        cx.debug_bounds("identity-cutpaste").is_none(),
        "no accepted slot draws no grain, band or dots"
    );
    assert!(
        cx.debug_bounds("identity-cutpaste-top").is_none(),
        "no accepted slot draws no strip, burst or underline"
    );
    assert!(cx.debug_bounds("identity-cutpaste-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 390.);
    assert_eq!(placed.rect.height(), 108.);
}

/// At 200% text the grown plate keeps a wide CJK heading, the host, the code
/// and the ordinal inside its strip and torn outline (Atlas `volumeArt` `ix =
/// 16`, AX-02).
#[gpui::test]
fn cutpaste_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(cutpaste::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_cutpaste(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 390.);
    let needed = cutpaste::CANVAS_HEIGHT * cutpaste::host_size(big) / cutpaste::SLIP_HEIGHT;
    assert!(placed.rect.height() > cutpaste::EXPANDED.height);
    assert!(
        (placed.rect.height() - needed).abs() < 0.01,
        "the grown plate {} against {needed}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, cutpaste::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::CutPaste, big),
        placed.rect.height()
    );
    // The project and code stay inside the strip's scaled room and the plate.
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    let code = cx
        .debug_bounds("identity-code")
        .expect("the grown plate draws its code");
    let strip_left = placed.rect.left + cutpaste::STRIP_TEXT_LEAD;
    let strip_right = strip_left + cutpaste::STRIP_TEXT_MAX;
    for (name, drawn) in [("project", project), ("code", code)] {
        assert!(
            f32::from(drawn.left()) >= strip_left - 0.5,
            "the {name} left the strip: {drawn:?}"
        );
        assert!(
            f32::from(drawn.right()) <= strip_right + 0.5,
            "the {name} crossed the strip: {drawn:?}"
        );
        assert!(
            drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom),
            "the {name} left the plate: {drawn:?}"
        );
    }
    let project_size = Style::CutPaste.project_size(big);
    assert!(
        (f32::from(project.size.height) - project_size).abs() <= 0.5,
        "the project's 1.0 line box: {project:?}"
    );
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the grown plate prints the ordinal");
    let box_ = cutpaste::ordinal_box(placed.rect);
    assert!(close(ordinal.left(), box_.left));
    assert!(close(ordinal.top(), box_.top));
    assert!(close(ordinal.size.width, box_.width()));
    assert!(close(ordinal.size.height, box_.height()));
    assert!(box_.top >= placed.rect.top && box_.bottom <= placed.rect.bottom);
    for selector in [
        "identity-cutpaste",
        "identity-host",
        "identity-cutpaste-top",
    ] {
        let canvas = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("the grown plate draws {selector}"));
        assert!(close(canvas.left(), placed.rect.left), "{selector}");
        assert!(
            close(canvas.size.height, placed.rect.height()),
            "{selector}"
        );
    }
    let plate_layer = cx
        .debug_bounds("identity-cutpaste-plate")
        .expect("the grown plate draws its torn plate");
    assert!(close(plate_layer.size.height, placed.rect.height()));
}

/// A host whose grapheme clusters combine stays one intact shaped run: the
/// combining mark shares its base character's slip instead of becoming a slip
/// of its own.
#[gpui::test]
fn cutpaste_keeps_a_combining_cluster_on_one_slip(cx: &mut TestAppContext) {
    let identity = commit(
        FIRST,
        "Sidebar rewrite",
        "e\u{301}\u{302}s",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(cutpaste::TREATMENT).unwrap());
    let (cx, placed, plate) = draw_cutpaste(
        cx,
        identity,
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert!(
        cx.debug_bounds("identity-host").is_some(),
        "the combined host is painted"
    );
    assert_eq!(cutpaste::clusters("E\u{301}\u{302}S").len(), 2);
    let words = measure::visible_text(&placed);
    assert!(words.contains("s"), "{words:?}");
}
