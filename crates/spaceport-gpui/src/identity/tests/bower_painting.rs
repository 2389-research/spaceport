// ABOUTME: Pins Bower's painter through the real GPUI window: the clipped plate, the tile, the label, the words and the folded flower.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::bower;
use crate::window::identity::shaped;
use display::{Density, Role, Style};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, Rgba, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Bower badge on an empty plate, drawn at one text size, colour mode and
/// cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Bower swings its medallions only on the expanded plate.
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

/// Draws one Bower plate at `density`, `text_size` and `color_mode`, answering
/// the placement, the plate the window painted and the context its window is
/// drawn in.
fn draw_bower(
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
    cx.simulate_resize(gpui::size(px(1200.), px(720.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |plate, _| plate.placement.clone());
    let plate = cx
        .debug_bounds("identity-badge")
        .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
    (cx, placed, plate)
}

/// Fixture 01's Bower identity: R = 0, F = 2 (five petals, the field shifted 8),
/// C = 0 (the gold centre at .22r, no opening), E = 2, D = 633415851.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(bower::TREATMENT).unwrap())
}

/// Row 03's Bower identity: R = 2, so F = 3 (six petals) and C = 2, which cuts
/// the paper opening in the centre.
fn opening_identity() -> state::Commit {
    commit(2, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(bower::TREATMENT).unwrap())
}

/// Row 05's Bower identity: R = 3, so F = 1 (four petals) and C = 3, whose
/// centre disc takes the ink instead of the gold.
fn ink_centre_identity() -> state::Commit {
    commit(4, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(bower::TREATMENT).unwrap())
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

/// The clipped plate layer and the art canvas both cover the whole plate, under
/// their own selectors.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    for selector in ["identity-bower-plate", "identity-bower"] {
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
        cx.debug_bounds("identity-bower-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The words stand centred on the label, inside the plate and inside the inner
/// gold border's room.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let centre = rect.left + bower::TEXT_CENTRE_X;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        f32::from(project.left()) >= rect.left + bower::TEXT_LEAD - 0.5,
        "the project crossed the column's lead: {project:?}"
    );
    assert!(
        f32::from(project.right()) <= rect.right - bower::TEXT_TRAIL + 0.5,
        "the project crossed the column's trail: {project:?}"
    );
    let project_centre = (f32::from(project.left()) + f32::from(project.right())) / 2.;
    assert!(
        (project_centre - centre).abs() <= 1.,
        "the project is centred on the plate: {project_centre} against {centre}"
    );
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(rect.bottom));
    assert!(
        (f32::from(project.size.height) - bower::PROJECT_SCALE * TEXT_SIZE).abs() <= 0.5,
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
            "{selector} stands under the project line"
        );
        assert!(
            (f32::from(drawn.size.height) - TEXT_SIZE).abs() <= 0.5,
            "{selector} keeps the body's 1.0 line box: {drawn:?}"
        );
    }
    let host = cx
        .debug_bounds("identity-host")
        .expect("the expanded plate draws its host");
    let host_line_centre = f32::from(host.left()) + f32::from(host.size.width) / 2.;
    let line_span = placed
        .display
        .line
        .iter()
        .filter_map(|part| cx.debug_bounds(selector(part.role)))
        .fold(
            (f32::INFINITY, f32::NEG_INFINITY),
            |(left, right), bounds| {
                (
                    left.min(f32::from(bounds.left())),
                    right.max(f32::from(bounds.right())),
                )
            },
        );
    assert!(
        ((line_span.0 + line_span.1) / 2. - centre).abs() <= 1.,
        "the host line is centred on the plate: {line_span:?} against {centre}"
    );
    assert!(host_line_centre > f32::from(project.left()));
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
fn bower_draws_the_clipped_plate_the_tile_the_label_and_the_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_bower(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 393.);
    assert_eq!(placed.rect.height(), 116.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 2 (five petals), C = 0 (the gold
    // centre at .22r, no opening), E = 2, D = 633415851.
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
        (0, 2, 0, 2, 633_415_851)
    );
    assert_eq!(bower::petals_of(inputs.form), 5);
    assert_eq!(bower::tile(1, inputs.form), (8., 5.));
    assert_eq!(bower::tile_phase(inputs.form), 1.);
    assert_eq!(bower::opening_radius(9., inputs.cut), None);
    // The plate paints the model's bounded operations: its own fill and edge,
    // the label and its two borders, then two leaves, five petals, a ringed
    // centre and no opening at each of the 60 tiles and the 2 medallions. No
    // wall-clock timing: the native frame and GPU cost stays owed on #1384.
    let count = bower::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= bower::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 5 + 62 * 9, "the pinned frame's bounded count");
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Bower draws no Waybill stub"
    );
    // The medallions are frozen at rest, and the canvas asks for no frame of
    // its own: the window's spinning path is pinned in
    // `window::tests::identity::motion_late`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_bower_empty_slot(cx);
}

#[gpui::test]
fn bower_draws_the_folded_tab_with_its_gold_ring_and_mini_flower(cx: &mut TestAppContext) {
    // Row 05 holds R = 3, so F = 1 (four outer discs) and C = 3 (the ink centre).
    let (cx, placed, plate) = draw_bower(
        cx,
        ink_centre_identity(),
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
    assert_eq!((inputs.form, inputs.cut), (1, 3));
    assert_eq!(bower::tab_discs(inputs.form).len(), 4);
    assert!(bower::centre_is_ink(inputs.cut));
    assert_eq!(bower::tab_centre_radius(inputs.cut), 8.);
    assert_eq!(bower::tab_opening(inputs.cut), None);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its flower box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-bower-tab")
        .expect("the folded tab draws its mini flower");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, 26.));
    assert!(close(box_.size.height, 26.));
    assert!(
        cx.debug_bounds("identity-bower").is_none(),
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
    // The tab carries the Atlas `.folio.mini.t27` 2 px inset gold ring inside
    // its 5 px corners, the plate's own ground behind it.
    let ring = cx
        .debug_bounds("identity-bower-ring")
        .expect("the folded tab draws its gold ring");
    assert!(close(ring.left(), placed.rect.left));
    assert!(close(ring.top(), placed.rect.top));
    assert!(close(ring.size.width, placed.rect.width()));
    assert!(close(ring.size.height, placed.rect.height()));
    let theme = crate::config::Theme::default();
    let reading = super::bower::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = bower::hue(Tint::Theme, theme.primary());
    let gold = bower::gold_stroke(reading, ColorMode::Full, hue);
    let quads = painted_in(cx, placed.rect);
    assert!(
        quads.iter().any(|&(colour, _)| colour == reading.ground),
        "the tab stands in the plate's dark paper"
    );
    assert!(
        quads.iter().any(|&(colour, _)| colour == gold),
        "the tab's quads carry no gold ring ({gold:06x})"
    );
    let count = bower::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(
        count,
        1 + 4 + 1,
        "the ring, four outer discs and the ink centre"
    );
}

#[gpui::test]
fn bower_draws_the_cut_two_opening_in_the_folded_tab(cx: &mut TestAppContext) {
    // Row 03 holds R = 2, so F = 3 (six outer discs) and C = 2 (the 4-unit
    // paper opening in the 7-unit centre).
    let (cx, placed, plate) = draw_bower(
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
    assert_eq!(bower::tab_discs(inputs.form).len(), 6);
    assert_eq!(bower::tab_centre_radius(inputs.cut), 7.);
    assert_eq!(bower::tab_opening(inputs.cut), Some(4.));
    assert!(
        cx.debug_bounds("identity-bower-tab").is_some(),
        "the folded tab draws the opening"
    );
    let count = bower::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(
        count,
        1 + 6 + 1 + 1,
        "the ring, six outer discs, the centre and the opening"
    );
}

#[gpui::test]
fn bower_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_bower(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-bower")
            .unwrap_or_else(|| panic!("{mode:?}: no art canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(393.));
        assert_eq!(plate.size.height, px(116.));
        assert_eq!(placed.mask, bower::art_box(placed.rect));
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
    // art box, project and host line: only the two medallions' blossoms swing
    // inside the canvas, and they stand at phase zero when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_bower(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-bower")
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
    // A paused plate draws the medallions at the rest frame, phase zero.
    assert_eq!(bower::swing(false), 0.);
    assert_eq!(bower::scene_swing(Density::Tab, true), 0.);
}

/// A workspace that holds every slot has no accepted dye: the plate, its words
/// and the plate layer stay, and no tile or medallion is drawn.
fn assert_bower_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(bower::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_bower(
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
        cx.debug_bounds("identity-bower-plate").is_some(),
        "the clipped plate stays without a dye"
    );
    assert!(
        cx.debug_bounds("identity-bower").is_none(),
        "no accepted slot draws no tile or medallion"
    );
    assert!(cx.debug_bounds("identity-bower-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 393.);
    assert_eq!(placed.rect.height(), 116.);
}

/// At 200% text the grown plate keeps a wide CJK heading, the host, the code
/// and the ordinal inside its inner gold border, with each line's own 1.0 line
/// box (Atlas `volumeArt` `ix = 12`, AX-02).
#[gpui::test]
fn bower_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(bower::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_bower(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 393.);
    let column = bower::column_height(big);
    let needed =
        (column + 2. * bower::LABEL_V_PAD) * bower::CANVAS_HEIGHT / bower::LABEL_INNER_HEIGHT;
    assert!(placed.rect.height() > bower::EXPANDED.height);
    assert!(
        (placed.rect.height() - needed).abs() < 0.01,
        "the grown plate {} against {needed}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, bower::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::Bower, big),
        placed.rect.height()
    );
    // The printed room inside the inner gold border, scaled with the plate.
    let frame = bower::Frame::expanded(placed.rect);
    let inner = bower::LABEL_INNER;
    let inner_left = placed.rect.left + inner.0 * frame.ux;
    let inner_right = placed.rect.left + (inner.0 + inner.2) * frame.ux;
    let inner_top = placed.rect.top + inner.1 * frame.uy;
    let inner_bottom = placed.rect.top + (inner.1 + inner.3) * frame.uy;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(project.left()) >= inner_left - 0.5,
        "the CJK heading left the inner border: {project:?}"
    );
    assert!(
        f32::from(project.right()) <= inner_right + 0.5,
        "the CJK heading crossed the inner border: {project:?}"
    );
    assert!(
        project.top() >= px(inner_top) && project.bottom() <= px(inner_bottom),
        "the project line left the printed room: {project:?} in {inner_top}..{inner_bottom}"
    );
    let project_size = bower::PROJECT_SCALE * big;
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
        assert!(
            drawn.left() >= px(inner_left) && drawn.right() <= px(inner_right),
            "{selector} left the inner border: {drawn:?}"
        );
        assert!(
            drawn.top() >= px(inner_top) && drawn.bottom() <= px(inner_bottom),
            "{selector} left the printed room: {drawn:?}"
        );
        assert!(
            (f32::from(drawn.size.height) - big).abs() <= 0.5,
            "{selector} keeps the body's 1.0 line box: {drawn:?}"
        );
    }
    // The art canvas covers the grown plate and the plate layer stretches with
    // it.
    let canvas = cx
        .debug_bounds("identity-bower")
        .expect("the grown plate draws its art canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
    let plate_layer = cx
        .debug_bounds("identity-bower-plate")
        .expect("the grown plate draws its clipped plate");
    assert!(close(plate_layer.size.height, placed.rect.height()));
    assert!((frame.uy - placed.rect.height() / bower::CANVAS_HEIGHT).abs() < 1e-6);
}
