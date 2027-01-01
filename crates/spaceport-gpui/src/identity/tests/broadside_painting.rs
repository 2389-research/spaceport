// ABOUTME: Draws Broadside's painter through the real GPUI window: the clipped plate, art, host, caption and folded shard box.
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
// paths: the clipped plate, the disc, slab, band, title box, shards, wedge and
// tilted host glyphs are exercised here through the real painter, while their
// geometry, inks and contrast floors are pinned headless in `tests/broadside.rs`
// and `tests/broadside_colours.rs`.

/// One Broadside badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Broadside moves its paper wedge only on the expanded plate.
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
/// C = 0, E = 1, D = 1393523891.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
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

/// The clipped plate layer covers the whole plate, and the art canvas and the
/// host canvas do too, under their own selectors.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    for selector in ["identity-broadside-plate", "identity-broadside"] {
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
        cx.debug_bounds("identity-broadside-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
    let host = cx
        .debug_bounds("identity-host")
        .expect("the expanded plate draws its oversized host");
    assert!(close(host.left(), placed.rect.left));
    assert!(close(host.size.width, placed.rect.width()));
}

/// The caption row — the project and the code, right-anchored in the caption's
/// 135 px room — and the ordinal fitted inside the disc, inside the plate.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its caption");
    assert!(
        f32::from(project.left()) >= rect.left - 0.5,
        "the caption left the plate: {project:?}"
    );
    assert!(
        f32::from(project.right()) <= rect.right - broadside::TEXT_TRAIL + 0.5,
        "the caption crossed the trailing margin: {project:?}"
    );
    assert!(project.top() >= px(rect.top) && project.bottom() <= px(rect.bottom));
    // The caption's line stands below the ink slab's lowest point.
    let slab_foot = rect.top + broadside::SLAB_FOOT;
    assert!(
        project.top() >= px(slab_foot - 0.5),
        "the caption at {project:?} reaches the ink slab at {slab_foot}"
    );
    if let Some(code) = cx.debug_bounds("identity-code") {
        assert!(
            f32::from(code.right()) <= rect.right - broadside::TEXT_TRAIL + 0.5,
            "the code crossed the trailing margin: {code:?}"
        );
        assert!(
            code.left() >= project.right() - px(0.5),
            "the code overlaps the caption: {code:?} against {project:?}"
        );
        assert!(code.top() >= px(rect.top) && code.bottom() <= px(rect.bottom));
    }
    let disc = broadside::disc_box(rect);
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the expanded plate prints the ordinal inside the disc");
    assert!(
        (f32::from(ordinal.left()) - disc.left).abs() <= 0.5
            && (f32::from(ordinal.right()) - disc.right).abs() <= 0.5,
        "the ordinal's box is not the painted disc's: {ordinal:?} in {disc:?}"
    );
    assert!(
        (f32::from(ordinal.top()) - disc.top).abs() <= 0.5
            && (f32::from(ordinal.bottom()) - disc.bottom).abs() <= 0.5,
        "the ordinal's box is not the painted disc's: {ordinal:?} in {disc:?}"
    );
}

#[gpui::test]
fn broadside_draws_the_clipped_plate_the_art_the_host_and_the_caption(cx: &mut TestAppContext) {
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
    // The plate paints the model's bounded operations: its own fill and edge,
    // the disc, slab, band and title box, the host's line, two shards, the
    // wedge, the ordinal's line and the caption's project and code. No
    // wall-clock timing: the native frame and GPU cost stays owed on #1384.
    let count = broadside::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= broadside::MAX_PRIMITIVES, "{count}");
    assert_eq!(count, 11 + 2, "the pinned frame's bounded operation count");
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Broadside draws no Waybill stub"
    );
    // The wedge is frozen at rest, and the canvas asks for no frame of its own:
    // the window's spinning path is pinned in `window::tests::identity::motion`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_broadside_empty_slot(cx);
}

#[gpui::test]
fn the_caption_row_is_right_anchored_in_its_room_so_it_never_crosses_the_edge(
    cx: &mut TestAppContext,
) {
    // A short caption sits at the trailing margin, and an elided project plus
    // its code stays inside the plate: the row is right-anchored in the caption
    // room rather than fixed at the Atlas's x = 243 (AX-02).
    for headline in ["agent-tubes", "Sidebar rewrite and review"] {
        let identity = commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
            .at_treatment(Treatment::new(broadside::TREATMENT).unwrap());
        let (cx, placed, plate) = draw_broadside(
            cx,
            identity,
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            false,
        );
        check_plate(plate, &placed);
        let rect = placed.rect;
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{headline:?}: no caption"));
        let code = cx
            .debug_bounds("identity-code")
            .unwrap_or_else(|| panic!("{headline:?}: no code"));
        assert!(
            close(code.right(), rect.right - broadside::TEXT_TRAIL),
            "{headline:?}: the row is right-anchored at the trailing margin: {code:?}"
        );
        assert!(
            f32::from(project.left()) >= rect.left,
            "{headline:?}: the caption left the plate: {project:?}"
        );
        assert!(code.left() >= project.right() - px(0.5));
    }
}

#[gpui::test]
fn broadside_draws_the_folded_tab_with_the_mini_canvas_shards(cx: &mut TestAppContext) {
    // Row 04 holds R = 4, so F = 0 (one shard) and C = 0: the folded tab draws
    // `shard(14, 14, 10, A)` in its 26 px box.
    let identity = commit(3, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(broadside::TREATMENT).unwrap());
    let (cx, placed, plate) = draw_broadside(
        cx,
        identity,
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
        .expect("the folded tab draws its mini canvas shards");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-broadside").is_none(),
        "the folded tab never draws the expanded art selector"
    );
    assert!(
        cx.debug_bounds("identity-broadside-plate").is_none(),
        "the folded tab is the badge's own rounded plate"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project caption"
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
    assert_eq!(
        count, 1,
        "the folded tab draws the mini canvas's shards alone"
    );
}

#[gpui::test]
fn broadside_draws_all_four_single_shard_angles(cx: &mut TestAppContext) {
    // "Check all four single-shard angles." Rows 04, 07, 13 and 19 hold dyes
    // 4, 9, 14 and 19, so F = 0 and C runs 0, 1, 2, 3.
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
                "row {:02} {density:?}: the shards are drawn",
                index + 1
            );
        }
    }
}

#[gpui::test]
fn broadside_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (
        ColorMode,
        Bounds<Pixels>,
        Bounds<Pixels>,
        Bounds<Pixels>,
        Bounds<Pixels>,
        Bounds<Pixels>,
    );
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_broadside(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let art = cx
            .debug_bounds("identity-broadside")
            .unwrap_or_else(|| panic!("{mode:?}: no art is drawn"));
        let host = cx
            .debug_bounds("identity-host")
            .unwrap_or_else(|| panic!("{mode:?}: no host is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no caption is drawn"));
        let ordinal = cx
            .debug_bounds("identity-ordinal")
            .unwrap_or_else(|| panic!("{mode:?}: no ordinal is drawn"));
        assert_eq!(plate.size.width, px(390.));
        assert_eq!(plate.size.height, px(108.));
        assert_eq!(placed.mask, broadside::art_box(placed.rect));
        drawn.push((mode, plate, art, host, project, ordinal));
    }
    let found = |want: ColorMode| {
        drawn
            .iter()
            .find(|(mode, ..)| *mode == want)
            .map(|(_, plate, art, host, project, ordinal)| {
                (*plate, *art, *host, *project, *ordinal)
            })
            .unwrap()
    };
    let full = found(ColorMode::Full);
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        assert_eq!(found(mode), full, "{mode:?}");
    }
}

#[gpui::test]
fn the_reduced_motion_frame_reads_the_same_words_as_a_running_one(cx: &mut TestAppContext) {
    // A working agent's corner and a paused one draw the same plate, art box,
    // host, caption and ordinal, and the reduced-motion frame has every word
    // inside the plate: only the paper wedge inside the canvas moves, and it
    // stands at phase zero when paused.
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
        let art = cx
            .debug_bounds("identity-broadside")
            .unwrap_or_else(|| panic!("animates={animates}: no art"));
        let host = cx
            .debug_bounds("identity-host")
            .unwrap_or_else(|| panic!("animates={animates}: no host"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no caption"));
        let code = cx
            .debug_bounds("identity-code")
            .unwrap_or_else(|| panic!("animates={animates}: no code"));
        let ordinal = cx
            .debug_bounds("identity-ordinal")
            .unwrap_or_else(|| panic!("animates={animates}: no ordinal"));
        for drawn in [project, code] {
            assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
            assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        }
        // The ordinal's box is the radius-52 disc, which overhangs the plate's
        // leading and top edges; its centre (the painted number's anchor) stays
        // on the plate.
        let disc = broadside::disc_box(placed.rect);
        assert!((f32::from(ordinal.left()) - disc.left).abs() <= 0.5);
        assert!((f32::from(ordinal.top()) - disc.top).abs() <= 0.5);
        let centre_x = ordinal.left() + ordinal.size.width / 2.;
        let centre_y = ordinal.top() + ordinal.size.height / 2.;
        assert!(centre_x > px(placed.rect.left) && centre_x < px(placed.rect.right));
        assert!(centre_y > px(placed.rect.top) && centre_y < px(placed.rect.bottom));
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "animates={animates}: a canvas asks for no frame");
        seen.push((plate, art, host, project, ordinal));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
}

/// A workspace that holds every slot has no accepted dye: the clipped plate and
/// its words stay, and no disc, slab, band, title box, shards or wedge are drawn
/// (H-06).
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
    assert!(
        cx.debug_bounds("identity-broadside-plate").is_some(),
        "the clipped plate is still drawn"
    );
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    assert!(
        cx.debug_bounds("identity-broadside").is_none(),
        "no accepted slot draws no disc, slab, band, box, shards or wedge"
    );
    assert!(cx.debug_bounds("identity-broadside-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 390.);
    assert_eq!(placed.rect.height(), 108.);
}

/// At 200% text the grown plate stretches the sheet with it: the host's canvas,
/// the caption and the ordinal stay inside the grown plate (AX-02).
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
        "the grown plate reserves the stretched title box's height"
    );
    assert_eq!(placed.mask, broadside::art_box(placed.rect));
    let host = cx
        .debug_bounds("identity-host")
        .expect("the grown plate draws its oversized host");
    assert!(close(host.size.width, placed.rect.width()));
    assert!(close(host.size.height, placed.rect.height()));
    // The caption's line stays below the stretched ink slab and inside the foot.
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its caption");
    assert!(
        f32::from(project.right()) <= placed.rect.right - broadside::TEXT_TRAIL + 0.5,
        "the CJK caption crossed the trailing margin: {project:?}"
    );
    let slab_foot =
        placed.rect.top + broadside::SLAB_FOOT * placed.rect.height() / broadside::PLATE_HEIGHT;
    assert!(
        project.top() >= px(slab_foot - 0.5),
        "the grown caption at {project:?} reaches the stretched ink slab at {slab_foot}"
    );
    assert!(
        project.bottom() <= px(placed.rect.bottom),
        "the grown caption left the foot: {project:?}"
    );
    let code = cx
        .debug_bounds("identity-code")
        .expect("the grown plate draws its code");
    assert!(f32::from(code.right()) <= placed.rect.right - broadside::TEXT_TRAIL + 0.5);
    assert!(code.left() >= project.right() - px(0.5));
    // The ordinal sits exactly in the stretched disc, inside the plate.
    let disc = broadside::disc_box(placed.rect);
    let ordinal = cx
        .debug_bounds("identity-ordinal")
        .expect("the grown plate prints the ordinal in the disc");
    assert!((f32::from(ordinal.left()) - disc.left).abs() <= 0.5);
    assert!((f32::from(ordinal.right()) - disc.right).abs() <= 0.5);
    assert!((f32::from(ordinal.top()) - disc.top).abs() <= 0.5);
    assert!((f32::from(ordinal.bottom()) - disc.bottom).abs() <= 0.5);
    // The radius-52 disc overhangs the top edge by 5 units stretched with the
    // plate, and the clip cuts it.
    let uy = placed.rect.height() / broadside::PLATE_HEIGHT;
    assert!((disc.top - (placed.rect.top - 5. * uy)).abs() <= 0.5);
    assert!(disc.bottom <= placed.rect.bottom);
    // The whole plate is the art canvas's bounds and the display words are all
    // drawn, as the shared painter contract reads.
    let canvas = cx
        .debug_bounds("identity-broadside")
        .expect("the grown plate draws its art");
    assert!(close(canvas.left(), placed.rect.left));
    assert!(close(canvas.size.height, placed.rect.height()));
    for part in &placed.display.line {
        let selector = selector(part.role);
        assert!(
            cx.debug_bounds(selector).is_some(),
            "the grown plate draws {selector}"
        );
    }
}
