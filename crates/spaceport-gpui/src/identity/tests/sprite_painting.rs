// ABOUTME: Pins Sprite's painter through the real GPUI window: plate, art box, creature and inks.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use super::painting::{Badge, TEXT_SIZE, selector};
use crate::identity::sprite;
use crate::window::identity::shaped;
use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{Bounds, Pixels, Rgba, TestAppContext, VisualTestContext, px, rgb, size};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, Tint, Treatment};

/// Sprite in the real painter: the 368 × 103 stepped plate, the 84 px creature
/// box at its 12 px lead, the bitmap project lettering and the monospaced host
/// line; the folded tab keeps the creature and drops the project line without
/// sparks or motion.
#[gpui::test]
fn sprite_draws_the_chassis_the_creature_and_the_project_line(cx: &mut TestAppContext) {
    let treatment = Treatment::new(sprite::TREATMENT).unwrap();
    for density in [Density::Expanded, Density::Tab] {
        let identity =
            commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
        draw_sprite(cx, identity, density);
    }
    assert_sprite_empty_slot(cx, treatment);
}

/// Draws one Sprite badge at `density` and checks its plate, art box, creature
/// canvas and fitted parts.
fn draw_sprite(cx: &mut TestAppContext, identity: state::Commit, density: Density) {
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
            animates: false,
            color_mode: ColorMode::Full,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |badge, _| badge.placement.clone());
    let plate = cx
        .debug_bounds("identity-badge")
        .unwrap_or_else(|| panic!("{density:?}: no plate is drawn"));
    let close = |left: Pixels, right: f32| (f32::from(left) - right).abs() <= 0.5;
    assert!(close(plate.left(), placed.rect.left), "{density:?}");
    assert!(close(plate.top(), placed.rect.top), "{density:?}");
    assert!(close(plate.size.width, placed.rect.width()), "{density:?}");
    assert!(
        close(plate.size.height, placed.rect.height()),
        "{density:?}"
    );
    let mark = cx
        .debug_bounds("identity-mark")
        .unwrap_or_else(|| panic!("{density:?}: no art box is drawn"));
    assert!(
        (f32::from(mark.size.width) - placed.mask.width()).abs() <= 0.5,
        "{density:?}: {:?}",
        mark.size
    );
    assert!(
        (f32::from(mark.size.height) - placed.mask.height()).abs() <= 0.5,
        "{density:?}: {:?}",
        mark.size
    );
    assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
    assert!(mark.top() >= plate.top() && mark.bottom() <= plate.bottom());
    let creature = cx
        .debug_bounds("identity-sprite")
        .unwrap_or_else(|| panic!("{density:?}: no creature is drawn"));
    assert!(creature.left() >= mark.left() && creature.right() <= mark.right());
    assert!(creature.top() >= mark.top() && creature.bottom() <= mark.bottom());
    for part in &placed.display.line {
        if part.role == Role::Project {
            continue;
        }
        let selector = selector(part.role);
        let drawn = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{density:?}: {selector} is not drawn"));
        assert!(drawn.left() >= plate.left() && drawn.right() <= plate.right());
        assert!(drawn.top() >= plate.top() && drawn.bottom() <= plate.bottom());
    }
    assert!(
        cx.debug_bounds("identity-stub").is_none(),
        "Sprite draws no Waybill stub"
    );
    check_sprite_density(cx, plate, &placed, density);
}

/// The density's own Sprite elements: the expanded stepped chassis, art zone
/// lead and project line, or the square tab without a project line.
fn check_sprite_density(
    cx: &mut VisualTestContext,
    plate: Bounds<Pixels>,
    placed: &measure::Placement,
    density: Density,
) {
    match density {
        Density::Expanded => {
            assert_eq!(placed.rect.width(), 368.);
            assert_eq!(placed.rect.height(), 103.);
            assert_eq!(placed.mask.width(), 84.);
            assert!(
                cx.debug_bounds("identity-sprite-chassis").is_some(),
                "the expanded plate draws its stepped chassis"
            );
            let project = cx
                .debug_bounds("identity-project")
                .expect("the expanded plate draws its bitmap project line");
            assert!(
                f32::from(project.left()) >= placed.rect.left + sprite::TEXT_LEAD - 0.5,
                "{project:?} starts at the art zone's lead"
            );
            assert!(project.right() <= plate.right());
        }
        Density::Tab => {
            assert!(
                cx.debug_bounds("identity-sprite-chassis").is_none(),
                "the folded tab is a square tab, not the stepped chassis"
            );
            assert!(
                cx.debug_bounds("identity-project").is_none(),
                "the folded tab drops the project line"
            );
            assert!(
                cx.debug_bounds("identity-initials").is_some(),
                "the folded tab keeps its initials"
            );
        }
    }
}

/// A workspace that holds every slot keeps Sprite's chassis and words, with no
/// creature in the art box.
fn assert_sprite_empty_slot(cx: &mut TestAppContext, treatment: Treatment) {
    let usable = Rect::new(0., 0., 800., 600.);
    let mut identity =
        commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
    identity.art = state::Art::of(&identity.owner, None, treatment);
    identity.slot = None;
    let (_, cx) = cx.add_window_view(move |window, _| {
        let config = crate::config::Config::default();
        let run = |role: Role, text: &str, at: f32| shaped(window, &config, role, text, at);
        let placement = place(
            &identity,
            &Inputs {
                advance: &run,
                obstacles: &[],
                rtl: false,
                start: Density::Expanded,
                text_size: TEXT_SIZE,
                usable,
            },
        )
        .unwrap();
        Badge {
            animates: false,
            color_mode: ColorMode::Full,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("identity-mark").is_some());
    assert!(
        cx.debug_bounds("identity-sprite").is_none(),
        "no accepted slot draws no creature"
    );
    assert!(
        cx.debug_bounds("identity-sprite-chassis").is_some(),
        "the chassis and words stay with no accepted slot"
    );
    assert!(cx.debug_bounds("identity-project").is_some());
    assert!(cx.debug_bounds("identity-host").is_some());
}

/// Sprite's painter puts its three inks inside the art box: body, dye on the
/// lower rows and the brow/eye highlight — real quads, not only layout bounds.
#[gpui::test]
fn sprite_paints_its_creature_cells_in_the_three_inks(cx: &mut TestAppContext) {
    let treatment = Treatment::new(sprite::TREATMENT).unwrap();
    let identity =
        commit(FIRST, "agent-tubes", "tinyboi", Some(1), Some("KJ")).at_treatment(treatment);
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
                start: Density::Expanded,
                text_size: TEXT_SIZE,
                usable,
            },
        )
        .unwrap();
        Badge {
            animates: false,
            color_mode: ColorMode::Full,
            placement,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let placed = view.read_with(cx, |badge, _| badge.placement.clone());
    let mark = cx
        .debug_bounds("identity-mark")
        .expect("the creature box is drawn");
    let colours = {
        let config = crate::config::Config::default();
        let theme = crate::config::Theme::default();
        let ink = Ink {
            color_mode: ColorMode::Full,
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme: &theme,
            opaque: false,
            tint: Tint::Theme,
            animates: false,
        };
        let reading = paint::reading(&placed, &ink);
        [
            sprite::soft(reading),
            reading.mark,
            sprite::highlight(reading),
        ]
    };
    let found = cx.update(|window, _| {
        let scale = window.scale_factor();
        let wanted = mark.scale(scale);
        let in_box = |x: f32, y: f32| {
            x >= wanted.origin.x.0
                && x <= (wanted.origin.x + wanted.size.width).0
                && y >= wanted.origin.y.0
                && y <= (wanted.origin.y + wanted.size.height).0
        };
        let mut found = [0_usize; 3];
        for quad in window.painted_quads() {
            if !in_box(quad.bounds.origin.x.0, quad.bounds.origin.y.0) {
                continue;
            }
            let Some(solid) = quad.background.as_solid() else {
                continue;
            };
            let got = Rgba::from(solid);
            for (index, colour) in colours.iter().enumerate() {
                let want = rgb(*colour);
                if (got.r - want.r).abs() <= 2. / 255.
                    && (got.g - want.g).abs() <= 2. / 255.
                    && (got.b - want.b).abs() <= 2. / 255.
                    && got.a > 0.5
                {
                    found[index] += 1;
                }
            }
        }
        found
    });
    for (index, label) in ["body", "dye", "highlight"].iter().enumerate() {
        assert!(found[index] > 0, "no {label} cell is painted: {found:?}");
    }
}
