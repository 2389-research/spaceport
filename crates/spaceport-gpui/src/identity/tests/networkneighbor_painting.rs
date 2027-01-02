// ABOUTME: Pins Network Neighbor's painter through the real GPUI window: the raised frame, title bar, controls, connection diagram, channel, words and folded strip.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::networkneighbor;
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

/// One Network Neighbor badge on an empty plate, drawn at one text size,
/// colour mode and cadence.
struct Plate {
    /// The handoff clip box, when a travel is cutting the plate.
    clip: Option<Rect>,
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Network Neighbor moves its block and channel sweep only expanded.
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

/// Draws one Network Neighbor plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate painted.
fn draw_networkneighbor(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    draw_networkneighbor_clip(cx, identity, density, text_size, color_mode, animates, None)
}

/// Draws one Network Neighbor plate cut by an explicit handoff `clip`, for the
/// travel anchoring test.
fn draw_networkneighbor_clip(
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

/// Fixture 01's Network Neighbor identity: R = 0, F = 2, C = 0, E = 2,
/// D = 344500328.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(networkneighbor::TREATMENT).unwrap())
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

/// One quad's identity for [`painted_in`]'s tally: the four colour channels
/// and the four edges, each as its bits.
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

/// Whether `quad` paints `colour` (within two steps of an 8-bit channel, as
/// the window's own blending may round).
fn paints(quad: &Painted, colour: u32) -> bool {
    let target = rgb(colour);
    let near = |a: f32, b: f32| (a - b).abs() <= 2. / 255.;
    near(quad.solid.r, target.r) && near(quad.solid.g, target.g) && near(quad.solid.b, target.b)
}

/// How many of `quads` paint `colour`.
fn counted(quads: &[Painted], colour: u32) -> usize {
    quads.iter().filter(|quad| paints(quad, colour)).count()
}

/// The expanded plate's canvas covers the measured mask and the density's
/// selector is the expanded one.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-networkneighbor")
        .expect("the expanded plate draws its plate canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the plate's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.size.width, placed.mask.width()));
    assert!(
        cx.debug_bounds("identity-networkneighbor-tab").is_none(),
        "the expanded plate never draws the folded strip"
    );
    assert!(
        cx.debug_bounds("identity-networkneighbor-icon").is_none(),
        "the expanded plate draws its icon in the plate canvas"
    );
}

/// The expanded words: the white project in the title bar, the host and
/// ordinal at their Atlas columns.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let title = networkneighbor::title_height(TEXT_SIZE);
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    let title_left = rect.left + networkneighbor::TITLE_LEAD;
    let title_right = title_left + networkneighbor::PROJECT_MAX_WIDTH;
    assert!(
        f32::from(project.left()) >= title_left - 0.5,
        "the project starts at x = 31: {project:?}"
    );
    assert!(
        f32::from(project.right()) <= title_right + 0.5,
        "the project crossed the 259-unit title column: {project:?}"
    );
    assert!(project.top() >= px(rect.top + networkneighbor::TITLE_TOP));
    assert!(project.bottom() <= px(rect.top + networkneighbor::TITLE_TOP + title + 0.5));
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its host line");
    assert!(
        close(host.left(), rect.left + networkneighbor::HOST_LEAD),
        "the host starts at x = 91: {host:?}"
    );
    assert!(
        host.top() >= px(rect.top + networkneighbor::TITLE_TOP + title),
        "the host is below the title bar"
    );
    assert!(
        host.bottom() <= px(rect.bottom - networkneighbor::V_PAD - networkneighbor::CHANNEL_HEIGHT),
        "the host stays above the channel"
    );
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate draws its ordinal");
    assert!(
        close(ordinal.left(), rect.left + networkneighbor::ORDINAL_LEAD),
        "the ordinal starts at x = 284: {ordinal:?}"
    );
    assert!(
        ordinal.top() >= px(rect.top + networkneighbor::TITLE_TOP + title),
        "the ordinal is below the title bar"
    );
    assert!(ordinal.bottom() <= px(rect.bottom - networkneighbor::BOTTOM_MARGIN));
    assert!(
        cx.debug_bounds(selector(Role::Code)).is_none(),
        "the expanded plate prints no extra code beside the ordinal"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

#[gpui::test]
fn networkneighbor_draws_the_plate_its_connection_diagram_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_networkneighbor(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 359.);
    assert_eq!(placed.rect.height(), 108.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 2, C = 0, E = 2, D = 344500328.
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
        (0, 2, 0, 2, 344_500_328)
    );
    assert_eq!(networkneighbor::icon_class(inputs.cut), 0);
    assert_eq!(networkneighbor::icon_object(inputs.form), 2);
    assert_eq!(networkneighbor::companion_object(inputs.form), 4);
    // The plate paints the badge field, the deep title bar, the held outline,
    // the channel's dim segments and both computer bodies; the native frame
    // cost stays owed on #1384.
    let theme = crate::config::Theme::default();
    let hue = networkneighbor::hue(Tint::Theme, &theme);
    let reading = networkneighbor::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(counted(&quads, reading.ground) >= 1, "the field is painted");
    assert!(
        counted(
            &quads,
            networkneighbor::title_bar_ink(reading, ColorMode::Full, hue)
        ) >= 1,
        "the deep-dye title bar is painted"
    );
    assert!(
        counted(
            &quads,
            networkneighbor::outline_ink(reading, ColorMode::Full, hue)
        ) >= 1,
        "the held outline paints the controls and icon details"
    );
    assert!(
        counted(
            &quads,
            networkneighbor::channel_ink(false, reading, ColorMode::Full, hue)
        ) >= 1,
        "the channel's dim segments are painted"
    );
    assert!(
        counted(
            &quads,
            networkneighbor::paint_ink(
                networkneighbor::COMPUTER_BODY[2],
                reading,
                ColorMode::Full,
                hue
            )
        ) >= 1,
        "the primary computer takes its body colour"
    );
    assert!(
        counted(
            &quads,
            networkneighbor::paint_ink(
                networkneighbor::COMPUTER_BODY[4],
                reading,
                ColorMode::Full,
                hue
            )
        ) >= 1,
        "the companion repeats the selected class at (F + 2) mod 5"
    );
    let count = networkneighbor::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= networkneighbor::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen window asks for no frame");
    assert_networkneighbor_empty_slot(cx);
}

#[gpui::test]
fn networkneighbor_draws_the_folded_tab_with_its_well_icon_key_and_bevel(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_networkneighbor(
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
    assert_eq!((inputs.form, inputs.cut), (2, 0));
    check_folded_tab_art(cx, &placed);
    check_folded_tab_words(cx, &placed);
    assert!(
        cx.debug_bounds("identity-initials").is_none(),
        "the tight key column elides the initials before the host"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
    let count = networkneighbor::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert!(count <= networkneighbor::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

/// The folded tab's light-well mark, mini icon canvas and strip cover the
/// measured mask and plate, and the expanded canvas is absent.
fn check_folded_tab_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its light well box");
    assert!(close(mark.size.width, 22.));
    assert!(close(mark.size.height, 22.));
    assert!(close(
        mark.left(),
        placed.rect.left + networkneighbor::TAB.inset
    ));
    assert!(close(
        mark.top(),
        placed.rect.top + (placed.rect.height() - 22.) / 2.
    ));
    let icon = cx
        .debug_bounds("identity-networkneighbor-icon")
        .expect("the folded tab draws its mini icon");
    assert!(close(icon.left(), f32::from(mark.left())));
    assert!(close(icon.top(), f32::from(mark.top())));
    assert!(close(icon.size.width, f32::from(mark.size.width)));
    assert!(close(icon.size.height, f32::from(mark.size.height)));
    let strip = cx
        .debug_bounds("identity-networkneighbor-tab")
        .expect("the folded tab draws its strip");
    assert!(close(strip.left(), placed.rect.left + 1.));
    assert!(close(strip.top(), placed.rect.top + 1.));
    assert!(close(strip.size.width, placed.rect.width() - 2.));
    assert!(close(strip.size.height, placed.rect.height() - 2.));
    assert!(
        cx.debug_bounds("identity-networkneighbor").is_none(),
        "the folded tab never draws the expanded plate"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
}

/// The shared line sits in the key column from x = 28, inside the reserved
/// right bevel's 9-unit gap.
fn check_folded_tab_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let (title_x, title_w) = networkneighbor::tab_title_box(placed.rect.width());
    assert_eq!(title_x, 28.);
    assert!(title_w <= networkneighbor::TAB_TITLE_MAX + 0.5);
    let bevel_left =
        placed.rect.right - networkneighbor::TAB.inset - networkneighbor::TAB_BEVEL_WIDTH;
    for role in [Role::Host, Role::Ordinal, Role::Code] {
        let drawn = cx
            .debug_bounds(selector(role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(role)));
        assert!(
            f32::from(drawn.left()) >= placed.rect.left + title_x - 0.5,
            "{role:?} crossed the light well: {drawn:?}"
        );
        // The shaped glyph box can run up to two pixels past the measured
        // advance; the reserved 9-unit gap before the bevel must still stand.
        assert!(
            f32::from(drawn.right()) <= placed.rect.left + title_x + title_w + 2.,
            "{role:?} crossed the key column: {drawn:?}"
        );
        assert!(
            f32::from(drawn.right()) <= bevel_left - networkneighbor::TAB_BEVEL_GAP + 2.,
            "{role:?} reached the right bevel: {drawn:?}"
        );
        assert!(drawn.top() >= px(placed.rect.top));
        assert!(drawn.bottom() <= px(placed.rect.bottom));
    }
}

#[gpui::test]
fn networkneighbor_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_networkneighbor(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let canvas = cx
            .debug_bounds("identity-networkneighbor")
            .unwrap_or_else(|| panic!("{mode:?}: no plate canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(359.));
        assert_eq!(plate.size.height, px(108.));
        assert_eq!(placed.mask, networkneighbor::art_box(placed.rect));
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
    // canvas, project line, host line and ordinal, and the reduced-motion
    // frame has every word inside the plate: only the data block and channel
    // sweep move, and they stand at the rest frame when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_networkneighbor(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let canvas = cx
            .debug_bounds("identity-networkneighbor")
            .unwrap_or_else(|| panic!("animates={animates}: no canvas"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("animates={animates}: no project"));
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
        seen.push((plate, canvas, project, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
    assert_eq!(networkneighbor::clock(false, Density::Expanded), 0.);
    assert_eq!(networkneighbor::clock(true, Density::Tab), 0.);
    assert_eq!(networkneighbor::data_step(0.), 0.);
    assert_eq!(networkneighbor::channel_sweep(0.), 0);
}

/// A workspace that holds every slot has no accepted dye: the plate, the words
/// and the art box stay, and no frame, title bar, icon, connector or channel
/// is drawn.
fn assert_networkneighbor_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(networkneighbor::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_networkneighbor(
        cx,
        identity.clone(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(
        cx.debug_bounds("identity-ordinal").is_some(),
        "the ordinal stays on its column"
    );
    assert!(
        cx.debug_bounds("identity-networkneighbor").is_none(),
        "no accepted slot draws no plate canvas"
    );
    assert!(cx.debug_bounds("identity-networkneighbor-tab").is_none());
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 359.);
    assert_eq!(placed.rect.height(), 108.);
    // The folded tab also keeps its words and its art box without its strip.
    let (cx, tab, tab_plate) = draw_networkneighbor(
        cx,
        identity,
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(tab_plate, &tab);
    assert!(cx.debug_bounds("identity-networkneighbor-icon").is_none());
    assert!(cx.debug_bounds("identity-networkneighbor-tab").is_none());
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
}

/// At 200% text the grown plate keeps a wide CJK heading, the host line and
/// the ordinal inside it, with the title bar and panel growing (AX-02).
#[gpui::test]
fn networkneighbor_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(networkneighbor::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_networkneighbor(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 359.);
    let expected = networkneighbor::plate_height(big);
    assert!(placed.rect.height() > networkneighbor::PLATE_HEIGHT);
    assert!(
        (placed.rect.height() - expected).abs() < 0.01,
        "the grown plate {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, networkneighbor::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::NetworkNeighbor, big),
        placed.rect.height()
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    // The measure step elided the heading into the Atlas 259-unit title
    // maximum and the window shapes the fitted string inside it.
    let fitted = placed
        .display
        .project
        .clone()
        .expect("the grown plate keeps its project line");
    let project_size = networkneighbor::project_size(big);
    let measured = cx.update(|window, _| {
        let config = crate::config::Config::default();
        shaped(window, &config, Role::Project, &fitted, project_size)
    });
    assert!(
        measured <= networkneighbor::PROJECT_MAX_WIDTH + 1.,
        "the fitted heading {fitted:?} shaped to {measured} past the 259-unit title column"
    );
    let title_left = placed.rect.left + networkneighbor::TITLE_LEAD;
    let title_right = title_left + networkneighbor::PROJECT_MAX_WIDTH;
    assert!(
        f32::from(project.left()) >= title_left - 1.
            && f32::from(project.right()) <= title_right + 1.,
        "the CJK heading crossed the title column: {project:?}"
    );
    assert!(project.top() >= px(placed.rect.top + networkneighbor::TITLE_TOP));
    assert!(
        project.bottom()
            <= px(placed.rect.top
                + networkneighbor::TITLE_TOP
                + networkneighbor::title_height(big)
                + 0.5)
    );
    // Every part of the connection panel stays inside the grown plate.
    let title_bottom =
        placed.rect.top + networkneighbor::TITLE_TOP + networkneighbor::title_height(big);
    for role in [Role::Host, Role::Ordinal] {
        let drawn = cx
            .debug_bounds(selector(role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(role)));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(title_bottom));
        assert!(
            drawn.bottom()
                <= px(placed.rect.bottom
                    - networkneighbor::BOTTOM_MARGIN
                    - networkneighbor::CHANNEL_HEIGHT
                    - networkneighbor::V_PAD
                    + 0.5)
        );
        assert!(
            f32::from(drawn.size.height) >= big - 0.5,
            "{role:?} is shorter than the model line: {:?}",
            drawn.size.height
        );
    }
    let host = cx.debug_bounds(selector(Role::Host)).unwrap();
    let ordinal = cx.debug_bounds(selector(Role::Ordinal)).unwrap();
    assert!(
        host.right() < ordinal.left(),
        "the host column and ordinal column do not overlap"
    );
    assert!(
        f32::from(host.right())
            <= placed.rect.left + networkneighbor::HOST_LEAD + networkneighbor::HOST_MAX_WIDTH + 1.
    );
    // The canvas covers the grown plate.
    let canvas = cx
        .debug_bounds("identity-networkneighbor")
        .expect("the grown plate draws its plate canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.size.height, placed.mask.height()));
}

/// During the reveal/fold travel the handoff cuts the badge to the moving clip
/// box; the plate art, words and folded strip stay anchored to the destination
/// plate rect instead of sliding and reflowing with the clip (MT-01).
#[gpui::test]
fn networkneighbor_anchors_art_and_words_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_networkneighbor(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    let project = cx.debug_bounds("identity-project").expect("project drawn");
    let host = cx.debug_bounds(selector(Role::Host)).expect("host drawn");
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("ordinal drawn");
    let canvas = cx
        .debug_bounds("identity-networkneighbor")
        .expect("art canvas drawn");
    let clip = Rect {
        left: placed.rect.left + 70.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, badge) = draw_networkneighbor_clip(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        true,
        Some(clip),
    );
    assert_eq!(clipped.rect, placed.rect);
    assert!(close(badge.left(), clip.left));
    for (name, before, after) in [
        (
            "project",
            project,
            cx.debug_bounds("identity-project")
                .expect("project drawn clipped"),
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
            "canvas",
            canvas,
            cx.debug_bounds("identity-networkneighbor")
                .expect("art canvas drawn clipped"),
        ),
    ] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}

/// The folded tab's strip and light-well icon stay anchored to the destination
/// plate while the handoff cuts the badge.
#[gpui::test]
fn networkneighbor_tab_stays_anchored_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_networkneighbor(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    let strip = cx
        .debug_bounds("identity-networkneighbor-tab")
        .expect("tab strip drawn");
    let icon = cx.debug_bounds("identity-mark").expect("tab icon drawn");
    let clip = Rect {
        left: placed.rect.left + 20.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, _) = draw_networkneighbor_clip(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        true,
        Some(clip),
    );
    assert_eq!(clipped.rect, placed.rect);
    let strip_after = cx
        .debug_bounds("identity-networkneighbor-tab")
        .expect("tab strip drawn clipped");
    let icon_after = cx
        .debug_bounds("identity-mark")
        .expect("tab icon drawn clipped");
    for (name, before, after) in [("strip", strip, strip_after), ("icon", icon, icon_after)] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}
