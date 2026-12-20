// ABOUTME: Pins the plain painter through the real text shaping: the plate, the mark box and the list.
// ABOUTME: A GPUI test: the shaped width is the window's, so the model stays pinned headless.
#![allow(clippy::unwrap_used)]
use super::*;

use display::Density;
use fixtures::{FIRST, commit};
use gpui::{SharedString, TestAppContext, Window, div, prelude::*, px, size};
use measure::{Inputs, Rect, place};
use paint::Ink;

/// One badge on an empty plate, drawn where the measure step placed it.
struct Badge {
    placement: measure::Placement,
}

impl Render for Badge {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let config = crate::config::Config::default();
        let theme = crate::config::Theme::default();
        let ink = Ink {
            accent: gpui::rgb(theme.active),
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: 12.,
            theme: &theme,
        };
        div()
            .relative()
            .size_full()
            .child(paint::badge(&self.placement, &ink))
    }
}

/// The width `text` takes as the window shapes it at `at`.
fn shaped(window: &Window, text: &str, at: f32) -> f32 {
    window
        .text_system()
        .shape_line(
            SharedString::from(text.to_owned()),
            px(at),
            &[window.text_style().to_run(text.len())],
            None,
        )
        .width
        .as_f32()
}

#[gpui::test]
fn both_densities_draw_inside_the_plate_they_measured(cx: &mut TestAppContext) {
    let identity = commit(FIRST, "Sidebar rewrite", "tinyboi", Some(3), Some("KJ"));
    let usable = Rect::new(0., 0., 800., 600.);
    for density in [Density::Expanded, Density::Tab] {
        let (view, cx) = cx.add_window_view(|window, _| {
            let run = |text: &str, at: f32| shaped(window, text, at);
            let placement = place(
                &identity,
                &Inputs {
                    advance: &run,
                    obstacles: &[],
                    rtl: false,
                    start: density,
                    text_size: 12.,
                    usable,
                },
            )
            .unwrap();
            Badge { placement }
        });
        cx.simulate_resize(size(px(800.), px(600.)));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let placed = view.read_with(cx, |badge, _| badge.placement.clone());
        let plate = cx.debug_bounds("identity-badge").unwrap();
        assert_eq!(plate.left(), px(placed.rect.left), "{density:?}");
        assert_eq!(plate.top(), px(placed.rect.top), "{density:?}");
        assert_eq!(plate.size.width, px(placed.rect.width()), "{density:?}");
        assert_eq!(plate.size.height, px(placed.rect.height()), "{density:?}");
        // The mark's box is the rectangle the treatment's art is clipped to.
        let mark = cx.debug_bounds("identity-mark").unwrap();
        assert_eq!(mark.size.width, px(placed.mask.width()), "{density:?}");
        assert_eq!(mark.size.height, px(placed.mask.height()), "{density:?}");
        assert!(mark.left() >= plate.left() && mark.right() <= plate.right());
        assert!(mark.top() >= plate.top() && mark.bottom() <= plate.bottom());
        // Whatever part was fitted to the plate ends inside it.
        for selector in [
            "identity-project",
            "identity-host",
            "identity-ordinal",
            "identity-code",
            "identity-initials",
        ] {
            if let Some(part) = cx.debug_bounds(selector) {
                assert!(
                    part.left() >= plate.left() && part.right() <= plate.right(),
                    "{density:?}: {selector} at {part:?} spills past {plate:?}"
                );
                assert!(
                    part.top() >= plate.top() && part.bottom() <= plate.bottom(),
                    "{density:?}: {selector} at {part:?} spills past {plate:?}"
                );
            }
        }
    }
}
