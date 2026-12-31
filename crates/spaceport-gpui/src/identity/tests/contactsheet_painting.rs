// ABOUTME: Pins Contact Sheet's painter through the real GPUI window: the film plate, aperture, sun, grain and folded tab.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::contactsheet::{TEXT_SIZE, reading_of};
use super::painting::selector;
use crate::identity::contactsheet;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, Rgba, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Contact Sheet badge on an empty plate, drawn at one text size, colour
/// mode and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02): the
    /// glint sweeps only the expanded plate.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, film box and list the measure step returned.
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

/// Draws one Contact Sheet plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_contactsheet(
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

/// Fixture 01's Contact Sheet identity: R = 0, F = 2 (the sun at x = 72,
/// radius 9), C = 0 (y = 33, three trees), D = 2390451419.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(contactsheet::TREATMENT).unwrap())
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

/// One solid quad the window painted, in the window's own logical pixels.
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

/// Every solid quad the window painted that intersects the logical rectangle
/// `area`, without de-duplicating.
fn solid_quads(cx: &mut VisualTestContext, area: Rect) -> Vec<Painted> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let mut found = Vec::new();
        for quad in window.painted_quads() {
            let Some(solid) = quad.background.as_solid().map(Rgba::from) else {
                continue;
            };
            let bounds = quad.bounds;
            let left = bounds.origin.x.0 / scale;
            let top = bounds.origin.y.0 / scale;
            let right = left + bounds.size.width.0 / scale;
            let bottom = top + bounds.size.height.0 / scale;
            if right < area.left || left > area.right || bottom < area.top || top > area.bottom {
                continue;
            }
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

/// Every solid quad the window painted inside `area`, counted once each: GPUI
/// tessellates a rounded quad into its corners and body, which share one
/// bounds, so the same rectangle arrives several times.
fn painted_in(cx: &mut VisualTestContext, area: Rect) -> Vec<Painted> {
    let mut seen: Vec<(u32, u32, u32, u32, u32, u32)> = Vec::new();
    let mut found = Vec::new();
    for quad in solid_quads(cx, area) {
        let key = (
            quad.solid.r.to_bits(),
            quad.solid.g.to_bits(),
            quad.solid.b.to_bits(),
            quad.solid.a.to_bits(),
            (quad.left + quad.top * 4096.).to_bits(),
            (quad.right + quad.bottom * 4096.).to_bits(),
        );
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        found.push(quad);
    }
    found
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

/// The expanded plate's own canvas covers the measured film box.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-contactsheet")
        .expect("the expanded plate draws its film canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the film plate's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
}

/// The words stay inside the column the lead and trailing margin leave.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(
            project.left(),
            rect.left + contactsheet::BORDER + contactsheet::TEXT_LEAD
        ),
        "the project starts at the 148 px lead"
    );
    assert!(
        f32::from(project.right())
            <= rect.right - contactsheet::BORDER - contactsheet::TEXT_TRAIL + 0.5,
        "the project crossed the trailing margin: {project:?}"
    );
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(rect.bottom));
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right));
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            f32::from(drawn.right())
                <= rect.right - contactsheet::BORDER - contactsheet::TEXT_TRAIL + 0.5,
            "{selector} at {drawn:?} crossed the trailing margin"
        );
        assert!(
            drawn.top() >= project.bottom(),
            "{selector} sits over the project line"
        );
    }
}

/// Checks the painted fills of the expanded plate: the opaque film stock and
/// sprocket holes, the translucent grain alphas and the sky gradient.
fn check_expanded_fills(
    cx: &mut VisualTestContext,
    placed: &measure::Placement,
    plate: Bounds<Pixels>,
    light: u32,
    deep: u32,
) {
    assert_ne!(light, deep);
    let quads = painted_in(cx, placed.mask);
    // The plate's 1 px border hides the last, overhanging hole column, so 20
    // columns paint in each of the two rows.
    let visible = (0..contactsheet::SPROCKET_COLUMNS)
        .filter(|&column| {
            let (x, _, w, _) = contactsheet::sprocket_rect(0, column);
            x < contactsheet::CANVAS_WIDTH - contactsheet::BORDER && x + w > contactsheet::BORDER
        })
        .count()
        * contactsheet::SPROCKET_ROWS.len();
    assert_eq!(visible, 40);
    assert_eq!(
        counted(&quads, light, Some(0xff)),
        visible,
        "both sprocket rows paint their visible holes opaque"
    );
    assert_eq!(
        counted(&quads, deep, Some(0xff)),
        1,
        "the film stock is one opaque quad"
    );
    // The grain quads carry exactly the two Atlas alphas inside the aperture.
    let aperture = Rect::new(
        f32::from(plate.left()) + contactsheet::APERTURE.0,
        f32::from(plate.top()) + contactsheet::APERTURE.1,
        contactsheet::APERTURE.2,
        contactsheet::APERTURE.3,
    );
    let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
    let grain: Vec<Painted> = solid_quads(cx, aperture)
        .into_iter()
        .filter(|quad| {
            near(quad.solid.a, contactsheet::GRAIN_LIGHT_ALPHA as f32 / 255.)
                || near(quad.solid.a, contactsheet::GRAIN_DEEP_ALPHA as f32 / 255.)
        })
        .collect();
    // A few 1 × 1 particles on the aperture's far edge are snapped away by the
    // renderer's device-pixel mask; the headless model test pins all 680.
    assert!(
        grain.len() >= contactsheet::GRAIN - 8 && grain.len() <= contactsheet::GRAIN,
        "{} translucent grain quads",
        grain.len()
    );
    assert!(
        grain.iter().all(|quad| {
            counted(std::slice::from_ref(quad), light, None) == 1
                || counted(std::slice::from_ref(quad), deep, None) == 1
        }),
        "every grain quad takes the light or the deep ink"
    );
    // The sky is a real linear gradient over the aperture.
    assert_eq!(
        gradients_in(cx, aperture),
        1,
        "the paused aperture holds only the sky gradient"
    );
}

#[gpui::test]
fn contactsheet_draws_the_film_plate_the_aperture_and_the_sun(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_contactsheet(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 387.);
    assert_eq!(placed.rect.height(), 109.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 2, C = 0, E = 2, D = 2390451419.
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
        (0, 2, 0, 2, 2_390_451_419)
    );
    // The bounded proxy: 733 operations, inside the 735 ceiling.
    let count = contactsheet::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= contactsheet::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 733);
    assert_eq!(
        contactsheet::sun_centre(inputs.form, inputs.cut),
        (72., 33.)
    );
    assert_eq!(contactsheet::sun_radius(inputs.form, inputs.cut), 9.);
    assert_eq!(contactsheet::tree_count(inputs.form), 3);
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Contact Sheet draws no Waybill stub"
    );
    let theme = crate::config::Theme::default();
    let reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    check_expanded_fills(
        cx,
        &placed,
        plate,
        contactsheet::light(reading),
        contactsheet::deep(reading),
    );
    assert_eq!(
        cx.update(|window, cx| window.simulate_next_frame(cx)),
        0,
        "a paused canvas asks for no frame"
    );
    assert_contactsheet_empty_slot(cx);
}

#[gpui::test]
fn contactsheet_draws_the_folded_tab_with_the_peak_and_sun(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_contactsheet(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its landscape box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let canvas = cx
        .debug_bounds("identity-contactsheet")
        .expect("the folded tab draws its mini landscape");
    assert!(close(canvas.left(), f32::from(mark.left())));
    assert!(close(canvas.top(), f32::from(mark.top())));
    assert!(close(canvas.size.width, f32::from(mark.size.width)));
    assert!(close(canvas.size.height, f32::from(mark.size.height)));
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
        contactsheet::primitive_count(2, 0, Density::Tab),
        3,
        "the backdrop, the mountain and the sun"
    );
    // Fixture 01's folded tab paints its opaque companion backdrop inside the
    // 26 px box; the mountain and sun are paths.
    let theme = crate::config::Theme::default();
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    let companion = contactsheet::companion_ink(reading);
    let quads = painted_in(cx, placed.mask);
    assert_eq!(counted(&quads, companion, Some(0xff)), 1);
}

#[gpui::test]
fn contactsheet_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_contactsheet(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-contactsheet")
            .unwrap_or_else(|| panic!("{mode:?}: no film canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(387.));
        assert_eq!(plate.size.height, px(109.));
        assert_eq!(placed.mask, contactsheet::art_box(placed.rect));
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
    // A working agent's corner and a paused one draw the same film plate,
    // art box, project line and host line, and the reduced-motion frame keeps
    // the sun and the foreground (the sprockets and grain) while drawing no
    // glint: only the glint inside the aperture moves.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_contactsheet(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-contactsheet")
            .unwrap_or_else(|| panic!("animates={animates}: no film canvas"));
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
        let theme = crate::config::Theme::default();
        let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
        let quads = painted_in(cx, placed.mask);
        let visible = (0..contactsheet::SPROCKET_COLUMNS)
            .filter(|&column| {
                let (x, _, w, _) = contactsheet::sprocket_rect(0, column);
                x < contactsheet::CANVAS_WIDTH - contactsheet::BORDER
                    && x + w > contactsheet::BORDER
            })
            .count()
            * contactsheet::SPROCKET_ROWS.len();
        assert_eq!(
            counted(&quads, contactsheet::light(reading), Some(0xff)),
            visible,
            "animates={animates}: the sprockets stay opaque"
        );
        assert_eq!(contactsheet::sun_radius(2, 0), 9.);
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "animates={animates}: a canvas asks for no frame");
        seen.push((plate, canvas, project, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no film canvas is drawn.
fn assert_contactsheet_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(contactsheet::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_contactsheet(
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
        cx.debug_bounds("identity-contactsheet").is_none(),
        "no accepted slot draws no film plate"
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 387.);
    assert_eq!(placed.rect.height(), 109.);
}

/// At 200% text the grown plate keeps a wide CJK heading and the host line
/// inside it, with the film canvas centred in the grown box (AX-02).
#[gpui::test]
fn contactsheet_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(contactsheet::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_contactsheet(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 387.);
    assert!(placed.rect.height() > 109.);
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project");
    assert!(project.left() >= px(placed.rect.left));
    assert!(project.right() <= px(placed.rect.right));
    assert!(project.top() >= px(placed.rect.top));
    assert!(project.bottom() <= px(placed.rect.bottom));
    let host = cx
        .debug_bounds("identity-host")
        .expect("the grown plate draws its host");
    assert!(host.left() >= px(placed.rect.left));
    assert!(host.right() <= px(placed.rect.right));
    assert!(host.top() >= px(placed.rect.top));
    assert!(host.bottom() <= px(placed.rect.bottom));
    let canvas = cx
        .debug_bounds("identity-contactsheet")
        .expect("the grown plate draws its film canvas");
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
}
