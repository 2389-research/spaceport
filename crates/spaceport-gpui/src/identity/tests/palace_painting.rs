// ABOUTME: Pins Palace's painter through the real GPUI window: the stepped plate canvas, the centred host and lower line, the folded fan and 200% text.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless; paths stay pinned by the geometry tests.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use super::palace::reading_of;
use crate::identity::palace;
use crate::window::identity::shaped;
use display::{Density, Role, Style};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, TestAppContext, VisualTestContext, Window, div, prelude::*, px, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::contrast::ratio;
use spaceport_settings::{ColorMode, Tint, Treatment};

// The GPUI test harness exposes element bounds and painted quads, not painted
// paths: the stepped plate, the frames, the fan bars, the bulbs and the folded
// fan are exercised here through the real painter, while their geometry, inks
// and contrast floors are pinned headless in `tests/palace.rs` and
// `tests/palace_colours.rs`.

/// One Palace badge on an empty plate, drawn at one text size, colour mode and
/// cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Palace chases its bulbs only on the expanded plate.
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
/// larger text still sits inside LY-01's height and area ceilings.
const USABLE: Rect = Rect {
    bottom: 720.,
    left: 0.,
    right: 1200.,
    top: 0.,
};

/// Draws one Palace plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate the window
/// painted.
fn draw_palace(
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

/// Fixture 01's Palace identity: R = 0, F = 1, C = 0, E = 1, D = 1326715232.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(palace::TREATMENT).unwrap())
}

/// Row 02's Palace identity: R = 1, F = 4, C = 1, E = 14, so the folded tab
/// draws five bars with the tallest at the last and one dark crossband.
fn turned_identity() -> state::Commit {
    commit(1, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(palace::TREATMENT).unwrap())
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

/// The stepped plate layer and the marquee canvas both cover the whole plate,
/// under their own selectors.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    for selector in ["identity-palace-plate", "identity-palace"] {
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
        cx.debug_bounds("identity-palace-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The host sits centred on x = 195 above the `project   /   ordinal` row,
/// both inside the plate's 218 px column.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let centre = rect.left + palace::TEXT_CENTRE_X;
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its oversized host");
    let host_centre = (f32::from(host.left()) + f32::from(host.right())) / 2.;
    assert!(
        (host_centre - centre).abs() <= 1.5,
        "the host is not centred on x = 195: {host:?}"
    );
    assert!(host.left() >= px(rect.left) && host.right() <= px(rect.right));
    assert!(host.top() >= px(rect.top) && host.bottom() <= px(rect.bottom));
    assert!(
        f32::from(host.size.width) <= palace::HOST_MAX_WIDTH + 1.5,
        "the host outgrew its 254 px ceiling: {host:?}"
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate prints the ordinal beside the project");
    for (name, drawn) in [("project", project), ("ordinal", ordinal)] {
        assert!(
            f32::from(drawn.left()) >= rect.left + palace::TEXT_LEAD - 1.5,
            "{name} crossed the leading margin: {drawn:?}"
        );
        assert!(
            f32::from(drawn.right()) <= rect.right - palace::TEXT_TRAIL + 1.5,
            "{name} crossed the trailing margin: {drawn:?}"
        );
        assert!(drawn.top() >= px(rect.top) && drawn.bottom() <= px(rect.bottom));
        assert!(
            drawn.top() >= host.bottom(),
            "{name} sits over the host: {drawn:?} against {host:?}"
        );
    }
    assert!(
        project.left() < ordinal.left(),
        "the ordinal stands beside the project: {project:?} {ordinal:?}"
    );
}

#[gpui::test]
fn palace_draws_the_stepped_plate_the_marquee_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_palace(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 390.);
    assert_eq!(placed.rect.height(), 117.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 1, C = 0, E = 1,
    // D = 1326715232.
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
        (0, 1, 0, 1, 1_326_715_232)
    );
    assert_eq!(palace::marquee_frame_count(inputs.cut), 1);
    assert_eq!(palace::fan_height(inputs.form, -1), 44.);
    assert_eq!(palace::mini_bar(inputs.form, 1), (7., 2., 3., 24.));
    let count = palace::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert_eq!(count, 71, "the pinned frame's bounded operation count");
    assert!(count <= palace::MAX_PRIMITIVES);
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Palace draws no Waybill stub"
    );
    let theme = crate::config::Theme::default();
    let reading = reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    assert!(
        ratio(
            palace::marquee_ink(reading, ColorMode::Full, 0),
            reading.ground
        ) >= palette::GRAPHIC_CONTRAST
    );
    // The chase is frozen at rest, and the canvas asks for no frame of its own:
    // the window's spinning path is pinned in `window::tests::identity::motion`.
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_palace_empty_slot(cx);
}

#[gpui::test]
fn the_host_and_lower_line_stay_centred_in_the_column(cx: &mut TestAppContext) {
    // A short and a long headline both keep the host centred on x = 195 and
    // the project and ordinal inside the 218 px lower line (AX-02).
    for headline in ["agent-tubes", "Sidebar rewrite and verification sweep"] {
        let identity = commit(FIRST, headline, "tinyboi", Some(1), Some("KJ"))
            .at_treatment(Treatment::new(palace::TREATMENT).unwrap());
        let (cx, placed, plate) = draw_palace(
            cx,
            identity,
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            false,
        );
        check_plate(plate, &placed);
        check_expanded_words(cx, &placed);
        let rect = placed.rect;
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{headline:?}: no project"));
        assert!(
            f32::from(project.right()) <= rect.right - palace::TEXT_TRAIL + 1.5,
            "{headline:?}: the project crossed the trailing margin: {project:?}"
        );
        assert!(project.left() >= px(rect.left));
    }
    // A host wider than 254 px is elided to the host ceiling.
    let wide = commit(
        FIRST,
        "Sidebar rewrite",
        "a-very-long-hostname-that-outgrows-the-atlas-254-px-host-ceiling",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(palace::TREATMENT).unwrap());
    let (cx, placed, plate) = draw_palace(
        cx,
        wide,
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    check_expanded_words(cx, &placed);
}

#[gpui::test]
fn palace_draws_the_folded_fan_with_crossbands_and_outline(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_palace(
        cx,
        turned_identity(),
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
        .expect("row 02 holds an accepted dye");
    assert_eq!((inputs.form, inputs.cut), (4, 1));
    assert_eq!(palace::mini_bar(inputs.form, 4), (22., 2., 3., 24.));
    assert_eq!(palace::mini_bands(inputs.cut), [(0., 19., 28., 3.)]);
    assert_eq!(palace::marquee_frame_count(inputs.cut), 2);
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its 26 px art box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-palace-tab")
        .expect("the folded tab draws its mini fan canvas");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-palace").is_none(),
        "the folded tab never draws the expanded marquee selector"
    );
    assert!(
        cx.debug_bounds("identity-palace-plate").is_none(),
        "the folded tab is the badge's own rounded plate"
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
        palace::primitive_count(inputs.form, inputs.cut, Density::Tab),
        7,
        "the folded tab paints its five bars, one crossband and the outline"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn palace_draws_every_frame_count_and_form(cx: &mut TestAppContext) {
    // Rows 01, 02, 03 and 05 hold dyes 0, 1, 2 and 3, so C runs 0, 1, 2 and 3
    // with F = 1, 4, 3 and 2.
    for (index, form, cut) in [(0_usize, 1u8, 0u8), (1, 4, 1), (2, 3, 2), (4, 2, 3)] {
        let identity = commit(index, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
            .at_treatment(Treatment::new(palace::TREATMENT).unwrap());
        for density in [Density::Expanded, Density::Tab] {
            let (cx, placed, plate) = draw_palace(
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
            assert_eq!(inputs.form, form, "row {:02}", index + 1);
            assert_eq!(inputs.cut, cut, "row {:02}", index + 1);
            assert_eq!(palace::marquee_frame_count(cut), cut + 1);
            let selector = match density {
                Density::Expanded => "identity-palace",
                Density::Tab => "identity-palace-tab",
            };
            assert!(
                cx.debug_bounds(selector).is_some(),
                "row {:02} {density:?}: the canvas is drawn",
                index + 1
            );
        }
    }
}

#[gpui::test]
fn palace_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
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
            draw_palace(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let art = cx
            .debug_bounds("identity-palace")
            .unwrap_or_else(|| panic!("{mode:?}: no marquee canvas is drawn"));
        let host = cx
            .debug_bounds(selector(Role::Host))
            .unwrap_or_else(|| panic!("{mode:?}: no host is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        let ordinal = cx
            .debug_bounds(selector(Role::Ordinal))
            .unwrap_or_else(|| panic!("{mode:?}: no ordinal is drawn"));
        assert_eq!(plate.size.width, px(390.));
        assert_eq!(plate.size.height, px(117.));
        assert_eq!(placed.mask, palace::art_box(placed.rect));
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
    // host, project and ordinal, and the reduced-motion frame has every word
    // inside the plate: only the bulbs chase, and they stand at step zero when
    // paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_palace(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let art = cx
            .debug_bounds("identity-palace")
            .unwrap_or_else(|| panic!("animates={animates}: no marquee canvas"));
        let host = cx
            .debug_bounds(selector(Role::Host))
            .unwrap_or_else(|| panic!("animates={animates}: no host"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no project"));
        let ordinal = cx
            .debug_bounds(selector(Role::Ordinal))
            .unwrap_or_else(|| panic!("animates={animates}: no ordinal"));
        for drawn in [host, project, ordinal] {
            assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
            assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        }
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "animates={animates}: a canvas asks for no frame");
        seen.push((plate, art, host, project, ordinal));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
}

/// A workspace that holds every slot has no accepted dye: the stepped plate and
/// its words stay, and no marquee or folded fan is drawn (H-06).
fn assert_palace_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(palace::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_palace(
        cx,
        identity,
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    assert!(
        cx.debug_bounds("identity-palace-plate").is_some(),
        "the stepped plate is still drawn"
    );
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-ordinal").is_some());
    assert!(
        cx.debug_bounds("identity-palace").is_none(),
        "no accepted slot draws no frames, fans or bulbs"
    );
    assert!(cx.debug_bounds("identity-palace-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 390.);
    assert_eq!(placed.rect.height(), 117.);
}

#[gpui::test]
fn palace_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(palace::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_palace(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 390.);
    let content = palace::host_size(big) + big * palace::PROJECT_SCALE + palace::EXPANDED.gap;
    let expected = content + 2. * palace::V_PAD;
    assert!(expected > palace::EXPANDED.height, "{expected}");
    assert!(
        (placed.rect.height() - expected).abs() <= 0.5,
        "the 200% plate height {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(measure::expanded_height(Style::Palace, big), expected);
    assert_eq!(placed.mask, palace::art_box(placed.rect));
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the grown plate draws its host line");
    let centre = placed.rect.left + palace::TEXT_CENTRE_X;
    let host_centre = (f32::from(host.left()) + f32::from(host.right())) / 2.;
    assert!(
        (host_centre - centre).abs() <= 1.5,
        "the grown host is not centred on x = 195: {host:?}"
    );
    assert!(host.left() >= px(placed.rect.left) && host.right() <= px(placed.rect.right));
    assert!(host.top() >= px(placed.rect.top) && host.bottom() <= px(placed.rect.bottom));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(project.right()) <= placed.rect.right - palace::TEXT_TRAIL + 1.5,
        "the CJK heading crossed the trailing margin: {project:?}"
    );
    assert!(project.top() >= host.bottom());
    let project_size = palace::PROJECT_SCALE * big;
    assert!(
        (f32::from(project.size.height) - project_size).abs() <= 0.5,
        "the project line box {} against {project_size}",
        f32::from(project.size.height)
    );
    for role in [Role::Host, Role::Ordinal] {
        let selector = selector(role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
    }
    assert!(
        cx.debug_bounds("identity-code").is_none(),
        "the expanded plate prints the host and the lower line alone"
    );
    let canvas = cx
        .debug_bounds("identity-palace")
        .expect("the grown plate draws its marquee canvas");
    assert!(close(canvas.left(), placed.rect.left));
    assert!(close(canvas.size.height, placed.rect.height()));
    let plate_layer = cx
        .debug_bounds("identity-palace-plate")
        .expect("the grown plate draws its stepped plate");
    assert!(close(plate_layer.size.height, placed.rect.height()));
}
