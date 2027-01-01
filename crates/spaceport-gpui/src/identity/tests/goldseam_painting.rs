// ABOUTME: Pins Gold Seam's painter through the real GPUI window: the clipped plate, the words, the folded tab and 200% text.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless; paths stay pinned by the geometry tests.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::goldseam;
use crate::window::identity::shaped;
use display::{Density, Role, Style};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Context, Pixels, TestAppContext, VisualTestContext, Window, div, prelude::*, px, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// One Gold Seam badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02): Gold
    /// Seam runs its glint only on the expanded plate.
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

/// Draws one Gold Seam plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate the window
/// painted.
fn draw_goldseam(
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

/// Fixture 01's Gold Seam identity: R = 0, F = 3 (five branches from
/// (298, 56)), C = 0, E = 3, D = 3333647044.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(goldseam::TREATMENT).unwrap())
}

/// Row 02's Gold Seam identity: R = 1, F = 2 (four branches), C = 1 (the 2.73
/// unit repairs and the 3.4 unit cracks), E = 7.
fn turned_identity() -> state::Commit {
    commit(1, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(goldseam::TREATMENT).unwrap())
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

/// The clipped plate layer and the art canvas both cover the whole measured
/// plate, under their own selectors.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    for selector in ["identity-goldseam-plate", "identity-goldseam"] {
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
        cx.debug_bounds("identity-goldseam-tab").is_none(),
        "the expanded plate never draws the folded tab's selector"
    );
}

/// The host above the project and ordinal line, inside the column the Atlas's
/// 21-unit lead and 165-unit trailing margin leave.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let host = cx
        .debug_bounds("identity-host")
        .expect("the expanded plate draws its brush-scale host");
    assert!(
        close(host.left(), rect.left + goldseam::TEXT_LEAD),
        "the host starts at the Atlas text lead: {host:?}"
    );
    assert!(host.top() >= px(rect.top) && host.bottom() <= px(rect.bottom));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        close(
            project.left(),
            rect.left + goldseam::TEXT_LEAD + goldseam::LINE_LEAD
        ),
        "the project line steps two units in: {project:?}"
    );
    assert!(
        f32::from(project.right()) <= rect.right - goldseam::TEXT_TRAIL + goldseam::LINE_LEAD + 1.5,
        "the project crossed the trailing margin: {project:?}"
    );
    assert!(
        project.top() >= host.bottom(),
        "the project line sits under the host"
    );
    assert!(project.bottom() <= px(rect.bottom));
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate prints the ordinal beside the project");
    assert!(
        ordinal.left() >= project.right() - px(0.5),
        "the ordinal overlaps the project: {ordinal:?} against {project:?}"
    );
    assert!(
        f32::from(ordinal.right()) <= rect.right - goldseam::TEXT_TRAIL + goldseam::LINE_LEAD + 1.5,
        "the ordinal crossed the trailing margin: {ordinal:?}"
    );
    assert!(
        cx.debug_bounds("identity-code").is_none(),
        "the expanded plate drops the code the Atlas branch does not print"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

#[gpui::test]
fn gold_seam_draws_the_clipped_plate_the_repairs_and_the_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_goldseam(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 368.);
    assert_eq!(placed.rect.height(), 104.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 3 (five branches from (298, 56)),
    // C = 0, E = 3, D = 3333647044.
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
        (0, 3, 0, 3, 3_333_647_044)
    );
    assert_eq!(goldseam::branch_count(inputs.form), 5);
    assert_eq!(goldseam::repair_width(inputs.cut), 2.);
    let network = goldseam::fractures(inputs.form, inputs.cut, inputs.detail);
    assert_eq!(network.speckles.len(), goldseam::GLAZE_COUNT);
    assert_eq!(network.repairs.len(), 5 + goldseam::BOUNDARY.len());
    let count = goldseam::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert_eq!(count, 211, "the pinned frame's bounded operation count");
    // The plate's ground, repairs and glint are paths and are pinned by the
    // geometry and ink tests; the harness reads element bounds only.
    assert!(
        cx.debug_bounds("identity-host").is_some(),
        "the host is drawn at the Atlas brush scale"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen canvas asks for no frame");
    assert_goldseam_empty_slot(cx);
}

#[gpui::test]
fn gold_seam_draws_the_folded_tab_with_its_cracks(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_goldseam(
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
    assert_eq!((inputs.form, inputs.cut), (2, 1));
    assert_eq!(goldseam::tab_cracks(inputs.form, inputs.cut).len(), 4);
    assert_eq!(
        goldseam::tab_cracks(inputs.form, inputs.cut)[0].width,
        3.4,
        "C = 1 strokes the cracks 3.4 units wide"
    );
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its 26 px art box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let box_ = cx
        .debug_bounds("identity-goldseam-tab")
        .expect("the folded tab draws its mini canvas");
    assert!(close(box_.left(), f32::from(mark.left())));
    assert!(close(box_.top(), f32::from(mark.top())));
    assert!(close(box_.size.width, f32::from(mark.size.width)));
    assert!(close(box_.size.height, f32::from(mark.size.height)));
    assert!(
        cx.debug_bounds("identity-goldseam").is_none(),
        "the folded tab never draws the expanded art selector"
    );
    assert!(
        cx.debug_bounds("identity-goldseam-plate").is_none(),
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
        goldseam::primitive_count(inputs.form, inputs.cut, Density::Tab),
        4,
        "the folded tab paints its four cracks"
    );
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

#[gpui::test]
fn gold_seam_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_goldseam(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let art = cx
            .debug_bounds("identity-goldseam")
            .unwrap_or_else(|| panic!("{mode:?}: no art is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(368.));
        assert_eq!(plate.size.height, px(104.));
        assert_eq!(placed.mask, goldseam::art_box(placed.rect));
        drawn.push((mode, plate, art, project));
    }
    let found = |want: ColorMode| {
        drawn
            .iter()
            .find(|(mode, ..)| *mode == want)
            .map(|(_, plate, art, project)| (*plate, *art, *project))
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
    // art canvas, host and project line, and the reduced-motion frame has
    // every word inside the plate: only the glint moves, and it stands at
    // t = 0 when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_goldseam(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let art = cx
            .debug_bounds("identity-goldseam")
            .unwrap_or_else(|| panic!("animates={animates}: no art canvas"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no project"));
        let host = cx
            .debug_bounds("identity-host")
            .unwrap_or_else(|| panic!("animates={animates}: no host"));
        for drawn in [host, project] {
            assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
            assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        }
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "animates={animates}: a canvas asks for no frame");
        seen.push((plate, art, project, host));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
}

/// A workspace that holds every slot has no accepted dye: the clipped plate and
/// the words stay, and no speckles, repairs or glint are drawn.
fn assert_goldseam_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(goldseam::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_goldseam(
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
        cx.debug_bounds("identity-goldseam").is_none(),
        "no accepted slot draws no art"
    );
    assert!(
        cx.debug_bounds("identity-goldseam-tab").is_none(),
        "no accepted slot draws no folded cracks"
    );
    assert!(
        cx.debug_bounds("identity-goldseam-plate").is_some(),
        "the clipped plate keeps the theme's surface"
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 368.);
    assert_eq!(placed.rect.height(), 104.);
}

#[gpui::test]
fn gold_seam_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(goldseam::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_goldseam(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 368.);
    let content = goldseam::host_size(big) + big * goldseam::PROJECT_SCALE + goldseam::EXPANDED.gap;
    let expected = content + 2. * goldseam::V_PAD;
    assert!(expected > goldseam::EXPANDED.height, "{expected}");
    assert!(
        (placed.rect.height() - expected).abs() <= 0.5,
        "the 200% plate height {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(measure::expanded_height(Style::GoldSeam, big), expected);
    assert_eq!(placed.mask, goldseam::art_box(placed.rect));
    let host = cx
        .debug_bounds("identity-host")
        .expect("the grown plate draws its host");
    assert!(host.top() >= px(placed.rect.top) && host.bottom() <= px(placed.rect.bottom));
    // The host stays inside the plate, and its glyph run inside the Atlas 190
    // px maximum: the bidi isolate pair the shared list wraps it in paints as
    // nothing, so the painted box may carry up to two host-size ems beside it.
    let host_size = goldseam::host_size(big);
    assert!(
        host.left() >= px(placed.rect.left) && host.right() <= px(placed.rect.right),
        "the host left the plate: {host:?}"
    );
    assert!(
        f32::from(host.size.width) <= goldseam::HOST_MAX_WIDTH + 2. * host_size + 1.5,
        "the host outgrew the Atlas 190 px maximum: {:?}",
        host.size.width
    );
    // The host keeps its explicit 1.0 line box at the Atlas 53/15 scale.
    assert!(
        (f32::from(host.size.height) - host_size).abs() <= 0.5,
        "the host line box {} against {host_size}",
        f32::from(host.size.height)
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    assert!(
        f32::from(project.right())
            <= placed.rect.right - goldseam::TEXT_TRAIL + goldseam::LINE_LEAD + 1.5,
        "the CJK heading crossed the trailing margin: {project:?}"
    );
    assert!(
        project.top() >= host.bottom(),
        "the project sits under the host"
    );
    assert!(project.bottom() <= px(placed.rect.bottom));
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the grown plate prints the ordinal");
    assert!(ordinal.left() >= project.right() - px(0.5));
    assert!(
        f32::from(ordinal.right())
            <= placed.rect.right - goldseam::TEXT_TRAIL + goldseam::LINE_LEAD + 1.5
    );
    assert!(ordinal.bottom() <= px(placed.rect.bottom));
    let art = cx
        .debug_bounds("identity-goldseam")
        .expect("the grown plate draws its art");
    assert!(close(art.left(), placed.mask.left));
    assert!(close(art.size.height, placed.mask.height()));
}
