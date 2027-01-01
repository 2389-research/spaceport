// ABOUTME: Pins International's painter through the real GPUI window: the host, block, matrix, bar, knockout and folded tab.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::international;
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

/// One International badge on an empty plate, drawn at one text size, colour
/// mode and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// International moves its knockout only on the expanded plate.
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

/// Draws one International plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_international(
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

/// Fixture 01's International identity: R = 0, F = 1 (two rules), C = 0 (one
/// row), E = 1, D = 1586889552.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(international::TREATMENT).unwrap())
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
    /// The lower edge.
    bottom: f32,
    /// The left edge.
    left: f32,
    /// The right edge.
    right: f32,
    /// The colour, as painted.
    solid: Rgba,
    /// The upper edge.
    top: f32,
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
            found.push(Painted {
                bottom,
                left,
                right,
                solid,
                top,
            });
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

/// The words the panel draws stay inside the plate, and the oversized host is
/// flush left with the project under it, above the registration bar.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let host = cx
        .debug_bounds("identity-host")
        .expect("the expanded plate draws its host");
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    let code = cx
        .debug_bounds("identity-code")
        .expect("the expanded plate draws its code");
    assert!(
        close(host.left(), rect.left + international::TEXT_LEAD),
        "the host starts at the lead"
    );
    assert!(
        close(project.left(), rect.left + international::TEXT_LEAD),
        "the project aligns flush left with the host"
    );
    assert!(
        f32::from(project.right())
            <= rect.left + international::BAR_X - international::BAR_GAP + 1.,
        "the project crossed the registration bar: {project:?}"
    );
    assert!(
        f32::from(code.right()) <= rect.left + international::BAR_X - international::BAR_GAP + 1.,
        "the code crossed the registration bar: {code:?}"
    );
    assert!(
        project.top() >= host.bottom(),
        "the project sits below the host"
    );
    assert!(
        f32::from(host.bottom()) <= rect.top + (rect.height() - international::BAR_FROM_BOTTOM),
        "the oversized host reached the registration bar: {host:?}"
    );
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right));
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
    }
    // The ordinal lives on the full-height dye block, not in the text column.
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the expanded plate draws its ordinal on the block");
    assert!(close(ordinal.left(), rect.left + international::BLOCK_X));
    assert!(close(ordinal.size.width, international::BLOCK_WIDTH));
    assert!(close(ordinal.size.height, rect.height()));
    let project_size = international::PROJECT_SCALE * TEXT_SIZE;
    assert!(
        (f32::from(project.size.height) - project_size).abs() <= 0.5,
        "the project line box {} against {project_size}",
        f32::from(project.size.height)
    );
    let host_size = international::host_size(TEXT_SIZE);
    assert!(
        (f32::from(host.size.height) - host_size).abs() <= 0.5,
        "the host line box {} against {host_size}",
        f32::from(host.size.height)
    );
}

/// The expanded plate's own canvas covers the measured plate, and the density's
/// selectors are distinct.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-international")
        .expect("the expanded plate draws its art canvas");
    assert!(close(canvas.left(), placed.rect.left));
    assert!(close(canvas.top(), placed.rect.top));
    assert!(close(canvas.size.width, placed.rect.width()));
    assert!(close(canvas.size.height, placed.rect.height()));
    assert!(
        cx.debug_bounds("identity-international-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// Whether `quads` paints `colour` at full alpha at the logical rectangle
/// `(x, y, width, height)` relative to `origin`, within a pixel.
fn draws_quad(
    quads: &[Painted],
    colour: u32,
    origin: (f32, f32),
    rect: (f32, f32, f32, f32),
    scale: f32,
) -> bool {
    let target = rgb(colour);
    let near = |a: f32, b: f32| (a - b).abs() <= 1.;
    let same = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
    let (x, y, width, height) = rect;
    let left = (origin.0 + x) * scale;
    let top = (origin.1 + y) * scale;
    quads.iter().any(|quad| {
        same(quad.solid.r, target.r)
            && same(quad.solid.g, target.g)
            && same(quad.solid.b, target.b)
            && near(quad.left, left)
            && near(quad.top, top)
            && near(quad.right, left + width * scale)
            && near(quad.bottom, top + height * scale)
    })
}

/// The pinned expanded quads, in their own inks: the plate fill and the
/// rest-frame knockout in the paper, the full-height block, the two matrix
/// rules in the reversed ink, and the registration bar in the plate's ink.
fn check_expanded_quads(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let theme = crate::config::Theme::default();
    let reading = super::international::reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    let hue = super::international::hue_of(Tint::Theme, &theme);
    let block = international::block(reading, ColorMode::Full, hue);
    let scale = cx.update(|window, _| window.scale_factor());
    let origin = (placed.rect.left, placed.rect.top);
    let quads = painted_in(cx, placed.rect);
    assert_eq!(
        counted(&quads, reading.ground, Some(0xff)),
        2,
        "the plate fill and the rest-frame knockout"
    );
    assert_eq!(counted(&quads, block.face, Some(0xff)), 1, "one dye block");
    assert!(draws_quad(
        &quads,
        block.face,
        origin,
        (
            international::BLOCK_X,
            0.,
            international::BLOCK_WIDTH,
            placed.rect.height()
        ),
        scale
    ));
    assert_eq!(
        counted(&quads, block.ink, Some(0xff)),
        2,
        "the two rules in the reversed ink"
    );
    for cell in international::expanded_matrix(1, 0) {
        assert!(
            draws_quad(
                &quads,
                block.ink,
                origin,
                (
                    cell[0].0,
                    cell[0].1,
                    cell[1].0 - cell[0].0,
                    cell[3].1 - cell[0].1
                ),
                scale
            ),
            "the rule at ({}, {})",
            cell[0].0,
            cell[0].1
        );
    }
    assert_eq!(
        counted(&quads, reading.text, Some(0xff)),
        1,
        "the registration bar"
    );
    let bar_top = 96. - international::BAR_FROM_BOTTOM;
    assert!(draws_quad(
        &quads,
        reading.text,
        origin,
        (
            international::BAR_X,
            bar_top,
            international::BAR_WIDTH,
            international::BAR_HEIGHT
        ),
        scale
    ));
    assert!(draws_quad(
        &quads,
        reading.ground,
        origin,
        (
            international::KNOCKOUT_X,
            bar_top,
            international::KNOCKOUT_WIDTH,
            international::BAR_HEIGHT
        ),
        scale
    ));
}

#[gpui::test]
fn international_draws_the_host_the_dye_block_the_rules_and_the_registration_bar(
    cx: &mut TestAppContext,
) {
    let (cx, placed, plate) = draw_international(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 336.);
    assert_eq!(placed.rect.height(), 96.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 1, C = 0, E = 1, D = 1586889552.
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
        (0, 1, 0, 1, 1_586_889_552)
    );
    assert_eq!(international::rules(inputs.form), 2);
    // The plate paints the model's bounded operations: its own fill and edge,
    // the block, two matrix rules, the ordinal's shaped line, the registration
    // bar and the knockout. No wall-clock timing: the native frame and GPU cost
    // stays owed on #1384.
    let count = international::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= international::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 6 + 2, "the pinned frame's bounded operation count");
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "International draws no Waybill stub"
    );
    check_expanded_quads(cx, &placed);
    // A frozen plate asks for no frame of its own in this harness; the
    // window's spinning path is pinned in `window::tests::identity`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_empty_slot(cx);
}

#[gpui::test]
fn international_draws_the_folded_tab_with_the_matrix(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_international(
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
        .expect("the folded tab draws its matrix box");
    assert!(close(mark.size.width, 28.));
    assert!(close(mark.size.height, 28.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-international-tab")
        .expect("the folded tab draws its matrix");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-international").is_none(),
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
    assert_eq!(international::primitive_count(1, 0, Density::Tab), 2);
    // The pinned tab's two solid-ink rules: 8.25 × 22 at (2, 3) and (14.5, 3)
    // in the 28-unit box, without a gradient (PRD §42).
    let theme = crate::config::Theme::default();
    let reading = super::international::reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    let ink = international::ink(reading);
    let scale = cx.update(|window, _| window.scale_factor());
    let origin = (placed.mask.left, placed.mask.top);
    let quads = painted_in(cx, placed.mask);
    assert_eq!(counted(&quads, ink, Some(0xff)), 2, "two solid rules");
    for cell in international::tab_matrix(1, 0) {
        assert!(draws_quad(
            &quads,
            ink,
            origin,
            (
                cell[0].0,
                cell[0].1,
                cell[1].0 - cell[0].0,
                cell[3].1 - cell[0].1
            ),
            scale
        ));
    }
}

#[gpui::test]
fn international_draws_the_folded_tab_rows_and_gaps(cx: &mut TestAppContext) {
    // Row 02 at treatment 17: R = 1 reads F = 3 (three rules), C = 1 (two
    // rows) — six cells with the 2 px gap in the 25 × 22 box.
    let two_rows = commit(FIRST + 1, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(international::TREATMENT).unwrap());
    let (cx, placed, _) = draw_international(
        cx,
        two_rows,
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    let inputs = placed
        .display
        .commit
        .art
        .inputs
        .expect("row 02 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (3, 1));
    assert_eq!(international::tab_matrix(inputs.form, inputs.cut).len(), 6);
    let theme = crate::config::Theme::default();
    let reading =
        super::international::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let ink = international::ink(reading);
    let scale = cx.update(|window, _| window.scale_factor());
    let origin = (placed.mask.left, placed.mask.top);
    let quads = painted_in(cx, placed.mask);
    assert_eq!(counted(&quads, ink, Some(0xff)), 6);
    for cell in international::tab_matrix(inputs.form, inputs.cut) {
        assert!(draws_quad(
            &quads,
            ink,
            origin,
            (
                cell[0].0,
                cell[0].1,
                cell[1].0 - cell[0].0,
                cell[3].1 - cell[0].1
            ),
            scale
        ));
    }
    // The two rows stand 12 units apart with 10-unit-tall rules: a 2 px gap.
    let cells = international::tab_matrix(3, 1);
    assert!((cells[1][0].1 - cells[0][0].1 - 12.).abs() < 1e-4);
    assert!((cells[0][3].1 - cells[0][0].1 - 10.).abs() < 1e-4);
    assert!((cells[0][0].1 - 3.).abs() < 1e-4);
}

#[gpui::test]
fn international_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (
        ColorMode,
        Bounds<Pixels>,
        Bounds<Pixels>,
        Bounds<Pixels>,
        Bounds<Pixels>,
    );
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_international(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-international")
            .unwrap_or_else(|| panic!("{mode:?}: no art is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        let host = cx
            .debug_bounds("identity-host")
            .unwrap_or_else(|| panic!("{mode:?}: no host is drawn"));
        assert_eq!(plate.size.width, px(336.));
        assert_eq!(plate.size.height, px(96.));
        assert_eq!(placed.mask, international::art_box(placed.rect));
        drawn.push((mode, plate, canvas, project, host));
    }
    let found = |want: ColorMode| {
        drawn
            .iter()
            .find(|(mode, ..)| *mode == want)
            .map(|(_, plate, canvas, project, host)| (*plate, *canvas, *project, *host))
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
    // art box, host, project, code and ordinal; only the knockout inside the
    // registration bar moves, and it stands at rest when paused (PRD §42).
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_international(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-international")
            .unwrap_or_else(|| panic!("animates={animates}: no art"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no project"));
        let host = cx
            .debug_bounds("identity-host")
            .unwrap_or_else(|| panic!("animates={animates}: no host"));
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
        seen.push((plate, canvas, project, host, ordinal, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
}

/// A workspace that holds every slot has no accepted dye: the plate, the
/// fallback dye block, the ordinal and the words stay, and the rules matrix,
/// the registration bar and the knockout are not drawn.
fn assert_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(international::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_international(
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
        "the ordinal stays on the fallback block"
    );
    assert!(cx.debug_bounds("identity-international").is_some());
    assert!(cx.debug_bounds("identity-international-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 336.);
    assert_eq!(placed.rect.height(), 96.);
    // No matrix rules, bar or knockout are drawn: the only quads are the plate
    // fill and the fallback block.
    let theme = crate::config::Theme::default();
    let config = crate::config::Config::default();
    let ink = Ink {
        color_mode: ColorMode::Full,
        mono: &config.terminal,
        project: &config.sidebar,
        text_size: TEXT_SIZE,
        theme: &theme,
        opaque: false,
        tint: Tint::Theme,
        animates: false,
    };
    let reading = paint::reading(&placed, &ink);
    let quads = painted_in(cx, placed.rect);
    assert_eq!(counted(&quads, reading.ground, Some(0xff)), 1);
    assert_eq!(counted(&quads, reading.text, Some(0xff)), 1);
}

/// The width, ascent and descent the window shapes `text` at in the mono face.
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
/// the code and the ordinal inside it, with the project's own 1.0 line height
/// and the shared elide on the heading (AX-02).
#[gpui::test]
fn international_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(international::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_international(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 336.);
    let content = international::host_size(big)
        + international::PROJECT_SCALE * big
        + international::EXPANDED.gap;
    assert!(placed.rect.height() > international::EXPANDED.height);
    assert!(
        content + 2. * international::V_PAD <= placed.rect.height() + 0.01,
        "the grown plate {} keeps the model's words {content} and padding",
        placed.rect.height()
    );
    assert_eq!(placed.mask, international::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    let host = cx
        .debug_bounds("identity-host")
        .expect("the grown plate draws its host");
    let code = cx
        .debug_bounds("identity-code")
        .expect("the grown plate draws its code");
    // The project line keeps the Atlas's 1.0 line height: its real box is the
    // shaped size, not GPUI's 1.618 default.
    let project_size = international::PROJECT_SCALE * big;
    assert!(
        (f32::from(project.size.height) - project_size).abs() <= 0.5,
        "the project line box {} against {project_size}",
        f32::from(project.size.height)
    );
    assert!(
        f32::from(project.right())
            <= placed.rect.left + international::BAR_X - international::BAR_GAP + 0.5,
        "the CJK heading crossed the registration bar: {project:?}"
    );
    assert!(project.top() >= px(placed.rect.top));
    let host_size = international::host_size(big);
    assert!(
        (f32::from(host.size.height) - host_size).abs() <= 0.5,
        "the host line box {} against {host_size}",
        f32::from(host.size.height)
    );
    assert!(
        f32::from(host.right())
            <= placed.rect.left + placed.rect.width() - international::TEXT_TRAIL + 0.5,
        "the host crossed the dye block: {host:?}"
    );
    assert!(host.bottom() <= px(placed.rect.bottom));
    assert!(code.bottom() <= px(placed.rect.bottom));
    // Every part of the display list stays inside the grown plate.
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
    }
    // The ordinal is fitted to the Atlas's 74 px maximum width with the
    // window's own shaping and stays inside the block.
    let natural = international::ordinal_size(big);
    cx.update(|window, _| {
        for text in ["#1", "#20", "#12345"] {
            let (width, _ascent, _descent) = shapes(window, text, natural);
            let scale = international::ordinal_fit(width);
            assert!(scale > 0. && scale <= 1., "{text}: {scale}");
            let fitted = width * scale;
            assert!(
                fitted <= international::ORDINAL_MAX_WIDTH + 0.6,
                "{text}: fitted width {fitted}"
            );
            let half = fitted / 2.;
            assert!(
                international::ORDINAL_CENTER_X - half >= international::BLOCK_X - 0.5,
                "{text}: the ordinal crosses the block's leading edge"
            );
            assert!(
                international::ORDINAL_CENTER_X + half
                    <= international::BLOCK_X + international::BLOCK_WIDTH + 0.5,
                "{text}: the ordinal crosses the block's trailing edge"
            );
        }
    });
    // The art canvas covers the grown plate and the block keeps its height.
    let canvas = cx
        .debug_bounds("identity-international")
        .expect("the grown plate draws its art");
    assert!(close(canvas.left(), placed.rect.left));
    assert!(close(canvas.top(), placed.rect.top));
    assert!(close(canvas.size.height, placed.rect.height()));
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the grown plate draws its ordinal");
    assert!(close(ordinal.size.height, placed.rect.height()));
}
