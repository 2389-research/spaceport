// ABOUTME: Pins Callsign's painter through the real text shaping: plate, mark box, drawn sign and list.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
use super::*;

use display::{Density, Role};
use fixtures::{FIRST, commit};
use gpui::{
    Bounds, Pixels, SharedString, TestAppContext, TextRun, Window, div, prelude::*, px, rgb, size,
};
use measure::{Inputs, Rect, place};
use paint::Ink;
use spaceport_settings::{ColorMode, FontConfig, Tint};

/// The size every part is measured and drawn at.
const TEXT_SIZE: f32 = 12.;

/// One badge on an empty plate, drawn where the measure step placed it, in one
/// colour mode.
struct Badge {
    color_mode: ColorMode,
    placement: measure::Placement,
}

impl Render for Badge {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let config = crate::config::Config::default();
        let theme = crate::config::Theme::default();
        let ink = Ink {
            color_mode: self.color_mode,
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme: &theme,
            tint: Tint::Theme,
        };
        div()
            .relative()
            .size_full()
            .child(paint::badge(&self.placement, &ink))
    }
}

/// The width `text` takes as the window shapes it in `face` at `at`: the face
/// the painter draws it in, so the measure step and the painter read the same
/// metrics.
fn shaped(window: &Window, face: &FontConfig, text: &str, at: f32) -> f32 {
    let font = spaceport_widgets::fonts::font_for(face);
    window
        .text_system()
        .shape_line(
            SharedString::from(text.to_owned()),
            px(at),
            &[TextRun {
                len: text.len(),
                font,
                color: rgb(0xffffff).into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            }],
            None,
        )
        .width
        .as_f32()
}

/// The debug selector one part of a display list is read back by.
fn selector(role: Role) -> &'static str {
    match role {
        Role::Code => "identity-code",
        Role::Host => "identity-host",
        Role::Initials => "identity-initials",
        Role::Ordinal => "identity-ordinal",
    }
}

#[gpui::test]
fn both_densities_draw_inside_the_plate_they_measured(cx: &mut TestAppContext) {
    let usable = Rect::new(0., 0., 800., 600.);
    for density in [Density::Expanded, Density::Tab] {
        let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
        let (view, cx) = cx.add_window_view(move |window, _| {
            let face = crate::config::Config::default().terminal;
            let run = |text: &str, at: f32| shaped(window, &face, text, at);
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
        // Shapes round to device pixels, so a plate placed from a shaped
        // width can sit a fraction of a pixel off its measured edge.
        let close = |left: Pixels, right: f32| (f32::from(left) - right).abs() <= 0.5;
        assert!(close(plate.left(), placed.rect.left), "{density:?}");
        assert!(close(plate.top(), placed.rect.top), "{density:?}");
        assert!(close(plate.size.width, placed.rect.width()), "{density:?}");
        assert!(
            close(plate.size.height, placed.rect.height()),
            "{density:?}"
        );
        // The mark's box is the rectangle the sign is clipped to, and the sign's
        // own element lies inside it.
        let mark = cx
            .debug_bounds("identity-mark")
            .unwrap_or_else(|| panic!("{density:?}: no mark is drawn"));
        assert_eq!(mark.size.width, px(placed.mask.width()), "{density:?}");
        assert_eq!(mark.size.height, px(placed.mask.height()), "{density:?}");
        assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
        assert!(mark.top() >= plate.top() && mark.bottom() <= plate.bottom());
        // The sign canvas is drawn inside the mark box. Its bounds are the box
        // by construction (an absolute fill inside the mask div); the fitted
        // geometry itself is pinned headless in tests/marks.rs.
        let sign = cx
            .debug_bounds("identity-sign")
            .unwrap_or_else(|| panic!("{density:?}: the sign is not drawn"));
        assert!(sign.left() >= mark.left() && sign.right() <= mark.right());
        assert!(sign.top() >= mark.top() && sign.bottom() <= mark.bottom());
        // Every part the measure step fitted is drawn, and ends inside the
        // plate: a part the painter drops is a failure, not a skip.
        for part in &placed.display.line {
            let selector = selector(part.role);
            let drawn = cx
                .debug_bounds(selector)
                .unwrap_or_else(|| panic!("{density:?}: {selector} is not drawn"));
            assert!(
                drawn.left() >= plate.left() && drawn.right() <= plate.right(),
                "{density:?}: {selector} at {drawn:?} spills past {plate:?}"
            );
            assert!(
                drawn.top() >= plate.top() && drawn.bottom() <= plate.bottom(),
                "{density:?}: {selector} at {drawn:?} spills past {plate:?}"
            );
        }
        if placed.display.project.is_some() {
            let project = cx
                .debug_bounds("identity-project")
                .expect("the expanded plate draws its project line");
            assert!(project.left() >= plate.left() && project.right() <= plate.right());
            assert!(project.top() >= plate.top() && project.bottom() <= plate.bottom());
        }
    }
}

#[gpui::test]
fn mono_draws_the_same_mark_box_and_sign(cx: &mut TestAppContext) {
    // The colour mode re-derives colour and moves nothing structural: the mark
    // box and the sign stand at the same place in every mode.
    let usable = Rect::new(0., 0., 800., 600.);
    let mut drawn: Vec<(Density, ColorMode, Bounds<Pixels>, Bounds<Pixels>)> = Vec::new();
    for density in [Density::Expanded, Density::Tab] {
        for color_mode in [ColorMode::Full, ColorMode::Monochrome] {
            let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
            let (_, cx) = cx.add_window_view(move |window, _| {
                let face = crate::config::Config::default().terminal;
                let run = |text: &str, at: f32| shaped(window, &face, text, at);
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
                    color_mode,
                    placement,
                }
            });
            cx.simulate_resize(size(px(800.), px(600.)));
            cx.update(|window, cx| window.draw(cx).clear(cx));
            let mark = cx
                .debug_bounds("identity-mark")
                .unwrap_or_else(|| panic!("{density:?} in {color_mode:?}: no mark box is drawn"));
            let sign = cx
                .debug_bounds("identity-sign")
                .unwrap_or_else(|| panic!("{density:?} in {color_mode:?}: no sign is drawn"));
            drawn.push((density, color_mode, mark, sign));
        }
    }
    for density in [Density::Expanded, Density::Tab] {
        let found = |mode: ColorMode| {
            drawn
                .iter()
                .find(|(found, mode_found, ..)| *found == density && *mode_found == mode)
                .map(|(.., mark, sign)| (*mark, *sign))
                .unwrap()
        };
        let (full_mark, full_sign) = found(ColorMode::Full);
        let (mono_mark, mono_sign) = found(ColorMode::Monochrome);
        assert_eq!(mono_mark, full_mark, "{density:?}");
        assert_eq!(mono_sign, full_sign, "{density:?}");
    }
}

/// The sign is fitted to the box the canvas covers, not to the pane's corner of
/// the frame: a GPUI path is painted in window coordinates, so a badge mounted
/// at the focused pane's corner would otherwise draw its mark at the window's
/// own upper left, on top of the first pane's cells (LY-01).
#[::std::prelude::v1::test]
fn the_sign_is_fitted_to_the_box_the_canvas_covers() {
    use gpui::{Bounds, point, size};
    let mask = Rect::new(519., 26.5, 49., 49.);
    // The mark box as the badge mounts it in a pane whose cells start 40 px in
    // and 8 px down.
    let bounds = Bounds::new(point(px(40.), px(8.)), size(px(49.), px(49.)));
    assert_eq!(paint::mask_at(bounds, mask), Rect::new(40., 8., 49., 49.));
    // The canvas's own size is the mask's, so nothing is stretched.
    let placed = paint::mask_at(bounds, mask);
    assert_eq!(placed.width(), mask.width());
    assert_eq!(placed.height(), mask.height());
}
