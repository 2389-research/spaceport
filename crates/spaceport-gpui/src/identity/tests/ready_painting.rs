// ABOUTME: Pins Ready's painter through the real GPUI window: the surround, screen, PET glyph, pixel words, cursor and folded strip.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::selector;
use crate::identity::ready;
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

/// The body size Ready's words are shaped at in the window: the Atlas 2 × 2
/// pixel line, 14 px.
const BODY: f32 = 14.;

/// One Ready badge on an empty plate, drawn at one text size, colour mode and
/// cadence.
struct Plate {
    /// The handoff clip box, when a travel is cutting the plate.
    clip: Option<Rect>,
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Ready blinks its block cursor only on the expanded plate.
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

/// Draws one Ready plate at `density`, `text_size`, `color_mode` and `animates`.
fn draw_ready(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    draw_ready_clip(cx, identity, density, text_size, color_mode, animates, None)
}

/// Draws one Ready plate cut by an explicit handoff `clip`, for the travel
/// anchoring test.
fn draw_ready_clip(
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

/// Fixture 01's Ready identity: R = 0, F = 1, C = 0, E = 1, D = 3750142791.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(ready::TREATMENT).unwrap())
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

/// The expanded plate's screen canvas covers the measured mask and the folded
/// selectors are absent.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-ready")
        .expect("the expanded plate draws its screen canvas");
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
        cx.debug_bounds("identity-ready-tab").is_none(),
        "the expanded plate never draws the folded strip"
    );
    assert!(
        cx.debug_bounds("identity-ready-icon").is_none(),
        "the expanded plate draws its pet in the screen canvas"
    );
}

/// The expanded words: the pixel title at the centred title box, the oversized
/// host, the TAB line and the READY prompt.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its title");
    assert!(close(project.left(), rect.left + 16.5), "{project:?}");
    assert!(
        close(project.top(), rect.top + ready::TITLE_TOP),
        "{project:?}"
    );
    assert!(close(project.size.width, 322.), "{project:?}");
    assert!(close(project.size.height, 14.), "{project:?}");
    assert!(f32::from(project.right()) <= rect.left + ready::TEXT_LEAD + ready::TITLE_COLUMN,);
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its host line");
    assert!(close(host.left(), rect.left + ready::HOST_LEAD));
    assert!(close(host.top(), rect.top + ready::host_top(BODY)));
    assert!(close(host.size.height, 28.));
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate draws its TAB line");
    assert!(close(ordinal.left(), rect.left + ready::TAB_LEAD));
    assert!(close(ordinal.top(), rect.top + ready::tab_top(BODY)));
    assert!(
        f32::from(ordinal.right()) <= rect.left + ready::PLATE_WIDTH - ready::SCREEN_SIDE,
        "the TAB line stays inside the screen: {ordinal:?}"
    );
    let prompt = cx
        .debug_bounds("identity-ready-prompt")
        .expect("the expanded plate draws its READY prompt");
    assert!(close(prompt.left(), rect.left + ready::READY_LEAD));
    assert!(close(prompt.top(), rect.top + ready::ready_top(BODY)));
    assert!(
        cx.debug_bounds(selector(Role::Code)).is_none(),
        "the expanded plate prints no extra code beside the ordinal"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

#[gpui::test]
fn ready_draws_the_plate_its_screen_pet_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_ready(
        cx,
        identity(),
        Density::Expanded,
        BODY,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 355.);
    assert_eq!(placed.rect.height(), 110.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 1, C = 0, E = 1, D = 3750142791.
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
        (0, 1, 0, 1, 3_750_142_791)
    );
    assert_eq!(
        ready::pet_mask(inputs.form, inputs.cut),
        &[102, 255, 255, 255, 126, 60, 24, 0]
    );
    // The plate paints the dark screen, the bright surround, pet and cursor,
    // and the role inks of the pixel words; it paints no gradient.
    let theme = crate::config::Theme::default();
    let reading = super::ready::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = ready::hue(Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground) >= 1,
        "the screen is painted"
    );
    assert!(
        counted(&quads, ready::phosphor_ink(reading, ColorMode::Full, hue)) >= 1,
        "the surround, pet and cursor take the bright phosphor"
    );
    assert!(
        counted(&quads, reading.text) >= 1,
        "the title and ordinal paint"
    );
    assert!(
        counted(&quads, reading.muted) >= 1,
        "the host and TAB label paint"
    );
    let count = ready::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= ready::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen window asks for no frame");
    assert_ready_empty_slot(cx);
}

#[gpui::test]
fn ready_draws_the_folded_tab_with_the_pet_and_shared_line(cx: &mut TestAppContext) {
    let (cx, placed, plate) =
        draw_ready(cx, identity(), Density::Tab, BODY, ColorMode::Full, false);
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
        .expect("the folded tab draws its pet box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + ready::TAB.inset));
    let icon = cx
        .debug_bounds("identity-ready-icon")
        .expect("the folded tab draws its mini pet");
    assert!(close(icon.left(), f32::from(mark.left())));
    assert!(close(icon.top(), f32::from(mark.top())));
    assert!(close(icon.size.width, f32::from(mark.size.width)));
    assert!(close(icon.size.height, f32::from(mark.size.height)));
    let strip = cx
        .debug_bounds("identity-ready-tab")
        .expect("the folded tab draws its strip");
    assert!(close(strip.left(), placed.rect.left + 1.));
    assert!(close(strip.top(), placed.rect.top + 1.));
    assert!(close(strip.size.width, placed.rect.width() - 2.));
    assert!(close(strip.size.height, placed.rect.height() - 2.));
    assert!(
        cx.debug_bounds("identity-ready").is_none(),
        "the folded tab never draws the expanded screen"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the title line"
    );
    // The shared line sits in the title column between the 26 px pet box and
    // the trailing 8 px inset.
    let (title_x, title_w) = ready::tab_title_box(placed.rect.width());
    assert!(title_w > 0.);
    let icon_right = placed.rect.left + ready::TAB.inset + ready::TAB.mark;
    let right = placed.rect.left + title_x + title_w;
    for part in &placed.display.line {
        let drawn = cx
            .debug_bounds(selector(part.role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(part.role)));
        assert!(
            f32::from(drawn.left()) >= icon_right + 1.,
            "{:?} crossed the pet box: {drawn:?}",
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
    assert!(cx.debug_bounds("identity-stub").is_none());
    let count = ready::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert!(count <= ready::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn ready_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) = draw_ready(cx, identity(), Density::Expanded, BODY, mode, false);
        let canvas = cx
            .debug_bounds("identity-ready")
            .unwrap_or_else(|| panic!("{mode:?}: no screen canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no title is drawn"));
        assert_eq!(plate.size.width, px(355.));
        assert_eq!(plate.size.height, px(110.));
        assert_eq!(placed.mask, ready::art_box(placed.rect));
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
        let (cx, placed, plate) = draw_ready(
            cx,
            identity(),
            Density::Expanded,
            BODY,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-ready")
            .unwrap_or_else(|| panic!("animates={animates}: no canvas"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no title"));
        let prompt = cx
            .debug_bounds("identity-ready-prompt")
            .unwrap_or_else(|| panic!("animates={animates}: no prompt"));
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
        seen.push((plate, canvas, project, prompt, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
    assert_eq!(ready::clock(false, Density::Expanded), 0.);
    assert_eq!(ready::clock(true, Density::Tab), 0.);
    assert!(
        ready::cursor_visible(0.),
        "the paused plate stands at the rest frame"
    );
    assert!(!ready::cursor_visible(0.6));
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no surround, screen, pet or cursor is drawn.
fn assert_ready_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(ready::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_ready(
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
        "the TAB line stays"
    );
    assert!(cx.debug_bounds("identity-ready-prompt").is_some());
    assert!(
        cx.debug_bounds("identity-ready").is_none(),
        "no accepted slot draws no screen"
    );
    assert!(cx.debug_bounds("identity-ready-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 355.);
    assert_eq!(placed.rect.height(), 110.);
    // The folded tab also keeps its words and its art box without its strip.
    let (cx, tab, tab_plate) = draw_ready(cx, identity, Density::Tab, BODY, ColorMode::Full, false);
    check_plate(tab_plate, &tab);
    assert!(cx.debug_bounds("identity-ready-icon").is_none());
    assert!(cx.debug_bounds("identity-ready-tab").is_none());
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
}

/// At 200% text the grown plate keeps a wide CJK title, the host line, the TAB
/// line and the READY prompt inside it, with the screen growing in height
/// (AX-02).
#[gpui::test]
fn ready_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(ready::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_ready(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 355.);
    let expected = ready::plate_height(big);
    assert!(placed.rect.height() > ready::PLATE_HEIGHT);
    assert!(
        (placed.rect.height() - expected).abs() < 0.01,
        "the grown plate {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, ready::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::Ready, big),
        placed.rect.height()
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its title");
    let fitted = placed
        .display
        .project
        .clone()
        .expect("the grown plate keeps its project line");
    assert!(!ready::title_bitmap_supports(&fitted));
    let title_left = placed.rect.left + ready::TEXT_LEAD;
    let title_right = title_left + ready::TITLE_COLUMN;
    assert!(
        f32::from(project.left()) >= title_left - 1.
            && f32::from(project.right()) <= title_right + 1.,
        "the CJK title crossed the title column: {project:?}"
    );
    let title_top = placed.rect.top + ready::TITLE_TOP;
    assert!(project.top() >= px(title_top - 1.));
    assert!(project.bottom() <= px(title_top + ready::title_row_height(big) + 1.));
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the grown plate draws its host");
    assert!(host.left() >= px(placed.rect.left) && host.right() <= px(placed.rect.right));
    assert!(host.top() >= px(placed.rect.top + ready::host_top(big) - 1.));
    assert!(
        f32::from(host.size.height) >= ready::host_size(big) - 0.5,
        "the host is shorter than the Atlas scale: {:?}",
        host.size.height
    );
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the grown plate draws its TAB line");
    assert!(ordinal.left() >= px(placed.rect.left));
    assert!(ordinal.right() <= px(placed.rect.right));
    let prompt = cx
        .debug_bounds("identity-ready-prompt")
        .expect("the grown plate draws its READY prompt");
    assert!(prompt.top() >= px(placed.rect.top + ready::ready_top(big) - 1.));
    assert!(prompt.bottom() <= px(placed.rect.bottom));
    let canvas = cx
        .debug_bounds("identity-ready")
        .expect("the grown plate draws its screen canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// During the reveal/fold travel the handoff cuts the badge to the moving clip
/// box; the screen, pet, words and prompt stay anchored to the destination
/// plate rect instead of sliding and reflowing with the clip (MT-01).
#[gpui::test]
fn ready_anchors_art_and_words_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_ready(
        cx,
        identity(),
        Density::Expanded,
        BODY,
        ColorMode::Full,
        true,
    );
    let project = cx.debug_bounds("identity-project").expect("title drawn");
    let host = cx.debug_bounds(selector(Role::Host)).expect("host drawn");
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("ordinal drawn");
    let prompt = cx
        .debug_bounds("identity-ready-prompt")
        .expect("prompt drawn");
    let canvas = cx.debug_bounds("identity-ready").expect("screen drawn");
    let clip = Rect {
        left: placed.rect.left + 70.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, badge) = draw_ready_clip(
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
            "title",
            project,
            cx.debug_bounds("identity-project")
                .expect("title drawn clipped"),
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
            "prompt",
            prompt,
            cx.debug_bounds("identity-ready-prompt")
                .expect("prompt drawn clipped"),
        ),
        (
            "canvas",
            canvas,
            cx.debug_bounds("identity-ready")
                .expect("screen drawn clipped"),
        ),
    ] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}

/// The folded tab's strip, pet box and line stay anchored to the destination
/// plate while the handoff cuts the badge.
#[gpui::test]
fn ready_tab_stays_anchored_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_ready(cx, identity(), Density::Tab, BODY, ColorMode::Full, true);
    let strip = cx
        .debug_bounds("identity-ready-tab")
        .expect("tab strip drawn");
    let icon = cx.debug_bounds("identity-mark").expect("tab pet drawn");
    let clip = Rect {
        left: placed.rect.left + 20.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, _) = draw_ready_clip(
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
        .debug_bounds("identity-ready-tab")
        .expect("tab strip drawn clipped");
    let icon_after = cx
        .debug_bounds("identity-mark")
        .expect("tab pet drawn clipped");
    for (name, before, after) in [("strip", strip, strip_after), ("pet", icon, icon_after)] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}
