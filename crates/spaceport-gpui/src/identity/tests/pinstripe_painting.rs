// ABOUTME: Pins Pinstripe's painter through the real GPUI window: the pinstriped sheet, the lamps, the beads, the pole, the words and the folded strip.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{TEXT_SIZE, selector};
use crate::identity::pinstripe;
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

/// One Pinstripe badge on an empty plate, drawn at one text size, colour mode
/// and cadence.
struct Plate {
    /// The handoff clip box, when a travel is cutting the plate.
    clip: Option<Rect>,
    /// Whether the treatment's own motion runs this frame (ID-05, MT-02):
    /// Pinstripe scrolls its pole only on the expanded plate.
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

/// Draws one Pinstripe plate at `density`, `text_size`, `color_mode` and
/// `animates`, answering the context, the placement and the plate painted.
fn draw_pinstripe(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    text_size: f32,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    draw_pinstripe_clip(cx, identity, density, text_size, color_mode, animates, None)
}

/// Draws one Pinstripe plate cut by an explicit handoff `clip`, for the travel
/// anchoring test.
fn draw_pinstripe_clip(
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

/// Fixture 01's Pinstripe identity: R = 0, F = 3, C = 0, E = 3, D = 22692485.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(pinstripe::TREATMENT).unwrap())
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
            found.push(Painted { solid });
        }
        found
    })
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

/// Whether `quad` paints `colour` (within two steps of an 8-bit channel, as the
/// window's own blending may round).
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
/// selectors are the expanded ones.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let canvas = cx
        .debug_bounds("identity-pinstripe")
        .expect("the expanded plate draws its sheet canvas");
    assert!(close(canvas.left(), placed.mask.left));
    assert!(close(canvas.top(), placed.mask.top));
    assert!(close(canvas.size.width, placed.mask.width()));
    assert!(close(canvas.size.height, placed.mask.height()));
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the plate's art box");
    assert!(close(mark.left(), placed.mask.left));
    assert!(close(mark.top(), placed.mask.top));
    assert!(
        cx.debug_bounds("identity-pinstripe-pole").is_none()
            || cx
                .debug_bounds("identity-pinstripe-pole")
                .is_some_and(|pole| close(pole.size.width, pinstripe::POLE_INNER_WIDTH)),
        "the pole layer is the inner rounded box"
    );
    assert!(
        cx.debug_bounds("identity-pinstripe-tab").is_none(),
        "the expanded plate never draws the folded strip"
    );
    assert!(
        cx.debug_bounds("identity-pinstripe-beads").is_none(),
        "the expanded plate draws its beads in the sheet canvas"
    );
}

/// The expanded words: the project centred in the title bar, the host at the
/// Atlas lead and the ordinal centred in its own column at x = 316.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let rect = placed.rect;
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded plate draws its project line");
    let column = rect.left + pinstripe::TEXT_LEAD;
    assert!(
        f32::from(project.left()) >= column - 0.5,
        "the project starts inside the title column: {project:?}"
    );
    assert!(
        f32::from(project.right()) <= column + pinstripe::PROJECT_MAX_WIDTH + 0.5,
        "the project crossed the title column: {project:?}"
    );
    let centre = (f32::from(project.left()) + f32::from(project.right())) / 2.;
    assert!(
        (centre - (rect.left + pinstripe::TEXT_CENTRE_X)).abs() <= 1.5,
        "the project is centred at x = 185: {centre}"
    );
    assert!(project.top() >= px(rect.top + pinstripe::TITLE_TOP));
    assert!(project.bottom() <= px(rect.top + pinstripe::TITLE_BAR));
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the expanded plate draws its host line");
    assert!(
        close(host.left(), rect.left + pinstripe::HOST_LEAD),
        "the host starts at x = 86: {host:?}"
    );
    assert!(
        host.top() >= px(rect.top + pinstripe::host_top(TEXT_SIZE)),
        "the host sits under the title bar"
    );
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the expanded plate draws its ordinal");
    let ordinal_centre = (f32::from(ordinal.left()) + f32::from(ordinal.right())) / 2.;
    assert!(
        (ordinal_centre - (rect.left + pinstripe::ORDINAL_CENTRE)).abs() <= 1.5,
        "the ordinal is centred at x = 316: {ordinal_centre}"
    );
    assert!(
        f32::from(ordinal.left()) > f32::from(host.right()),
        "the ordinal sits beside the host, never over it: {ordinal:?} {host:?}"
    );
    assert!(
        cx.debug_bounds(selector(Role::Code)).is_none(),
        "the expanded plate prints no extra code beside the ordinal"
    );
    assert!(cx.debug_bounds("identity-stub").is_none());
}

#[gpui::test]
fn pinstripe_draws_the_sheet_lamps_beads_pole_and_words(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_pinstripe(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 370.);
    assert_eq!(placed.rect.height(), 113.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // The pinned fixture-01 frame: R = 0, F = 3, C = 0, E = 3, D = 22692485.
    let inputs = placed
        .display
        .commit
        .art
        .inputs
        .expect("fixture 01 holds an accepted dye");
    assert_eq!(
        (
            inputs.form,
            inputs.cut,
            inputs.index,
            inputs.detail,
            inputs.dye
        ),
        (3, 0, 3, 22_692_485, 0)
    );
    // The sheet's own stops are painted: the three-stop field, the title ramp
    // and the pole's gloss are gradients, and the pole's bars are solid.
    let reading = paint::reading(
        &placed,
        &Ink {
            color_mode: ColorMode::Full,
            mono: &crate::config::Config::default().terminal,
            project: &crate::config::Config::default().sidebar,
            text_size: TEXT_SIZE,
            theme: &crate::config::Theme::default(),
            opaque: false,
            tint: Tint::Theme,
            animates: true,
        },
    );
    let hue = pinstripe::hue(Tint::Theme, &crate::config::Theme::default());
    let area = placed.rect;
    assert!(
        gradients_in(cx, area) >= 6,
        "the field, the title ramp, the pole's gloss and the beads are gradients"
    );
    let quads = painted_in(cx, area);
    assert!(
        counted(&quads, reading.ground) >= 1,
        "the sheet's ground is painted"
    );
    // The three conventional lamps and the beads are discs, which the window
    // paints as paths; the pole's housing is the one flat quad among them.
    // The barber pole's own fill is painted under its bars.
    let pole = pinstripe::paint_ink(pinstripe::POLE_FILL, reading, ColorMode::Full, hue) >> 8;
    assert!(counted(&quads, pole) >= 1, "the pole's housing is painted");
    assert!(
        cx.debug_bounds("identity-pinstripe-pole").is_some(),
        "the pole's clipped layer is drawn"
    );
    // Advancing the clock moves the bars and nothing else: the plate, the
    // words and the bead box stay where they are (MT-02).
    let before = (
        cx.debug_bounds("identity-project"),
        cx.debug_bounds(selector(Role::Host)),
        cx.debug_bounds(selector(Role::Ordinal)),
    );
    cx.update(|_, cx| cx.refresh_windows());
    let after = (
        cx.debug_bounds("identity-project"),
        cx.debug_bounds(selector(Role::Host)),
        cx.debug_bounds(selector(Role::Ordinal)),
    );
    assert_eq!(before, after, "the words never move");
}

/// The capsule's four-stop ramp is cut to its pill outline instead of being
/// painted as square gradient quads: GPUI 0.3 clips overflow to a rectangle, so
/// the silhouette has to be the geometry.
#[gpui::test]
fn pinstripe_cuts_the_capsule_ramp_to_its_pill_outline(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_pinstripe(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    let capsule = Rect::new(
        placed.rect.left + pinstripe::CAPSULE_LEAD,
        placed.rect.top + pinstripe::CAPSULE_TOP,
        pinstripe::CAPSULE_WIDTH,
        pinstripe::CAPSULE_HEIGHT,
    );
    let (square_bands, outlined) = cx.update(|window, _| {
        let scale = window.scale_factor();
        let mut square_bands = 0;
        let mut outlined = false;
        for quad in window.painted_quads() {
            let left = quad.bounds.origin.x.0 / scale;
            let top = quad.bounds.origin.y.0 / scale;
            let right = left + quad.bounds.size.width.0 / scale;
            let bottom = top + quad.bounds.size.height.0 / scale;
            let inside = left >= capsule.left - 1.
                && right <= capsule.right + 1.
                && top >= capsule.top - 1.
                && bottom <= capsule.bottom + 1.;
            if inside && quad.background.as_solid().is_none() {
                square_bands += 1;
            }
            let on_box = (left - capsule.left).abs() <= 0.5
                && (top - capsule.top).abs() <= 0.5
                && (right - capsule.right).abs() <= 0.5
                && (bottom - capsule.bottom).abs() <= 0.5;
            if on_box && quad.border_widths.top.0 > 0. {
                outlined = true;
            }
        }
        (square_bands, outlined)
    });
    assert_eq!(
        square_bands, 0,
        "the capsule's ramp is cut to its pill, never painted as square gradient quads"
    );
    assert!(
        outlined,
        "the capsule keeps its 1-unit outline on the pill's own box"
    );
}

#[gpui::test]
fn pinstripe_draws_the_folded_tab_with_its_beads_and_title(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_pinstripe(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    check_plate(plate, &placed);
    assert!(
        cx.debug_bounds("identity-pinstripe").is_none(),
        "the folded tab draws no expanded sheet"
    );
    assert!(
        cx.debug_bounds("identity-pinstripe-pole").is_none(),
        "the folded tab draws no pole"
    );
    let strip = cx
        .debug_bounds("identity-pinstripe-tab")
        .expect("the folded tab draws its strip");
    assert!(close(strip.left(), placed.rect.left + pinstripe::BORDER));
    assert!(close(
        strip.size.width,
        placed.rect.width() - 2. * pinstripe::BORDER
    ));
    let beads = cx
        .debug_bounds("identity-pinstripe-beads")
        .expect("the folded tab draws its bead canvas");
    assert!(close(beads.size.width, pinstripe::TAB.mark));
    assert!(close(beads.size.height, pinstripe::TAB.mark));
    let mark = cx.debug_bounds("identity-mark").expect("the tab art box");
    assert_eq!(mark.size.width, px(pinstripe::TAB.mark));
    assert_eq!(mark.size.height, px(pinstripe::TAB.mark));
    // The shared line prints the initials, the host, the ordinal and the code
    // in the Atlas title column.
    for role in [Role::Host, Role::Ordinal, Role::Code] {
        assert!(
            cx.debug_bounds(selector(role)).is_some(),
            "the folded tab prints {role:?}"
        );
    }
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the tab prints its ordinal");
    assert!(
        f32::from(ordinal.left()) >= placed.rect.left + pinstripe::TAB.inset + pinstripe::TAB.mark,
        "the title column starts past the bead box: {ordinal:?}"
    );
    // The strip paints the title ramp's white rules.
    let reading = paint::reading(
        &placed,
        &Ink {
            color_mode: ColorMode::Full,
            mono: &crate::config::Config::default().terminal,
            project: &crate::config::Config::default().sidebar,
            text_size: TEXT_SIZE,
            theme: &crate::config::Theme::default(),
            opaque: false,
            tint: Tint::Theme,
            animates: true,
        },
    );
    let hue = pinstripe::hue(Tint::Theme, &crate::config::Theme::default());
    let quads = painted_in(cx, placed.rect);
    let rule = pinstripe::paint_ink(pinstripe::RAMP_LOW, reading, ColorMode::Full, hue) >> 8;
    assert!(
        counted(&quads, rule) >= 1,
        "the strip's ramp foot is painted"
    );
}

#[gpui::test]
fn pinstripe_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    let mut plates = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (_, placed, plate) =
            draw_pinstripe(cx, identity(), Density::Expanded, TEXT_SIZE, mode, false);
        check_plate(plate, &placed);
        assert_eq!(
            placed.rect,
            plates
                .first()
                .map_or(placed.rect, |p: &measure::Placement| p.rect)
        );
        plates.push(placed);
    }
    assert_eq!(
        plates[0].rect, plates[2].rect,
        "the mode never moves the plate"
    );
}

#[gpui::test]
fn the_reduced_motion_frame_reads_the_same_words_as_a_running_one(cx: &mut TestAppContext) {
    let (cx, still, still_plate) = draw_pinstripe(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        false,
    );
    let still_words = (
        cx.debug_bounds("identity-project"),
        cx.debug_bounds(selector(Role::Host)),
        cx.debug_bounds(selector(Role::Ordinal)),
    );
    let (cx, running, running_plate) = draw_pinstripe(
        cx,
        identity(),
        Density::Expanded,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    let running_words = (
        cx.debug_bounds("identity-project"),
        cx.debug_bounds(selector(Role::Host)),
        cx.debug_bounds(selector(Role::Ordinal)),
    );
    assert_eq!(still.rect, running.rect);
    assert_eq!(
        still_plate, running_plate,
        "the resting plate keeps its size"
    );
    assert_eq!(
        still_words, running_words,
        "a plate that may not animate draws the same words"
    );
    assert!(
        cx.debug_bounds("identity-pinstripe-pole").is_some(),
        "the resting plate still draws its pole"
    );
}

#[gpui::test]
fn pinstripe_holds_a_wide_glyph_and_a_long_heading_inside_the_plate_at_two_hundred_percent_text(
    cx: &mut TestAppContext,
) {
    let big = TEXT_SIZE * 2.;
    let heading = commit(
        FIRST,
        "agent-tubes nightlies and verification sweep for the whole fleet",
        "tinyboi",
        Some(1),
        Some("KJ"),
    )
    .at_treatment(Treatment::new(pinstripe::TREATMENT).unwrap());
    let (cx, placed, plate) =
        draw_pinstripe(cx, heading, Density::Expanded, big, ColorMode::Full, false);
    check_plate(plate, &placed);
    let expected = pinstripe::plate_height(big);
    assert!(expected > pinstripe::PLATE_HEIGHT);
    assert!(close(plate.size.height, expected));
    let rect = placed.rect;
    let canvas = cx
        .debug_bounds("identity-pinstripe")
        .expect("the grown plate draws its sheet");
    assert!(close(canvas.size.height, placed.mask.height()));
    let project = cx
        .debug_bounds("identity-project")
        .expect("the grown plate draws its project");
    assert!(
        f32::from(project.left()) >= rect.left + pinstripe::TEXT_LEAD - 0.5,
        "the project stays inside its column"
    );
    assert!(
        f32::from(project.right())
            <= rect.left + pinstripe::TEXT_LEAD + pinstripe::PROJECT_MAX_WIDTH + 0.5,
        "the project stays inside its column: {project:?}"
    );
    let host = cx
        .debug_bounds(selector(Role::Host))
        .expect("the grown plate draws its host");
    assert!(
        f32::from(host.right())
            <= rect.left + pinstripe::HOST_LEAD + pinstripe::HOST_MAX_WIDTH + 1.
    );
    let ordinal = cx
        .debug_bounds(selector(Role::Ordinal))
        .expect("the grown plate draws its ordinal");
    assert!(
        f32::from(ordinal.right()) <= rect.right,
        "the ordinal stays inside the plate"
    );
    assert!(
        cx.debug_bounds("identity-pinstripe-pole").is_some(),
        "the pole still draws under the grown column"
    );
    let pole = cx
        .debug_bounds("identity-pinstripe-pole")
        .expect("the pole layer");
    assert!(
        f32::from(pole.top()) >= f32::from(ordinal.bottom()),
        "the pole sits below the column: {pole:?} {ordinal:?}"
    );
}

/// During the reveal/fold travel the handoff cuts the badge to the moving clip
/// box; the art, words and folded strip stay anchored to the destination plate
/// rect instead of sliding and reflowing with the clip (MT-01).
#[gpui::test]
fn pinstripe_anchors_art_and_words_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_pinstripe(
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
        .debug_bounds("identity-pinstripe")
        .expect("art canvas drawn");
    let pole = cx
        .debug_bounds("identity-pinstripe-pole")
        .expect("pole layer drawn");
    let clip = Rect {
        left: placed.rect.left + 70.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, badge) = draw_pinstripe_clip(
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
            cx.debug_bounds("identity-pinstripe")
                .expect("art canvas drawn clipped"),
        ),
        (
            "pole",
            pole,
            cx.debug_bounds("identity-pinstripe-pole")
                .expect("pole layer drawn clipped"),
        ),
    ] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}

/// The folded tab's strip and bead box stay anchored to the destination plate
/// while the handoff cuts the badge.
#[gpui::test]
fn pinstripe_tab_stays_anchored_to_the_plate_during_handoff(cx: &mut TestAppContext) {
    let (cx, placed, _) = draw_pinstripe(
        cx,
        identity(),
        Density::Tab,
        TEXT_SIZE,
        ColorMode::Full,
        true,
    );
    let strip = cx
        .debug_bounds("identity-pinstripe-tab")
        .expect("tab strip drawn");
    let beads = cx
        .debug_bounds("identity-pinstripe-beads")
        .expect("bead canvas drawn");
    let clip = Rect {
        left: placed.rect.left + 20.,
        top: placed.rect.top,
        right: placed.rect.right,
        bottom: placed.rect.bottom,
    };
    let (cx, clipped, _) = draw_pinstripe_clip(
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
        .debug_bounds("identity-pinstripe-tab")
        .expect("tab strip drawn clipped");
    let beads_after = cx
        .debug_bounds("identity-pinstripe-beads")
        .expect("bead canvas drawn clipped");
    for (name, before, after) in [("strip", strip, strip_after), ("beads", beads, beads_after)] {
        assert!(
            close(after.left(), f32::from(before.left()))
                && close(after.top(), f32::from(before.top())),
            "{name} slid with the clip: {before:?} -> {after:?}"
        );
    }
}
