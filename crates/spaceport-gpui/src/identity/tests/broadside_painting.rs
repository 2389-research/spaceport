// ABOUTME: Draws Broadside's painter through the real GPUI window: the plate, art box, words, tilt and folded square.
// ABOUTME: The harness reads element bounds and painted quads only, so the geometry and inks stay pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::broadside;
use crate::window::identity::shaped;
use display::{Density, Role, Style};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, TestAppContext, VisualTestContext, Window, div, prelude::*, px, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

// The GPUI test harness exposes element bounds and painted quads, not painted
// paths: the disc, corridor wedges, shards and title glyphs are exercised here
// through the real painter, while their geometry, inks and contrast floors are
// pinned headless in `tests/broadside.rs` and `tests/broadside_colours.rs`.

/// One Broadside badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Broadside moves its white wedge only on the expanded plate.
    animates: bool,
    /// The colour mode the plate paints with.
    color_mode: ColorMode,
    /// The plate, shard box and list the measure step returned.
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

/// Draws one Broadside plate at `density`, `text_size` and `color_mode`,
/// answering the placement, the plate the window painted and the context its
/// window is drawn in.
fn draw_broadside(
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

/// Fixture 01's Broadside identity: R = 0, F = 1 (two shards at -0.8 rad),
/// C = 0, D = 1393523891.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(broadside::TREATMENT).unwrap())
}

/// Row 04's Broadside identity: R = 4, so F = 0 (one shard) and C = 0.
fn single_identity() -> state::Commit {
    commit(3, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(broadside::TREATMENT).unwrap())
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

/// The expanded plate's own canvas covers the measured art box, and the
/// density's selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-broadside")
        .expect("the expanded plate draws its art");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx.debug_bounds("identity-mark").expect("the art's box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-broadside-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The ordinal is printed inside the disc, the host and code along the head and
/// the tilted title along the foot, each inside the plate and clear of the
/// trailing room.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let disc = broadside::disc_box(rect);
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the expanded plate prints the ordinal inside the disc");
    let (disc_cx, disc_cy) = (disc.left + disc.width() / 2., disc.top + disc.height() / 2.);
    let (ordinal_cx, ordinal_cy) = (
        f32::from(ordinal.left()) + f32::from(ordinal.size.width) / 2.,
        f32::from(ordinal.top()) + f32::from(ordinal.size.height) / 2.,
    );
    assert!(
        (ordinal_cx - disc_cx).abs() <= 0.25,
        "the ordinal is centred in the disc across: {ordinal_cx} against {disc_cx}"
    );
    assert!(
        (ordinal_cy - disc_cy).abs() <= 0.25,
        "the ordinal is centred in the disc down: {ordinal_cy} against {disc_cy}"
    );
    assert!(
        (f32::from(ordinal.left()) - disc.left).abs() <= 0.25
            && (f32::from(ordinal.right()) - disc.right).abs() <= 0.25,
        "the ordinal's box is not the painted disc's: {ordinal:?} in {disc:?}"
    );
    assert!(
        (f32::from(ordinal.top()) - disc.top).abs() <= 0.25
            && (f32::from(ordinal.bottom()) - disc.bottom).abs() <= 0.25,
        "the ordinal's box is not the painted disc's: {ordinal:?} in {disc:?}"
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its tilted project title");
    assert!(
        close(project.left(), rect.left + broadside::TEXT_LEAD),
        "the title starts at the lead past the disc"
    );
    assert!(
        f32::from(project.right()) <= rect.right - broadside::TEXT_TRAIL + 0.5,
        "the title crossed the shard room: {project:?}"
    );
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(rect.bottom));
    let size = broadside::PROJECT_SCALE * TEXT_SIZE;
    let rise = broadside::title_rise(broadside::text_room(rect));
    let baseline = broadside::title_anchor(rect).1 - rect.top;
    assert!(
        close(project.top(), rect.top + baseline - size - rise),
        "the title's box starts where the tilted run's bounds start"
    );
    // The head band is the body's own line height, and the title's box stays
    // below it, so the words stand on the plain plate (AX-02).
    let head = broadside::head_band(rect, TEXT_SIZE);
    assert!(
        project.top() >= px(head.bottom) - px(0.5),
        "the title reaches the head band: {project:?} against {head:?}"
    );
    for part in placed
        .display
        .line
        .iter()
        .filter(|part| part.role != Role::Ordinal)
    {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(
            f32::from(drawn.left()) >= rect.left + broadside::TEXT_LEAD - 0.5,
            "{selector} starts before the lead: {drawn:?}"
        );
        assert!(drawn.left() >= px(rect.left) && drawn.right() <= px(rect.right));
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            f32::from(drawn.right()) <= rect.right - broadside::TEXT_TRAIL + 0.5,
            "{selector} at {drawn:?} crossed the trailing room"
        );
        assert!(
            (f32::from(drawn.size.height) - measure::body_height(TEXT_SIZE)).abs() <= 0.6,
            "{selector} is not the body's line height: {drawn:?}"
        );
        assert!(
            f32::from(drawn.bottom()) <= head.bottom + 0.5,
            "{selector} outgrew the head band: {drawn:?} against {head:?}"
        );
    }
}

#[gpui::test]
fn broadside_draws_the_disc_the_wedges_the_shards_and_the_tilted_title(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_broadside(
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
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // A painted-op check: the badge paints its ground quad across the plate.
    let config = crate::config::Config::default();
    let theme = crate::config::Theme::default();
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
    let ground = paint::reading(&placed, &ink).ground;
    let plate_ground = cx.update(|window, _| {
        let scale = window.scale_factor();
        let target = gpui::rgb(ground);
        let wanted = placed.rect;
        window.painted_quads().into_iter().any(|quad| {
            let Some(solid) = quad.background.as_solid().map(gpui::Rgba::from) else {
                return false;
            };
            let near = |a: f32, b: f32| (a - b).abs() <= 3. / 255.;
            near(solid.r, target.r)
                && near(solid.g, target.g)
                && near(solid.b, target.b)
                && solid.a > 0.5
                && quad.bounds.origin.x.0 <= wanted.left * scale + 2.
                && quad.bounds.origin.y.0 <= wanted.top * scale + 2.
                && quad.bounds.origin.x.0 + quad.bounds.size.width.0 >= wanted.right * scale - 2.
                && quad.bounds.origin.y.0 + quad.bounds.size.height.0 >= wanted.bottom * scale - 2.
        })
    });
    assert!(
        plate_ground,
        "the badge paints its ground quad across the plate"
    );
    // The pinned fixture-01 frame: R = 0, F = 1 (two shards at -0.8 rad),
    // C = 0, E = 1, D = 1393523891.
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
        (0, 1, 0, 1, 1_393_523_891)
    );
    assert_eq!(broadside::shard_count(inputs.form), 2);
    assert_eq!(broadside::shard_angle(inputs.form, inputs.cut), -0.8);
    // The plate paints the model's bounded operations: the disc, the two
    // diagonal wedges and the white wedge, plus the two shards. No wall-clock
    // timing: the native frame and GPU cost stays owed on #1384.
    let count = broadside::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= broadside::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 4 + 2, "the pinned frame's bounded operation count");
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Broadside draws no Waybill stub"
    );
    // The frozen frame asks for no frame of its own in this harness; the
    // window's spinning path is pinned in `window::tests::identity::motion`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_broadside_empty_slot(cx);
}

#[gpui::test]
fn broadside_draws_the_folded_tab_with_its_fitted_shards(cx: &mut TestAppContext) {
    // Row 04 holds R = 4, so F = 0 (one shard) and C = 0: the folded tab fits
    // one cut paper shard into its 20-unit square.
    let (cx, placed, plate) = draw_broadside(
        cx,
        single_identity(),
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
        .expect("row 04 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (0, 0));
    assert_eq!(broadside::shard_count(inputs.form), 1);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its shard box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-broadside-tab")
        .expect("the folded tab draws its fitted shards");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-broadside").is_none(),
        "the folded tab never draws the expanded selector"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project title"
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
    let count = broadside::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert_eq!(count, 1, "the folded tab draws the fitted shards alone");
    let gap = broadside::tab_gap(inputs.form, inputs.cut);
    assert!(gap > 0.);
}

#[gpui::test]
fn broadside_draws_all_four_single_shard_angles(cx: &mut TestAppContext) {
    // PRD §43: "Check all four single-shard angles." Rows 04, 07, 13 and 19
    // hold dyes 4, 9, 14 and 19, so F = 0 and C runs 0, 1, 2, 3.
    for (index, cut) in [(3_usize, 0u8), (6, 1), (12, 2), (18, 3)] {
        let identity = commit(index, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
            .at_treatment(Treatment::new(broadside::TREATMENT).unwrap());
        for density in [Density::Expanded, Density::Tab] {
            let (cx, placed, plate) = draw_broadside(
                cx,
                identity.clone(),
                density,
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
                .expect("the row holds an accepted dye");
            assert_eq!(inputs.form, 0, "row {:02}", index + 1);
            assert_eq!(inputs.cut, cut, "row {:02}", index + 1);
            assert_eq!(broadside::shard_count(0), 1);
            assert!(
                (broadside::shard_angle(0, cut) - 0.73 * f32::from(cut)).abs() < 1e-6,
                "row {:02}: one shard at {cut} x 0.73 rad",
                index + 1
            );
            let selector = match density {
                Density::Expanded => "identity-broadside",
                Density::Tab => "identity-broadside-tab",
            };
            assert!(
                cx.debug_bounds(selector).is_some(),
                "row {:02} {density:?}: the shard is drawn",
                index + 1
            );
        }
    }
}

#[gpui::test]
fn broadside_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_broadside(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-broadside")
            .unwrap_or_else(|| panic!("{mode:?}: no art is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(390.));
        assert_eq!(plate.size.height, px(108.));
        assert_eq!(placed.mask, broadside::art_box(placed.rect));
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
    // art box, ordinal, host line and title, and the reduced-motion frame has
    // every word inside the plate: only the separate white wedge moves inside
    // the canvas, and it stands at phase zero when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_broadside(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-broadside")
            .unwrap_or_else(|| panic!("animates={animates}: no art"));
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
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the disc box stay, and no disc, wedges or shards are drawn.
fn assert_broadside_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(broadside::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_broadside(
        cx,
        identity,
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    assert!(
        cx.debug_bounds("identity-broadside").is_none(),
        "no accepted slot draws no disc, wedges or shards"
    );
    assert!(cx.debug_bounds("identity-broadside-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 390.);
    assert_eq!(placed.rect.height(), 108.);
}

/// At 200% text the grown plate keeps a wide CJK heading, the host line and the
/// ordinal inside the disc and the plate (AX-02).
#[gpui::test]
fn broadside_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(broadside::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_broadside(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 390.);
    let content = measure::body_height(broadside::PROJECT_SCALE * big)
        + measure::body_height(big)
        + broadside::EXPANDED.gap;
    assert!(placed.rect.height() > broadside::EXPANDED.height);
    assert!(
        content + 2. * broadside::V_PAD <= placed.rect.height() + 0.01,
        "the grown plate {} keeps the model's words {content} and padding",
        placed.rect.height()
    );
    assert!(
        (placed.rect.height() - measure::expanded_height(Style::Broadside, big)).abs() < 0.01,
        "the grown plate reserves the tilted title's rise"
    );
    assert_eq!(placed.mask, broadside::art_box(placed.rect));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its title");
    assert!(
        f32::from(project.right()) <= placed.rect.right - broadside::TEXT_TRAIL + 0.5,
        "the CJK heading crossed the shard room: {project:?}"
    );
    assert!(
        project.top() >= px(placed.rect.top),
        "the grown title left the plate: {project:?}"
    );
    assert!(
        project.bottom() <= px(placed.rect.bottom),
        "the grown title left the foot: {project:?}"
    );
    let size = broadside::PROJECT_SCALE * big;
    let rise = broadside::title_rise(broadside::text_room(placed.rect));
    let baseline = broadside::title_anchor(placed.rect).1 - placed.rect.top;
    assert!(
        close(project.top(), placed.rect.top + baseline - size - rise),
        "the grown title's box starts where the tilted run's bounds start"
    );
    let head = broadside::head_band(placed.rect, big);
    assert!(
        project.top() >= px(head.bottom) - px(0.5),
        "the grown title reaches the head band: {project:?} against {head:?}"
    );
    // The ordinal sits exactly in the grown disc and the disc inside the plate.
    let disc = broadside::disc_box(placed.rect);
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the grown plate prints the ordinal in the disc");
    assert!((f32::from(ordinal.left()) - disc.left).abs() <= 0.25);
    assert!((f32::from(ordinal.right()) - disc.right).abs() <= 0.25);
    assert!((f32::from(ordinal.top()) - disc.top).abs() <= 0.25);
    assert!((f32::from(ordinal.bottom()) - disc.bottom).abs() <= 0.25);
    // Every part of the host line stays inside the grown plate.
    for part in placed
        .display
        .line
        .iter()
        .filter(|part| part.role != Role::Ordinal)
    {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        assert!(
            f32::from(drawn.right()) <= placed.rect.right - broadside::TEXT_TRAIL + 0.5,
            "{selector} crossed the shard room: {drawn:?}"
        );
        let host_height = f32::from(drawn.size.height);
        assert!(
            (host_height - measure::body_height(big)).abs() <= 0.6,
            "{selector} is not the body's line height: {host_height}"
        );
        assert!(
            f32::from(drawn.bottom()) <= broadside::head_band(placed.rect, big).bottom + 0.5,
            "{selector} outgrew the head band: {drawn:?}"
        );
    }
    // The canvas covers the grown plate and the disc and shards scale with it.
    let canvas = cx
        .debug_bounds("identity-broadside")
        .expect("the grown plate draws its art");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}
