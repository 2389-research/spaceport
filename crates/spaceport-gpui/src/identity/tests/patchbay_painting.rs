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
