// ABOUTME: Pins Patchbay's painter through the real GPUI window: the plate, the socket canvas and the words.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{Badge, TEXT_SIZE, selector};
use crate::identity::patchbay;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext, px, size};
use measure::{Inputs, Rect, place};
use spaceport_settings::Treatment;

const USABLE: Rect = Rect {
    bottom: 720.,
    left: 0.,
    right: 1200.,
    top: 0.,
};

/// Fixture 01's Patchbay identity: R = 0, F = 1, C = 0, D = 1586889552.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(patchbay::TREATMENT).unwrap())
}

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
    (cx, plate)
}

#[gpui::test]
fn patchbay_draws_the_plate_and_the_socket_canvas(cx: &mut TestAppContext) {
    let (cx, plate) = draw(cx, Density::Expanded, false);
    assert!(
        (f32::from(plate.size.width) - patchbay::PLATE_WIDTH).abs() <= 1.,
        "the expanded plate is {} wide",
        f32::from(plate.size.width)
    );
    assert!(
        (f32::from(plate.size.height) - patchbay::PLATE_HEIGHT).abs() <= 1.,
        "the expanded plate is {} tall",
        f32::from(plate.size.height)
    );
    assert!(
        cx.debug_bounds("identity-patchbay").is_some(),
        "the socket canvas is drawn"
    );
    assert!(
        cx.debug_bounds(selector(Role::Project)).is_some(),
        "the project line is drawn"
    );
}

#[gpui::test]
fn patchbay_draws_the_folded_tab_with_its_box(cx: &mut TestAppContext) {
    let (cx, _plate) = draw(cx, Density::Tab, false);
    let canvas = cx
        .debug_bounds("identity-patchbay")
        .expect("the socket canvas is drawn in the tab");
    assert!(
        (f32::from(canvas.size.width) - patchbay::TAB.mark).abs() <= 1.,
        "the tab's box is {} wide",
        f32::from(canvas.size.width)
    );
    assert!(
        cx.debug_bounds(selector(Role::Initials)).is_some(),
        "the folded tab leads with initials"
    );
}

/// Every solid quad the plate paints is opaque and the plate-size quad is the
/// study's paper at full alpha: a palette `0xRRGGBB` colour passed to `rgba`,
/// which reads `0xRRGGBBAA`, would shift every channel and leave the plate
/// translucent (the #1956 Primary regression, found in Patchbay's review).
///
/// Coverage limit: GPUI 0.3.0's test window exposes `painted_quads()` only, so
/// this pins the plate stock and the socket shell bands; the discs, lamps and
/// cable strokes go through `paint_path` and are pinned by the code read
/// against the Atlas instead.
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
    let want = patchbay::paper(reading.mark);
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
                || left + width > origin.0 + patchbay::PLATE_WIDTH + 1.
                || top + height > origin.1 + patchbay::PLATE_HEIGHT + 1.
            {
                continue;
            }
            // A fully transparent, plate-wide quad paints nothing: GPUI emits
            // one for the rounded plate's own mask. It cannot hide this bug:
            // read as rrggbbaa, the palette colours' alpha byte would be their
            // blue channel (0xd5 paper, 0x1a ink, 0x23 dye, 0xc0 companion),
            // never 0.
            if solid.a == 0. && (width - patchbay::PLATE_WIDTH).abs() <= 1.5 {
                continue;
            }
            if (solid.a - 1.).abs() > 1e-3 {
                opaque = false;
            }
            if (width - patchbay::PLATE_WIDTH).abs() <= 1.5
                && (height - patchbay::PLATE_HEIGHT).abs() <= 1.5
                && (solid.r - want_r).abs() <= 0.01
                && (solid.g - want_g).abs() <= 0.01
                && (solid.b - want_b).abs() <= 0.01
            {
                stock = true;
            }
        }
        (opaque, stock)
    });
    assert!(
        opaque,
        "a solid quad is translucent: colour passed as rrggbb to rgba?"
    );
    assert!(
        stock,
        "the plate stock is not the study paper at full alpha"
    );
}
