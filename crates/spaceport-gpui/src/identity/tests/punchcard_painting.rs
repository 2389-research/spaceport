// ABOUTME: Pins Punchcard's painter through the real GPUI window: card, holes, reader, host code and folded tab.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{Badge, TEXT_SIZE, selector};
use crate::identity::punchcard;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{Bounds, Pixels, Rgba, TestAppContext, VisualTestContext, Window, px, rgb, size};
use measure::{Inputs, Rect, place};
use paint::Ink;
use palette::Reading;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// Draws one Punchcard badge at `density` in `color_mode`, answering the
/// placement, the plate the window painted and the context its window is drawn
/// in.
fn draw_punchcard(
    cx: &mut TestAppContext,
    identity: state::Commit,
    density: Density,
    color_mode: ColorMode,
    animates: bool,
) -> (&mut VisualTestContext, measure::Placement, Bounds<Pixels>) {
    let usable = Rect::new(0., 0., 800., 600.);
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
                usable,
            },
        )
        .unwrap();
        Badge {
            animates,
            color_mode,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |badge, _| badge.placement.clone());
    let plate = cx
        .debug_bounds("identity-badge")
        .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
    (cx, placed, plate)
}

/// The reading the badge paints `placed` with in `color_mode`.
fn reading_of(placed: &measure::Placement, color_mode: ColorMode) -> Reading {
    let config = crate::config::Config::default();
    let theme = crate::config::Theme::default();
    let ink = Ink {
        color_mode,
        mono: &config.terminal,
        project: &config.sidebar,
        text_size: TEXT_SIZE,
        theme: &theme,
        opaque: false,
        tint: Tint::Theme,
        animates: false,
    };
    paint::reading(placed, &ink)
}

/// The hole quads painted in the physical rectangle `[left, right]` × `[top,
/// bottom]`: total, punched (opaque) and ghost (translucent, under 0.25), in
/// the dark ink's `deep`.
fn hole_quads(
    window: &Window,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    deep: u32,
) -> (usize, usize, usize) {
    let target = rgb(deep);
    let mut total = 0;
    let mut punched = 0;
    let mut ghost = 0;
    for quad in window.painted_quads() {
        let bounds = quad.bounds;
        let x = bounds.origin.x.0;
        let y = bounds.origin.y.0;
        if x < left - 1. || x + bounds.size.width.0 > right + 1. {
            continue;
        }
        if y < top - 1. || y + bounds.size.height.0 > bottom + 1. {
            continue;
        }
        let Some(solid) = quad.background.as_solid() else {
            continue;
        };
        let got = Rgba::from(solid);
        if (got.r - target.r).abs() > 2. / 255.
            || (got.g - target.g).abs() > 2. / 255.
            || (got.b - target.b).abs() > 2. / 255.
        {
            continue;
        }
        total += 1;
        if got.a > 0.9 {
            punched += 1;
        } else if got.a < 0.25 {
            ghost += 1;
        }
    }
    (total, punched, ghost)
}

/// The matrix's hole quads on the expanded card, from its physical bounds.
fn expanded_holes(
    cx: &mut VisualTestContext,
    plate: Bounds<Pixels>,
    deep: u32,
) -> (usize, usize, usize) {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let wanted = plate.scale(scale);
        let x0 = wanted.origin.x.0;
        let y0 = wanted.origin.y.0;
        let x1 = x0 + wanted.size.width.0;
        let y1 = y0 + wanted.size.height.0;
        let title = punchcard::title_height(380., 104.) * scale + 2.;
        hole_quads(window, x0, y0 + title + 1., x1, y1, deep)
    })
}

/// The fixture row's Punchcard identity at `treatment`.
fn identity() -> state::Commit {
    commit(FIRST, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(Treatment::new(punchcard::TREATMENT).unwrap())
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

/// The expanded card's own canvas, its holes canvas, its read head and its
/// host code, each where the sheet puts it.
fn check_expanded_art(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let title = punchcard::title_height(380., 104.);
    let card = cx
        .debug_bounds("identity-punchcard-card")
        .expect("the expanded card draws its own outline");
    let holes = cx
        .debug_bounds("identity-punchcard")
        .expect("the expanded card draws its matrix");
    for layer in [card, holes] {
        assert!(close(layer.left(), placed.rect.left));
        assert!(close(layer.top(), placed.rect.top));
        assert!(close(layer.size.width, 380.));
        assert!(close(layer.size.height, 104.));
    }
    // The reduced-motion frame stands at phase zero: the 6 × 32 head is over
    // the first column, under its title rule.
    let reader = cx
        .debug_bounds("identity-reader")
        .expect("the expanded card draws its read head");
    assert!(close(reader.left(), placed.rect.left + 9.));
    assert!(close(
        reader.top(),
        placed.rect.top + title + 3. * 104. / 108.
    ));
    assert!(close(reader.size.width, 6.));
    assert!(close(reader.size.height, 32. * 104. / 108.));
    // The host code sits in the right title cell, centred at x 309.
    let code = cx
        .debug_bounds("identity-host-code")
        .expect("the expanded card draws its host code");
    assert!(close(code.left(), placed.rect.left + 259.));
    assert!(close(code.size.width, 100.));
    assert!(close(code.size.height, title));
    assert!(
        (f32::from(code.left()) + f32::from(code.size.width) / 2. - (placed.rect.left + 309.))
            .abs()
            <= 0.5
    );
}

/// The words stay in the ruled title area left of the seam and right of the
/// 19 px lead.
fn check_expanded_words(cx: &mut VisualTestContext, placed: &measure::Placement) {
    let title = punchcard::title_height(380., 104.);
    for part in &placed.display.line {
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        assert!(drawn.left() >= px(placed.rect.left) && drawn.right() <= px(placed.rect.right));
        assert!(drawn.top() >= px(placed.rect.top) && drawn.bottom() <= px(placed.rect.bottom));
        assert!(
            f32::from(drawn.right()) <= placed.rect.left + 259. + 0.5,
            "{selector} at {drawn:?} crossed the seam"
        );
    }
    let project = cx
        .debug_bounds("identity-project")
        .expect("the expanded card draws its project line");
    assert!(f32::from(project.left()) >= placed.rect.left + 19. - 0.5);
    assert!(f32::from(project.right()) <= placed.rect.left + 259. + 0.5);
    assert!(f32::from(project.bottom()) <= placed.rect.top + title + 0.5);
}

#[gpui::test]
fn punchcard_draws_the_expanded_card_the_holes_and_the_reader(cx: &mut TestAppContext) {
    let (cx, placed, plate) =
        draw_punchcard(cx, identity(), Density::Expanded, ColorMode::Full, false);
    check_plate(plate, &placed);
    assert_eq!(placed.rect.width(), 380.);
    assert_eq!(placed.rect.height(), 104.);
    check_expanded_art(cx, &placed);
    check_expanded_words(cx, &placed);
    // Fixture 01's reduced-motion frame paints all 135 holes: the word 0x842's
    // 36 set bits opaque and 99 ghosts — the bounded frame budget this host
    // counts (no wall-clock timing: the native frame/GPU cost stays owed on
    // #1384).
    let deep = punchcard::deep(reading_of(&placed, ColorMode::Full));
    let (total, punched, ghost) = expanded_holes(cx, plate, deep);
    assert_eq!((total, punched, ghost), (135, 36, 99));
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Punchcard draws no Waybill stub"
    );
    assert_punchcard_empty_slot(cx);
}

#[gpui::test]
fn punchcard_draws_the_folded_tab_as_four_columns_and_three_rows(cx: &mut TestAppContext) {
    let (cx, placed, plate) = draw_punchcard(cx, identity(), Density::Tab, ColorMode::Full, false);
    check_plate(plate, &placed);
    // The tab's 26 px hole patch leads the line at its 8 px inset.
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the folded tab draws its hole patch box");
    assert!(close(mark.size.width, 26.));
    assert!(close(mark.size.height, 26.));
    assert!(close(mark.left(), placed.rect.left + 8.));
    let patch = cx
        .debug_bounds("identity-punchcard")
        .expect("the folded tab draws its first four columns");
    assert_eq!(patch, mark);
    assert!(
        cx.debug_bounds("identity-punchcard-card").is_none(),
        "the folded tab draws no expanded card"
    );
    assert!(
        cx.debug_bounds("identity-reader").is_none(),
        "the folded tab draws no read head"
    );
    assert!(
        cx.debug_bounds("identity-host-code").is_none(),
        "the folded tab draws no host code"
    );
    assert!(
        cx.debug_bounds("identity-project").is_none(),
        "the folded tab drops the project line"
    );
    assert!(
        cx.debug_bounds("identity-initials").is_some(),
        "the folded tab keeps its initials"
    );
    // The word 0x842's 12 holes: 3 punched and 9 ghosts in the 26 px patch.
    let deep = punchcard::deep(reading_of(&placed, ColorMode::Full));
    let (total, punched, ghost) = cx.update(|window, _| {
        let scale = window.scale_factor();
        let wanted = mark.scale(scale);
        let left = wanted.origin.x.0;
        let top = wanted.origin.y.0;
        hole_quads(
            window,
            left,
            top,
            left + wanted.size.width.0,
            top + wanted.size.height.0,
            deep,
        )
    });
    assert_eq!((total, punched, ghost), (12, 3, 9));
}

#[gpui::test]
fn punchcard_draws_the_same_geometry_in_every_colour_mode(cx: &mut TestAppContext) {
    type Drawn = (
        ColorMode,
        Bounds<Pixels>,
        Bounds<Pixels>,
        Bounds<Pixels>,
        Bounds<Pixels>,
    );
    let mut drawn: Vec<Drawn> = Vec::new();
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let (cx, placed, plate) = draw_punchcard(cx, identity(), Density::Expanded, mode, false);
        let card = cx
            .debug_bounds("identity-punchcard-card")
            .unwrap_or_else(|| panic!("{mode:?}: no card is drawn"));
        let holes = cx
            .debug_bounds("identity-punchcard")
            .unwrap_or_else(|| panic!("{mode:?}: no matrix is drawn"));
        let reader = cx
            .debug_bounds("identity-reader")
            .unwrap_or_else(|| panic!("{mode:?}: no reader is drawn"));
        let deep = punchcard::deep(reading_of(&placed, mode));
        let (total, punched, _) = expanded_holes(cx, plate, deep);
        assert_eq!((total, punched), (135, 36), "{mode:?}");
        drawn.push((mode, plate, card, holes, reader));
    }
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let found = |want: ColorMode| {
            drawn
                .iter()
                .find(|(mode, ..)| *mode == want)
                .map(|(_, plate, card, holes, reader)| (*plate, *card, *holes, *reader))
                .unwrap()
        };
        let (full_plate, full_card, full_holes, full_reader) = found(ColorMode::Full);
        let (plate, card, holes, reader) = found(mode);
        assert_eq!(plate, full_plate, "{mode:?}");
        assert_eq!(card, full_card, "{mode:?}");
        assert_eq!(holes, full_holes, "{mode:?}");
        assert_eq!(reader, full_reader, "{mode:?}");
    }
}

#[gpui::test]
fn a_punchcard_canvas_asks_for_no_frame_of_its_own(cx: &mut TestAppContext) {
    for animates in [false, true] {
        let (cx, _, _) =
            draw_punchcard(cx, identity(), Density::Expanded, ColorMode::Full, animates);
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(
            asked, 0,
            "animates={animates}: a canvas asks for no frame of its own"
        );
    }
}

/// A workspace that holds every slot has no accepted dye: the card, its rules,
/// host code and words stay, and no holes or read head are drawn.
fn assert_punchcard_empty_slot(cx: &mut TestAppContext) {
    let treatment = Treatment::new(punchcard::TREATMENT).unwrap();
    let mut identity = identity();
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (cx, placed, plate) =
        draw_punchcard(cx, identity, Density::Expanded, ColorMode::Full, false);
    assert!(cx.debug_bounds("identity-punchcard-card").is_some());
    assert!(cx.debug_bounds("identity-host-code").is_some());
    assert!(
        cx.debug_bounds("identity-punchcard").is_none(),
        "no accepted slot draws no holes"
    );
    assert!(
        cx.debug_bounds("identity-reader").is_none(),
        "no accepted slot draws no read head"
    );
    assert!(cx.debug_bounds("identity-host").is_some());
    assert!(cx.debug_bounds("identity-project").is_some());
    let deep = punchcard::deep(reading_of(&placed, ColorMode::Full));
    let (total, _, _) = expanded_holes(cx, plate, deep);
    assert_eq!(total, 0, "no accepted slot paints no hole quads");
}
