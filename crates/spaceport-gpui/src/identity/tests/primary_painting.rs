// ABOUTME: Pins Primary's painter through the real GPUI window: the plate, the study canvas, the words.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{Badge, TEXT_SIZE, selector};
use crate::identity::primary;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext, px, size};
use measure::{Inputs, Rect, place};
use spaceport_settings::Treatment;

/// The pane every draw here leaves room in.
const USABLE: Rect = Rect {
    bottom: 720.,
    left: 0.,
    right: 1200.,
    top: 0.,
};

/// Fixture 01's Primary identity: R = 0, F = 3 (the semicircle at x = 78),
/// C = 0 (solid, no foot marks), D = 1183054366.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(primary::TREATMENT).unwrap())
}

/// Draws one Primary badge at `density` and answers the plate the window
/// painted with its context.
fn draw(
    cx: &mut TestAppContext,
    density: Density,
    animates: bool,
) -> (&mut VisualTestContext, Bounds<Pixels>) {
    let identity = identity();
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
                text_size: TEXT_SIZE,
                usable: USABLE,
            },
        )
        .unwrap();
        Badge {
            animates,
            color_mode: spaceport_settings::ColorMode::Full,
            placement,
        }
    });
    cx.simulate_resize(size(px(1200.), px(720.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let plate = cx
        .debug_bounds("identity-badge")
        .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
    let placed = view.read_with(cx, |badge, _| badge.placement.clone());
    assert!(
        (f32::from(plate.size.width) - placed.rect.width()).abs() <= 0.5,
        "{density:?}: the plate is {} wide, measured {}",
        f32::from(plate.size.width),
        placed.rect.width()
    );
    assert!(
        (f32::from(plate.size.height) - placed.rect.height()).abs() <= 0.5,
        "{density:?}: the plate is {} tall, measured {}",
        f32::from(plate.size.height),
        placed.rect.height()
    );
    (cx, plate)
}

/// The expanded plate is the 362 × 104 study with its canvas and its project
/// line, and it asks for no frame of its own while still.
#[gpui::test]
fn primary_draws_the_plate_and_the_study(cx: &mut TestAppContext) {
    let (cx, plate) = draw(cx, Density::Expanded, false);
    assert!(
        (f32::from(plate.size.width) - primary::PLATE_WIDTH).abs() <= 1.,
        "the expanded plate is {} wide",
        f32::from(plate.size.width)
    );
    assert!(
        cx.debug_bounds("identity-primary").is_some(),
        "the study canvas is drawn"
    );
    assert!(
        cx.debug_bounds(selector(Role::Project)).is_some(),
        "the project line is drawn"
    );
    assert!(
        cx.debug_bounds("identity-cassette").is_none(),
        "no other treatment's canvas is drawn"
    );
}

/// A still or covered plate paints the rule at rest: an axis-aligned 30 × 3
/// quad at the lower disc's centre, never a turned path (PRD §41: "Spin only
/// the little rule on the lower disc"; ID-05, MT-02).
#[gpui::test]
fn primary_draws_the_rule_at_rest_when_it_may_not_animate(cx: &mut TestAppContext) {
    let (cx, plate) = draw(cx, Density::Expanded, false);
    let origin_x = f32::from(plate.origin.x);
    let origin_y = f32::from(plate.origin.y);
    // The disc sits at (79, 73) of the plate's 362 × 104 canvas, and the rule
    // spans x −15..15 and y −1.5..1.5 about it.
    let (want_x, want_y) = (origin_x + 79. - 15., origin_y + 73. - 1.5);
    let found = cx.update(|window, _cx| {
        let scale = window.scale_factor();
        window.painted_quads().into_iter().any(|quad| {
            let left = quad.bounds.origin.x.0 / scale;
            let top = quad.bounds.origin.y.0 / scale;
            let width = quad.bounds.size.width.0 / scale;
            let height = quad.bounds.size.height.0 / scale;
            (left - want_x).abs() <= 1.5
                && (top - want_y).abs() <= 1.5
                && (width - 30.).abs() <= 1.5
                && (height - 3.).abs() <= 1.5
        })
    });
    assert!(found, "the rule is painted at rest as a 30 × 3 quad");
}

/// The folded tab draws the study's 26 px box and no project line (PRD §41).
#[gpui::test]
fn primary_draws_the_folded_tab_with_its_study_box(cx: &mut TestAppContext) {
    let (cx, _plate) = draw(cx, Density::Tab, false);
    let canvas = cx
        .debug_bounds("identity-primary")
        .expect("the study canvas is drawn in the tab");
    assert!(
        (f32::from(canvas.size.width) - primary::TAB.mark).abs() <= 1.,
        "the tab's study box is {} wide",
        f32::from(canvas.size.width)
    );
    assert!(
        cx.debug_bounds(selector(Role::Project)).is_none(),
        "the folded tab draws no project line"
    );
    assert!(
        cx.debug_bounds(selector(Role::Initials)).is_some(),
        "the folded tab leads with initials"
    );
}

/// Every solid rectangle the plate paints is opaque and in the palette's own
/// `0xRRGGBB` at full alpha: the plate stock is the study paper
/// `mix(#f5ecd7, dye, .18)`. A palette colour handed straight to `rgba`
/// (`0xRRGGBBAA`) would shift every channel and paint it translucent.
#[gpui::test]
fn every_solid_quad_is_painted_opaque_in_the_study_paper(cx: &mut TestAppContext) {
    use palette::{Reading, Wash};
    use spaceport_settings::Theme;
    use spaceport_settings::{ColorMode, Tint};

    let (cx, plate) = draw(cx, Density::Expanded, false);
    let theme = Theme::builtin("Default").expect("the default theme");
    let wash = Wash::of(
        0,
        ColorMode::Full,
        palette::Field::Pale,
        Tint::Theme,
        theme.primary(),
    )
    .expect("a wash for fixture 01's dye 0");
    let reading = Reading::of(Some(wash), palette::Field::Pale, &theme);
    let want = primary::paper(reading.mark, crate::caption::dark(&theme));
    let (want_r, want_g, want_b) = (
        (want >> 16 & 255) as f32 / 255.,
        (want >> 8 & 255) as f32 / 255.,
        (want & 255) as f32 / 255.,
    );
    let origin = (f32::from(plate.origin.x), f32::from(plate.origin.y));
    let (opaque, stock) = cx.update(|window, _| {
        let scale = window.scale_factor();
        let mut opaque = true;
        let mut stock = false;
        for quad in window.painted_quads() {
            let Some(solid) = quad.background.as_solid().map(gpui::Rgba::from) else {
                continue;
            };
            let left = quad.bounds.origin.x.0 / scale;
            let top = quad.bounds.origin.y.0 / scale;
            let width = quad.bounds.size.width.0 / scale;
            let height = quad.bounds.size.height.0 / scale;
            if left < origin.0 - 1.
                || top < origin.1 - 1.
                || left + width > origin.0 + primary::PLATE_WIDTH + 1.
                || top + height > origin.1 + primary::PLATE_HEIGHT + 1.
            {
                continue;
            }
            if (solid.a - 1.).abs() > 1e-3 {
                opaque = false;
            }
            if (width - primary::PLATE_WIDTH).abs() <= 1.5
                && (height - primary::PLATE_HEIGHT).abs() <= 1.5
                && (solid.r - want_r).abs() < 1e-2
                && (solid.g - want_g).abs() < 1e-2
                && (solid.b - want_b).abs() < 1e-2
            {
                stock = true;
            }
        }
        (opaque, stock)
    });
    assert!(opaque, "every solid quad the plate paints is opaque");
    assert!(
        stock,
        "the plate stock quad is the study paper in 0xRRGGBB at full alpha"
    );
}
