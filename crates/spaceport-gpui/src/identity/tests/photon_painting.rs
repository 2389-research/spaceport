// ABOUTME: Pins Photon's painter through the real GPUI window: the console plate, host field, Workplace map, bars, words and folded grid.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::photon;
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

/// One Photon badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// The handoff clip box, when a travel is cutting the plate.
    clip: Option<Rect>,
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Photon moves its meter bars only on the expanded plate.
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

/// Draws one Photon plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate painted.
fn draw_photon(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    draw_photon_clip(cx, identity, density, text_size, color_mode, animates, None)
}

/// Draws one Photon plate cut by an explicit handoff `clip`, for the travel
/// anchoring test.
fn draw_photon_clip(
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

/// Fixture 01's Photon identity: R = 0, F = 3, C = 0, E = 3, D = 983937545.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(photon::TREATMENT).unwrap())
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

/// The expanded plate's plate and art canvases cover the measured rect.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let plate = cx
        .debug_bounds("identity-photon-plate")
        .expect("the expanded plate draws its plate canvas");
    assert!(close(plate.left(), placed.rect.left));
    assert!(close(plate.top(), placed.rect.top));
    assert!(close(plate.size.width, placed.rect.width()));
    assert!(close(plate.size.height, placed.rect.height()));
    let art = cx
        .debug_bounds("identity-photon")
        .expect("the expanded plate draws its art canvas");
    assert!(close(art.left(), placed.rect.left));
    assert!(close(art.top(), placed.rect.top));
    assert!(close(art.size.width, placed.rect.width()));
    assert!(close(art.size.height, placed.rect.height()));
    assert!(
        cx.debug_bounds("identity-photon-tab").is_none(),
        "the expanded plate never draws the folded strip"
    );
    assert!(
        cx.debug_bounds("identity-photon-grid").is_none(),
        "the expanded plate draws its map in the art canvas"
    );
}

/// The expanded words: the project inside the header band, the host and
/// ordinal inside the recessed host field and the World View heading over its
/// blue bar.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let header = photon::header_height(photon::LINE_SIZE);
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    assert!(
        f32::from(project.left()) >= rect.left + photon::TEXT_LEAD - 0.5,
        "the project starts at x = 14: {project:?}"
    );
    assert!(
        f32::from(project.right())
            <= rect.left + photon::TEXT_LEAD + photon::PROJECT_MAX_WIDTH + 0.5,
        "the project crossed the 260-unit header column: {project:?}"
    );
    assert!(project.top() >= px(rect.top));
    assert!(project.bottom() <= px(rect.top + header));
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its host line");
    assert!(
        close(host.left(), rect.left + photon::HOST_LEAD),
        "the host starts at x = 20: {host:?}"
    );
    assert!(
        host.top() >= px(rect.top + header + photon::HOST_FIELD_TOP)
            && host.bottom() <= px(rect.bottom),
        "the host is inside the host field"
    );
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate draws its ordinal");
    assert!(
        close(ordinal.left(), rect.left + photon::ORDINAL_LEAD),
        "the ordinal starts one unit in from the host: {ordinal:?}"
    );
    assert!(
        ordinal.top() >= host.bottom(),
        "the ordinal sits below the host"
    );
    assert!(ordinal.bottom() <= px(rect.bottom - photon::HOST_FIELD_BOTTOM));
    assert!(
        cx.debug_bounds(selector(Role::Code)).is_none(),
        "the expanded plate prints no extra code beside the ordinal"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
    let heading = cx
        .debug_bounds("identity-photon-heading")
        .expect("the expanded plate draws the World View heading");
    let header_left = rect.left + photon::PANEL_LEFT + photon::WORLD_VIEW_LEFT;
    let header_top = rect.top + header + photon::PANEL_TOP + photon::WORLD_VIEW_TOP;
    assert!(f32::from(heading.left()) >= header_left - 0.5);
    assert!(f32::from(heading.right()) <= header_left + photon::WORLD_VIEW_WIDTH + 0.5);
    assert!(heading.top() >= px(header_top));
    assert!(heading.bottom() <= px(header_top + photon::WORLD_VIEW_HEIGHT));
}

#[gpui::test]
fn photon_draws_the_plate_its_field_map_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_photon(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 374.);
    assert_eq!(placed.rect.height(), 106.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 3, C = 0, E = 3, D = 983937545.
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
        (0, 3, 0, 3, 983_937_545)
    );
    assert_eq!(photon::wiring(inputs.index.into()), "246");
    assert_eq!(photon::tag_color(inputs.form), 0xBB2567);
    // The plate paints solid quads for the field, host field, map, controls
    // and bars.
    let theme = crate::config::Theme::default();
    let reading = super::photon::reading_of(inputs.dye, ColorMode::Full, Tint::Theme, &theme);
    let hue = photon::hue(Tint::Theme, &theme);
    let quads = painted_in(cx, placed.rect);
    assert!(
        counted(&quads, reading.ground) >= 1,
        "the pale field is painted"
    );
    assert!(
        counted(
            &quads,
            photon::paint_ink(photon::HOST_FILL, reading, ColorMode::Full, hue)
        ) >= 1,
        "the recessed host field is painted"
    );
    assert!(
        counted(&quads, photon::blue_ink(reading, ColorMode::Full, hue)) >= 1,
        "the World View header and active cells paint the blue"
    );
    assert!(
        counted(
            &quads,
            photon::paint_ink(photon::WHITE, reading, ColorMode::Full, hue)
        ) >= 1,
        "an active cell's pale inset is painted"
    );
    assert!(
        counted(
            &quads,
            photon::tag_ink(usize::from(inputs.form), reading, ColorMode::Full, hue)
        ) >= 1,
        "the form's meter bar takes its tag colour"
    );
    let count = photon::primitive_count(inputs.form, inputs.cut, Density::Expanded);
    assert!(count <= photon::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "a frozen window asks for no frame");
    assert_photon_empty_slot(cx);
}

#[gpui::test]
fn photon_draws_the_folded_tab_with_its_grid_and_line(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_photon(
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
    assert_eq!((inputs.form, inputs.cut), (3, 0));
    check_folded_tab_art(cx, &placed);
    check_folded_tab_line(cx, &placed);
    let count = photon::primitive_count(inputs.form, inputs.cut, Density::Tab);
    assert!(count <= photon::MAX_PRIMITIVES);
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(asked, 0, "the folded tab asks for no frame");
}

/// The folded tab's plate layer, strip, 20 px grid box and grid canvas.
fn check_folded_tab_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let plate_layer = cx
        .debug_bounds("identity-photon-plate")
        .expect("the folded tab draws its plate canvas");
    assert!(close(plate_layer.size.width, placed.rect.width()));
    assert!(close(plate_layer.size.height, placed.rect.height()));
    let strip = cx
        .debug_bounds("identity-photon-tab")
        .expect("the folded tab draws its strip");
    assert!(close(strip.left(), placed.rect.left));
    assert!(close(strip.top(), placed.rect.top));
    assert!(close(strip.size.width, placed.rect.width()));
    assert!(close(strip.size.height, placed.rect.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its grid box");
    assert!(close(mark.size.width, 20.));
    assert!(close(mark.size.height, 20.));
    assert!(close(mark.left(), placed.rect.left + photon::TAB.inset));
    assert!(close(
        mark.top(),
        placed.rect.top + (placed.rect.height() - photon::TAB.mark) / 2.
    ));
    let grid = cx
        .debug_bounds("identity-photon-grid")
        .expect("the folded tab draws its wired grid");
    assert!(close(grid.left(), f32::from(mark.left())));
    assert!(close(grid.top(), f32::from(mark.top())));
    assert!(close(grid.size.width, f32::from(mark.size.width)));
    assert!(close(grid.size.height, f32::from(mark.size.height)));
}

/// The folded tab drops the expanded art and keeps its shared line centred
/// between the grid box and the reserved trailing control.
fn check_folded_tab_line(cx: &mut VisualTestContext, placed: &measure::Placement) {
    assert!(
        cx.debug_bounds("identity-photon").is_none(),
        "the folded tab never draws the expanded art"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
    assert!(
        cx.debug_bounds("identity-photon-heading").is_none(),
        "the folded tab drops the World View heading"
    );
    let (title_x, title_w) = photon::tab_title_box(placed.rect.width());
    assert!(title_w <= photon::TAB_TITLE_MAX + 0.5);
    let grid_right = placed.rect.left + photon::TAB.inset + photon::TAB.mark;
    let control_left = placed.rect.right - photon::TAB_CONTROL_RIGHT;
    for role in [Role::Host, Role::Ordinal, Role::Code] {
        let drawn = cx
            .debug_bounds(selector(role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(role)));
        assert!(
            f32::from(drawn.left()) >= grid_right + 0.5,
            "{role:?} crossed the grid box: {drawn:?}"
        );
        assert!(
            f32::from(drawn.right()) <= control_left - 0.5,
            "{role:?} crossed the trailing control: {drawn:?}"
        );
        assert!(f32::from(drawn.left()) >= placed.rect.left + title_x - 1.);
        assert!(drawn.top() >= px(placed.rect.top));
        assert!(drawn.bottom() <= px(placed.rect.bottom));
    }
    assert!(
        cx.debug_bounds("identity-initials").is_none(),
        "the tight title column elides the initials before the host"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

#[gpui::test]
fn photon_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (ColorMode, Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>);
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) =
            draw_photon(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        let art = cx
            .debug_bounds("identity-photon")
            .unwrap_or_else(|| panic!("{mode:?}: no art canvas is drawn"));
        let project = cx
            .debug_bounds("identity-project")
            .unwrap_or_else(|| panic!("{mode:?}: no project is drawn"));
        assert_eq!(plate.size.width, px(374.));
        assert_eq!(plate.size.height, px(106.));
        assert_eq!(placed.mask, photon::art_box(placed.rect));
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
    // A working agent's corner and a paused one draw the same plate, art,
    // project line, host line, ordinal and heading, and the reduced-motion
    // frame has every word inside the plate: only the meter bars read a clock
    // and stand at their non-zero rest heights when paused.
    let mut seen = Vec::new();
    for animates in [false, true] {
        let (cx, placed, plate) = draw_photon(
            cx,
            identity(),
            Density::Expanded,
            TEXT_SIZE,
            ColorMode::Full,
            animates,
        );
        let art = cx
            .debug_bounds("identity-photon")
            .unwrap_or_else(|| panic!("animates={animates}: no art canvas"));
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
        seen.push((plate, art, project, row));
    }
    assert_eq!(seen[0], seen[1], "motion never moves the plate or words");
    assert_eq!(photon::clock(false, Density::Expanded), 0.);
    assert_eq!(photon::clock(true, Density::Tab), 0.);
    for bar in 0..photon::BAR_COUNT {
        assert!(photon::bar_height(3, 0., bar) >= photon::BAR_MIN);
    }
}

/// A workspace that holds every slot has no accepted dye: the plate layer,
/// words and folded line stay, and no map, meter, control or grid is drawn.
fn assert_photon_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(photon::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) = draw_photon(
        cx,
        identity.clone(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    assert!(cx.debug_bounds("identity-photon-plate").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(
        cx.debug_bounds("identity-ordinal").is_some(),
        "the ordinal stays on the host line"
    );
    assert!(
        cx.debug_bounds("identity-photon").is_none(),
        "no accepted slot draws no map or meter"
    );
    assert!(
        cx.debug_bounds("identity-photon-heading").is_none(),
        "no map means no World View heading"
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 374.);
    assert_eq!(placed.rect.height(), 106.);
    // The folded tab keeps its plate, words and grid box without its strip or
    // wired squares.
    let (cx, tab, tab_plate) = draw_photon(
        cx,
        identity,
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    check_plate(tab_plate, &tab);
    assert!(cx.debug_bounds("identity-photon-plate").is_some());
    assert!(cx.debug_bounds("identity-photon-grid").is_none());
    assert!(cx.debug_bounds("identity-photon-tab").is_none());
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(cx.debug_bounds(selector(Role::Host)).is_some());
}

/// At 200% text the grown plate keeps a wide CJK heading, the host line and
/// the ordinal inside it, with the header and host field growing (AX-02).
#[gpui::test]
fn photon_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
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
    .at_treatment(Treatment::new(photon::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_photon(cx, identity, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 374.);
    let expected = photon::plate_height(big);
    assert!(placed.rect.height() > photon::PLATE_HEIGHT);
    assert!(
        (placed.rect.height() - expected).abs() < 0.01,
        "the grown plate {} against {expected}",
        placed.rect.height()
    );
    assert_eq!(placed.mask, photon::art_box(placed.rect));
    assert_eq!(
        measure::expanded_height(Style::Photon, big),
        placed.rect.height()
    );
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project line");
    let fitted = placed
        .display
        .project
        .clone()
        .expect("the grown plate keeps its project line");
    let project_size = photon::project_size(big);
    let measured = cx.update(|window, _| {
        let config = crate::config::Config::default();
        shaped(window, &config, Role::Project, &fitted, project_size)
    });
    assert!(
        measured <= photon::PROJECT_MAX_WIDTH + 1.,
        "the fitted heading {fitted:?} shaped to {measured} past the 260-unit header column"
    );
    let title_left = placed.rect.left + photon::TEXT_LEAD;
    let title_right = title_left + photon::PROJECT_MAX_WIDTH;
    assert!(
        f32::from(project.left()) >= title_left - 1.
            && f32::from(project.right()) <= title_right + 1.,
        "the CJK heading crossed the header column: {project:?}"
    );
    assert!(project.top() >= px(placed.rect.top));
    assert!(project.bottom() <= px(placed.rect.top + photon::header_height(big)));
    for role in [Role::Host, Role::Ordinal] {
        let drawn = cx
            .debug_bounds(selector(role))
            .unwrap_or_else(|| panic!("{} is not drawn", selector(role)));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top + photon::header_height(big)));
        assert!(drawn.bottom() <= px(placed.rect.bottom - photon::HOST_FIELD_BOTTOM));
        assert!(
            f32::from(drawn.size.height) >= big - 0.5,
            "{role:?} is shorter than the model line: {:?}",
            drawn.size.height
        );
    }
    let host = cx.debug_bounds(selector(Role::Host)).unwrap();
    let ordinal = cx.debug_bounds(selector(Role::Ordinal)).unwrap();
    assert!(
        ordinal.top() >= host.bottom(),
        "the ordinal sits below the grown host"
    );
    let art = cx
        .debug_bounds("identity-photon")
        .expect("the grown plate draws its art canvas");
    assert!(close(art.left(), placed.rect.left));
    assert!(close(art.size.height, placed.rect.height()));
}

/// During the reveal/fold travel the handoff cuts the badge to the moving clip
/// box; the plate, art and words stay anchored to the destination plate rect
/// instead of sliding and reflowing with the clip (MT-01).
#[gpui::test]
fn photon_anchors_art_and_words_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_photon(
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
    let heading = cx
        .debug_bounds("identity-photon-heading")
        .expect("heading drawn");
    let art = cx
        .debug_bounds("identity-photon")
        .expect("art canvas drawn");
    let clip = Rect {
        left: placed.rect.left + 70.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, badge) = draw_photon_clip(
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
            "heading",
            heading,
            cx.debug_bounds("identity-photon-heading")
                .expect("heading drawn clipped"),
        ),
        (
            "art",
            art,
            cx.debug_bounds("identity-photon")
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

/// The folded tab's strip, grid box and title stay anchored to the destination
/// plate while the handoff cuts the badge.
#[gpui::test]
fn photon_tab_stays_anchored_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_photon(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    let strip = cx
        .debug_bounds("identity-photon-tab")
        .expect("tab strip drawn");
    let grid = cx
        .debug_bounds("identity-photon-grid")
        .expect("tab grid drawn");
    let clip = Rect {
        left: placed.rect.left + 20.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, _) = draw_photon_clip(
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
        .debug_bounds("identity-photon-tab")
        .expect("tab strip drawn clipped");
    let grid_after = cx
        .debug_bounds("identity-photon-grid")
        .expect("tab grid drawn clipped");
    for (name, before, after) in [("strip", strip, strip_after), ("grid", grid, grid_after)] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}
